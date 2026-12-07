// What the Tag view's track list shows: quick filters, search and sorting (6.2)
import type { QTTrack } from '../scripts/quicktag';
import type { LibraryQuickFilter } from '../scripts/library';
import { columnValue, getTagColumn } from '../scripts/qtcolumns';

export type PendingFilter = Exclude<LibraryQuickFilter, 'duplicates'>;
export const PENDING_FILTERS: PendingFilter[] = ['notAnalyzed', 'noGenre', 'noBpm', 'noKey'];

/** "Not analyzed", "no genre" … (the Library's pending-work shortcuts) */
export function matchesPending(tr: QTTrack, f: LibraryQuickFilter, analyzed: Set<string>): boolean {
    switch (f) {
        case 'notAnalyzed': return !analyzed.has(tr.path);
        case 'noGenre': return !(tr.genres ?? []).some(g => g.trim());
        case 'noBpm': return !(tr.bpm != null && tr.bpm > 0);
        case 'noKey': return !(tr.key ?? '').trim();
        default: return true;
    }
}

/** How many tracks each pending filter would show */
export function countPending(tracks: QTTrack[], analyzed: Set<string>): Record<string, number> {
    const out: Record<PendingFilter, number> = { notAnalyzed: 0, noGenre: 0, noBpm: 0, noKey: 0 };
    for (const tr of tracks) {
        for (const f of PENDING_FILTERS) {
            if (matchesPending(tr, f, analyzed)) out[f]++;
        }
    }
    return out;
}

/** Free-text search over the fields and tags shown */
export function matchesQtSearch(t: QTTrack, query: string): boolean {
    const q = query.toLowerCase();
    if (!q) return true;
    return t.title.toLowerCase().includes(q) ||
        t.path.toLowerCase().includes(q) ||
        t.artists.some((a) => a.toLowerCase().includes(q)) ||
        (t.mood ?? '').toLowerCase().includes(q) ||
        (t.key ?? '').toLowerCase().includes(q) ||
        (t.bpm ? String(t.bpm).includes(q) : false) ||
        (t.year ? String(t.year).includes(q) : false) ||
        t.format.toLowerCase().includes(q) ||
        t.getAllCustom().some((i) => i.value.toLowerCase().includes(q)) ||
        (t.genres ?? []).some((i) => i.toLowerCase().includes(q)) ||
        columnValue(t, 'album').toLowerCase().includes(q) ||
        columnValue(t, 'label').toLowerCase().includes(q);
}

const NUMERIC = new Set(['duration', 'bitrate', 'sampleRate', 'bitDepth', 'channels', 'fileSize', 'modifiedAt']);

/** The value a column sorts by: numbers for numeric columns, lowercase text otherwise (R-038) */
export function sortValue(t: QTTrack, option: string): string | number {
    if (option === 'artist') return t.artists.join(', ').toLowerCase();
    // The two-line column sorts by its first line
    if (option === 'titleArtist') return (t.title ?? '').toLowerCase();
    if (option === 'genre') return t.genres.join(', ').toLowerCase();
    if (NUMERIC.has(option)) return (t as any)[option] ?? 0;
    if (getTagColumn(option)) return columnValue(t, option).toLowerCase();
    const v = (t as any)[option];
    if (v == null) return '';
    return typeof v === 'string' ? v.toLowerCase() : v;
}

/** Sort in place by a column */
export function sortQtTracks(tracks: QTTrack[], option: string, descending: boolean): QTTrack[] {
    tracks.sort((a, b) => {
        const va = sortValue(a, option);
        const vb = sortValue(b, option);
        return va < vb ? -1 : va > vb ? 1 : 0;
    });
    if (descending) tracks.reverse();
    return tracks;
}

/** Where the list comes from, for its title: the library, the saved tracks, a playlist (its name)
 *  or a folder (its last part) */
export type QtPlace =
    | { kind: 'library' } | { kind: 'saved' } | { kind: 'none' }
    | { kind: 'playlist'; name: string } | { kind: 'folder'; name: string; path: string };

export function qtPlace(loadedPath: string | null | undefined, playlistName?: string | null): QtPlace {
    const p = loadedPath ?? '';
    if (!p) return { kind: 'none' };
    if (p === '__library__') return { kind: 'library' };
    if (p === '__saved__') return { kind: 'saved' };
    if (p.startsWith('__playlist__:')) return { kind: 'playlist', name: playlistName ?? '' };
    const parts = p.split(/[\\/]/).filter(Boolean);
    return { kind: 'folder', name: parts[parts.length - 1] ?? p, path: p };
}
