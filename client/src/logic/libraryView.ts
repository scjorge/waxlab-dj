// What the Library list shows: dashboard filter, search and sorting (6.2)
import type { LibraryTrackItem } from '../scripts/library';

/** A dashboard tile clicked as a filter */
export type DashFilter = {
    kind: 'genre' | 'bpm' | 'key' | 'missingGenre' | 'missingBpm' | 'missingKey' | 'missingFile';
    value?: string;
    label: string;
};

/** BPM bucket labels, as the backend names them (`similarity/db.rs`) */
const BPM_BUCKETS: Record<string, (bpm: number) => boolean> = {
    '< 100': (b) => b < 100,
    '100–117': (b) => b >= 100 && b < 118,
    '118–125': (b) => b >= 118 && b < 126,
    '126–135': (b) => b >= 126 && b <= 135,
    '> 135': (b) => b > 135,
};
export const NO_BPM_BUCKET = 'Sem BPM';

export function matchesDashFilter(item: LibraryTrackItem, df: DashFilter): boolean {
    const genreStr = item.genre || '';
    const hasBpm = item.bpm != null && item.bpm > 0;
    switch (df.kind) {
        case 'missingGenre': return genreStr.trim() === '';
        case 'missingBpm': return !hasBpm;
        case 'missingKey': return !(item.key && item.key.trim() !== '');
        case 'missingFile': return !item.available;
        case 'genre': {
            const target = (df.value || '').toLowerCase();
            return genreStr.split(',').map(s => s.trim().toLowerCase()).includes(target);
        }
        case 'key': return (item.key || '').trim() === df.value;
        case 'bpm': {
            if (df.value === NO_BPM_BUCKET) return !hasBpm;
            if (!hasBpm) return false;
            const inBucket = BPM_BUCKETS[df.value ?? ''];
            return inBucket ? inBucket(item.bpm!) : true;
        }
    }
}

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
