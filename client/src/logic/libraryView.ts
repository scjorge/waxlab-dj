// What the Library list shows: search and sorting (6.2)
import type { LibraryTrackItem } from '../scripts/library';

/** Free-text search over the main fields */
export function matchesSearch(item: LibraryTrackItem, query: string): boolean {
    const q = query.trim().toLowerCase();
    if (!q) return true;
    return `${item.artist} ${item.title} ${item.genre} ${item.key || ''} ${item.filename}`.toLowerCase().includes(q);
}

/** Comparator for a column (default: artist) */
export function compareLibraryTracks(sortBy: string, dir: 'asc' | 'desc'): (a: LibraryTrackItem, b: LibraryTrackItem) => number {
    const m = dir === 'asc' ? 1 : -1;
    const num = (f: (t: LibraryTrackItem) => number) => (a: LibraryTrackItem, b: LibraryTrackItem) => (f(a) - f(b)) * m;
    const text = (f: (t: LibraryTrackItem) => string) => (a: LibraryTrackItem, b: LibraryTrackItem) => f(a).localeCompare(f(b)) * m;
    switch (sortBy) {
        case 'bpm': return num(t => t.bpm ?? -1);
        case 'energy': return num(t => t.energy ?? -1);
        case 'duration': return num(t => t.durationSec ?? 0);
        case 'year': return num(t => t.year ?? 0);
        case 'fileSize': return num(t => t.fileSize ?? 0);
        case 'status': return num(t => Number(t.analyzed));
        case 'key': return text(t => t.key || '');
        case 'genre': return text(t => t.genre || '');
        case 'album': return text(t => t.album || '');
        case 'mood': return text(t => t.mood || '');
        case 'comment': return text(t => t.comments || '');
        case 'path': return text(t => t.path);
        case 'title': return text(t => t.title || t.filename);
        default: return text(t => t.artist || '');
    }
}

function normPath(p: string): string {
    return p.trim().replace(/\\/g, '/').replace(/\/+$/, '');
}

/** Is `filePath` the folder `dirPath` or inside it (either separator) */
export function isUnderDir(filePath: string, dirPath: string): boolean {
    const fp = normPath(filePath);
    const dp = normPath(dirPath);
    if (!dp) return false;
    return fp === dp || fp.startsWith(dp + '/');
}
