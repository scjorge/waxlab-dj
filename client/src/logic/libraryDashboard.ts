// The Collection's overview as data: the stat cards, the work still to do and the bar charts
// (formats, genres, BPM), from the backend's dashboard numbers. Pure: the view only draws them.
import type { LibraryDashboardStats, LibraryQuickFilter, LibraryStatBucket } from '../scripts/library';
import type { Tone } from '../components/ui/tone';

/** The backend's label for tracks without a BPM (also its lookup key: kept as is there) */
export const NO_BPM_BUCKET = 'Sem BPM';

/** A share of a whole, 0–100 with one decimal; 0 when the whole is empty */
export function percentOf(part: number, whole: number): number {
    if (!whole || whole <= 0) return 0;
    return Math.round((part / whole) * 1000) / 10;
}

/** 12.5 → "12.5%", 40 → "40%" */
export function formatPercent(val: number): string {
    if (!val || Number.isNaN(val)) return '0%';
    const r = Math.round(val * 10) / 10;
    return Number.isInteger(r) ? `${r}%` : `${r.toFixed(1)}%`;
}

/** 5400 s → "1h 30m", 300 s → "5m" */
export function formatHours(sec: number): string {
    if (!sec || sec <= 0) return '0h';
    const totalMin = Math.round(sec / 60);
    const h = Math.floor(totalMin / 60);
    const m = totalMin % 60;
    return h > 0 ? `${h}h ${m}m` : `${m}m`;
}

/** Bytes as GB with one decimal from 1 GB up, else whole MB */
export function formatBytes(bytes: number): string {
    if (!bytes || bytes <= 0) return '0 MB';
    const gb = bytes / (1024 * 1024 * 1024);
    if (gb >= 1) return `${gb.toFixed(1)} GB`;
    return `${Math.round(bytes / (1024 * 1024))} MB`;
}

export interface DashStat { key: string; label: string; value: string | number; caption?: string; tone: Tone }

/** The four stat cards: tracks, play time, size on disk, lossless share (labels are i18n keys) */
export function dashboardStats(d: LibraryDashboardStats): DashStat[] {
    return [
        { key: 'tracks', label: 'library.dash.tracks', value: d.totalTracks, tone: 'default' },
        { key: 'duration', label: 'library.dash.duration', value: formatHours(d.totalDurationSec), tone: 'default' },
        { key: 'size', label: 'library.dash.size', value: formatBytes(d.totalSizeBytes), tone: 'default' },
        { key: 'lossless', label: 'library.dash.lossless', value: formatPercent(percentOf(d.losslessCount, d.totalTracks)), tone: 'info' },
    ];
}

export interface DashTodo { filter: LibraryQuickFilter; label: string; count: number; icon: string; tone: Tone }

/** The work still to do, each opening its tracks in Tag; only what has tracks */
export function dashboardTodos(d: LibraryDashboardStats): DashTodo[] {
    const all: DashTodo[] = [
        { filter: 'notAnalyzed', label: 'library.dash.notAnalyzed', count: d.notAnalyzedCount, icon: 'mdi-waveform', tone: 'accent' },
        { filter: 'noGenre', label: 'library.dash.noGenre', count: d.missingGenreCount, icon: 'mdi-tag-outline', tone: 'info' },
        { filter: 'noBpm', label: 'library.dash.noBpm', count: d.missingBpmCount, icon: 'mdi-metronome', tone: 'info' },
        { filter: 'noKey', label: 'library.dash.noKey', count: d.missingKeyCount, icon: 'mdi-music-clef-treble', tone: 'info' },
        { filter: 'duplicates', label: 'library.dash.duplicates', count: d.duplicateHashCount, icon: 'mdi-content-duplicate', tone: 'warn' },
    ];
    return all.filter(x => x.count > 0);
}

export interface DashBar { label: string; percent: number; count: number; translate: boolean }
export interface DashChart { key: string; title: string; icon: string; tone: Tone; empty: string; bars: DashBar[] }

function bars(list: readonly LibraryStatBucket[]): DashBar[] {
    return list.map(b => (b.label === NO_BPM_BUCKET
        ? { label: 'library.dash.noBpm', percent: Math.min(100, b.percent), count: b.count, translate: true }
        : { label: b.label, percent: Math.min(100, b.percent), count: b.count, translate: false }));
}

/** The bar charts: formats, top genres and BPM ranges (titles and empty texts are i18n keys) */
export function dashboardCharts(d: LibraryDashboardStats): DashChart[] {
    return [
        { key: 'formats', title: 'library.dash.formats', icon: 'mdi-file-music-outline', tone: 'info', empty: 'library.dash.noFormats', bars: bars(d.formats) },
        { key: 'genres', title: 'library.dash.topGenres', icon: 'mdi-tag-multiple-outline', tone: 'accent', empty: 'library.dash.noGenres', bars: bars(d.genres) },
        { key: 'bpm', title: 'library.dash.bpm', icon: 'mdi-metronome', tone: 'warn', empty: 'library.dash.noBpmData', bars: d.totalTracks > 0 ? bars(d.bpmBuckets) : [] },
    ];
}
