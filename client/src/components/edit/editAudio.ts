// Audio resources: the AudioContext, peaks for drawing, on-demand decoding within a memory budget,
// the per-clip effects graph and the live track mix.
import { httpUrl } from '../../scripts/utils';
import { ensureHealthyAudioContext, registerAudioResetHandler, decodeAudioDataSafe } from '../../scripts/audioRecovery';
import { DawClip, clipTempoRatio, estimateNormGain } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditAudio(d: EditState & EditorLinks) {
    const {
        tracks, clips, undoStack, redoStack, bufferCache, trackMixNodes, playing, playheadSec,
        stretchCache, rt,
    } = d;

    async function ensureEditCtx(forceRecreate = false): Promise<AudioContext> {
        const res = await ensureHealthyAudioContext({
            ctx: rt.audioCtx,
            lastEpoch: rt.audioCtxEpoch,
            isPlaying: playing.value,
            forceRecreate,
        });
        rt.audioCtx = res.ctx;
        rt.audioCtxEpoch = res.epoch;
        if (res.recreated) {
            rt.reverbIr = undefined;
        }
        return rt.audioCtx;
    }

    const unregisterEditAudioReset = registerAudioResetHandler(() => {
        if (playing.value) return;
        if (rt.audioCtx) {
            const old = rt.audioCtx;
            rt.audioCtx = undefined;
            trackMixNodes.clear();
            rt.reverbIr = undefined;
            if (old.state !== 'closed') {
                try { old.close().catch(() => {}); } catch { /* best effort */ }
            }
        }
    });

    const PEAK_BINS = 4096;

    const shadeCache = new Map<string, string>();
    /** Opaque mix of a #rgb/#rrggbb color toward the clip body tone (t = 0 keeps the color). */

    function shadeColor(color: string, t: number): string {
        const key = `${color}|${t}`;
        const hit = shadeCache.get(key);
        if (hit) return hit;
        let out = color;
        const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(color.trim());
        if (m) {
            const h = m[1].length === 3 ? m[1].split('').map(ch => ch + ch).join('') : m[1];
            const bg = [30, 34, 40];
            const rgb = [0, 2, 4].map((i, j) => Math.round(parseInt(h.slice(i, i + 2), 16) * (1 - t) + bg[j] * t));
            out = `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})`;
        }
        shadeCache.set(key, out);
        return out;
    }

    /** peaks: interleaved min/max per bin; rms: per-bin RMS (backend peaks only). */

    const peaksCache = new Map<string, { peaks: Float32Array; bins: number; duration: number; rms?: Float32Array }>();

    function buildPeaks(buf: AudioBuffer): { peaks: Float32Array; bins: number; duration: number } {
        const data = buf.getChannelData(0);
        const len = data.length;
        const bins = Math.min(PEAK_BINS, Math.max(1, len));
        const peaks = new Float32Array(bins * 2);
        const samplesPerBin = len / bins;
        for (let b = 0; b < bins; b++) {
            const s0 = Math.floor(b * samplesPerBin);
            const s1 = Math.min(len, Math.max(s0 + 1, Math.floor((b + 1) * samplesPerBin)));
            let min = 1;
            let max = -1;
            const step = Math.max(1, Math.floor((s1 - s0) / 16));
            for (let i = s0; i < s1; i += step) {
                const v = data[i];
                if (v < min) min = v;
                if (v > max) max = v;
            }
            if (min > max) { min = 0; max = 0; }
            peaks[b * 2] = min;
            peaks[b * 2 + 1] = max;
        }
        return { peaks, bins, duration: buf.duration };
    }

    // Decoded PCM (~21 MB per stereo minute) is the Edit view's real memory cost. Waveforms are
    // drawn from backend peaks, and PCM is decoded on demand (clips around the playhead) and kept
    // in an LRU within this budget. Buffers of sounding sources are never evicted.
    const EDIT_AUDIO_BUDGET_BYTES = 300 * 1024 * 1024;
    /** Clips audible within this window must be decoded before playback starts. */

    const PLAY_PREP_AHEAD_SEC = 10;
    /** Clips starting within this window get scheduled on the audio clock. */

    const PLAY_SCHEDULE_AHEAD_SEC = 6;
    /** Clips starting within this window are decoded in the background while playing. */

    const PLAY_DECODE_AHEAD_SEC = 45;

    const PEAK_CONCURRENCY = 3;

    let bufferUseStamp = 0;

    const bufferLastUse = new WeakMap<AudioBuffer, number>();

    function markBufferUsed(b: AudioBuffer) {
        bufferLastUse.set(b, ++bufferUseStamp);
    }

    function bufferBytes(b: AudioBuffer) {
        return b.length * b.numberOfChannels * 4;
    }

    /** Over budget, evict least recently used audio, except what is sounding or needed around the
     *  playhead (so the budget may be exceeded when that window alone needs more). */

    function enforceEditAudioBudget() {
        const pinned = new Set<AudioBuffer>();
        for (const s of rt.activeSources) if (s.buffer) pinned.add(s.buffer);
        const neededKeys = new Set<string>();
        const ph = playheadSec.value;
        for (const c of clips.value) {
            if (!d.clipOverlaps(c, ph - 1, ph + PLAY_DECODE_AHEAD_SEC)) continue;
            neededKeys.add(c.path);
            const key = stretchKeyFor(c);
            if (key) neededKeys.add(key);
        }
        const entries: Array<{ map: Map<string, AudioBuffer>; key: string; buf: AudioBuffer }> = [];
        let total = 0;
        for (const map of [bufferCache, stretchCache]) {
            for (const [key, buf] of map) {
                total += bufferBytes(buf);
                if (!pinned.has(buf) && !neededKeys.has(key)) entries.push({ map, key, buf });
            }
        }
        if (total <= EDIT_AUDIO_BUDGET_BYTES) return;
        entries.sort((a, b) => (bufferLastUse.get(a.buf) || 0) - (bufferLastUse.get(b.buf) || 0));
        let evicted = 0;
        for (const e of entries) {
            if (total <= EDIT_AUDIO_BUDGET_BYTES) break;
            e.map.delete(e.key);
            total -= bufferBytes(e.buf);
            evicted++;
        }
        if (evicted > 0) requestWebviewGc();
    }

    let gcTimers: number[] = [];
    /** JSC frees dropped AudioBuffers only on a full collection, which an idle page may not run
     *  for minutes; the desktop shell can trigger one (no-op in a plain browser). A second pass
     *  catches buffers that stopped source nodes still held during the first one. */

    function requestWebviewGc(delayMs = 1500) {
        for (const t of gcTimers) window.clearTimeout(t);
        const send = () => {
            try { (window as any).ipc?.postMessage('gc'); } catch { /* best effort */ }
        };
        gcTimers = [window.setTimeout(send, delayMs), window.setTimeout(send, delayMs + 4000)];
    }

    const peakPromises = new Map<string, Promise<void>>();

    const peakFailures = new Set<string>();
    /** Waveform peaks computed by the backend, so drawing never needs decoded PCM. */

    function loadPeaks(path: string): Promise<void> {
        if (peaksCache.has(path) || peakFailures.has(path)) return Promise.resolve();
        const pending = peakPromises.get(path);
        if (pending) return pending;
        const epoch = rt.audioCacheEpoch;
        const p = (async () => {
            try {
                const res = await fetch(`${httpUrl()}/peaks?path=${encodeURIComponent(path)}`);
                if (!res.ok) throw new Error(`HTTP ${res.status}`);
                const arr = await res.arrayBuffer();
                const dv = new DataView(arr);
                const duration = dv.getFloat32(0, true);
                const bins = dv.getUint32(4, true);
                if (bins === 0 || arr.byteLength < 12 + bins * 3) throw new Error('bad peaks');
                const raw = new Int8Array(arr, 12, bins * 3);
                const rawU = new Uint8Array(arr, 12, bins * 3);
                const peaks = new Float32Array(bins * 2);
                const rms = new Float32Array(bins);
                for (let b = 0; b < bins; b++) {
                    peaks[b * 2] = raw[b * 3] / 127;
                    peaks[b * 2 + 1] = raw[b * 3 + 1] / 127;
                    rms[b] = rawU[b * 3 + 2] / 255;
                }
                if (epoch === rt.audioCacheEpoch) peaksCache.set(path, { peaks, bins, duration, rms });
            } catch {
                // Backend could not decode it: the browser decoder builds the peaks instead
                try {
                    await decodePath(path);
                } catch {
                    if (epoch === rt.audioCacheEpoch) peakFailures.add(path);
                }
            } finally {
                peakPromises.delete(path);
            }
        })();
        peakPromises.set(path, p);
        return p;
    }

    function stretchKeyFor(c: DawClip): string | undefined {
        const ratio = clipTempoRatio(c);
        const st = c.pitchSemitones || 0;
        if ((c.preservePitch && Math.abs(ratio - 1) > 0.002) || st !== 0) {
            return `${c.path}|${ratio.toFixed(4)}|${st}`;
        }
        return undefined;
    }

    // Drop audio no current clip references (deleted clips, old tempo/pitch variants); what is
    // still referenced is bounded by enforceEditAudioBudget. Peaks are tiny and kept for drawing.
    function pruneEditAudioCaches() {
        const usedPaths = new Set<string>();
        const usedStretch = new Set<string>();
        for (const c of clips.value) {
            usedPaths.add(c.path);
            const key = stretchKeyFor(c);
            if (key) usedStretch.add(key);
        }
        for (const key of Array.from(bufferCache.keys())) {
            if (!usedPaths.has(key)) bufferCache.delete(key);
        }
        // Peaks are a few KB each: also keep them for clips that undo/redo can bring back
        const peakPaths = new Set(usedPaths);
        for (const snapshot of [...undoStack.value, ...redoStack.value]) {
            for (const c of snapshot.clips || []) peakPaths.add(c.path);
        }
        for (const key of Array.from(peaksCache.keys())) {
            if (!peakPaths.has(key)) peaksCache.delete(key);
        }
        for (const key of Array.from(stretchCache.keys())) {
            if (!usedStretch.has(key)) stretchCache.delete(key);
        }
    }

    function schedulePruneEditAudioCaches() {
        if (rt.pruneTimer) window.clearTimeout(rt.pruneTimer);
        rt.pruneTimer = window.setTimeout(() => {
            rt.pruneTimer = undefined;
            pruneEditAudioCaches();
        }, 1500);
    }

    // Bumped when the editor releases its audio; decodes started before that must not refill caches.

    const decodePromises = new Map<string, Promise<AudioBuffer>>();

    function decodePath(path: string): Promise<AudioBuffer> {
        const cached = bufferCache.get(path);
        if (cached) {
            markBufferUsed(cached);
            if (!peaksCache.has(path)) {
                peaksCache.set(path, buildPeaks(cached));
            }
            return Promise.resolve(cached);
        }
        const pending = decodePromises.get(path);
        if (pending) return pending;
        const epoch = rt.audioCacheEpoch;
        let p: Promise<AudioBuffer> | undefined = undefined;
        p = (async () => {
            try {
                const res = await fetch(`${httpUrl()}/audio?path=${encodeURIComponent(path)}`);
                if (!res.ok) throw new Error(`HTTP ${res.status}`);
                const arr = await res.arrayBuffer();
                const buf = await decodeAudioDataSafe(arr, () => ensureEditCtx());
                if (epoch !== rt.audioCacheEpoch) return buf;
                if (!peaksCache.has(path)) {
                    peaksCache.set(path, buildPeaks(buf));
                }
                bufferCache.set(path, buf);
                markBufferUsed(buf);
                enforceEditAudioBudget();
                return buf;
            } finally {
                if (decodePromises.get(path) === p) decodePromises.delete(path);
            }
        })();
        decodePromises.set(path, p);
        return p;
    }

    function updateLiveTrackMix() {
        if (!rt.audioCtx) return;
        const now = rt.audioCtx.currentTime;
        for (const tr of tracks.value) {
            const nodes = trackMixNodes.get(tr.id);
            if (!nodes) continue;
            const g = d.isTrackAudible(tr) ? Math.pow(10, tr.volumeDb / 20) : 0;
            nodes.gain.gain.setValueAtTime(g, now);
            nodes.pan.pan.setValueAtTime(tr.pan, now);
        }
    }

    function getReverbIr(ctx: AudioContext): AudioBuffer {
        if (rt.reverbIr && rt.reverbIr.sampleRate === ctx.sampleRate) return rt.reverbIr;
        const len = Math.floor(ctx.sampleRate * 1.4);
        const ir = ctx.createBuffer(2, len, ctx.sampleRate);
        for (let ch = 0; ch < 2; ch++) {
            const data = ir.getChannelData(ch);
            for (let i = 0; i < len; i++) {
                data[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / len, 2.6);
            }
        }
        rt.reverbIr = ir;
        return ir;
    }

    
    function connectClipWithFx(ctx: AudioContext, buf: AudioBuffer, c: DawClip, src: AudioNode, dest: AudioNode) {
        let tail: AudioNode = src;

        if (c.hpfHz > 25) {
            const hpf = ctx.createBiquadFilter();
            hpf.type = 'highpass';
            hpf.frequency.value = c.hpfHz;
            tail.connect(hpf);
            rt.fxNodes.push(hpf);
            tail = hpf;
        }
        if (c.lpfHz < 19500) {
            const lpf = ctx.createBiquadFilter();
            lpf.type = 'lowpass';
            lpf.frequency.value = c.lpfHz;
            tail.connect(lpf);
            rt.fxNodes.push(lpf);
            tail = lpf;
        }
        if (Math.abs(c.eqLowDb) > 0.1) {
            const low = ctx.createBiquadFilter();
            low.type = 'lowshelf';
            low.frequency.value = 200;
            low.gain.value = c.eqLowDb;
            tail.connect(low);
            rt.fxNodes.push(low);
            tail = low;
        }
        if (Math.abs(c.eqMidDb) > 0.1) {
            const mid = ctx.createBiquadFilter();
            mid.type = 'peaking';
            mid.frequency.value = 1000;
            mid.Q.value = 0.9;
            mid.gain.value = c.eqMidDb;
            tail.connect(mid);
            rt.fxNodes.push(mid);
            tail = mid;
        }
        if (Math.abs(c.eqHighDb) > 0.1) {
            const high = ctx.createBiquadFilter();
            high.type = 'highshelf';
            high.frequency.value = 3500;
            high.gain.value = c.eqHighDb;
            tail.connect(high);
            rt.fxNodes.push(high);
            tail = high;
        }
        if (c.comp || c.normalize) {
            const comp = ctx.createDynamicsCompressor();
            comp.threshold.value = c.normalize ? -16 : -18;
            comp.ratio.value = c.normalize ? 6 : 4;
            comp.attack.value = 0.005;
            comp.release.value = 0.08;
            if (c.normalize) {
                const normGain = ctx.createGain();
                normGain.gain.value = estimateNormGain(buf, c.trimStart, c.trimEnd, c.loudnessLufs ?? -14);
                tail.connect(normGain);
                normGain.connect(comp);
                rt.fxNodes.push(normGain);
            } else {
                tail.connect(comp);
            }
            rt.fxNodes.push(comp);
            tail = comp;
        }
        if (c.delayMix > 0.02) {
            const dry = ctx.createGain();
            const wet = ctx.createGain();
            const delay = ctx.createDelay(1.0);
            const fb = ctx.createGain();
            const sum = ctx.createGain();
            dry.gain.value = 1 - c.delayMix * 0.4;
            wet.gain.value = c.delayMix;
            delay.delayTime.value = Math.max(0.05, Math.min(0.95, c.delayMs / 1000));
            fb.gain.value = 0.35;
            tail.connect(dry);
            dry.connect(sum);
            tail.connect(delay);
            delay.connect(fb);
            fb.connect(delay);
            delay.connect(wet);
            wet.connect(sum);
            rt.fxNodes.push(dry, wet, delay, fb, sum);
            tail = sum;
        }
        if (c.reverbMix > 0.02) {
            const dry = ctx.createGain();
            const wet = ctx.createGain();
            const conv = ctx.createConvolver();
            const sum = ctx.createGain();
            conv.buffer = getReverbIr(ctx);
            dry.gain.value = 1 - c.reverbMix * 0.35;
            wet.gain.value = c.reverbMix;
            tail.connect(dry);
            dry.connect(sum);
            tail.connect(conv);
            conv.connect(wet);
            wet.connect(sum);
            rt.fxNodes.push(dry, wet, conv, sum);
            tail = sum;
        }

        tail.connect(dest);
    }

    return {
        ensureEditCtx, unregisterEditAudioReset, PEAK_BINS, shadeCache, shadeColor, peaksCache, buildPeaks,
        EDIT_AUDIO_BUDGET_BYTES, PLAY_PREP_AHEAD_SEC, PLAY_SCHEDULE_AHEAD_SEC, PLAY_DECODE_AHEAD_SEC,
        PEAK_CONCURRENCY, bufferLastUse, markBufferUsed, bufferBytes, enforceEditAudioBudget,
        requestWebviewGc, peakPromises, peakFailures, loadPeaks, stretchKeyFor, pruneEditAudioCaches,
        schedulePruneEditAudioCaches, decodePromises, decodePath, updateLiveTrackMix, getReverbIr,
        estimateNormGain, connectClipWithFx,
    };
}
export type EditAudio = ReturnType<typeof createEditAudio>;
