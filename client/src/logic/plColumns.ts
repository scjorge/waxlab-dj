// The playlist table's columns as data, managed the way Tag's are: the user orders them by
// dragging, resizes them, hides them or adds more from the header's menu. Pure: the state is saved
// by components/playlists/usePlaylistColumns.ts.
import { lockedTitleColumn, thinRowHeight } from '../scripts/qtcolumns';

export type PlColumnId =
    | 'art' | 'titleArtist' | 'title' | 'artist' | 'album' | 'genre' | 'bpm' | 'key' | 'energy'
    | 'mood' | 'comments' | 'duration' | 'filename' | 'format' | 'added';

export interface PlColumn {
    id: PlColumnId;
    /** i18n key of the header */
    label: string;
    /** Default and smallest width, px */
    width: number;
    min: number;
    align: 'left' | 'center' | 'right';
    /** A click on the header sorts by it (art doesn't) */
    sortable: boolean;
}

const col = (id: PlColumnId, label: string, width: number, min: number, align: PlColumn['align'] = 'left', sortable = true): PlColumn =>
    ({ id, label, width, min, align, sortable });

/** Every column, in the default order */
export const PL_COLUMNS: readonly PlColumn[] = [
    col('art', 'playlists.colArt', 44, 36, 'center', false),
    col('titleArtist', 'field.titleArtist', 300, 140),
    col('title', 'playlists.colTitle', 260, 100),
    col('artist', 'playlists.colArtist', 190, 80),
    col('album', 'playlists.colAlbum', 180, 80),
    col('genre', 'playlists.colGenre', 120, 70),
    col('bpm', 'playlists.colBpm', 72, 52, 'right'),
    col('key', 'playlists.colKey', 68, 52, 'center'),
    col('energy', 'playlists.colEnergy', 96, 68, 'center'),
    col('mood', 'playlists.colMood', 105, 72, 'center'),
    col('comments', 'playlists.colComments', 180, 90),
    col('duration', 'playlists.colDuration', 80, 60, 'right'),
    col('filename', 'playlists.colFilename', 220, 90),
    col('format', 'playlists.colFormat', 70, 52, 'center'),
    col('added', 'playlists.colAdded', 100, 70, 'right'),
];
const BY_ID = new Map(PL_COLUMNS.map(c => [c.id, c]));

export function plColumn(id: PlColumnId): PlColumn {
    return BY_ID.get(id) ?? PL_COLUMNS[0];
}

/** Shown at first: today's fields, Title and Artist as the two-line column (as in Tag) */
export const PL_DEFAULT_HIDDEN: readonly PlColumnId[] = ['title', 'artist', 'album', 'filename', 'format', 'added'];

export interface PlColumnState {
    order: string[];
    hidden: string[];
    widths: Record<string, number>;
}

export function defaultPlColumnState(): PlColumnState {
    return { order: [], hidden: [...PL_DEFAULT_HIDDEN], widths: {} };
}

/** Every known column id in the user's order; columns the order doesn't know yet go at the end */
export function orderedPlColumns(state: PlColumnState): PlColumnId[] {
    const known = state.order.filter((id): id is PlColumnId => BY_ID.has(id as PlColumnId));
    const rest = PL_COLUMNS.map(c => c.id).filter(id => !known.includes(id));
    return [...new Set([...known, ...rest])];
}

/** The columns shown, in order */
export function visiblePlColumns(state: PlColumnState): PlColumnId[] {
    return orderedPlColumns(state).filter(id => !state.hidden.includes(id));
}

/** The column dropped on another takes its place (the others move along) */
export function movePlColumn(state: PlColumnState, from: string, to: string): string[] {
    const order: string[] = orderedPlColumns(state);
    const i = order.indexOf(from);
    const j = order.indexOf(to);
    if (i === -1 || j === -1 || i === j) return order;
    order.splice(i, 1);
    order.splice(j, 0, from);
    return order;
}

/** The column that can't be hidden now: the only one of Title and Title / Artist still shown */
export function lockedPlColumn(state: PlColumnState): string | undefined {
    return lockedTitleColumn(state.hidden);
}

/** Show a hidden column or hide a shown one (never the locked title column) */
export function togglePlColumn(state: PlColumnState, id: string): string[] {
    if (state.hidden.includes(id)) return state.hidden.filter(h => h !== id);
    if (id === lockedPlColumn(state)) return state.hidden;
    return [...state.hidden, id];
}

/** The width of a column: the user's, never under its minimum, or its default */
export function plColumnWidth(state: PlColumnState, id: PlColumnId): number {
    const c = plColumn(id);
    const w = Number(state.widths[id]);
    return Number.isFinite(w) && w > 0 ? Math.max(c.min, Math.round(w)) : c.width;
}

/** Rows: 44 px with the two-line column, 32 without (Tag's heights) */
export function plRowHeight(visible: readonly string[]): number {
    return thinRowHeight(visible);
}

/** "track.flac" → "FLAC" */
export function fileFormat(filename: string): string {
    const dot = filename.lastIndexOf('.');
    return dot > 0 ? filename.slice(dot + 1).toUpperCase() : '';
}

/** A Unix time (s) as a short local date; empty for none */
export function formatAddedAt(ts: number): string {
    if (!ts || ts <= 0) return '';
    const d = new Date(ts * 1000);
    const pad = (n: number) => n.toString().padStart(2, '0');
    return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()}`;
}
