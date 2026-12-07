import type { QTTrack } from './quicktag';
import { formatBpm } from './utils';

/// Quick Tag thin list column
interface QTColumn {
    id: string;
    label: string;
    sortable: boolean;
}

/// Tag column, tag names to try (in order) for every tag format
interface QTTagColumn extends QTColumn {
    id3: string[];
    vorbis: string[];
    mp4: string[];
}

/// Built-in columns in display order; `title` and `titleArtist` (the title with the artist under
/// it) can't both be hidden
const BUILTIN_COLUMNS: QTColumn[] = [
    { id: 'art', label: 'Art', sortable: false },
    { id: 'titleArtist', label: 'Title / Artist', sortable: true },
    { id: 'title', label: 'Title', sortable: true },
    { id: 'artist', label: 'Artist', sortable: true },
    { id: 'mood', label: 'Mood', sortable: true },
    { id: 'energy', label: 'Energy', sortable: true },
    { id: 'genre', label: 'Genre', sortable: true },
    { id: 'year', label: 'Year', sortable: true },
    { id: 'bpm', label: 'BPM', sortable: true },
    { id: 'key', label: 'Key', sortable: true },
    { id: 'custom', label: 'Custom', sortable: true },
];

/// Optional columns which can be enabled from the header context menu
const TAG_COLUMNS: QTTagColumn[] = [
    { id: 'album', label: 'Album', sortable: true, id3: ['TALB'], vorbis: ['ALBUM'], mp4: ['©alb'] },
    { id: 'albumArtist', label: 'Album Artist', sortable: true, id3: ['TPE2'], vorbis: ['ALBUMARTIST', 'ALBUM ARTIST'], mp4: ['aART'] },
    { id: 'label', label: 'Label', sortable: true, id3: ['TPUB', 'LABEL'], vorbis: ['LABEL', 'ORGANIZATION', 'PUBLISHER'], mp4: ['com.apple.iTunes:LABEL'] },
    { id: 'trackNumber', label: 'Track #', sortable: true, id3: ['TRCK'], vorbis: ['TRACKNUMBER'], mp4: ['trkn'] },
    { id: 'composer', label: 'Composer', sortable: true, id3: ['TCOM'], vorbis: ['COMPOSER'], mp4: ['©wrt'] },
    { id: 'remixer', label: 'Remixer', sortable: true, id3: ['TPE4', 'REMIXER'], vorbis: ['REMIXER'], mp4: ['com.apple.iTunes:REMIXER'] },
    { id: 'grouping', label: 'Grouping', sortable: true, id3: ['TIT1', 'GRP1'], vorbis: ['GROUPING'], mp4: ['©grp'] },
    { id: 'comment', label: 'Comment', sortable: true, id3: ['COMM'], vorbis: ['COMMENT', 'DESCRIPTION'], mp4: ['©cmt'] },
    { id: 'isrc', label: 'ISRC', sortable: true, id3: ['TSRC', 'ISRC'], vorbis: ['ISRC'], mp4: ['com.apple.iTunes:ISRC'] },
    { id: 'copyright', label: 'Copyright', sortable: true, id3: ['TCOP'], vorbis: ['COPYRIGHT'], mp4: ['cprt'] },
    { id: 'filename', label: 'Filename', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'format', label: 'Format', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'duration', label: 'Duration', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'bitrate', label: 'Bitrate', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'sampleRate', label: 'Sample Rate', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'bitDepth', label: 'Bit Depth', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'channels', label: 'Channels', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'fileSize', label: 'File Size', sortable: true, id3: [], vorbis: [], mp4: [] },
    { id: 'modifiedAt', label: 'Modified', sortable: true, id3: [], vorbis: [], mp4: [] },
];

/// Prefix of user defined tag columns (`tag:NAME`)
const CUSTOM_TAG_PREFIX = 'tag:';

/// Get column definition of extra (tag) column
function getTagColumn(id: string): QTTagColumn | undefined {
    if (id.startsWith(CUSTOM_TAG_PREFIX)) {
        const name = id.substring(CUSTOM_TAG_PREFIX.length);
        return { id, label: name, sortable: true, id3: [name], vorbis: [name], mp4: [name, `com.apple.iTunes:${name}`] };
    }
    return TAG_COLUMNS.find(c => c.id == id);
}

/// Value of extra column for track
function columnValue(track: QTTrack, id: string): string {
    if (id == 'filename') return track.path.split(/[\\/]/).pop() ?? '';
    if (id == 'format') return track.format.toUpperCase();
    if (id == 'duration') {
        if (!track.duration) return '';
        const s = Math.round(track.duration / 1000);
        const pad = (n: number) => n.toString().padStart(2, '0');
        return s >= 3600 ? `${Math.floor(s / 3600)}:${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}` : `${Math.floor(s / 60)}:${pad(s % 60)}`;
    }
    if (id == 'bitrate') return track.bitrate ? `${track.bitrate} kbps` : '';
    if (id == 'sampleRate') return track.sampleRate ? `${(track.sampleRate / 1000).toFixed(track.sampleRate % 1000 === 0 ? 0 : 1)} kHz` : '';
    if (id == 'bitDepth') return track.bitDepth ? `${track.bitDepth}-bit` : '';
    if (id == 'channels') {
        if (!track.channels) return '';
        if (track.channels == 1) return 'Mono';
        if (track.channels == 2) return 'Stereo';
        return `${track.channels} ch`;
    }
    if (id == 'fileSize') {
        if (!track.fileSize) return '';
        const mb = track.fileSize / (1024 * 1024);
        return mb >= 1 ? `${mb.toFixed(1)} MB` : `${Math.round(track.fileSize / 1024)} KB`;
    }
    if (id == 'modifiedAt') {
        if (!track.modifiedAt) return '';
        const d = new Date(track.modifiedAt * 1000);
        const pad = (n: number) => n.toString().padStart(2, '0');
        return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
    }
    const column = getTagColumn(id);
    if (!column) return '';
    const names = track.format == 'mp4' ? column.mp4 : (['flac', 'ogg'].includes(track.format) ? column.vorbis : column.id3);
    for (const name of names) {
        // Exact first, tag names are case insensitive in some formats
        let value = track.tags[name];
        if (!value) {
            const key = Object.keys(track.tags).find(k => k.toLowerCase() == name.toLowerCase());
            if (key) value = track.tags[key];
        }
        if (value && value.length > 0 && value.join('').trim()) return value.join(', ');
    }
    return '';
}

/// Column id usable in CSS variable name
function columnVar(id: string): string {
    return `--qt-w-${id.replace(/[^a-zA-Z0-9_-]/g, '_')}`;
}

/// Ordered visible column ids for Quick Tag thin list
function orderedThinColumnIds(qt: { columnOrder?: string[], hiddenColumns: string[], extraColumns: string[] }): string[] {
    const builtinIds = BUILTIN_COLUMNS.map(c => c.id);
    const valid = new Set<string>([...builtinIds, ...qt.extraColumns]);
    const defaultOrder = [...builtinIds.filter(id => id != 'custom'), ...qt.extraColumns, 'custom'];

    const order = (qt.columnOrder && qt.columnOrder.length > 0)
        ? qt.columnOrder.filter(id => valid.has(id))
        : [...defaultOrder];

    for (const id of defaultOrder) {
        if (!order.includes(id)) {
            const customIdx = order.indexOf('custom');
            if (customIdx != -1 && id != 'custom') order.splice(customIdx, 0, id);
            else order.push(id);
        }
    }
    return order.filter(id => !qt.hiddenColumns.includes(id));
}

/// The columns a new list shows by title: the two-line Title / Artist, not the separate ones
const DEFAULT_HIDDEN_COLUMNS = ['title', 'artist'];

/// Row height of the thin list in px: 44 with the two-line Title / Artist column (as the
/// Collection's track table), 32 without
function thinRowHeight(visibleIds: readonly string[]): number {
    return visibleIds.includes('titleArtist') ? 44 : 32;
}

/// The column that can't be hidden right now: the one of Title and Title / Artist still shown
function lockedTitleColumn(hidden: readonly string[]): string | undefined {
    if (hidden.includes('titleArtist')) return 'title';
    if (hidden.includes('title')) return 'titleArtist';
    return undefined;
}

/// Settings saved before the Title / Artist column existed: show it in place of Title and Artist,
/// once (`migrated` says whether that was done already)
function withTitleArtistColumn(qt: { columnOrder: string[], hiddenColumns: string[] }, migrated: boolean) {
    if (migrated) return;
    for (const id of DEFAULT_HIDDEN_COLUMNS) {
        if (!qt.hiddenColumns.includes(id)) qt.hiddenColumns.push(id);
    }
    qt.hiddenColumns = qt.hiddenColumns.filter(id => id !== 'titleArtist');
    if (qt.columnOrder.length > 0 && !qt.columnOrder.includes('titleArtist')) {
        const at = qt.columnOrder.indexOf('title');
        qt.columnOrder.splice(at === -1 ? 0 : at, 0, 'titleArtist');
    }
}

/// All columns available for filtering (built-in + extra + user custom tag columns)
function getFilterableColumns(extraCols: string[] = []): QTColumn[] {
    const base = BUILTIN_COLUMNS.filter(c => c.id !== 'art' && c.id !== 'titleArtist');
    const customCols: QTColumn[] = extraCols
        .filter(id => id.startsWith(CUSTOM_TAG_PREFIX))
        .map(id => ({ id, label: id.substring(CUSTOM_TAG_PREFIX.length), sortable: true }));
    return [...base, ...TAG_COLUMNS, ...customCols];
}

/// Extract text and optional numeric value of any column for filtering
function getColumnFilterValue(track: QTTrack, id: string): { text: string; num?: number } {
    switch (id) {
        case 'title':
            return { text: track.title ?? '' };
        case 'artist':
            return { text: (track.artists ?? []).join(', ') };
        case 'mood':
            return { text: track.mood ?? '' };
        case 'energy':
            return { text: track.energy ? String(track.energy) : '', num: track.energy || undefined };
        case 'genre':
            return { text: (track.genres ?? []).join(', ') };
        case 'year': {
            const n = track.year ? Number(track.year) : NaN;
            return { text: track.year ? String(track.year) : '', num: Number.isFinite(n) && n > 0 ? n : undefined };
        }
        case 'bpm': {
            const n = track.bpm ? Number(track.bpm) : NaN;
            return { text: track.bpm ? formatBpm(track.bpm) : '', num: Number.isFinite(n) && n > 0 ? n : undefined };
        }
        case 'key':
            return { text: track.key ?? '' };
        case 'custom':
            return { text: track.getAllCustom().map(c => c.value).filter(Boolean).join(', ') };
        case 'duration':
            return {
                text: columnValue(track, 'duration'),
                num: track.duration ? Math.round(track.duration / 1000) : undefined,
            };
        case 'bitrate':
            return { text: columnValue(track, 'bitrate'), num: track.bitrate || undefined };
        case 'sampleRate':
            return { text: columnValue(track, 'sampleRate'), num: track.sampleRate || undefined };
        case 'bitDepth':
            return { text: columnValue(track, 'bitDepth'), num: track.bitDepth || undefined };
        case 'channels':
            return { text: columnValue(track, 'channels'), num: track.channels || undefined };
        case 'fileSize':
            return {
                text: columnValue(track, 'fileSize'),
                num: track.fileSize ? Math.round((track.fileSize / (1024 * 1024)) * 100) / 100 : undefined,
            };
        case 'modifiedAt':
            return { text: columnValue(track, 'modifiedAt'), num: track.modifiedAt || undefined };
        default: {
            const text = columnValue(track, id);
            const parsed = Number(text);
            return { text, num: text.trim() !== '' && Number.isFinite(parsed) ? parsed : undefined };
        }
    }
}

export type { QTColumn, QTTagColumn };
export { BUILTIN_COLUMNS, TAG_COLUMNS, CUSTOM_TAG_PREFIX, DEFAULT_HIDDEN_COLUMNS, thinRowHeight, lockedTitleColumn, withTitleArtistColumn, getTagColumn, columnValue, columnVar, orderedThinColumnIds, getFilterableColumns, getColumnFilterValue };
