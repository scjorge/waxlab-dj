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

export interface ChartDot { x: number; bpmY: number; energyY: number; label: string }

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
        const e = s.track.energy ?? 0.5;
        const energyY = Number((74 - Math.min(1, Math.max(0, e)) * 60).toFixed(1));
        const label = `${s.track.title || s.track.filename} (${Math.round(b)} BPM · E${Math.round(e * 100)})`;
        return { x, bpmY, energyY, label };
    });
}

export function bpmRange(steps: JourneyStep[]): string {
    const bpms = steps.map(s => s.track.bpm).filter((b): b is number => !!b && b > 0);
    if (!bpms.length) return '—';
    return `${Math.round(Math.min(...bpms))}–${Math.round(Math.max(...bpms))}`;
}

export function pointColor(pt: GalaxyPoint, colorBy: State['mapColorBy']): string {
    if (colorBy === 'similarity') {
        if (pt.similarity == null) return '#667085';
        const norm = Math.max(0, Math.min(1, (pt.similarity - 40) / 60));
        const hue = Math.round(180 - norm * 130); // cyan -> bright green/gold
        const light = Math.round(35 + norm * 35);
        return `hsl(${hue}, 88%, ${light}%)`;
    }
    if (colorBy === 'bpm') {
        const norm = Math.max(0, Math.min(1, ((pt.bpm || 120) - 75) / 85));
        return `hsl(${Math.round((1 - norm) * 220)}, 82%, 60%)`;
    }
    if (colorBy === 'key') {
        const num = parseInt(String(pt.key || '0'), 10) || 0;
        return num > 0 ? `hsl(${(num * 30) % 360}, 80%, 60%)` : '#667085';
    }
    // Genre hash
    const g = (pt.genre || 'unknown').toLowerCase();
    let hash = 0;
    for (let i = 0; i < g.length; i++) hash = (hash * 31 + g.charCodeAt(i)) | 0;
    return `hsl(${Math.abs(hash) % 360}, 72%, 60%)`;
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
export function mapKey(seeds: string[], s: State): string {
    return `${seeds.join('|')}::${s.seedPlaylistId || ''}::${s.mapMinSimilarity}::${s.genreFilter}`;
}
