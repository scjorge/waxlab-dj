import { describe, expect, it } from 'vitest';
import {
    buildCuePayload, computeRgbWave, estimateGridPhase, fmtTime, hotCuesFromTags, HOT_CUE_COLORS, loopBarsLabel,
    loopLengthSec, parseServerWave, parseTagBpm, tapTempo, waveColor,
} from './playerDeck';

function pcm(samples: Float32Array, sampleRate = 22050) {
    return { sampleRate, length: samples.length, numberOfChannels: 1, getChannelData: () => samples };
}

describe('fmtTime', () => {
    it('shows minutes, seconds and tenths', () => {
        expect(fmtTime(65.47)).toBe('01:05.4');
        expect(fmtTime(0)).toBe('00:00.0');
    });
    it('adds hours when asked or needed', () => {
        expect(fmtTime(3725.25)).toBe('01:02:05.2');
        expect(fmtTime(5, true)).toBe('00:00:05.0');
    });
    it('treats invalid input as zero', () => {
        expect(fmtTime(NaN)).toBe('00:00.0');
        expect(fmtTime(-3)).toBe('00:00.0');
    });
});

describe('loops', () => {
    it('labels fractions of a bar', () => {
        expect(loopBarsLabel(0)).toBe('1/16');
        expect(loopBarsLabel(6)).toBe('4');
    });
    it('measures bars at the tempo, 120 BPM when unknown', () => {
        expect(loopLengthSec(120, 1)).toBeCloseTo(2);
        expect(loopLengthSec(0, 4)).toBeCloseTo(8);
        expect(loopLengthSec(128, 0.5)).toBeCloseTo(0.9375);
    });
});

describe('tapTempo', () => {
    it('needs two taps and averages intervals', () => {
        let r = tapTempo([], 0);
        expect(r.bpm).toBeUndefined();
        r = tapTempo(r.times, 500);
        expect(r.bpm).toBe(120);
        r = tapTempo(r.times, 1000);
        expect(r.bpm).toBe(120);
    });
    it('starts over after a 2 s pause', () => {
        const r = tapTempo([0, 500], 3000);
        expect(r.times).toEqual([3000]);
        expect(r.bpm).toBeUndefined();
    });
    it('keeps the last six taps and rejects out-of-range tempos', () => {
        const r = tapTempo([0, 100, 200, 300, 400, 500], 600);
        expect(r.times).toHaveLength(6);
        expect(r.bpm).toBeUndefined(); // 600 BPM
    });
});

describe('cues', () => {
    it('serialises set hot cues with default colours and the beat grid only when given', () => {
        const p = buildCuePayload('/m/a.mp3', 1.2345, [0.5, null, 2, null, null, null, null, null],
            [null, null, '#123456', null, null, null, null, null], ['Drop', null, null, null, null, null, null, null], null);
        expect(p.mainCueMs).toBe(1235);
        expect(p.hotCues).toEqual([
            { index: 0, positionMs: 500, color: HOT_CUE_COLORS[0], name: 'Drop' },
            { index: 2, positionMs: 2000, color: '#123456', name: '' },
        ]);
        expect(p.beatgrid).toBeUndefined();
        const g = buildCuePayload('/m/a.mp3', null, Array(8).fill(null), Array(8).fill(null), Array(8).fill(null), { offsetSec: -1, bpm: 127.456 });
        expect(g.mainCueMs).toBeNull();
        expect(g.beatgrid?.terminal).toEqual({ positionSec: 0, bpm: 127.46 });
    });
    it('reads tags back into 8 slots, skipping bad entries', () => {
        const r = hotCuesFromTags([
            { index: 1, positionMs: 1500, color: '', name: 'Intro' },
            { index: 9, positionMs: 100 },
            { index: 3, positionMs: 'x' },
        ]);
        expect(r.cues[1]).toBe(1.5);
        expect(r.colors[1]).toBe(HOT_CUE_COLORS[1]);
        expect(r.names[1]).toBe('Intro');
        expect(r.cues.filter((c) => c !== null)).toHaveLength(1);
    });
    it('parses tag BPM with a decimal comma', () => {
        expect(parseTagBpm('127,5')).toBe(127.5);
        expect(parseTagBpm(undefined)).toBe(0);
        expect(parseTagBpm('abc')).toBe(0);
    });
});

describe('waveforms', () => {
    it('decodes the backend waveform format and rejects short data', () => {
        const buf = new ArrayBuffer(8 + 6);
        const view = new DataView(buf);
        view.setFloat32(0, 100, true);
        view.setUint32(4, 2, true);
        new Uint8Array(buf, 8).set([255, 0, 51, 0, 255, 0]);
        const w = parseServerWave(buf)!;
        expect(w.bucketsPerSec).toBe(100);
        expect(Array.from(w.low)).toEqual([1, 0]);
        expect(w.high[0]).toBeCloseTo(0.2);
        expect(parseServerWave(new ArrayBuffer(4))).toBeNull();
        view.setUint32(4, 5, true);
        expect(parseServerWave(buf)).toBeNull();
    });
    it('computes normalised bands at the real bucket rate', () => {
        const sr = 22050;
        const s = new Float32Array(sr);
        for (let i = 0; i < s.length; i++) s[i] = Math.sin((2 * Math.PI * 60 * i) / sr);
        const w = computeRgbWave(pcm(s, sr));
        expect(w.bucketsPerSec).toBeCloseTo(sr / Math.floor(sr / 240));
        expect(Math.max(...w.low)).toBeLessThanOrEqual(1);
        // A 60 Hz tone is mostly bass
        const mid = Math.floor(w.low.length / 2);
        expect(w.low[mid]).toBeGreaterThan(w.high[mid]);
    });
    it('finds the beat-grid phase of a kick pattern', () => {
        const bucketsPerSec = 100;
        const n = 60 * bucketsPerSec;
        const low = new Float32Array(n);
        // 120 BPM kicks starting at 0.25 s
        for (let t = 0.25; t < 60; t += 0.5) low[Math.round(t * bucketsPerSec)] = 1;
        const phase = estimateGridPhase({ low, mid: new Float32Array(n), high: new Float32Array(n), bucketsPerSec }, 120);
        expect(((phase - 0.25) / 0.5) % 1).toBeCloseTo(0, 1);
        expect(estimateGridPhase({ low, mid: low, high: low, bucketsPerSec }, 0)).toBe(0);
    });
    it('gives every theme a valid colour', () => {
        for (const th of ['rgb', 'blue', 'amber', 'emerald', 'purple', 'mono'] as const) {
            expect(waveColor(th, 0.8, 0.3, 0.1)).toMatch(/^rgb\(\d+,\d+,\d+\)$/);
        }
        expect(waveColor('mono', 1, 0, 0)).toBe('rgb(255,255,255)');
    });
});
