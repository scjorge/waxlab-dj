// Playback: time-stretched clip audio, scheduling clips ahead of the playhead, start / pause /
// stop, metronome, and the per-frame tick.
import { httpUrl } from '../../scripts/utils';
import { watchAudioClock, markAudioStart, markAudioStop } from '../../scripts/audioRecovery';
import { DawClip, clipTempoRatio, clipTimelineDuration } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditPlayback(d: EditState & EditorLinks) {
    const {
        tracks, clips, rangeSelection, bufferCache, trackMixNodes, decodingCount, playing, loop, metronome,
        playheadSec, markerSec, bpm, stretchCache, arrangementEndSec, hasRange, $1t, rt,
    } = d;

    function togglePlay() {
        if (playing.value) {
            pausePlayback();
        } else {
            if (!rt.playFromPlayheadOnce) {
                playheadSec.value = markerSec.value;
            }
            rt.playFromPlayheadOnce = false;
            startPlayback();
        }
    }

    function restartIfPlaying() {
        if (playing.value) startPlayback();
    }

    const stretchPromises = new Map<string, Promise<AudioBuffer>>();

    let playSessionSeq = 0;

    async function decodeStretchedPath(path: string, ratio: number, semitones = 0): Promise<AudioBuffer> {
        const key = `${path}|${ratio.toFixed(4)}|${semitones}`;
        const cached = stretchCache.get(key);
        if (cached) {
            d.markBufferUsed(cached);
            return cached;
        }
        const existing = stretchPromises.get(key);
        if (existing) return existing;

        const epoch = rt.audioCacheEpoch;
        const p = (async () => {
            const ctx = await d.ensureEditCtx();
            decodingCount.value += 1;
            try {
                const res = await fetch(`${httpUrl()}/audio_stretch?path=${encodeURIComponent(path)}&ratio=${ratio.toFixed(5)}&semitones=${semitones}`);
                if (!res.ok) throw new Error(`HTTP ${res.status}`);
                const arr = await res.arrayBuffer();
                const buf = await ctx.decodeAudioData(arr);
                if (epoch === rt.audioCacheEpoch) {
                    stretchCache.set(key, buf);
                    d.markBufferUsed(buf);
                    d.enforceEditAudioBudget();
                }
                return buf;
            } finally {
                decodingCount.value = Math.max(0, decodingCount.value - 1);
                stretchPromises.delete(key);
            }
        })();
        stretchPromises.set(key, p);
        return p;
    }

    function clipOverlaps(c: DawClip, t0: number, t1: number) {
        const start = c.timelineStart;
        return start + clipTimelineDuration(c) > t0 && start < t1;
    }

    /** Decode what a clip plays: its time-stretched copy when it needs one (raw only as fallback). */

    function ensureClipAudio(c: DawClip): Promise<unknown> {
        const key = d.stretchKeyFor(c);
        if (key) {
            if (stretchCache.has(key)) return Promise.resolve();
            return decodeStretchedPath(c.path, clipTempoRatio(c), c.pitchSemitones || 0)
                .catch(() => d.decodePath(c.path))
                .catch(() => undefined);
        }
        if (bufferCache.has(c.path)) return Promise.resolve();
        return d.decodePath(c.path).catch(() => undefined);
    }

    const scheduledClipIds = new Set<string>();

    const requestedClipIds = new Set<string>();

    let lastScheduleCheck = 0;

    /** Schedule clips starting soon (decoding further ones ahead); `fromTl` is the earliest
     *  timeline point a late clip may still start from. */

    function scheduleUpcomingClips(ctx: AudioContext, curTl: number, fromTl: number) {
        for (const c of clips.value) {
            if (scheduledClipIds.has(c.id)) continue;
            const start = c.timelineStart;
            if (start + clipTimelineDuration(c) <= curTl) continue;
            if (start > curTl + d.PLAY_SCHEDULE_AHEAD_SEC) {
                if (start <= curTl + d.PLAY_DECODE_AHEAD_SEC && !requestedClipIds.has(c.id)) {
                    requestedClipIds.add(c.id);
                    ensureClipAudio(c);
                }
                continue;
            }
            if (scheduleClip(ctx, c, fromTl)) {
                scheduledClipIds.add(c.id);
            } else if (!requestedClipIds.has(c.id)) {
                requestedClipIds.add(c.id);
                ensureClipAudio(c);
            }
        }
    }

    /** WebKit keeps stopped source nodes reachable until their AudioContext closes; dropping the
     *  node's buffer lets an evicted AudioBuffer actually be freed. */

    function releaseSourceBuffer(s: AudioBufferSourceNode) {
        try { s.buffer = null; } catch { /* best effort */ }
    }

    /** Returns false when the clip's audio is not decoded yet. */

    function scheduleClip(ctx: AudioContext, c: DawClip, fromTl: number): boolean {
        const mix = trackMixNodes.get(c.trackId);
        if (!mix) return true;
        const ratio = clipTempoRatio(c);
        const key = d.stretchKeyFor(c);
        const stretchedBuf = key ? stretchCache.get(key) : undefined;
        const buf = stretchedBuf || bufferCache.get(c.path);
        if (!buf) return false;
        d.markBufferUsed(buf);
        const usingStretched = !!stretchedBuf;

        const clipLen = clipTimelineDuration(c);
        const startTl = Math.max(c.timelineStart, fromTl);
        if (c.timelineStart + clipLen <= startTl) return true;
        const when = Math.max(ctx.currentTime, rt.playStartCtxTime + (startTl - rt.playStartTimelineSec));
        const offsetInClip = Math.max(0, startTl - c.timelineStart);
        const playDur = clipLen - offsetInClip;
        if (playDur <= 0.01) return true;

        const rawOffset = usingStretched
            ? (c.trimStart / ratio) + offsetInClip
            : c.trimStart + offsetInClip * ratio;
        const bufferOffset = Math.max(0, Math.min(Math.max(0, buf.duration - 0.02), rawOffset));
        const rawPlayLen = usingStretched ? playDur : playDur * ratio;
        const playLen = Math.max(0.01, Math.min(buf.duration - bufferOffset, rawPlayLen));

        const src = ctx.createBufferSource();
        src.buffer = buf;
        if (!usingStretched && Math.abs(ratio - 1) > 0.002) {
            src.playbackRate.setValueAtTime(ratio, when);
        }
        const clipGain = ctx.createGain();
        const baseGain = Math.pow(10, Number(c.gainDb) || 0 ? (Number(c.gainDb) / 20) : 0);
        clipGain.gain.setValueAtTime(baseGain, when);

        if (c.fadeIn > 0.01 && offsetInClip < c.fadeIn) {
            const frac = offsetInClip / c.fadeIn;
            clipGain.gain.setValueAtTime(baseGain * frac, when);
            clipGain.gain.linearRampToValueAtTime(baseGain, when + (c.fadeIn - offsetInClip));
        }
        if (c.fadeOut > 0.01) {
            const fadeOutStartInClip = clipLen - c.fadeOut;
            if (offsetInClip >= fadeOutStartInClip) {
                const frac = Math.max(0, (clipLen - offsetInClip) / c.fadeOut);
                clipGain.gain.setValueAtTime(baseGain * frac, when);
                clipGain.gain.linearRampToValueAtTime(0, when + playDur);
            } else {
                const delay = fadeOutStartInClip - offsetInClip;
                clipGain.gain.setValueAtTime(baseGain, when + delay);
                clipGain.gain.linearRampToValueAtTime(0, when + playDur);
            }
        }

        src.connect(clipGain);
        d.connectClipWithFx(ctx, buf, c, clipGain, mix.gain);
        // Finished sources stop pinning their buffer, so the budget can evict it
        src.onended = () => {
            const i = rt.activeSources.indexOf(src);
            if (i >= 0) rt.activeSources.splice(i, 1);
            releaseSourceBuffer(src);
        };
        src.start(when, bufferOffset, playLen);
        rt.activeSources.push(src);
        return true;
    }

    async function startPlayback(forceRecreate = false, stallRetries = 2) {
        if (clips.value.length === 0) return;
        await d.ensureEditCtx(forceRecreate);
        if ($1t.player.value.playing) $1t.player.value.pause();

        stopSourcesOnly();
        const mySeq = ++playSessionSeq;

        const endSec = arrangementEndSec.value;
        if (loop.value && hasRange.value && rangeSelection.value) {
            const rs = rangeSelection.value;
            if (playheadSec.value < rs.startSec - 0.01 || playheadSec.value >= rs.endSec - 0.01) {
                playheadSec.value = rs.startSec;
            }
        } else if (playheadSec.value >= endSec - 0.01) {
            playheadSec.value = 0;
        }

        // Only clips audible in the first seconds must be decoded before starting; the rest is
        // decoded and scheduled while playing, so memory stays within the budget.
        const startTl = playheadSec.value;
        const prepTasks = clips.value
            .filter(c => clipOverlaps(c, startTl, startTl + d.PLAY_PREP_AHEAD_SEC))
            .map(c => ensureClipAudio(c));
        if (prepTasks.length > 0) {
            decodingCount.value += 1;
            try {
                await Promise.all(prepTasks);
            } finally {
                decodingCount.value = Math.max(0, decodingCount.value - 1);
            }
            if (mySeq !== playSessionSeq) return;
        }

        const ctx = await d.ensureEditCtx();
        if (mySeq !== playSessionSeq) return;

        const now = ctx.currentTime;
        rt.playStartCtxTime = now;
        rt.playStartTimelineSec = startTl;
        playing.value = true;
        scheduledClipIds.clear();
        requestedClipIds.clear();
        lastScheduleCheck = now;

        for (const tr of tracks.value) {
            const trGain = ctx.createGain();
            const trPan = ctx.createStereoPanner();
            const volDb = Number(tr.volumeDb) || 0;
            const panVal = Math.max(-1, Math.min(1, Number(tr.pan) || 0));
            trGain.gain.setValueAtTime(d.isTrackAudible(tr) ? Math.pow(10, volDb / 20) : 0, now);
            trPan.pan.setValueAtTime(panVal, now);
            trGain.connect(trPan);
            trPan.connect(ctx.destination);
            trackMixNodes.set(tr.id, { gain: trGain, pan: trPan });
        }
        scheduleUpcomingClips(ctx, startTl, startTl);

        markAudioStart();
        tick();

        if (stallRetries > 0) {
            rt.cancelClockWatch = watchAudioClock(
                ctx,
                () => mySeq === playSessionSeq && playing.value,
                () => {
                    startPlayback(true, stallRetries - 1);
                },
            );
        }
    }

    function pausePlayback() {
        if (!playing.value || !rt.audioCtx) return;
        playheadSec.value = Math.min(arrangementEndSec.value, rt.playStartTimelineSec + (rt.audioCtx.currentTime - rt.playStartCtxTime));
        stopSourcesOnly();
        playing.value = false;
        rt.playFromPlayheadOnce = false;
        d.draw();
    }

    function stopPlayback() {
        stopSourcesOnly();
        playing.value = false;
        rt.playFromPlayheadOnce = true;
        playheadSec.value = 0;
        d.draw();
    }

    function scheduleMetronome(curSec: number) {
        if (!metronome.value || !playing.value || !rt.audioCtx) return;
        const b = Number(bpm.value);
        if (!Number.isFinite(b) || b <= 0) return;
        const beatSec = 60 / b;
        const lookaheadEnd = curSec + 0.14;
        const firstBeat = Math.max(0, Math.ceil((curSec - 0.005) / beatSec));
        const lastBeat = Math.floor(lookaheadEnd / beatSec);

        for (let idx = firstBeat; idx <= lastBeat; idx++) {
            if (idx <= rt.lastMetronomeBeat) continue;
            rt.lastMetronomeBeat = idx;
            const beatTime = idx * beatSec;
            const when = rt.playStartCtxTime + (beatTime - rt.playStartTimelineSec);
            if (when < rt.audioCtx.currentTime - 0.01) continue;

            const isDownbeat = idx % 4 === 0;
            const osc = rt.audioCtx.createOscillator();
            const gain = rt.audioCtx.createGain();
            osc.type = 'triangle';
            osc.frequency.setValueAtTime(isDownbeat ? 1250 : 880, when);
            gain.gain.setValueAtTime(0.0001, when);
            gain.gain.exponentialRampToValueAtTime(isDownbeat ? 0.28 : 0.16, when + 0.003);
            gain.gain.exponentialRampToValueAtTime(0.0001, when + 0.045);
            osc.connect(gain);
            gain.connect(rt.audioCtx.destination);
            osc.start(when);
            osc.stop(when + 0.05);
            rt.metroNodes.push(osc, gain);
            osc.onended = () => {
                osc.disconnect();
                gain.disconnect();
                rt.metroNodes = rt.metroNodes.filter(n => n !== osc && n !== gain);
            };
        }
    }

    function stopSourcesOnly() {
        markAudioStop();
        playSessionSeq++;
        rt.cancelClockWatch?.();
        rt.cancelClockWatch = null;
        if (rt.rafId) {
            cancelAnimationFrame(rt.rafId);
            rt.rafId = undefined;
        }
        for (const s of rt.activeSources) {
            try { s.stop(); } catch { /* best effort */ }
            s.disconnect();
            releaseSourceBuffer(s);
        }
        rt.activeSources = [];
        for (const n of rt.metroNodes) {
            try { if ('stop' in n && typeof (n as any).stop === 'function') (n as any).stop(); } catch { /* best effort */ }
            try { n.disconnect(); } catch { /* best effort */ }
        }
        rt.metroNodes = [];
        for (const n of rt.fxNodes) {
            try { n.disconnect(); } catch { /* best effort */ }
        }
        rt.fxNodes = [];
        rt.lastMetronomeBeat = -1;
        if (rt.staticLayer) {
            rt.staticLayer.width = 0;
            rt.staticLayer.height = 0;
            rt.staticLayer = null;
        }
        for (const nodes of trackMixNodes.values()) {
            nodes.gain.disconnect();
            nodes.pan.disconnect();
        }
        trackMixNodes.clear();
    }

    function tick() {
        if (!playing.value || !rt.audioCtx) return;
        const cur = rt.playStartTimelineSec + (rt.audioCtx.currentTime - rt.playStartCtxTime);
        if (loop.value && hasRange.value && rangeSelection.value) {
            const rs = rangeSelection.value;
            if (cur >= rs.endSec) {
                playheadSec.value = rs.startSec;
                startPlayback();
                return;
            }
        } else {
            const end = arrangementEndSec.value;
            if (cur >= end && end > 0) {
                if (loop.value) {
                    playheadSec.value = 0;
                    startPlayback();
                    return;
                } else {
                    stopPlayback();
                    return;
                }
            }
        }
        if (rt.audioCtx.currentTime - lastScheduleCheck >= 0.25) {
            lastScheduleCheck = rt.audioCtx.currentTime;
            scheduleUpcomingClips(rt.audioCtx, cur, cur + 0.12);
        }
        scheduleMetronome(cur);
        playheadSec.value = cur;
        d.renderPlaybackFrame();
        rt.rafId = requestAnimationFrame(tick);
    }

    return {
        togglePlay, restartIfPlaying, stretchPromises, decodeStretchedPath, clipOverlaps, ensureClipAudio,
        scheduledClipIds, requestedClipIds, scheduleUpcomingClips, releaseSourceBuffer, scheduleClip,
        startPlayback, pausePlayback, stopPlayback, scheduleMetronome, stopSourcesOnly, tick,
    };
}
export type EditPlayback = ReturnType<typeof createEditPlayback>;
