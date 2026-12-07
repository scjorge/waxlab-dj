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
        // The two-line column sorts by its first line
        case 'title': case 'titleArtist': return text(t => t.title || t.filename);
        case 'album': return text(t => t.album || '');
        case 'filename': return text(t => t.filename);
        case 'format': return text(t => t.filename.slice(t.filename.lastIndexOf('.') + 1));
        case 'added': return (a, b) => ((a.addedAt || 0) - (b.addedAt || 0)) * dir;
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

export interface KeyBpm { key?: string | null; bpm?: number | null }

/**
 * How well `track` mixes after the playing track: "perfect" (compatible Camelot key and BPM within
 * 6%, also at half/double time), "key" (compatible key only) or null.
 */
export function harmonicMatch(ref: KeyBpm, track: KeyBpm): 'perfect' | 'key' | null {
    const refKey = parseCamelot(ref.key || undefined);
    const trKey = parseCamelot(track.key || undefined);
    if (!refKey || !trKey) return null;
    const diff = (trKey.num - refKey.num + 12) % 12;
    const keyCompatible = refKey.num === trKey.num || (refKey.letter === trKey.letter && (diff === 1 || diff === 11));
    if (!keyCompatible) return null;
    const refBpm = ref.bpm || 0;
    const trBpm = track.bpm || 0;
    // Within 6% of the playing BPM, as is or at half / double time (6% of the BPM, not of the ratio)
    if (refBpm > 0 && trBpm > 0 && [1, 2, 0.5].some(k => Math.abs(trBpm * k - refBpm) <= 0.06 * refBpm)) {
        return 'perfect';
    }
    return 'key';
}

/** "m:ss", or "h:mm:ss" from one hour on */
export function formatDuration(sec: number): string {
    if (!sec || sec <= 0) return '0:00';
    const total = Math.round(sec);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
    return `${m}:${String(s).padStart(2, '0')}`;
}

/** Items whose file already appeared earlier in the playlist (the first one stays) */
export function duplicateItemIds(tracks: PlaylistTrackItem[]): string[] {
    const seen = new Set<string>();
    const dups: string[] = [];
    for (const tr of tracks) {
        const norm = tr.path.trim();
        if (seen.has(norm)) dups.push(tr.itemId);
        else seen.add(norm);
    }
    return dups;
}

export function bpmRangeOf(tracks: PlaylistTrackItem[]): { min: number; max: number } | null {
    let min = Infinity;
    let max = -Infinity;
    for (const tr of tracks) {
        if (tr.bpm && tr.bpm > 0) {
            const b = Math.round(tr.bpm);
            min = Math.min(min, b);
            max = Math.max(max, b);
        }
    }
    return min <= max ? { min, max } : null;
}

/** `ids` with the item at `from` moved to `to` (clamped); the same array when nothing moves */
export function moveTo(ids: string[], from: number, to: number): string[] {
    const target = Math.max(0, Math.min(ids.length - 1, to));
    if (from < 0 || from >= ids.length || target === from) return ids;
    const out = ids.slice();
    const [moved] = out.splice(from, 1);
    out.splice(target, 0, moved);
    return out;
}

/** `ids` after dropping the item at `from` before/after the row at `over` */
export function dropAt(ids: string[], from: number, over: number, position: 'before' | 'after'): string[] {
    let insertAt = over;
    if (from < insertAt) insertAt -= 1;
    if (position === 'after') insertAt += 1;
    const out = ids.slice();
    const [moved] = out.splice(from, 1);
    out.splice(Math.max(0, Math.min(out.length, insertAt)), 0, moved);
    return out;
}
