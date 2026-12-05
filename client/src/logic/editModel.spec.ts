import { describe, expect, it } from 'vitest';
import {
    clipTempoRatio, clipTimelineDuration, copiedClipSound, defaultClipFx, estimateNormGain, filenameOf, fmtTime, transposeKeyStr, uid,
    type DawClip,
} from './editModel';

function clip(over: Partial<DawClip> = {}): DawClip {
    return {
        id: 'c', path: '/a.mp3', name: 'a', trackId: 't', start: 0, trimStart: 0, trimEnd: 10, duration: 10,
        gain: 1, fadeIn: 0, fadeOut: 0, ...defaultClipFx(120), ...over,
    } as DawClip;
}

function fakeBuffer(samples: number[], sampleRate = 10) {
    const data = Float32Array.from(samples);
    return { sampleRate, length: data.length, getChannelData: () => data };
}

describe('editModel', () => {
    it('a copied clip keeps the sound of the original, its loudness target included (R-044)', () => {
        const c = clip({ gainDb: -3, normalize: true, loudnessLufs: -9, eqLowDb: 4, reverbMix: 0.3, clipBpm: 126, pitchSemitones: 2, origKey: '8A' });
        const sound = copiedClipSound(c);
        expect(sound).toMatchObject({ gainDb: -3, normalize: true, loudnessLufs: -9, eqLowDb: 4, reverbMix: 0.3, clipBpm: 126, pitchSemitones: 2, origKey: '8A' });
        // Only the sound: never the identity or the place of the clip
        expect(Object.keys(sound)).not.toContain('id');
        expect(Object.keys(sound)).not.toContain('path');
        expect(Object.keys(sound)).not.toContain('timelineStart');
    });

    it('defaultClipFx starts neutral at the given bpm', () => {
        const fx = defaultClipFx(128);
        expect(fx.origBpm).toBe(128);
        expect(fx.clipBpm).toBe(128);
        expect(fx.normalize).toBe(false);
        expect(fx.pitchSemitones).toBe(0);
        expect(fx.hpfHz).toBe(20);
        expect(fx.lpfHz).toBe(20000);
    });

    it('clipTempoRatio is clamped to 0.25–4 and 1 without bpm', () => {
        expect(clipTempoRatio(clip({ origBpm: 120, clipBpm: 132 }))).toBeCloseTo(1.1);
        expect(clipTempoRatio(clip({ origBpm: 120, clipBpm: 1000 }))).toBe(4);
        expect(clipTempoRatio(clip({ origBpm: 120, clipBpm: 1 }))).toBe(0.25);
        expect(clipTempoRatio(clip({ origBpm: 0, clipBpm: 120 }))).toBe(1);
    });

    it('clipTimelineDuration scales by tempo and never collapses', () => {
        expect(clipTimelineDuration(clip({ trimStart: 2, trimEnd: 12, origBpm: 100, clipBpm: 200 }))).toBeCloseTo(5);
        expect(clipTimelineDuration(clip({ trimStart: 5, trimEnd: 5 }))).toBe(0.05);
    });

    it('fmtTime formats minutes, hours and bad input', () => {
        expect(fmtTime(65.5)).toBe('01:05.500');
        expect(fmtTime(3725.25)).toBe('01:02:05.250');
        expect(fmtTime(5, true)).toBe('00:00:05.000');
        expect(fmtTime(-3)).toBe('00:00.000');
        expect(fmtTime(Number.NaN)).toBe('00:00.000');
    });

    it('transposeKeyStr walks the Camelot wheel by semitones', () => {
        expect(transposeKeyStr('8B', undefined, 0)).toBe('8B · C');
        expect(transposeKeyStr('8B', undefined, 2)).toBe('10B · D');
        expect(transposeKeyStr('8A', undefined, -1)).toBe('1A · G#m');
        expect(transposeKeyStr('8B', undefined, 12)).toBe('8B · C');
        expect(transposeKeyStr('08b', undefined, 2)).toBe('10B · D');
        // Bug: a key known only in standard notation was shown without transposing
        expect(transposeKeyStr(undefined, 'F#m', 3)).toBe('8A · Am');
        expect(transposeKeyStr(undefined, 'C', -2)).toBe('6B · Bb');
        expect(transposeKeyStr(undefined, 'weird', 3)).toBe('weird');
        expect(transposeKeyStr()).toBe('...');
    });

    it('estimateNormGain targets the loudness and stays within 0.25–4', () => {
        const quiet = fakeBuffer(new Array(100).fill(0.01));
        expect(estimateNormGain(quiet, 0, 10)).toBe(4);
        const loud = fakeBuffer(new Array(100).fill(0.5));
        expect(estimateNormGain(loud, 0, 10)).toBeCloseTo(Math.pow(10, -14 / 20) / 0.5);
        expect(estimateNormGain(fakeBuffer(new Array(100).fill(0)), 0, 10)).toBe(1);
        expect(estimateNormGain(loud, 5, 5)).toBe(1);
    });

    it('filenameOf handles both separators', () => {
        expect(filenameOf('/music/set/a.mp3')).toBe('a.mp3');
        expect(filenameOf('C:\\Music\\b.flac')).toBe('b.flac');
        expect(filenameOf('dir/')).toBe('dir');
    });

    it('uid is unique per call', () => {
        expect(uid('clip')).not.toBe(uid('clip'));
        expect(uid('trk').startsWith('trk-')).toBe(true);
    });
});
