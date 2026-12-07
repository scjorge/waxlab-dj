// The Explorer's info dialog, worded and laid out (docs/specs/explorer-info.md): the kind of an
// item, an audio file's sound in one line, and the share of space each audio format takes.
import type { ExplorerInfoAudio, ExplorerInfoItem, ExplorerInfoTotals } from '../generated/protocol';

type Translate = (key: string, params?: Record<string, string | number>) => string;

/** Colours of the format bar, by rank (tokens; the rest of the space takes --text-3) */
export const SHARE_TONES = ['--accent', '--info', '--purple', '--warn', '--wave-mid'];

export interface Share {
    /** Upper-case format id, or '' for the space that is not audio */
    format: string;
    bytes: number;
    /** Percentage of the total, rounded */
    pct: number;
    tone: string;
}

/** "6:48", or "1:02:03" past an hour */
export function formatDuration(ms: number | null | undefined): string {
    if (!ms || ms <= 0) return '';
    const total = Math.round(ms / 1000);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = String(total % 60).padStart(2, '0');
    return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${m}:${s}`;
}

/** "44.1 kHz · 16 bit · stereo · 868 kbps", leaving out what is unknown */
export function audioQuality(a: ExplorerInfoAudio, t: Translate): string {
    const parts: string[] = [];
    if (a.sampleRate) parts.push(`${Number((a.sampleRate / 1000).toFixed(1))} kHz`);
    if (a.bitDepth) parts.push(`${a.bitDepth} bit`);
    else if (a.float) parts.push(t('expInfo.float'));
    if (a.channels === 1) parts.push(t('expInfo.mono'));
    else if (a.channels === 2) parts.push(t('expInfo.stereo'));
    else if (a.channels) parts.push(t('expInfo.channels', { n: a.channels }));
    if (a.bitrateKbps) parts.push(`${a.bitrateKbps} kbps`);
    return parts.join(' · ');
}

/** What an item is: folder, audio format or file type */
export function itemKind(item: ExplorerInfoItem, t: Translate): string {
    if (item.dir) return t('expInfo.folder');
    if (item.format) return t('expInfo.audio', { format: item.format.toUpperCase() });
    return item.ext ? t('expInfo.file', { ext: item.ext.toUpperCase() }) : t('expInfo.fileNoExt');
}

/** The space of each audio format and of the rest, largest audio formats first */
export function formatShares(totals: ExplorerInfoTotals): Share[] {
    if (totals.bytes <= 0) return [];
    const pct = (b: number) => Math.round((b / totals.bytes) * 100);
    const shares: Share[] = totals.formats
        .filter(f => f.bytes > 0)
        .map((f, i) => ({ format: f.format.toUpperCase(), bytes: f.bytes, pct: pct(f.bytes), tone: SHARE_TONES[i % SHARE_TONES.length] }));
    const rest = totals.bytes - totals.formats.reduce((n, f) => n + f.bytes, 0);
    if (rest > 0) shares.push({ format: '', bytes: rest, pct: pct(rest), tone: '--text-3' });
    return shares;
}

/** The parent folder of a path, as the Location row shows it */
export function parentFolder(path: string): string {
    const trimmed = path.replace(/[\\/]+$/, '');
    const i = Math.max(trimmed.lastIndexOf('/'), trimmed.lastIndexOf('\\'));
    if (i < 0) return '';
    return i === 0 ? trimmed.slice(0, 1) : trimmed.slice(0, i);
}
