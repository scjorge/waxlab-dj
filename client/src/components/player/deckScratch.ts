// Scratch audio while the scrolling waveform is dragged: a forward or reversed copy of the track
// played at the drag speed.
import { DeckState } from './deckState';

export function createDeckScratch(d: DeckState) {
    const { rt, durationSec, currentSec } = d;

    function getReverseBuffer(buf: AudioBuffer): AudioBuffer | null {
        if (!rt.audioCtx) return null;
        if (rt.reverseBufferFor === buf && rt.activeReverseBuffer) return rt.activeReverseBuffer;
        const rev = rt.audioCtx.createBuffer(buf.numberOfChannels, buf.length, buf.sampleRate);
        for (let ch = 0; ch < buf.numberOfChannels; ch++) {
            const src = buf.getChannelData(ch);
            const dst = rev.getChannelData(ch);
            const len = src.length;
            for (let i = 0; i < len; i++) {
                dst[i] = src[len - 1 - i];
            }
        }
        rt.activeReverseBuffer = rev;
        rt.reverseBufferFor = buf;
        return rev;
    }

    function stopScratchAudio(immediate = false) {
        const src = rt.scratchSrc;
        const g = rt.scratchNodeGain;
        rt.scratchSrc = null;
        rt.scratchNodeGain = null;
        rt.scratchDir = 0;
        if (!src) return;
        if (immediate || !rt.audioCtx || !g) {
            try { src.stop(); } catch { /* already stopped */ }
            try { src.disconnect(); } catch { /* already stopped */ }
            try { g?.disconnect(); } catch { /* already stopped */ }
            return;
        }
        const now = rt.audioCtx.currentTime;
        try {
            g.gain.cancelScheduledValues(now);
            g.gain.setValueAtTime(g.gain.value, now);
            g.gain.linearRampToValueAtTime(0.0001, now + 0.01);
            src.stop(now + 0.012);
        } catch {
            try { src.stop(); } catch { /* already stopped */ }
        }
    }

    function updateScratchAudio() {
        if (!rt.isScrubbing || !rt.audioCtx || !rt.gainNode || !rt.activeBuffer) return;
        const now = rt.audioCtx.currentTime;
        const idleMs = performance.now() - rt.scratchLastMoveMs;
        if (idleMs > 28) {
            rt.scratchSmoothVel *= 0.45;
            if (Math.abs(rt.scratchSmoothVel) < 0.06) rt.scratchSmoothVel = 0;
        }
        if (Math.abs(rt.scratchSmoothVel) < 0.06) {
            if (rt.scratchNodeGain && rt.scratchSrc) {
                rt.scratchNodeGain.gain.setTargetAtTime(0, now, 0.008);
            }
            return;
        }

        const dir: 1 | -1 = rt.scratchSmoothVel > 0 ? 1 : -1;
        const rate = Math.min(4.0, Math.max(0.08, Math.abs(rt.scratchSmoothVel)));
        const estPos = rt.scratchDir === 1
            ? rt.scratchStartPos + (now - rt.scratchStartCtx) * rt.scratchRate
            : rt.scratchStartPos - (now - rt.scratchStartCtx) * rt.scratchRate;

        if (!rt.scratchSrc || rt.scratchDir !== dir || Math.abs(estPos - currentSec.value) > 0.06) {
            stopScratchAudio(false);
            const buf = dir === 1 ? rt.activeBuffer : getReverseBuffer(rt.activeBuffer);
            if (!buf) return;
            const offset = dir === 1
                ? Math.max(0, Math.min(durationSec.value - 0.02, currentSec.value))
                : Math.max(0, Math.min(durationSec.value - 0.02, durationSec.value - currentSec.value));

            const src = rt.audioCtx.createBufferSource();
            const g = rt.audioCtx.createGain();
            src.buffer = buf;
            src.playbackRate.setValueAtTime(rate, now);
            g.gain.setValueAtTime(0.001, now);
            g.gain.linearRampToValueAtTime(1.0, now + 0.008);
            src.connect(g);
            g.connect(rt.gainNode);
            src.start(now, offset);

            rt.scratchSrc = src;
            rt.scratchNodeGain = g;
            rt.scratchDir = dir;
            rt.scratchStartPos = currentSec.value;
            rt.scratchStartCtx = now;
            rt.scratchRate = rate;
        } else if (rt.scratchNodeGain) {
            rt.scratchStartPos = estPos;
            rt.scratchStartCtx = now;
            rt.scratchRate = rate;
            rt.scratchSrc.playbackRate.setTargetAtTime(rate, now, 0.012);
            rt.scratchNodeGain.gain.setTargetAtTime(1.0, now, 0.008);
        }
    }

    return { getReverseBuffer, stopScratchAudio, updateScratchAudio };
}
export type DeckScratch = ReturnType<typeof createDeckScratch>;
