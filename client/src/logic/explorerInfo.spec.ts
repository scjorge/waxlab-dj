import { describe, expect, it } from 'vitest';
import { audioQuality, formatDuration, formatShares, itemKind, parentFolder } from './explorerInfo';
import type { ExplorerInfoAudio, ExplorerInfoItem } from '../generated/protocol';

const t = (key: string, params?: Record<string, string | number>) => `${key}${params ? JSON.stringify(params) : ''}`;

const audio = (a: Partial<ExplorerInfoAudio>): ExplorerInfoAudio => ({
    durationMs: null, sampleRate: null, channels: null, bitDepth: null, float: false, bitrateKbps: null,
    title: null, artist: null, bpm: null, key: null, ...a,
});

const item = (i: Partial<ExplorerInfoItem>): ExplorerInfoItem => ({
    path: '/m/a', name: 'a', dir: false, ext: '', format: null, modifiedSec: null, readonly: false, ...i,
});

describe('explorer info', () => {
    it('durations read as minutes, or hours past one', () => {
        expect(formatDuration(408_000)).toBe('6:48');
        expect(formatDuration(3_723_400)).toBe('1:02:03');
        expect(formatDuration(null)).toBe('');
        expect(formatDuration(0)).toBe('');
    });

    it('the sound fits one line and leaves out what is unknown', () => {
        expect(audioQuality(audio({ sampleRate: 44_100, bitDepth: 16, channels: 2, bitrateKbps: 868 }), t))
            .toBe('44.1 kHz · 16 bit · expInfo.stereo · 868 kbps');
        expect(audioQuality(audio({ sampleRate: 48_000, float: true, channels: 6 }), t))
            .toBe('48 kHz · expInfo.float · expInfo.channels{"n":6}');
        expect(audioQuality(audio({ channels: 1 }), t)).toBe('expInfo.mono');
        expect(audioQuality(audio({}), t)).toBe('');
    });

    it('an item says what it is', () => {
        expect(itemKind(item({ dir: true }), t)).toBe('expInfo.folder');
        expect(itemKind(item({ ext: 'flac', format: 'flac' }), t)).toBe('expInfo.audio{"format":"FLAC"}');
        expect(itemKind(item({ ext: 'txt' }), t)).toBe('expInfo.file{"ext":"TXT"}');
        expect(itemKind(item({}), t)).toBe('expInfo.fileNoExt');
    });

    it('the format bar splits the space between audio formats and the rest', () => {
        const shares = formatShares({
            bytes: 1000, files: 4, dirs: 0, audioFiles: 3, unreadable: 0,
            formats: [{ format: 'flac', files: 1, bytes: 600 }, { format: 'mp3', files: 2, bytes: 300 }],
        });
        expect(shares.map(s => [s.format, s.pct, s.tone])).toEqual([
            ['FLAC', 60, '--accent'], ['MP3', 30, '--info'], ['', 10, '--text-3'],
        ]);
        expect(formatShares({ bytes: 0, files: 0, dirs: 0, audioFiles: 0, unreadable: 0, formats: [] })).toEqual([]);
    });

    it('the location is the parent folder, on every OS', () => {
        expect(parentFolder('/Volumes/DJ/Sets 2026')).toBe('/Volumes/DJ');
        expect(parentFolder('/Volumes/DJ/Sets 2026/')).toBe('/Volumes/DJ');
        expect(parentFolder('C:\\Music\\set')).toBe('C:\\Music');
        expect(parentFolder('/music')).toBe('/');
        expect(parentFolder('music')).toBe('');
    });
});
