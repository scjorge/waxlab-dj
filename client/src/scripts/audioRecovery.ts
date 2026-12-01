let sleepEpoch = 0;
let initialized = false;
let lastWallMs = Date.now();
let hiddenAtMs = 0;

function bumpSleepEpoch() {
    sleepEpoch += 1;
}

function initSleepTracker() {
    if (initialized || typeof window === 'undefined') return;
    initialized = true;
    lastWallMs = Date.now();

    window.setInterval(() => {
        const now = Date.now();
        if (now - lastWallMs > 30_000) {
            bumpSleepEpoch();
        }
        lastWallMs = now;
    }, 5000);

    if (typeof document !== 'undefined') {
        document.addEventListener('visibilitychange', () => {
            if (document.visibilityState === 'hidden') {
                hiddenAtMs = Date.now();
            } else if (document.visibilityState === 'visible') {
                if (hiddenAtMs > 0 && Date.now() - hiddenAtMs >= 45_000) {
                    bumpSleepEpoch();
                }
                hiddenAtMs = 0;
                lastWallMs = Date.now();
            }
        });
    }

    navigator.mediaDevices?.addEventListener?.('devicechange', () => {
        bumpSleepEpoch();
    });
}

initSleepTracker();

export function getAudioSleepEpoch(): number {
    return sleepEpoch;
}

export async function resumeWithTimeout(ctx: AudioContext, timeoutMs = 1500): Promise<boolean> {
    if ((ctx.state as string) === 'running') return true;
    if (ctx.state === 'closed') return false;
    let timer: number | undefined;
    try {
        await Promise.race([
            ctx.resume(),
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

    const shouldRecreate =
        !ctx ||
        ctx.state === 'closed' ||
        !!opts.forceRecreate ||
        (epoch > opts.lastEpoch && !opts.isPlaying);

    if (shouldRecreate) {
        if (ctx && ctx.state !== 'closed') {
            try {
                await Promise.race([
                    ctx.close(),
                    new Promise<void>((resolve) => window.setTimeout(resolve, 250)),
                ]);
            } catch {}
        }
        ctx = new AudioContext();
        recreated = true;
    }

    if (ctx && (ctx.state as string) !== 'running') {
        const ok = await resumeWithTimeout(ctx);
        if (!ok) {
            try {
                if (ctx.state !== 'closed') {
                    await Promise.race([
                        ctx.close(),
                        new Promise<void>((resolve) => window.setTimeout(resolve, 250)),
                    ]);
                }
            } catch {}
            ctx = new AudioContext();
            recreated = true;
            await resumeWithTimeout(ctx);
        }
    }

    return { ctx: ctx!, recreated, epoch: getAudioSleepEpoch() };
}

export function watchAudioClock(
    ctx: AudioContext,
    isStillPlaying: () => boolean,
    onStalled: () => void,
    delayMs = 400,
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
