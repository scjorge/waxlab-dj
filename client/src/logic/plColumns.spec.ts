// The playlist table's columns, managed as Tag's are: order, show/hide, widths
import { describe, expect, it } from 'vitest';
import { defaultPlColumnState, fileFormat, formatAddedAt, movePlColumn, orderedPlColumns, plColumnWidth, plRowHeight, togglePlColumn, visiblePlColumns } from './plColumns';

describe('playlist columns', () => {
    it("shows today's fields at first, Title and Artist as the two-line column", () => {
        expect(visiblePlColumns(defaultPlColumnState())).toEqual(['art', 'titleArtist', 'genre', 'bpm', 'key', 'energy', 'mood', 'comments', 'duration']);
    });

    it('keeps the saved order, drops unknown ids and appends columns it did not know', () => {
        const ids = orderedPlColumns({ order: ['bpm', 'nope', 'titleArtist'], hidden: [], widths: {} });
        expect(ids.slice(0, 2)).toEqual(['bpm', 'titleArtist']);
        expect(ids).not.toContain('nope');
        expect(ids).toHaveLength(15);
    });

    it('moves a dropped column to where it was dropped', () => {
        const order = movePlColumn(defaultPlColumnState(), 'duration', 'titleArtist');
        expect(order.slice(0, 3)).toEqual(['art', 'duration', 'titleArtist']);
    });

    it('shows and hides columns, never both title columns', () => {
        const s = defaultPlColumnState();
        expect(togglePlColumn(s, 'album')).not.toContain('album');
        // Title and Artist are hidden: the two-line column is the last title, it stays
        expect(togglePlColumn(s, 'titleArtist')).toEqual(s.hidden);
        expect(togglePlColumn({ ...s, hidden: ['titleArtist'] }, 'genre')).toEqual(['titleArtist', 'genre']);
    });

    it('uses the saved width, never under the minimum, else the default', () => {
        expect(plColumnWidth({ order: [], hidden: [], widths: { bpm: 10 } }, 'bpm')).toBe(52);
        expect(plColumnWidth({ order: [], hidden: [], widths: { bpm: 90.4 } }, 'bpm')).toBe(90);
        expect(plColumnWidth(defaultPlColumnState(), 'genre')).toBe(120);
    });

    it("gives Tag's row heights and the extra columns' text", () => {
        expect(plRowHeight(['titleArtist'])).toBe(44);
        expect(plRowHeight(['title', 'artist'])).toBe(32);
        expect(fileFormat('a.b.flac')).toBe('FLAC');
        expect(fileFormat('noext')).toBe('');
        expect(formatAddedAt(0)).toBe('');
        expect(formatAddedAt(1_700_000_000)).toMatch(/^\d{2}\/\d{2}\/2023$/);
    });
});
