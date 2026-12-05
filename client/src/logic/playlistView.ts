// What the playlist track list shows: search and sorting (6.2)
import type { PlaylistTrackItem } from '../scripts/playlists';
import { parseCamelot } from '../scripts/camelot';

export function matchesPlaylistSearch(tr: PlaylistTrackItem, query: string): boolean {
    const q = query.trim().toLowerCase();
    if (!q) return true;
    return tr.title.toLowerCase().includes(q)
        || tr.artist.toLowerCase().includes(q)
        || tr.genre.toLowerCase().includes(q)
        || (tr.key || '').toLowerCase().includes(q)
        || (tr.mood || '').toLowerCase().includes(q)
        || (tr.comments || '').toLowerCase().includes(q)
        || tr.filename.toLowerCase().includes(q);
}

/** Energy shown for a track: its rating, when set */
export function energyScore(tr: PlaylistTrackItem): number | null {
    if (tr.rating && tr.rating > 0) return tr.rating;
    return null;
}

/** Position on the Camelot wheel (1A, 1B, 2A …); keys that aren't Camelot go last */
export function camelotRank(key?: string | null): number {
    const p = parseCamelot(key || undefined);
    if (!p) return 9999;
    return p.num * 2 + (p.letter === 'B' ? 1 : 0);
}

export interface PlaylistSortContext {
    isAnalyzed: (tr: PlaylistTrackItem) => boolean;
    /** The track playing (first when sorting by similarity) */
    playingPath?: string;
    similarityScore: (tr: PlaylistTrackItem) => { score: number } | null | undefined;
}

/** Comparator for a column. Missing numbers always go last, in both directions. */
export function comparePlaylistTracks(sortBy: string, sortDir: 'asc' | 'desc', ctx: PlaylistSortContext): (a: PlaylistTrackItem, b: PlaylistTrackItem) => number {
    const dir = sortDir === 'asc' ? 1 : -1;
    const missing = dir > 0 ? Number.POSITIVE_INFINITY : Number.NEGATIVE_INFINITY;
    const text = (f: (t: PlaylistTrackItem) => string) =>
        (a: PlaylistTrackItem, b: PlaylistTrackItem) => f(a).localeCompare(f(b), undefined, { sensitivity: 'base' }) * dir;
    const numLast = (f: (t: PlaylistTrackItem) => number | null) => (a: PlaylistTrackItem, b: PlaylistTrackItem) => {
        const av = f(a) ?? missing;
        const bv = f(b) ?? missing;
        // Both missing: equal (Infinity - Infinity is NaN)
        return av === bv ? 0 : (av - bv) * dir;
    };
    switch (sortBy) {
        case 'title': return text(t => t.title || t.filename);
        case 'artist': return text(t => t.artist || '');
        case 'genre': return text(t => t.genre || '');
        case 'mood': return text(t => t.mood || '');
        case 'comments': return text(t => t.comments || '');
        case 'bpm': return numLast(t => (t.bpm && t.bpm > 0 ? t.bpm : null));
        case 'energy': return numLast(energyScore);
        case 'duration': return (a, b) => ((a.durationSec || 0) - (b.durationSec || 0)) * dir;
        case 'status': return (a, b) => (Number(ctx.isAnalyzed(a)) - Number(ctx.isAnalyzed(b))) * dir;
        case 'key': return (a, b) => {
            const ar = camelotRank(a.key);
            const br = camelotRank(b.key);
            if (ar !== br) return (ar - br) * dir;
            return (a.key || '').localeCompare(b.key || '') * dir;
        };
        case 'similarity': return (a, b) => {
            const aPlaying = Boolean(ctx.playingPath && a.path === ctx.playingPath);
            const bPlaying = Boolean(ctx.playingPath && b.path === ctx.playingPath);
            if (aPlaying !== bPlaying) return aPlaying ? -1 : 1;
            const as = ctx.similarityScore(a);
            const bs = ctx.similarityScore(b);
            if (!as && !bs) return 0;
            if (!as) return 1;
            if (!bs) return -1;
            return (as.score - bs.score) * dir;
        };
        default: return () => 0;
    }
}
