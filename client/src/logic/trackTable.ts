// WlTrackTable (redesign phase 5): its columns as data, the grid they make, and the placeholder art

/** A row of the track table: what every track list of the app has */
export interface TrackRow {
    trackId: string;
    path: string;
    title: string;
    filename?: string;
    artist: string;
    genre?: string;
    bpm: number | null;
    key: string | null;
    /** 0–1 */
    energy: number | null;
    durationSec: number;
    available?: boolean;
}

export type TrackColumnKey = 'title' | 'wave' | 'bpm' | 'key' | 'energy' | 'genre' | 'duration';

export interface TrackColumn {
    key: TrackColumnKey;
    /** i18n key of the header */
    label: string;
    /** What a click on the header sorts by (the sort keys of logic/libraryView.ts); none: not sortable */
    sort?: string;
    align: 'left' | 'center' | 'right';
    /** Its track in the CSS grid, in tokens */
    width: string;
}

export const TRACK_COLUMNS: Record<TrackColumnKey, TrackColumn> = {
    title: { key: 'title', label: 'tracks.colTitle', sort: 'title', align: 'left', width: 'minmax(0, 3fr)' },
    wave: { key: 'wave', label: 'tracks.colWave', align: 'left', width: 'calc(4 * var(--space-7))' },
    bpm: { key: 'bpm', label: 'tracks.colBpm', sort: 'bpm', align: 'right', width: 'calc(2 * var(--space-7))' },
    key: { key: 'key', label: 'tracks.colKey', sort: 'key', align: 'center', width: 'calc(2 * var(--space-7))' },
    energy: { key: 'energy', label: 'tracks.colEnergy', sort: 'energy', align: 'left', width: 'calc(2.5 * var(--space-7))' },
    genre: { key: 'genre', label: 'tracks.colGenre', sort: 'genre', align: 'left', width: 'minmax(0, 1.4fr)' },
    duration: { key: 'duration', label: 'tracks.colTime', sort: 'duration', align: 'right', width: 'calc(2 * var(--space-7))' },
};

export const DEFAULT_TRACK_COLUMNS: TrackColumnKey[] = ['title', 'wave', 'bpm', 'key', 'energy', 'genre', 'duration'];

/** The narrowest each column can be, in CSS pixels, to decide which fit (fitColumns) */
const MIN_WIDTH: Record<TrackColumnKey, number> = { title: 200, wave: 128, bpm: 64, key: 64, energy: 80, genre: 96, duration: 64 };
/** Which columns go first when the table is too narrow for all of them */
const DROP_ORDER: TrackColumnKey[] = ['genre', 'energy', 'duration', 'key', 'wave', 'bpm'];
/** The play button, the gaps between columns and the row's side padding, in CSS pixels */
const PLAY_W = 32;
const GAP = 16;

/** The columns of `keys` that fit in `width` CSS pixels, dropping the least useful first (never the
 *  title). All of them when the width is not known yet (0). */
export function fitColumns(keys: readonly TrackColumnKey[], width: number): TrackColumnKey[] {
    if (width <= 0) return [...keys];
    const need = (ks: readonly TrackColumnKey[]) => PLAY_W + 2 * GAP + ks.reduce((n, k) => n + MIN_WIDTH[k] + GAP, 0);
    let out = [...keys];
    for (const k of DROP_ORDER) {
        if (need(out) <= width) break;
        out = out.filter(c => c !== k);
    }
    return out;
}

/** The CSS grid of a row: the play button, then the columns */
export function gridColumns(keys: readonly TrackColumnKey[]): string {
    return ['var(--control-h)', ...keys.map(k => TRACK_COLUMNS[k].width)].join(' ');
}

/** A hue (0–359) that is always the same for a track: its placeholder art is a gradient of it */
export function artHue(id: string): number {
    let h = 0;
    for (let i = 0; i < id.length; i++) h = (h * 31 + id.charCodeAt(i)) % 360;
    return h;
}

/** The ids of the rows from `from` to `to` (both included), for asking their waveforms */
export function visibleIds(rows: readonly TrackRow[], from: number, to: number): string[] {
    return rows.slice(Math.max(0, from), Math.max(0, to + 1)).map(r => r.trackId);
}

/** What WlTrackTable exposes to a parent's ref (a generic component has no InstanceType) */
export interface TrackTableApi {
    scrollTo: (index: number, align?: 'start' | 'center' | 'end' | 'start-force' | 'center-force' | 'end-force') => void;
    scrollEl: () => HTMLElement | undefined;
}
