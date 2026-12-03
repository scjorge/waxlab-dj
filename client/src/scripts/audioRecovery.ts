let sleepEpoch = 0;
let initialized = false;
let lastWallMs = Date.now();
let hiddenAtMs = 0;
/// Moment when audio output last stopped (0 = playing or never played)
let idleSinceMs = 0;
const IDLE_RECREATE_MS = 15_000;
const IDLE_TEARDOWN_MS = 30_000;
const SLEEP_GAP_MS = 15_000;
const HIDDEN_RECREATE_MS = 5_000;

const resetHandlers = new Set<() => void>();
let silentKickAudio: HTMLAudioElement | null = null;
// Tiny 1-sample silent 44.1kHz PCM WAV used solely to wake WebKit's AVFoundation/CoreAudio hardware route
const SILENT_WAV_DATA_URI = 'data:audio/wav;base64,UklGRigAAABXQVZFZm10IBIAAAABAAEARKwAAIhYAQACABAAAABkYXRhAgAAAAEA';

export function markAudioStart() {
    idleSinceMs = 0;
}

export function markAudioStop() {
    idleSinceMs = Date.now();
}

export function registerAudioResetHandler(handler: () => void): () => void {
    resetHandlers.add(handler);
    return () => {
        resetHandlers.delete(handler);
    };
}

function triggerReset() {
    sleepEpoch += 1;
    for (const handler of resetHandlers) {
        try {
            handler();
        } catch {}
    }
}

/// Synchronously kicks WebKit's native AVFoundation audio pipeline inside a user gesture or wake event
export function kickWebKitAudioRoute() {
    if (typeof Audio === 'undefined') return;
    try {
        if (!silentKickAudio) {
            silentKickAudio = new Audio(SILENT_WAV_DATA_URI);
            silentKickAudio.preload = 'auto';
            silentKickAudio.volume = 0.01;
        }
        silentKickAudio.currentTime = 0;
        const p = silentKickAudio.play();
        if (p && typeof p.catch === 'function') {
            p.catch(() => {});
        }
    } catch {}
}

function closeContextFireAndForget(ctx: AudioContext | null | undefined) {
    if (!ctx || ctx.state === 'closed') return;
    try {
        ctx.close().catch(() => {});
    } catch {}
}

function attachCtxListeners(ctx: AudioContext) {
    let wasRunning = (ctx.state as string) === 'running';
    ctx.addEventListener('statechange', () => {
        const st = ctx.state as string;
        if (st === 'running') {
            wasRunning = true;
        } else if (st === 'interrupted' || (wasRunning && st === 'suspended')) {
            sleepEpoch += 1;
        }
    });
}

function initSleepTracker() {
    if (initialized || typeof window === 'undefined') return;
    initialized = true;
    lastWallMs = Date.now();

    window.setInterval(() => {
        const now = Date.now();
        if (now - lastWallMs > SLEEP_GAP_MS) {
            triggerReset();
        } else if (idleSinceMs > 0 && now - idleSinceMs >= IDLE_TEARDOWN_MS) {
            // Proactively drop idle AudioContext so macOS CoreAudio doesn't orphan it over long pauses
            triggerReset();
        }
        lastWallMs = now;
    }, 5000);

    if (typeof document !== 'undefined') {
        document.addEventListener('visibilitychange', () => {
            if (document.visibilityState === 'hidden') {
                hiddenAtMs = Date.now();
            } else if (document.visibilityState === 'visible') {
                const hiddenDuration = hiddenAtMs > 0 ? Date.now() - hiddenAtMs : 0;
                const idleDuration = idleSinceMs > 0 ? Date.now() - idleSinceMs : 0;
                hiddenAtMs = 0;
                lastWallMs = Date.now();
                if (hiddenDuration >= HIDDEN_RECREATE_MS || idleDuration >= IDLE_RECREATE_MS) {
                    triggerReset();
                }
            }
        });
    }

    navigator.mediaDevices?.addEventListener?.('devicechange', () => {
        triggerReset();
    });

    // Native macOS NSWorkspace / screen unlock event dispatched by wry
    window.addEventListener('waxlab-system-wake', () => {
        lastWallMs = Date.now();
        triggerReset();
    });
    window.addEventListener('pageshow', () => triggerReset());
    window.addEventListener('focus', () => {
        if (idleSinceMs > 0 && Date.now() - idleSinceMs >= IDLE_RECREATE_MS) {
            triggerReset();
        }
    });
}

initSleepTracker();

export function getAudioSleepEpoch(): number {
    return sleepEpoch;
}

export async function resumeWithTimeout(
    ctx: AudioContext,
    timeoutMs = 1500,
    existingPromise?: Promise<void> | null,
): Promise<boolean> {
    if ((ctx.state as string) === 'running') return true;
    if (ctx.state === 'closed') return false;
    let timer: number | undefined;
    try {
        const p = existingPromise ?? ctx.resume();
        await Promise.race([
            p,
            new Promise<void>((resolve) => {
                timer = window.setTimeout(resolve, timeoutMs);
            }),
        ]);
    } catch {
        return false;
    } finally {
        if (timer !== undefined) {
            window.clearTimeout(timer);
        }
    }
    return (ctx.state as string) === 'running';
}

export async function ensureHealthyAudioContext(opts: {
    ctx: AudioContext | null | undefined;
    lastEpoch: number;
    isPlaying: boolean;
    forceRecreate?: boolean;
}): Promise<{ ctx: AudioContext; recreated: boolean; epoch: number }> {
    const epoch = getAudioSleepEpoch();
    let ctx = opts.ctx ?? null;
    let recreated = false;

    const stateStr = (ctx?.state as string | undefined) ?? 'closed';
    const shouldRecreate =
        !ctx ||
        stateStr === 'closed' ||
        stateStr === 'interrupted' ||
        !!opts.forceRecreate ||
        (epoch > opts.lastEpoch && !opts.isPlaying) ||
        (!opts.isPlaying && idleSinceMs > 0 && Date.now() - idleSinceMs >= IDLE_RECREATE_MS);

    let pendingResume: Promise<void> | null = null;

    if (shouldRecreate) {
        // Close old context without awaiting so synchronous user gesture activation stays intact
        closeContextFireAndForget(ctx);
        kickWebKitAudioRoute();
        ctx = new AudioContext();
        attachCtxListeners(ctx);
        recreated = true;
        if ((ctx.state as string) !== 'running') {
            pendingResume = ctx.resume().catch(() => {});
        }
    } else if (ctx && (ctx.state as string) !== 'running') {
        kickWebKitAudioRoute();
        pendingResume = ctx.resume().catch(() => {});
    }

    if (ctx && (ctx.state as string) !== 'running') {
        const ok = await resumeWithTimeout(ctx, 1500, pendingResume);
        if (!ok) {
            closeContextFireAndForget(ctx);
            kickWebKitAudioRoute();
            ctx = new AudioContext();
            attachCtxListeners(ctx);
            recreated = true;
            const retryResume = ctx.resume().catch(() => {});
            await resumeWithTimeout(ctx, 1500, retryResume);
        }
    }

    return { ctx: ctx!, recreated, epoch: getAudioSleepEpoch() };
}

let sharedOfflineCtx: OfflineAudioContext | null = null;

function getSharedOfflineCtx(): OfflineAudioContext | null {
    if (sharedOfflineCtx) return sharedOfflineCtx;
    const OfflineCtor = (window as any).OfflineAudioContext || (window as any).webkitOfflineAudioContext;
    if (!OfflineCtor) return null;
    try {
        sharedOfflineCtx = new OfflineCtor(1, 1, 44100);
    } catch {
        sharedOfflineCtx = null;
    }
    return sharedOfflineCtx;
}

/// Decodes audio without touching or keeping alive a hardware CoreAudio stream unless fallback is required
export async function decodeAudioDataSafe(
    arr: ArrayBuffer,
    fallbackCtx: () => Promise<AudioContext>,
): Promise<AudioBuffer> {
    const off = getSharedOfflineCtx();
    if (off) {
        try {
            const copy = arr.byteLength <= 16 * 1024 * 1024 ? arr.slice(0) : arr;
            return await off.decodeAudioData(copy);
        } catch {
            if (arr.byteLength > 16 * 1024 * 1024) {
                throw new Error('Failed to decode large audio buffer');
            }
        }
    }
    const ctx = await fallbackCtx();
    return await ctx.decodeAudioData(arr);
}

export function watchAudioClock(
    ctx: AudioContext,
    isStillPlaying: () => boolean,
    onStalled: () => void,
    delayMs = 350,
): () => void {
    const t0 = ctx.currentTime;
    const timer = window.setTimeout(() => {
        if (!isStillPlaying()) return;
        if ((ctx.state as string) !== 'running' || ctx.currentTime - t0 < 0.04) {
            onStalled();
        }
    }, delayMs);
    return () => window.clearTimeout(timer);
}
