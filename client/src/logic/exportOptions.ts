// Edit export options (spec docs/specs/edit-export-options.md): the choices of each format, the
// defaults when a format is picked, cleaning saved options, the rate the encoder will really write
// and the one-line summary. The backend (waxlab-media presets) stays the authority: this only
// shapes the dialog.
import type { ExportOptions, ExportTags, Normalize, RenderTargets } from '../generated/protocol';

export type ExportFormat = 'wav' | 'aiff' | 'flac' | 'mp3' | 'm4a' | 'ogg' | 'opus';
export type BitDepth = '16' | '24' | 'f32';

export const EXPORT_FORMATS: { value: ExportFormat; label: string }[] = [
    { value: 'wav', label: 'WAV' },
    { value: 'aiff', label: 'AIFF' },
    { value: 'flac', label: 'FLAC' },
    { value: 'mp3', label: 'MP3' },
    { value: 'm4a', label: 'M4A (AAC)' },
    { value: 'ogg', label: 'OGG Vorbis' },
    { value: 'opus', label: 'Opus' },
];

/** Sample rates the dialog offers; null is the source's rate */
export const SAMPLE_RATES = [44100, 48000, 88200, 96000, 192000];

/** CBR bitrates (kbps) of each lossy format */
export const BITRATES: Partial<Record<ExportFormat, number[]>> = {
    mp3: [128, 160, 192, 224, 256, 320],
    m4a: [128, 160, 192, 224, 256, 320],
    opus: [64, 96, 128, 160, 192, 256],
};

/** Loudness targets with a name */
export const LOUDNESS_PRESETS = [
    { lufs: -14, key: 'streaming' },
    { lufs: -9, key: 'club' },
    { lufs: -23, key: 'broadcast' },
] as const;

export const RENDER_TARGETS: RenderTargets[] = ['master', 'tracks', 'both'];

/** Bit depths of a format (empty: lossy, the encoder decides) */
export function bitDepths(format: string): BitDepth[] {
    switch (format) {
        case 'wav': return ['16', '24', 'f32'];
        case 'aiff':
        case 'flac': return ['16', '24'];
        default: return [];
    }
}

/** Only the rates the encoder takes: MP3 stops at 48 kHz, Opus is always 48 kHz */
const ENCODER_RATES: Partial<Record<ExportFormat, number[]>> = {
    mp3: [8000, 11025, 12000, 16000, 22050, 24000, 32000, 44100, 48000],
    opus: [8000, 12000, 16000, 24000, 48000],
};

/** The rate that will be written for `rate` (the next one up the encoder takes, else its highest) */
export function effectiveRate(format: string, rate: number): number {
    const rates = ENCODER_RATES[format as ExportFormat];
    if (!rates || rates.includes(rate)) return rate;
    return rates.find(r => r >= rate) ?? rates[rates.length - 1];
}

/** Dither only means something when the result is 16-bit integer PCM (WAV, AIFF, FLAC) */
export function canDither(o: Pick<ExportOptions, 'format' | 'bitDepth'>): boolean {
    return bitDepths(o.format).length > 0 && (o.bitDepth ?? '16') === '16';
}

function emptyTags(): ExportTags {
    return { title: null, artist: null, album: null, genre: null, bpm: null, key: null };
}

/** The options a format starts with: its usual encoding, keeping rate, channels, normalize, tags */
export function withFormat(o: ExportOptions, format: ExportFormat): ExportOptions {
    const depth = bitDepths(format);
    const keepDepth = o.bitDepth && depth.includes(o.bitDepth as BitDepth) ? o.bitDepth : '16';
    return {
        ...o,
        format,
        bitDepth: depth.length ? keepDepth : null,
        bitrateKbps: format === 'mp3' ? 320 : format === 'm4a' ? 256 : format === 'opus' ? 192 : null,
        vbrQuality: null,
        compression: format === 'flac' ? 5 : null,
        vorbisQuality: format === 'ogg' ? 8 : null,
        dither: depth.length ? keepDepth === '16' : false,
    };
}

export function defaultOptions(): ExportOptions {
    return withFormat({
        format: 'wav', bitDepth: null, bitrateKbps: null, vbrQuality: null, compression: null,
        vorbisQuality: null, sampleRate: null, mono: false, dither: false,
        normalize: { mode: 'off' }, tags: emptyTags(),
    }, 'wav');
}

const clampInt = (v: unknown, lo: number, hi: number): number | null =>
    typeof v === 'number' && Number.isFinite(v) ? Math.round(Math.min(hi, Math.max(lo, v))) : null;

const clampNum = (v: unknown, lo: number, hi: number, fallback: number): number =>
    typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : fallback;

function cleanNormalize(raw: unknown): Normalize {
    const n = (raw ?? {}) as Record<string, unknown>;
    if (n.mode === 'loudness') {
        return { mode: 'loudness', lufs: clampNum(n.lufs, -40, 0, -14), ceiling: clampNum(n.ceiling, -2, 0, -1) };
    }
    if (n.mode === 'peak') return { mode: 'peak', db: clampNum(n.db, -20, 0, -1) };
    return { mode: 'off' };
}

/** Every tag of an export, in the order the tags dialog shows them */
export const TAG_FIELDS: (keyof ExportTags)[] = ['title', 'artist', 'album', 'genre', 'bpm', 'key'];

/** Tags made valid: text, trimmed blank to null */
export function cleanTags(raw: unknown): ExportTags {
    const t = (raw ?? {}) as Record<string, unknown>;
    const s = (v: unknown) => (typeof v === 'string' && v.trim() ? v : null);
    return { title: s(t.title), artist: s(t.artist), album: s(t.album), genre: s(t.genre), bpm: s(t.bpm), key: s(t.key) };
}

/** Saved (or any) options made valid: unknown format -> WAV, values clamped, settings the format
 *  doesn't have dropped */
export function cleanOptions(raw: unknown): ExportOptions {
    const r = (raw && typeof raw === 'object' ? raw : {}) as Record<string, unknown>;
    const format = EXPORT_FORMATS.some(f => f.value === r.format) ? (r.format as ExportFormat) : 'wav';
    const base = withFormat(
        { ...defaultOptions(), bitDepth: typeof r.bitDepth === 'string' ? r.bitDepth : null },
        format,
    );
    const rates = BITRATES[format];
    const bitrate = clampInt(r.bitrateKbps, 0, 1000);
    const o: ExportOptions = {
        ...base,
        bitrateKbps: rates && bitrate !== null && rates.includes(bitrate) ? bitrate : base.bitrateKbps,
        vbrQuality: format === 'mp3' ? clampInt(r.vbrQuality, 0, 9) : null,
        compression: format === 'flac' ? (clampInt(r.compression, 0, 8) ?? base.compression) : null,
        vorbisQuality: format === 'ogg' ? (clampInt(r.vorbisQuality, 0, 10) ?? base.vorbisQuality) : null,
        sampleRate: typeof r.sampleRate === 'number' && SAMPLE_RATES.includes(r.sampleRate) ? r.sampleRate : null,
        mono: r.mono === true,
        normalize: cleanNormalize(r.normalize),
        tags: cleanTags(r.tags),
    };
    o.dither = canDither(o) && (typeof r.dither === 'boolean' ? r.dither : true);
    return o;
}

/** What is kept between exports: the settings, never a tag (the tags are each project's) */
export function rememberable(o: ExportOptions): ExportOptions {
    return { ...cleanOptions(o), tags: emptyTags() };
}

/** The tags a project exports with: the ones saved in it (an object, even with cleared fields),
 *  or, when it has none yet, its name, bpm and key */
export function projectExportTags(saved: unknown, defaults: { title: string; bpm: string; key: string }): ExportTags {
    if (saved && typeof saved === 'object' && TAG_FIELDS.some(k => k in saved)) return cleanTags(saved);
    return cleanTags({ ...emptyTags(), ...defaults });
}

/** The filled tags in one line, for the button that opens the tags dialog: `Live · DJ B · Techno` */
export function tagsSummary(tags: ExportTags): string {
    return TAG_FIELDS.map(f => tags[f]).filter(Boolean).join(' · ');
}

/** The encoding part of the summary: `24-bit`, `VBR V2`, `320 kbps`, `q8`… */
export function encodingLabel(o: ExportOptions): string {
    if (o.format === 'mp3' && o.vbrQuality !== null && o.vbrQuality !== undefined) return `VBR V${o.vbrQuality}`;
    if (o.bitrateKbps) return `${o.bitrateKbps} kbps`;
    if (o.format === 'ogg') return `q${o.vorbisQuality ?? 8}`;
    if (o.bitDepth === 'f32') return '32-bit float';
    if (o.bitDepth) return `${o.bitDepth}-bit`;
    return '';
}

const khz = (rate: number) => `${+(rate / 1000).toFixed(1)} kHz`;

/** One line describing the export: `MP3 · VBR V2 · 48 kHz · mono · −14 LUFS`. `sourceLabel` names
 *  the source rate and `channels` the words for mono / stereo, in the interface's language. */
export function summaryLabel(o: ExportOptions, sourceLabel: string, channels: { mono: string; stereo: string }): string {
    const format = EXPORT_FORMATS.find(f => f.value === o.format)?.label ?? o.format.toUpperCase();
    const parts = [format, encodingLabel(o)];
    parts.push(o.sampleRate ? khz(effectiveRate(o.format, o.sampleRate)) : sourceLabel);
    parts.push(o.mono ? channels.mono : channels.stereo);
    if (o.normalize.mode === 'loudness') parts.push(`${o.normalize.lufs} LUFS`);
    if (o.normalize.mode === 'peak') parts.push(`${o.normalize.db} dBFS`);
    return parts.filter(Boolean).join(' · ');
}

export { khz as formatRate };
