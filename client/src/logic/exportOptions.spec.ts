import { describe, expect, it } from 'vitest';
import {
    bitDepths, canDither, cleanOptions, defaultOptions, effectiveRate, rememberable, summaryLabel, withFormat,
} from './exportOptions';

const words = { mono: 'mono', stereo: 'stereo' };

describe('export options', () => {
    it('starts as 16-bit WAV at the source rate, dithered, stereo, not normalized', () => {
        const o = defaultOptions();
        expect(o).toMatchObject({ format: 'wav', bitDepth: '16', dither: true, sampleRate: null, mono: false });
        expect(o.normalize).toEqual({ mode: 'off' });
        expect(summaryLabel(o, 'source rate', words)).toBe('WAV · 16-bit · source rate · stereo');
    });

    it('picking a format gives its usual encoding and keeps the rest', () => {
        const base = { ...defaultOptions(), sampleRate: 96000, mono: true, bitDepth: '24' };
        const mp3 = withFormat(base, 'mp3');
        expect(mp3).toMatchObject({ bitDepth: null, bitrateKbps: 320, dither: false, sampleRate: 96000, mono: true });
        expect(withFormat(base, 'flac')).toMatchObject({ bitDepth: '24', compression: 5, dither: false });
        expect(withFormat({ ...base, bitDepth: 'f32' }, 'aiff').bitDepth).toBe('16');
        expect(withFormat(base, 'ogg').vorbisQuality).toBe(8);
        expect(withFormat(base, 'opus').bitrateKbps).toBe(192);
    });

    it('fits the rate to the encoder, as the backend does', () => {
        expect(effectiveRate('mp3', 96000)).toBe(48000);
        expect(effectiveRate('mp3', 44100)).toBe(44100);
        expect(effectiveRate('opus', 44100)).toBe(48000);
        expect(effectiveRate('wav', 192000)).toBe(192000);
        const o = { ...withFormat(defaultOptions(), 'mp3'), vbrQuality: 2, sampleRate: 96000, mono: true,
            normalize: { mode: 'loudness' as const, lufs: -14, ceiling: -1 } };
        expect(summaryLabel(o, 'source', words)).toBe('MP3 · VBR V2 · 48 kHz · mono · -14 LUFS');
    });

    it('dither only applies to 16-bit lossless results', () => {
        expect(canDither({ format: 'wav', bitDepth: '16' })).toBe(true);
        expect(canDither({ format: 'flac', bitDepth: '24' })).toBe(false);
        expect(canDither({ format: 'wav', bitDepth: 'f32' })).toBe(false);
        expect(canDither({ format: 'mp3', bitDepth: null })).toBe(false);
        expect(bitDepths('aiff')).toEqual(['16', '24']);
    });

    it('cleans saved options: unknown values become defaults, ranges are clamped', () => {
        const o = cleanOptions({
            format: 'flac', bitDepth: '24', compression: 99, sampleRate: 12345, dither: true,
            normalize: { mode: 'loudness', lufs: -100, ceiling: 3 }, bitrateKbps: 320, vbrQuality: 3,
        });
        expect(o).toMatchObject({ format: 'flac', bitDepth: '24', compression: 8, sampleRate: null, dither: false,
            bitrateKbps: null, vbrQuality: null });
        expect(o.normalize).toEqual({ mode: 'loudness', lufs: -40, ceiling: 0 });
        expect(cleanOptions(null)).toEqual(defaultOptions());
        expect(cleanOptions({ format: 'exe' }).format).toBe('wav');
        expect(cleanOptions({ format: 'mp3', bitrateKbps: 333 }).bitrateKbps).toBe(320);
        expect(cleanOptions({ normalize: { mode: 'peak', db: 5 } }).normalize).toEqual({ mode: 'peak', db: 0 });
    });

    it('remembers the settings but not the tags that name one export', () => {
        const o = { ...defaultOptions(), tags: { title: 'Mix', artist: 'DJ', album: null, genre: 'House', bpm: '128', key: '8A' } };
        expect(rememberable(o).tags).toEqual({ title: null, artist: 'DJ', album: null, genre: 'House', bpm: null, key: null });
    });
});
