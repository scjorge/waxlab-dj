// Tag's two-line Title / Artist column: shown in place of Title and Artist, taller rows with it,
// one of the title columns always visible, and settings saved before it get it once.
import { describe, expect, it } from 'vitest';
import { getFilterableColumns, lockedTitleColumn, orderedThinColumnIds, thinRowHeight, withTitleArtistColumn } from '../scripts/qtcolumns';
import { QuickTagSettings } from '../scripts/settings';

describe('Title / Artist column', () => {
    it('is shown by default, with Title and Artist hidden', () => {
        const ids = orderedThinColumnIds(new QuickTagSettings());
        expect(ids.slice(0, 2)).toEqual(['art', 'titleArtist']);
        expect(ids).not.toContain('title');
        expect(ids).not.toContain('artist');
    });

    it('makes rows 44 px tall, 32 without it', () => {
        expect(thinRowHeight(['art', 'titleArtist', 'bpm'])).toBe(44);
        expect(thinRowHeight(['art', 'title', 'artist'])).toBe(32);
    });

    it('keeps one of Title and Title / Artist visible', () => {
        expect(lockedTitleColumn(['title', 'artist'])).toBe('titleArtist');
        expect(lockedTitleColumn(['titleArtist'])).toBe('title');
        expect(lockedTitleColumn([])).toBeUndefined();
    });

    it('replaces Title and Artist once in settings saved before it, beside where Title was', () => {
        const qt = { columnOrder: ['art', 'bpm', 'title', 'artist', 'custom'], hiddenColumns: ['year'] };
        withTitleArtistColumn(qt, false);
        expect(qt.columnOrder).toEqual(['art', 'bpm', 'titleArtist', 'title', 'artist', 'custom']);
        expect(qt.hiddenColumns).toEqual(['year', 'title', 'artist']);
        // Already migrated: the user's later choice stays
        const later = { columnOrder: [], hiddenColumns: ['titleArtist'] };
        withTitleArtistColumn(later, true);
        expect(later.hiddenColumns).toEqual(['titleArtist']);
    });

    it('is not offered as a filter (Title and Artist are)', () => {
        const ids = getFilterableColumns().map(c => c.id);
        expect(ids).not.toContain('titleArtist');
        expect(ids).toEqual(expect.arrayContaining(['title', 'artist']));
    });
});
