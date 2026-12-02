import { reactive } from 'vue';
import { get1t } from './onetagger';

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
    mode: 'seeds' as 'seeds' | 'journey' | 'galaxy',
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

    // Galaxy Map
    mapPoints: [] as GalaxyPoint[],
    mapRefTrack: null as DiscoveryTrackSummary | null,
    mapColorBy: 'genre' as 'genre' | 'bpm' | 'key' | 'similarity',
    mapMinSimilarity: 0,
    mapLoading: false,
    lassoPaths: [] as string[],
});

let registered = false;

export function registerDiscoveryEvents(onSearchResults?: (tracks: DiscoveryTrackSummary[]) => void) {
    const $1t = get1t();
    $1t.onDiscoveryEvent = (json: any) => {
        if (json.action === 'discoveryResults') {
            discoveryState.loading = false;
            if (json.ok && json.data) {
                discoveryState.error = null;
                discoveryState.results = json.data.results || [];
                discoveryState.lastSeedCount = json.data.seedCount || 0;
                discoveryState.avgBpm = json.data.avgBpm ?? null;
                discoveryState.topKeys = json.data.topKeys || [];
                discoveryState.totalIndexed = json.data.totalIndexed || 0;
                discoveryState.modelName = json.data.modelName || '';
            } else {
                discoveryState.error = String(json.error || 'Discovery error');
            }
        } else if (json.action === 'discoveryJourneyResults') {
            discoveryState.loading = false;
            if (json.ok && json.data) {
                discoveryState.error = null;
                discoveryState.journeySteps = json.data.steps || [];
                discoveryState.modelName = json.data.modelName || '';
            } else {
                discoveryState.error = String(json.error || 'Journey error');
            }
        } else if (json.action === 'discoveryMapResults') {
            discoveryState.mapLoading = false;
            if (json.ok && json.data) {
                discoveryState.error = null;
                discoveryState.mapPoints = json.data.points || [];
                discoveryState.totalIndexed = json.data.totalIndexed || 0;
                discoveryState.modelName = json.data.modelName || '';
            } else {
                discoveryState.error = String(json.error || 'Map error');
            }
        } else if (json.action === 'discoveryTrackSearchResults') {
            if (json.ok && Array.isArray(json.data) && onSearchResults) {
                onSearchResults(json.data);
            }
        }
    };
    registered = true;
}

export function isDiscoveryRegistered() {
    return registered;
}
