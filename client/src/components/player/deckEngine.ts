// DJ deck audio engine: decoded (Web Audio) or streamed (<audio>) playback, keep-pitch time
// stretch, loops, end of track, and the render loop that follows the play position.
import { onUnmounted } from 'vue';
import { playbackOpt } from '../../scripts/playbackOptions';
import { httpUrl } from '../../scripts/utils';
import { ensureHealthyAudioContext, watchAudioClock, markAudioStart, markAudioStop, registerAudioResetHandler, decodeAudioDataSafe } from '../../scripts/audioRecovery';
import { detectBpmFromBuffer } from '../../scripts/bpm';
import { computeRgbWave, estimateGridPhase, parseServerWave } from '../../logic/playerDeck';
import { choosePlaybackRoute, NATIVE_STALL_MS } from '../../logic/playbackRoute';
import { DeckState, isLocalTrackPath, KEEP_PITCH_KEY } from './deckState';
import { DeckRender } from './deckRender';
import { DeckScratch } from './deckScratch';

export function createDeckEngine(d: DeckState & DeckRender & DeckScratch) {
    const {
        $1t, rt, decoding, durationSec, currentSec, pitchPct, loopActive, loopStartSec, loopEndSec,
        cuePointSec, gridOffsetSec, detectedBpm, pitchSemitones, keepPitch, streamMode, baseBpm,
        setTrackDuration, loadDeckMeta, flushPendingCueSave, drawAll, stopScratchAudio, updateScratchAudio
    } = d;

    function toggleKeepPitch() {
        keepPitch.value = !keepPitch.value;
        try { localStorage.setItem(KEEP_PITCH_KEY, String(keepPitch.value)); } catch { /* storage unavailable */ }
        if (streamMode.value) {
            if (rt.mediaEl) setMediaPreservesPitch(rt.mediaEl, keepPitch.value);
            return;
        }
        if (!keepPitch.value) {
            ++rt.stretchSeq;
            if (rt.stretchTimer) { clearTimeout(rt.stretchTimer); rt.stretchTimer = undefined; }
            const wasStretched = rt.stretchedBuffer !== null;
            rt.stretchedBuffer = null;
            rt.stretchedRate = 1;
            if (wasStretched && $1t.player.value.playing) {
                startSourceAt(getLivePositionSec());
            }
        } else if (Math.abs(pitchPct.value) >= 0.05) {
            scheduleKeepPitchStretch();
        }
    }

    function getMediaEl(): HTMLAudioElement {
        if (!rt.mediaEl) {
            rt.mediaEl = new Audio();
            rt.mediaEl.preload = 'auto';
            rt.mediaEl.addEventListener('ended', () => {
                if (streamMode.value && $1t.player.value.playing) handleTrackEnded();
            });
        }
        return rt.mediaEl;
    }

    function clearStallWatch() {
        if (rt.nativeStallTimer) clearTimeout(rt.nativeStallTimer);
        rt.nativeStallTimer = undefined;
    }

    function releaseMedia() {
        clearStallWatch();
        if (!rt.mediaEl) return;
        rt.mediaEl.onerror = null;
        rt.mediaEl.onloadedmetadata = null;
        try { rt.mediaEl.pause(); } catch { /* already stopped */ }
        if (rt.mediaEl.getAttribute('src')) {
            rt.mediaEl.removeAttribute('src');
            try { rt.mediaEl.load(); } catch { /* already stopped */ }
        }
    }

    function setMediaPreservesPitch(el: HTMLAudioElement, on: boolean) {
        el.preservesPitch = on;
        (el as any).webkitPreservesPitch = on;
    }

    /// Shared end-of-track handling (buffer source and <audio>)
    function handleTrackEnded() {
        rt.cancelClockWatch?.();
        rt.cancelClockWatch = null;
        rt.sourceNode = null;
        $1t.player.value.playing = false;
        currentSec.value = 0;
        $1t.player.value.position = 0;
        if ($1t.onPlayerTrackEnded && $1t.onPlayerTrackEnded()) {
            return;
        }
        if (playbackOpt($1t.settings.value, 'autoPlayNext')) {
            $1t.player.value.wasPlaying = true;
            $1t.onQuickTagEvent('changeTrack', { offset: 1 });
        }
    }

    async function shouldStream(path: string): Promise<{ stream: boolean; durationSec: number }> {
        if (!isLocalTrackPath(path)) return { stream: false, durationSec: 0 };
        try {
            const resp = await fetch(`${httpUrl()}/audio_info?path=${encodeURIComponent(path)}`);
            if (!resp.ok) return { stream: false, durationSec: 0 };
            const info = await resp.json();
            const dur = typeof info?.durationMs === 'number' ? info.durationMs / 1000 : 0;
            const el = getMediaEl();
            const route = choosePlaybackRoute({
                mime: info?.mime,
                canPlayType: (mime) => el.canPlayType(mime),
                durationSec: dur,
                alwaysStream: !!$1t.settings.value.alwaysStream,
            });
            return { stream: route === 'native', durationSec: dur };
        } catch {
            return { stream: false, durationSec: 0 };
        }
    }

    async function loadStreamed(path: string, seq: number, headerDurationSec: number) {
        streamMode.value = true;
        rt.streamWaveDuration = false;
        const el = getMediaEl();
        setMediaPreservesPitch(el, keepPitch.value);
        el.playbackRate = 1 + pitchPct.value / 100;
        el.volume = Math.max(0, Math.min(1, $1t.player.value.volume ?? 0.5));
        // Format the webview cannot play after all (an error, or a load that never starts): the
        // backend decodes it instead (6.8)
        const fallBackToDecoded = () => {
            clearStallWatch();
            if (seq !== rt.loadSeq || !streamMode.value) return;
            // R-041: play pressed while the native load was pending keeps playing once decoded
            const resume = rt.pendingAutoPlay || $1t.player.value.playing;
            streamMode.value = false;
            releaseMedia();
            $1t.player.value.playing = false;
            rt.pendingAutoPlay = resume;
            loadBuffered(path, seq);
        };
        clearStallWatch();
        rt.nativeStallTimer = setTimeout(fallBackToDecoded, NATIVE_STALL_MS);
        el.onerror = fallBackToDecoded;
        el.onloadedmetadata = () => {
            clearStallWatch();
            if (seq !== rt.loadSeq || rt.streamWaveDuration) return;
            if (Number.isFinite(el.duration) && el.duration > 0) setTrackDuration(el.duration);
        };
        el.src = `${httpUrl()}/audio_file?path=${encodeURIComponent(path)}`;
        el.load();
        detectedBpm.value = 0;
        setTrackDuration(headerDurationSec);
        drawAll();
        if (rt.pendingAutoPlay) enginePlay();

        // Waveform is computed by the backend while the track already plays
        try {
            const resp = await fetch(`${httpUrl()}/waveform?path=${encodeURIComponent(path)}`);
            if (resp.status !== 200 || seq !== rt.loadSeq) return;
            const wave = parseServerWave(await resp.arrayBuffer());
            if (!wave || seq !== rt.loadSeq) return;
            rt.activeWave = wave;
            // Decoded length beats header duration (broken VBR headers report hours for 30 min files)
            const realDur = wave.low.length / wave.bucketsPerSec;
            if (realDur > 1) {
                rt.streamWaveDuration = true;
                setTrackDuration(realDur);
            }
            if (!rt.hasSavedGridOffset && baseBpm.value > 0) {
                gridOffsetSec.value = estimateGridPhase(wave, baseBpm.value);
            }
            drawAll();
        } catch {
            // Playback keeps working without a waveform
        } finally {
            if (seq === rt.loadSeq) decoding.value = false;
        }
    }

    function startStreamAt(offsetSec: number) {
        const el = rt.mediaEl;
        if (!el) return;
        let clamped = Math.max(0, Math.min(Math.max(0, durationSec.value - 0.05), offsetSec));
        const hasValidLoop = loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null && loopEndSec.value > loopStartSec.value + 0.02;
        if (hasValidLoop && (clamped < loopStartSec.value! || clamped >= loopEndSec.value!)) {
            clamped = loopStartSec.value!;
        }
        try { el.currentTime = clamped; } catch { /* not seekable yet */ }
        currentSec.value = clamped;
        $1t.player.value.position = Math.round(clamped * 1000);
        $1t.player.value.playing = true;
        const myPath = rt.loadedPath;
        el.play().then(() => markAudioStart()).catch(() => {
            // A source the webview cannot play rejects play() before (or after, by engine) its
            // error event: the fallback to the decoded route resumes playback (R-041)
            if (el.error) return;
            if (rt.loadedPath === myPath && streamMode.value) $1t.player.value.playing = false;
        });
    }

    // No decoded-track cache: only the loaded track (and its time-stretched copy) stays in memory.

    function teardownIdleAudioCtx() {
        if ($1t.player.value.playing || rt.isScrubbing) return;
        stopSource();
        stopScratchAudio(true);
        rt.activeReverseBuffer = null;
        rt.reverseBufferFor = null;
        if (rt.gainNode) {
            try { rt.gainNode.disconnect(); } catch { /* already stopped */ }
            rt.gainNode = null;
        }
        if (rt.audioCtx) {
            const old = rt.audioCtx;
            rt.audioCtx = null;
            if (old.state !== 'closed') {
                try { old.close().catch(() => {}); } catch { /* already closed */ }
            }
        }
    }

    const unregisterAudioReset = registerAudioResetHandler(teardownIdleAudioCtx);

    onUnmounted(() => {
        unregisterAudioReset();
        rt.cancelClockWatch?.();
        rt.cancelClockWatch = null;
    });

    async function ensureCtx(forceRecreate = false) {
        const res = await ensureHealthyAudioContext({
            ctx: rt.audioCtx,
            lastEpoch: rt.audioCtxEpoch,
            isPlaying: $1t.player.value.playing,
            forceRecreate,
        });
        rt.audioCtx = res.ctx;
        rt.audioCtxEpoch = res.epoch;

        if (res.recreated || !rt.gainNode) {
            stopSource();
            stopScratchAudio(true);
            rt.activeReverseBuffer = null;
            rt.reverseBufferFor = null;
            rt.gainNode = rt.audioCtx.createGain();
            rt.gainNode.gain.value = $1t.player.value.volume ?? 0.5;
            rt.gainNode.connect(rt.audioCtx.destination);
        }
    }

    function scheduleKeepPitchStretch() {
        if (rt.stretchTimer) {
            clearTimeout(rt.stretchTimer);
            rt.stretchTimer = undefined;
        }
        const seq = ++rt.stretchSeq;
        const path = rt.loadedPath;
        const rate = 1 + pitchPct.value / 100;
        if (!keepPitch.value || Math.abs(pitchPct.value) < 0.05 || !path) {
            const wasStretched = rt.stretchedBuffer !== null;
            rt.stretchedBuffer = null;
            rt.stretchedRate = 1;
            if (wasStretched && $1t.player.value.playing) {
                startSourceAt(getLivePositionSec());
            }
            return;
        }

        rt.stretchTimer = window.setTimeout(async () => {
            if (seq !== rt.stretchSeq || path !== rt.loadedPath || !keepPitch.value) return;
            try {
                const resp = await fetch(`${httpUrl()}/audio_stretch?path=${encodeURIComponent(path)}&ratio=${rate.toFixed(5)}&semitones=0`);
                if (!resp.ok || seq !== rt.stretchSeq || path !== rt.loadedPath) return;
                const arr = await resp.arrayBuffer();
                if (seq !== rt.stretchSeq || path !== rt.loadedPath) return;
                const buf = await decodeAudioDataSafe(arr, async () => {
                    await ensureCtx();
                    return rt.audioCtx!;
                });
                if (seq !== rt.stretchSeq || path !== rt.loadedPath || !keepPitch.value) return;
                rt.stretchedBuffer = buf;
                rt.stretchedRate = rate;
                rt.stretchedForPath = path;
                if ($1t.player.value.playing) {
                    startSourceAt(getLivePositionSec());
                }
            } catch {
                // Keep playing rt.activeBuffer smoothly if stretch fails
            }
        }, 180);
    }

    function stopSource() {
        if (rt.mediaEl && !rt.mediaEl.paused) {
            try { rt.mediaEl.pause(); } catch { /* already stopped */ }
        }
        markAudioStop();
        rt.cancelClockWatch?.();
        rt.cancelClockWatch = null;
        if (rt.sourceNode) {
            rt.sourceNode.onended = null;
            try { rt.sourceNode.stop(); } catch { /* already stopped */ }
            try { rt.sourceNode.disconnect(); } catch { /* already stopped */ }
            rt.sourceNode = null;
        }
    }

    function getLivePositionSec(): number {
        if (streamMode.value) {
            if (!rt.mediaEl || !$1t.player.value.playing) return currentSec.value;
            return Math.max(0, Math.min(durationSec.value, rt.mediaEl.currentTime));
        }
        if (!rt.sourceNode || !$1t.player.value.playing || !rt.audioCtx) return currentSec.value;
        const rate = 1 + pitchPct.value / 100;
        // currentTime is when samples enter the graph; what is heard lags by the output latency.
        const latency = (rt.audioCtx.outputLatency || 0) + (rt.audioCtx.baseLatency || 0);
        const elapsed = Math.max(0, rt.audioCtx.currentTime - rt.startCtxTime - latency) * rate;
        let pos = rt.startOffsetSec + elapsed;
        if (loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null && loopEndSec.value > loopStartSec.value) {
            const len = loopEndSec.value - loopStartSec.value;
            if (pos >= loopEndSec.value) {
                pos = loopStartSec.value + ((pos - loopStartSec.value) % len);
            }
        }
        return Math.max(0, Math.min(durationSec.value, pos));
    }

    async function startSourceAt(offsetSec: number, forceRecreate = false, stallRetries = 2) {
        if (streamMode.value) {
            ++rt.playStartSeq;
            startStreamAt(offsetSec);
            return;
        }
        if (!rt.activeBuffer) return;
        const myStartSeq = ++rt.playStartSeq;
        rt.cancelClockWatch?.();
        rt.cancelClockWatch = null;
        await ensureCtx(forceRecreate);
        if (myStartSeq !== rt.playStartSeq || !rt.activeBuffer || !rt.audioCtx || !rt.gainNode) return;
        stopSource();

        let clamped = Math.max(0, Math.min(durationSec.value - 0.01, offsetSec));
        const hasValidLoop = loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null && loopEndSec.value > loopStartSec.value + 0.02;
        if (hasValidLoop && (clamped < loopStartSec.value! || clamped >= loopEndSec.value!)) {
            clamped = loopStartSec.value!;
        }

        const rate = 1 + pitchPct.value / 100;
        const useStretched = keepPitch.value && Math.abs(pitchPct.value) >= 0.05 && rt.stretchedBuffer !== null && rt.stretchedForPath === rt.loadedPath;
        const buf = useStretched ? rt.stretchedBuffer! : rt.activeBuffer;
        const bufRate = useStretched ? rt.stretchedRate : 1;

        const ctx = rt.audioCtx;
        const makeSource = (b: AudioBuffer, dest: AudioNode) => {
            const s = ctx.createBufferSource();
            s.buffer = b;
            s.playbackRate.setValueAtTime(rate / bufRate, ctx.currentTime);
            s.detune.setValueAtTime(pitchSemitones.value * 100, ctx.currentTime);
            if (hasValidLoop) {
                s.loop = true;
                s.loopStart = loopStartSec.value! / bufRate;
                s.loopEnd = loopEndSec.value! / bufRate;
            }
            s.connect(dest);
            return s;
        };

        const src = makeSource(buf, rt.gainNode);

        src.onended = () => {
            if (rt.sourceNode !== src) return;
            handleTrackEnded();
        };

        const now = ctx.currentTime;
        rt.startCtxTime = now;
        rt.startOffsetSec = clamped;
        currentSec.value = clamped;
        $1t.player.value.position = Math.round(clamped * 1000);
        src.start(0, clamped / bufRate);
        markAudioStart();
        rt.sourceNode = src;
        $1t.player.value.playing = true;

        if (stallRetries > 0) {
            rt.cancelClockWatch = watchAudioClock(
                ctx,
                () => myStartSeq === rt.playStartSeq && rt.sourceNode === src && $1t.player.value.playing,
                () => {
                    startSourceAt(getLivePositionSec(), true, stallRetries - 1);
                },
            );
        }
    }

    function enginePlay() {
        $1t.onLocalAudioPlay();
        if (streamMode.value) {
            rt.pendingAutoPlay = false;
            const pos = currentSec.value >= durationSec.value - 0.05 ? 0 : currentSec.value;
            startSourceAt(pos);
            return;
        }
        if (!rt.activeBuffer) {
            if (decoding.value) rt.pendingAutoPlay = true;
            return;
        }
        rt.pendingAutoPlay = false;
        const pos = currentSec.value >= durationSec.value - 0.05 ? 0 : currentSec.value;
        startSourceAt(pos);
    }

    function enginePause() {
        rt.cuePreviewing = false;
        rt.pendingAutoPlay = false;
        if ($1t.player.value.playing) {
            currentSec.value = getLivePositionSec();
            $1t.player.value.position = Math.round(currentSec.value * 1000);
        }
        stopSource();
        $1t.player.value.playing = false;
    }

    function engineSeek(posMs: number, allowPlayOnSeek = true) {
        const sec = Math.max(0, Math.min(durationSec.value, posMs / 1000));
        currentSec.value = sec;
        $1t.player.value.position = Math.round(sec * 1000);
        if ($1t.player.value.playing || (allowPlayOnSeek && playbackOpt($1t.settings.value, 'playOnSeek'))) {
            startSourceAt(sec);
        }
        drawAll();
    }

    function engineSetVolume(vol: number) {
        if (rt.mediaEl) rt.mediaEl.volume = Math.max(0, Math.min(1, vol));
        if (rt.gainNode && rt.audioCtx) {
            rt.gainNode.gain.setValueAtTime(Math.max(0, Math.min(1, vol)), rt.audioCtx.currentTime);
        }
    }

    function engineStop() {
        flushPendingCueSave();
        rt.beatGridDirty = false;
        rt.cuePreviewing = false;
        rt.pendingAutoPlay = false;
        stopSource();
        $1t.player.value.playing = false;
        $1t.player.value.wasPlaying = false;
        rt.activeBuffer = null;
        rt.activeWave = null;
        rt.stretchedBuffer = null;
        rt.stretchedRate = 1;
        ++rt.stretchSeq;
        rt.activeReverseBuffer = null;
        rt.reverseBufferFor = null;
        releaseMedia();
        streamMode.value = false;
        rt.loadedPath = '';
        durationSec.value = 0;
        currentSec.value = 0;
        cuePointSec.value = null;
        loopActive.value = false;
        loopStartSec.value = null;
        loopEndSec.value = null;
        drawAll();
    }

    async function engineLoadTrack(path: string) {
        flushPendingCueSave();
        rt.beatGridDirty = false;
        rt.cuePreviewing = false;
        const seq = ++rt.loadSeq;
        const shouldAutoPlay = playbackOpt($1t.settings.value, 'continuePlayback') && (rt.pendingAutoPlay || $1t.player.value.wasPlaying || $1t.player.value.playing);
        rt.pendingAutoPlay = shouldAutoPlay;
        stopSource();
        stopScratchAudio(true);
        // The reversed copy (scratch) belongs to the previous track; don't keep it alive
        rt.activeReverseBuffer = null;
        rt.reverseBufferFor = null;
        $1t.player.value.playing = false;
        $1t.player.value.wasPlaying = false;
        rt.loadedPath = path;
        currentSec.value = 0;
        $1t.player.value.position = 0;
        loopActive.value = false;
        loopStartSec.value = null;
        loopEndSec.value = null;
        pitchPct.value = 0;
        loadDeckMeta(path);
        if (isLocalTrackPath(path)) {
            $1t.send('trackCuesLoad', { path });
        }

        // Populate metadata from QuickTag track immediately
        const qt = $1t.quickTag.value.tracks.find(t => t.path === path);
        if (qt) {
            $1t.player.value.title = qt.title || path.split(/[\\/]/).pop();
            $1t.player.value.artists = qt.artists || [];
        } else {
            $1t.player.value.title = path.split(/[\\/]/).pop();
            $1t.player.value.artists = [];
        }
        $1t.player.value.updateCurrentHistoryMeta($1t.player.value.title, $1t.player.value.artists);

        rt.stretchedBuffer = null;
        rt.stretchedRate = 1;
        ++rt.stretchSeq;
        if (rt.stretchTimer) { clearTimeout(rt.stretchTimer); rt.stretchTimer = undefined; }

        releaseMedia();
        streamMode.value = false;
        decoding.value = true;
        rt.activeBuffer = null;
        rt.activeWave = null;
        drawAll();

        const mode = await shouldStream(path);
        if (seq !== rt.loadSeq) return;
        if (mode.stream) {
            await loadStreamed(path, seq, mode.durationSec);
            return;
        }
        await loadBuffered(path, seq);
    }

    async function loadBuffered(path: string, seq: number) {
        decoding.value = true;
        try {
            const resp = await fetch(`${httpUrl()}/audio?path=${encodeURIComponent(path)}`);
            if (!resp.ok || seq !== rt.loadSeq) return;
            const arr = await resp.arrayBuffer();
            if (seq !== rt.loadSeq) return;
            const buf = await decodeAudioDataSafe(arr, async () => {
                await ensureCtx();
                return rt.audioCtx!;
            });
            if (seq !== rt.loadSeq) return;
            const wave = computeRgbWave(buf);
            const autoBpm = detectBpmFromBuffer(buf);
            rt.activeBuffer = buf;
            rt.activeWave = wave;
            detectedBpm.value = autoBpm;
            durationSec.value = buf.duration;
            $1t.player.value.duration = Math.round(buf.duration * 1000);
            if (!rt.hasSavedGridOffset) {
                const bpmForGrid = baseBpm.value > 0 ? baseBpm.value : autoBpm;
                gridOffsetSec.value = estimateGridPhase(wave, bpmForGrid);
            }
            drawAll();
            if (rt.pendingAutoPlay) enginePlay();
        } catch {
            // Ignore decode errors for unsupported/missing files
        } finally {
            if (seq === rt.loadSeq) decoding.value = false;
        }
    }

    function startRenderLoop() {
        const loop = () => {
            if (rt.isScrubbing) {
                updateScratchAudio();
            } else if ($1t.player.value.playing) {
                let pos = getLivePositionSec();
                if (streamMode.value && rt.mediaEl && loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null
                    && loopEndSec.value > loopStartSec.value + 0.02 && pos >= loopEndSec.value) {
                    try { rt.mediaEl.currentTime = loopStartSec.value; } catch { /* not seekable yet */ }
                    pos = loopStartSec.value;
                }
                currentSec.value = pos;
                $1t.player.value.position = Math.round(pos * 1000);
            }
            drawAll();
            rt.rafId = requestAnimationFrame(loop);
        };
        rt.rafId = requestAnimationFrame(loop);
    }

    return {
        toggleKeepPitch, handleTrackEnded, releaseMedia, setMediaPreservesPitch, ensureCtx,
        scheduleKeepPitchStretch, stopSource, getLivePositionSec, startSourceAt, enginePlay, enginePause,
        engineSeek, engineSetVolume, engineStop, engineLoadTrack, startRenderLoop,
    };
}
export type DeckEngine = ReturnType<typeof createDeckEngine>;
