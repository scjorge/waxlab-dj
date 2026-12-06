import { reactive } from 'vue';
import type { PlaylistNode } from './playlists';
import { events } from './events';

export interface DiscoveryTrackSummary {
    trackId: string;
    path: string;
    filename: string;
    artist: string;
    title: string;
    genre: string;
    bpm: number | null;
    key: string | null;
    energy: number | null;
    durationSec: number;
}

export interface DiscoveryTrackResult {
    trackId: string;
    path: string;
    filename: string;
    artist: string;
    title: string;
    genre: string;
    bpm: number | null;
    key: string | null;
    energy: number | null;
    durationSec: number;
    sonicSimilarity: number;
    bpmScore: number;
    keyScore: number;
    energyScore: number;
    score: number;
    matchReasons: string[];
    detectedStyles?: string[];
    inPlaylistsCount: number;
    available: boolean;
}

export interface JourneyStep {
    stepIndex: number;
    track: DiscoveryTrackResult;
    bpmDelta: number | null;
    keyRelation: string;
    transitionScore: number;
}

export interface JourneyAlternative {
    track: DiscoveryTrackResult;
    prevBpmDelta: number | null;
    prevKeyRelation: string;
    prevSonic: number;
    nextBpmDelta: number | null;
    nextKeyRelation: string;
    nextSonic: number;
    transitionScore: number;
}

export interface VibeCluster {
    clusterId: number;
    label: string;
    trackCount: number;
    avgBpm: number | null;
    avgEnergy: number | null;
    topGenres: string[];
    topKeys: string[];
    tracks: DiscoveryTrackResult[];
}

export interface GalaxyPoint {
    trackId: string;
    path: string;
    title: string;
    artist: string;
    genre: string;
    bpm: number | null;
    key: string | null;
    energy: number | null;
    similarity: number | null;
    x: number;
    y: number;
}

export const discoveryState = reactive({
    mode: 'seeds' as 'seeds' | 'journey' | 'galaxy' | 'clusters',
    loading: false,
    error: null as string | null,

    // Seed & Grow
    positiveSeeds: [] as DiscoveryTrackSummary[],
    negativeSeeds: [] as DiscoveryTrackSummary[],
    seedPlaylistId: null as string | null,
    excludeInAnyPlaylist: false,
    weights: {
        sonic: 55,
        bpm: 20,
        key: 17,
        energy: 8,
    },
    bpmMin: null as number | null,
    bpmMax: null as number | null,
    allowHalfDoubleBpm: true,
    allowedKeys: [] as string[],
    genreFilter: '',
    matchPreset: 'dj' as 'sonic' | 'dj' | 'custom',
    minSimilarity: 0,
    sortBy: 'score' as 'score' | 'sonic' | 'bpm',
    seedsLimit: 50,
    results: [] as DiscoveryTrackResult[],
    lastSeedCount: 0,
    /// Positive seeds without a sound analysis (they count with BPM, key and energy only)
    seedsWithoutSound: 0,
    /// Tracks the active sound model can't see until they are analyzed again
    needsReanalysis: 0,
    avgBpm: null as number | null,
    topKeys: [] as string[],
    totalIndexed: 0,
    modelName: '',

    // Journey
    startTrack: null as DiscoveryTrackSummary | null,
    endTrack: null as DiscoveryTrackSummary | null,
    journeyStepsCount: 10,
    maxBpmStep: 6,
    preferCompatibleKey: true,
    energyArc: 'build' as 'build' | 'steady' | 'cooldown' | 'wave',
    journeyMatchMode: 'balanced' as 'balanced' | 'sonic',
    journeyMinSimilarity: 0,
    journeySteps: [] as JourneyStep[],
    /// Locked slots the backend couldn't honour
    journeyWarnings: [] as { index: number, path: string, reason: string }[],
    /// Analyzed tracks without energy: the energy arc can't steer by them until analyzed again
    journeyTracksWithoutEnergy: 0,
    journeyLocked: {} as Record<number, string>,
    journeyAlternatives: [] as JourneyAlternative[],
    journeyAlternativesLoading: false,
    journeyAlternativesSlot: null as number | null,

    // Galaxy Map
    mapPoints: [] as GalaxyPoint[],
    mapRefTrack: null as DiscoveryTrackSummary | null,
    mapColorBy: 'genre' as 'genre' | 'bpm' | 'key' | 'similarity',
    mapMinSimilarity: 0,
    mapLoading: false,
    lassoPaths: [] as string[],

    // Vibe / Auto-Clusters
    clusters: [] as VibeCluster[],
    clustersLoading: false,
    clustersNum: 0,
    selectedClusterId: null as number | null,
});

let registered = false;
let pickerSearchHandler: ((tracks: DiscoveryTrackSummary[]) => void) | null = null;

export function setDiscoveryPickerSearchHandler(fn: ((tracks: DiscoveryTrackSummary[]) => void) | null) {
    pickerSearchHandler = fn;
}

let discoveryOff: (() => void) | null = null;
/// The latest registration wins (the Discovery view registers on mount with its callback)
export function registerDiscoveryEvents(onSearchResults?: (tracks: DiscoveryTrackSummary[]) => void) {
    discoveryOff?.();
    discoveryOff = events.onPrefix('discovery', (json) => {
        if (json.action === 'discoveryResults') {
            discoveryState.loading = false;
            if (json.ok && json.data) {
                discoveryState.error = null;
                discoveryState.results = json.data.results || [];
                discoveryState.lastSeedCount = json.data.seedCount || 0;
                discoveryState.seedsWithoutSound = json.data.seedsWithoutSound || 0;
                discoveryState.avgBpm = json.data.avgBpm ?? null;
                discoveryState.topKeys = json.data.topKeys || [];
                discoveryState.totalIndexed = json.data.totalIndexed || 0;
                discoveryState.modelName = json.data.modelName || '';
                discoveryState.needsReanalysis = json.data.needsReanalysis || 0;
            } else {
                discoveryState.error = String(json.error || 'Discovery error');
            }
        } else if (json.action === 'discoveryJourneyResults') {
            discoveryState.loading = false;
            if (json.ok && json.data) {
                discoveryState.error = null;
                discoveryState.journeySteps = json.data.steps || [];
                discoveryState.journeyWarnings = json.data.warnings || [];
                discoveryState.journeyTracksWithoutEnergy = json.data.tracksWithoutEnergy || 0;
                discoveryState.modelName = json.data.modelName || '';
                discoveryState.needsReanalysis = json.data.needsReanalysis || 0;
            } else {
                discoveryState.error = String(json.error || 'Journey error');
            }
        } else if (json.action === 'discoveryJourneyAlternativesResults') {
            discoveryState.journeyAlternativesLoading = false;
            if (json.ok && json.data) {
                discoveryState.journeyAlternatives = json.data.alternatives || [];
            } else {
                discoveryState.error = String(json.error || 'Alternatives error');
            }
        } else if (json.action === 'discoveryClustersResults') {
            discoveryState.clustersLoading = false;
            if (json.ok && json.data) {
                discoveryState.error = null;
                discoveryState.clusters = json.data.clusters || [];
                discoveryState.totalIndexed = json.data.totalIndexed || 0;
                discoveryState.modelName = json.data.modelName || '';
                discoveryState.needsReanalysis = json.data.needsReanalysis || 0;
                if (discoveryState.clusters.length > 0 && !discoveryState.clusters.some(c => c.clusterId === discoveryState.selectedClusterId)) {
                    discoveryState.selectedClusterId = discoveryState.clusters[0].clusterId;
                }
            } else {
                discoveryState.error = String(json.error || 'Clusters error');
            }
        } else if (json.action === 'discoveryMapResults') {
            discoveryState.mapLoading = false;
            if (json.ok && json.data) {
                discoveryState.error = null;
                discoveryState.mapPoints = json.data.points || [];
                discoveryState.totalIndexed = json.data.totalIndexed || 0;
                discoveryState.modelName = json.data.modelName || '';
                discoveryState.needsReanalysis = json.data.needsReanalysis || 0;
            } else {
                discoveryState.error = String(json.error || 'Map error');
            }
        } else if (json.action === 'discoveryTrackSearchResults') {
            if (json.ok && Array.isArray(json.data)) {
                if (pickerSearchHandler) pickerSearchHandler(json.data);
                else if (onSearchResults) onSearchResults(json.data);
            }
        }
    });
    registered = true;
}

export function isDiscoveryRegistered() {
    return registered;
}

export function addTracksToDiscoverySeeds(tracks: DiscoveryTrackSummary[], kind: 'pos' | 'neg' = 'pos') {
    const target = kind === 'pos' ? discoveryState.positiveSeeds : discoveryState.negativeSeeds;
    const other = kind === 'pos' ? discoveryState.negativeSeeds : discoveryState.positiveSeeds;
    let added = 0;
    for (const tr of tracks) {
        if (!tr.path) continue;
        const otherIdx = other.findIndex(x => x.path === tr.path);
        if (otherIdx >= 0) other.splice(otherIdx, 1);
        if (!target.some(x => x.path === tr.path)) {
            target.push(tr);
            added++;
        }
    }
    discoveryState.mode = 'seeds';
    return added;
}

export function setDiscoveryJourneyTrack(track: DiscoveryTrackSummary, which: 'start' | 'end') {
    if (which === 'start') discoveryState.startTrack = track;
    else discoveryState.endTrack = track;
    discoveryState.mode = 'journey';
}

export function setDiscoveryGalaxyRef(track: DiscoveryTrackSummary) {
    discoveryState.mapRefTrack = track;
    discoveryState.mapColorBy = 'similarity';
    discoveryState.mode = 'galaxy';
}

export function getPlaylistBreadcrumb(nodeId: string | null, nodes: PlaylistNode[]): string {
    if (!nodeId) return '';
    const byId = new Map(nodes.map(n => [n.nodeId, n]));
    const parts: string[] = [];
    let cur = byId.get(nodeId);
    let guard = 0;
    while (cur && guard < 16) {
        parts.unshift(cur.name);
        cur = cur.parentId ? byId.get(cur.parentId) : undefined;
        guard++;
    }
    return parts.join(' / ');
}
