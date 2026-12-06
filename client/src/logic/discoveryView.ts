// Pure helpers of the Discovery screen: queries sent to the backend, the journey chart and the
// galaxy map's colors and lasso hit test.
import type {
    discoveryState,
    DiscoveryTrackResult,
    DiscoveryTrackSummary,
    GalaxyPoint,
    JourneyAlternative,
    JourneyStep,
} from '../scripts/discovery';
import { parseCamelot } from '../scripts/camelot';
import { KEY_COLORS, OPENKEY_KEYS } from '../scripts/quicktag';

type State = typeof discoveryState;

export const CAMELOT_KEYS = [
    '1A', '2A', '3A', '4A', '5A', '6A', '7A', '8A', '9A', '10A', '11A', '12A',
    '1B', '2B', '3B', '4B', '5B', '6B', '7B', '8B', '9B', '10B', '11B', '12B',
];

export function summaryOf(item: DiscoveryTrackResult): DiscoveryTrackSummary {
    return {
        trackId: item.trackId,
        path: item.path,
        filename: item.filename,
        artist: item.artist,
        title: item.title,
        genre: item.genre,
        bpm: item.bpm,
        key: item.key,
        energy: item.energy,
        durationSec: item.durationSec,
    };
}

export function galaxyPointSummary(pt: GalaxyPoint): DiscoveryTrackSummary {
    return {
        trackId: pt.trackId,
        path: pt.path,
        filename: pt.title,
        artist: pt.artist,
        title: pt.title,
        genre: pt.genre,
        bpm: pt.bpm,
        key: pt.key,
        energy: pt.energy,
        durationSec: 0,
    };
}

const orNull = (n: number) => (n > 0 ? n : null);

export function seedsQuery(s: State) {
    return {
        positivePaths: s.positiveSeeds.map(x => x.path),
        negativePaths: s.negativeSeeds.map(x => x.path),
        playlistNodeId: s.seedPlaylistId || null,
        excludeInAnyPlaylist: s.excludeInAnyPlaylist,
        weights: { ...s.weights },
        bpmMin: s.bpmMin || null,
        bpmMax: s.bpmMax || null,
        allowHalfDoubleBpm: s.allowHalfDoubleBpm,
        allowedKeys: [...s.allowedKeys],
        genreFilter: s.genreFilter,
        minSimilarity: orNull(s.minSimilarity),
        sortBy: s.sortBy,
        limit: s.seedsLimit,
    };
}

/** Locked journey slots the backend can honour: inside the journey, not the start. */
export function lockedSlots(locked: Record<number, string>, steps: number) {
    return Object.entries(locked)
        .map(([index, path]) => ({ index: Number(index), path }))
        .filter(x => Number.isFinite(x.index) && x.index > 0 && x.index < steps && !!x.path);
}

export function journeyQuery(s: State & { startTrack: DiscoveryTrackSummary }) {
    return {
        startPath: s.startTrack.path,
        endPath: s.endTrack?.path || null,
        steps: s.journeyStepsCount,
        maxBpmStep: s.maxBpmStep,
        preferCompatibleKey: s.preferCompatibleKey,
        energyArc: s.energyArc,
        matchMode: s.journeyMatchMode,
        minSimilarity: orNull(s.journeyMinSimilarity),
        lockedSlots: lockedSlots(s.journeyLocked, s.journeyStepsCount),
    };
}

export function alternativesQuery(s: State, idx: number) {
    return {
        prevPath: s.journeySteps[idx - 1]?.track.path || null,
        nextPath: s.journeySteps[idx + 1]?.track.path || null,
        excludePaths: s.journeySteps.map(x => x.track.path),
        maxBpmStep: s.maxBpmStep,
        preferCompatibleKey: s.preferCompatibleKey,
        matchMode: s.journeyMatchMode,
        minSimilarity: orNull(s.journeyMinSimilarity),
        limit: 5,
    };
}

/** The journey with `alt` in slot `idx`; the next step's transition follows the new track. */
export function withAlternative(steps: JourneyStep[], idx: number, alt: JourneyAlternative): JourneyStep[] {
    const cur = steps[idx];
    if (!cur) return steps;
    const out = [...steps];
    out[idx] = { ...cur, track: alt.track, bpmDelta: alt.prevBpmDelta, keyRelation: alt.prevKeyRelation, transitionScore: alt.transitionScore };
    const next = steps[idx + 1];
    if (next) {
        out[idx + 1] = {
            ...next,
            bpmDelta: alt.nextBpmDelta,
            keyRelation: alt.nextKeyRelation,
            track: { ...next.track, sonicSimilarity: alt.nextSonic },
        };
    }
    return out;
}

/** A step on the chart; `energyY` is null when the track has no energy (not analyzed again yet) */
export interface ChartDot { x: number; bpmY: number; energyY: number | null; label: string }

/** Points of the BPM/energy curve, in a 600x84 SVG viewBox. */
export function journeyChart(steps: JourneyStep[]): ChartDot[] {
    if (steps.length < 2) return [];
    const bpms = steps.map(s => s.track.bpm || 120);
    const minB = Math.min(...bpms) - 2;
    const maxB = Math.max(...bpms) + 2;
    const span = Math.max(1, maxB - minB);
    return steps.map((s, i) => {
        const x = Number(((i / (steps.length - 1)) * 580 + 10).toFixed(1));
        const b = s.track.bpm || 120;
        const bpmY = Number((74 - ((b - minB) / span) * 60).toFixed(1));
        const e = s.track.energy;
        const energyY = e == null ? null : Number((74 - Math.min(1, Math.max(0, e)) * 60).toFixed(1));
        const energyText = e == null ? '' : ` · E${Math.round(e * 100)}`;
        const label = `${s.track.title || s.track.filename} (${Math.round(b)} BPM${energyText})`;
        return { x, bpmY, energyY, label };
    });
}

/** SVG points of the energy line, through the steps that have an energy ('' when none has) */
export function energyPolyline(dots: ChartDot[]): string {
    return dots.filter(d => d.energyY !== null).map(d => `${d.x},${d.energyY}`).join(' ');
}

export function bpmRange(steps: JourneyStep[]): string {
    const bpms = steps.map(s => s.track.bpm).filter((b): b is number => !!b && b > 0);
    if (!bpms.length) return '—';
    return `${Math.round(Math.min(...bpms))}–${Math.round(Math.max(...bpms))}`;
}

/** Color of a galaxy point that has no value for the chosen coloring (no BPM, key or reference) */
export const NO_VALUE_COLOR = '#667085';

const BPM_MIN = 75;
const BPM_MAX = 160;
const SIM_MIN = 40;

function bpmColor(bpm: number): string {
    const norm = Math.max(0, Math.min(1, (bpm - BPM_MIN) / (BPM_MAX - BPM_MIN)));
    return `hsl(${Math.round((1 - norm) * 220)}, 82%, 60%)`;
}

function similarityColor(sim: number): string {
    const norm = Math.max(0, Math.min(1, (sim - SIM_MIN) / (100 - SIM_MIN)));
    const hue = Math.round(180 - norm * 130); // cyan -> bright green/gold
    const light = Math.round(35 + norm * 35);
    return `hsl(${hue}, 88%, ${light}%)`;
}

/** The app's key color for a Camelot position; minor (A) a shade darker than major (B) */
function camelotColor(num: number, letter: 'A' | 'B'): string {
    const hex = KEY_COLORS[`${String(num).padStart(2, '0')}${letter}`];
    if (!hex) return NO_VALUE_COLOR;
    if (letter === 'B') return hex;
    const shade = (i: number) => Math.round(parseInt(hex.slice(i, i + 2), 16) * 0.6).toString(16).padStart(2, '0');
    return `#${shade(1)}${shade(3)}${shade(5)}`;
}

/** A key in Camelot (8A), standard (Am) or OpenKey (1m) notation, as a Camelot position */
function galaxyKey(key: string | null): { num: number; letter: 'A' | 'B' } | null {
    if (!key) return null;
    return parseCamelot(key) ?? parseCamelot(OPENKEY_KEYS[key.trim().toLowerCase()]);
}

function genreColor(genre: string): string {
    const g = genre.toLowerCase();
    let hash = 0;
    for (let i = 0; i < g.length; i++) hash = (hash * 31 + g.charCodeAt(i)) | 0;
    return `hsl(${Math.abs(hash) % 360}, 72%, 60%)`;
}

export function pointColor(pt: GalaxyPoint, colorBy: State['mapColorBy']): string {
    if (colorBy === 'similarity') return pt.similarity == null ? NO_VALUE_COLOR : similarityColor(pt.similarity);
    if (colorBy === 'bpm') return pt.bpm && pt.bpm > 0 ? bpmColor(pt.bpm) : NO_VALUE_COLOR;
    if (colorBy === 'key') {
        const k = galaxyKey(pt.key);
        return k ? camelotColor(k.num, k.letter) : NO_VALUE_COLOR;
    }
    return pt.genre?.trim() ? genreColor(pt.genre.trim()) : NO_VALUE_COLOR;
}

/** What the colors of the galaxy map mean, for its legend */
export type MapLegend =
    | { kind: 'gradient'; stops: string[]; from: string; to: string; noValue: number }
    | { kind: 'keys'; items: { num: number; minor: string; major: string }[]; noValue: number }
    | { kind: 'swatches'; items: { label: string; color: string; count: number }[]; others: number; noValue: number };

const LEGEND_GENRES = 8;

export function mapLegend(points: GalaxyPoint[], colorBy: State['mapColorBy']): MapLegend {
    if (colorBy === 'bpm' || colorBy === 'similarity') {
        const isBpm = colorBy === 'bpm';
        const [lo, hi] = isBpm ? [BPM_MIN, BPM_MAX] : [SIM_MIN, 100];
        const stops = [0, 0.25, 0.5, 0.75, 1].map(f => (isBpm ? bpmColor : similarityColor)(lo + f * (hi - lo)));
        const noValue = points.filter(p => pointColor(p, colorBy) === NO_VALUE_COLOR).length;
        return isBpm
            ? { kind: 'gradient', stops, from: `${BPM_MIN}`, to: `${BPM_MAX} BPM`, noValue }
            : { kind: 'gradient', stops, from: `${SIM_MIN}%`, to: '100%', noValue };
    }
    if (colorBy === 'key') {
        const items = Array.from({ length: 12 }, (_, i) => ({ num: i + 1, minor: camelotColor(i + 1, 'A'), major: camelotColor(i + 1, 'B') }));
        return { kind: 'keys', items, noValue: points.filter(p => !galaxyKey(p.key)).length };
    }
    // Genre: the most common ones on the map (same color for different letter case), the rest summed
    const counts = new Map<string, { label: string; count: number }>();
    let noValue = 0;
    for (const p of points) {
        const label = (p.genre || '').trim();
        if (!label) {
            noValue++;
            continue;
        }
        const entry = counts.get(label.toLowerCase());
        if (entry) entry.count++;
        else counts.set(label.toLowerCase(), { label, count: 1 });
    }
    const sorted = [...counts.values()].sort((a, b) => b.count - a.count || a.label.localeCompare(b.label));
    const items = sorted.slice(0, LEGEND_GENRES).map(g => ({ label: g.label, color: genreColor(g.label), count: g.count }));
    const others = sorted.slice(LEGEND_GENRES).reduce((n, g) => n + g.count, 0);
    return { kind: 'swatches', items, others, noValue };
}

export function pointInPoly(x: number, y: number, poly: { x: number; y: number }[]): boolean {
    let inside = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
        const xi = poly[i].x, yi = poly[i].y;
        const xj = poly[j].x, yj = poly[j].y;
        const intersect = yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi + 1e-9) + xi;
        if (intersect) inside = !inside;
    }
    return inside;
}

/** Identifies what a galaxy map was loaded for; a different key means the map is stale. */
/** What the galaxy's similarity is measured against: a reference track, else the positive seeds
 *  (pulled away from the negatives, like the seed search), else the playing track. */
export function mapReference(s: State, playingPath: string | null | undefined): { seeds: string[]; negatives: string[] } {
    if (s.mapRefTrack) return { seeds: [s.mapRefTrack.path], negatives: [] };
    if (s.positiveSeeds.length > 0) return { seeds: s.positiveSeeds.map(x => x.path), negatives: s.negativeSeeds.map(x => x.path) };
    return { seeds: playingPath ? [playingPath] : [], negatives: [] };
}

export function mapKey(ref: { seeds: string[]; negatives: string[] }, s: State): string {
    return `${ref.seeds.join('|')}::${ref.negatives.join('|')}::${s.seedPlaylistId || ''}::${s.mapMinSimilarity}::${s.genreFilter}`;
}

/** A cluster's name: its label, or its track count when the backend had nothing to say */
export function clusterLabel(label: string, trackCount: number, tracksText: (n: number) => string): string {
    return label || tracksText(trackCount);
}
