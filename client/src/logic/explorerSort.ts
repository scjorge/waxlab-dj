// What an Explorer tab lists: audio-only, name filter, sorting (6.2)

export interface ListedEntry {
    filename: string;
    dir: boolean;
    isAudio?: boolean;
    size: number;
    mtimeSec: number;
    ext: string;
}

export type ExplorerSortBy = 'name' | 'size' | 'date' | 'ext';

// One collator for all comparisons: per-comparison toLowerCase()+localeCompare() allocates
// two strings each time and was the main cost of sorting folders with tens of thousands of files.
const nameCollator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

/** Folders first, then by the column; names compare like people read them ("2" before "10") */
export function compareEntries(by: ExplorerSortBy, desc: boolean): (a: ListedEntry, b: ListedEntry) => number {
    const m = desc ? -1 : 1;
    return (a, b) => {
        if (a.dir !== b.dir) return a.dir ? -1 : 1;
        if (by === 'size') return (a.size - b.size) * m;
        if (by === 'date') return (a.mtimeSec - b.mtimeSec) * m;
        if (by === 'ext') return nameCollator.compare(a.ext, b.ext) * m;
        return nameCollator.compare(a.filename, b.filename) * m;
    };
}

export function listEntries<T extends ListedEntry>(entries: T[], opts: { audioOnly: boolean; filter: string; sortBy: ExplorerSortBy; sortDesc: boolean }): T[] {
    const q = opts.filter.trim().toLowerCase();
    let list = opts.audioOnly ? entries.filter(e => e.dir || e.isAudio) : entries.slice();
    if (q) list = list.filter(e => e.filename.toLowerCase().includes(q));
    return list.sort(compareEntries(opts.sortBy, opts.sortDesc));
}
