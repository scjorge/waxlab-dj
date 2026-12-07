import { describe, expect, it } from 'vitest';
import { artHue, DEFAULT_TRACK_COLUMNS, fitColumns, gridColumns, visibleIds, type TrackRow } from './trackTable';

describe('trackTable', () => {
    it('builds the grid from the play button and the columns', () => {
        expect(gridColumns(['title', 'bpm'])).toBe('var(--control-h) minmax(0, 3fr) calc(2 * var(--space-7))');
    });

    it('gives a track always the same hue, within 0–359', () => {
        expect(artHue('abc')).toBe(artHue('abc'));
        expect(artHue('abc')).not.toBe(artHue('abd'));
        expect(artHue('a'.repeat(100))).toBeLessThan(360);
        expect(artHue('')).toBe(0);
    });

    it('lists the ids of the visible rows, clamped to the list', () => {
        const rows = ['a', 'b', 'c'].map(trackId => ({ trackId }) as TrackRow);
        expect(visibleIds(rows, 1, 5)).toEqual(['b', 'c']);
        expect(visibleIds(rows, -2, 0)).toEqual(['a']);
    });

    it('keeps every column when they fit or the width is unknown', () => {
        expect(fitColumns(DEFAULT_TRACK_COLUMNS, 2000)).toEqual(DEFAULT_TRACK_COLUMNS);
        expect(fitColumns(DEFAULT_TRACK_COLUMNS, 0)).toEqual(DEFAULT_TRACK_COLUMNS);
    });

    it('drops genre, then energy and time as the table narrows, keeping the waveform longer, never the title', () => {
        expect(fitColumns(DEFAULT_TRACK_COLUMNS, 800)).toEqual(['title', 'wave', 'bpm', 'key', 'energy', 'duration']);
        expect(fitColumns(DEFAULT_TRACK_COLUMNS, 640)).toEqual(['title', 'wave', 'bpm', 'key']);
        expect(fitColumns(DEFAULT_TRACK_COLUMNS, 100)).toEqual(['title']);
    });
});
