// Harmony and similarity highlights of a playlist's tracks, relative to the playing track: the
// Playlists screen and a playlist loaded in the Tag list share them (and their saved preferences).
import { computed, ref, watch } from 'vue';
import type { PlaylistTrackItem } from '../scripts/playlists';
import { harmonicMatch } from '../logic/playlistView';

function stored(key: string): string | null {
    try { return localStorage.getItem(key); } catch { return null; }
}
function store(key: string, value: string) {
    try { localStorage.setItem(key, value); } catch { /* storage unavailable */ }
}

export interface SimilarityScoresReply {
    sourcePath: string;
    sourceAnalyzed?: boolean;
    scores?: Record<string, { sonic: number; dj: number }>;
}

export function useMatchHighlights(d: {
    /** The playlist's tracks */
    tracks: () => PlaylistTrackItem[];
    /** The playing track's path, if any */
    playingPath: () => string | null | undefined;
    /** Key and BPM of the playing track when it is not in the playlist */
    playingMeta?: (path: string) => { key?: string | null; bpm?: number | null } | null;
    /** Asks the server for the similarity scores (answered by `similarityTrackScores`) */
    requestScores: (sourcePath: string, targetTrackIds: string[]) => void;
    /** The similarity highlight was turned off */
    onSimilarityOff?: () => void;
}) {
    const highlightHarmony = ref(stored('waxlab_pl_harmony') !== 'false');
    const highlightSimilarity = ref(stored('waxlab_pl_similarity') === 'true');
    const similarityMinPct = ref((() => {
        const parsed = parseInt(stored('waxlab_pl_similarity_min') || '75', 10);
        return Number.isFinite(parsed) ? Math.max(50, Math.min(98, parsed)) : 75;
    })());
    const similarityMode = ref<'sonic' | 'dj'>(stored('waxlab_pl_similarity_mode') === 'dj' ? 'dj' : 'sonic');
    const simScores = ref<Record<string, { sonic: number; dj: number }>>({});
    const simSourcePath = ref<string | null>(null);
    const simSourceAnalyzed = ref<boolean | null>(null);
    const simLoading = ref(false);

    function toggleHighlightHarmony() {
        highlightHarmony.value = !highlightHarmony.value;
        store('waxlab_pl_harmony', String(highlightHarmony.value));
    }
    function saveSimilarityPrefs() {
        similarityMinPct.value = Math.max(50, Math.min(98, Math.round(similarityMinPct.value)));
        store('waxlab_pl_similarity', String(highlightSimilarity.value));
        store('waxlab_pl_similarity_min', String(similarityMinPct.value));
        store('waxlab_pl_similarity_mode', similarityMode.value);
    }
    function setSimilarityPreset(val: number) {
        similarityMinPct.value = val;
        saveSimilarityPrefs();
    }
    function clearSimilarityState() {
        simScores.value = {};
        simSourcePath.value = null;
        simSourceAnalyzed.value = null;
        simLoading.value = false;
    }
    function setHighlightSimilarity(on: boolean) {
        highlightSimilarity.value = on;
        saveSimilarityPrefs();
        if (!on) {
            clearSimilarityState();
            d.onSimilarityOff?.();
        }
    }
    const toggleHighlightSimilarity = () => setHighlightSimilarity(!highlightSimilarity.value);

    let simRequestTimer: ReturnType<typeof setTimeout> | null = null;
    function requestSimilarityScores() {
        if (!highlightSimilarity.value) return;
        const src = d.playingPath();
        const targetTrackIds = Array.from(new Set(d.tracks().map(tr => tr.trackId).filter(Boolean)));
        if (!src || targetTrackIds.length === 0) {
            clearSimilarityState();
            return;
        }
        simLoading.value = true;
        d.requestScores(src, targetTrackIds);
    }
    function scheduleSimilarityScores() {
        if (simRequestTimer !== null) clearTimeout(simRequestTimer);
        simRequestTimer = setTimeout(() => {
            simRequestTimer = null;
            requestSimilarityScores();
        }, 30);
    }
    function receiveSimilarityScores(data: SimilarityScoresReply | undefined, ok: boolean) {
        simLoading.value = false;
        if (!ok || !data || data.sourcePath !== d.playingPath()) return;
        simSourcePath.value = data.sourcePath;
        simSourceAnalyzed.value = Boolean(data.sourceAnalyzed);
        simScores.value = data.scores || {};
    }
    watch(
        [highlightSimilarity, d.playingPath, d.tracks],
        ([enabled]) => {
            if (enabled) scheduleSimilarityScores();
            else clearSimilarityState();
        },
        { immediate: true },
    );
    /** Drops a pending score request (the screen is closing) */
    function dispose() {
        if (simRequestTimer !== null) clearTimeout(simRequestTimer);
        simRequestTimer = null;
    }

    const playingTrackMeta = computed(() => {
        const p = d.playingPath();
        if (!p) return null;
        const pl = d.tracks().find(tr => tr.path === p);
        if (pl) return { key: pl.key, bpm: pl.bpm };
        return d.playingMeta?.(p) ?? null;
    });
    function harmonicMatchFor(track: PlaylistTrackItem): 'perfect' | 'key' | null {
        const p = d.playingPath();
        if (!highlightHarmony.value || !p || track.path === p || !playingTrackMeta.value) return null;
        return harmonicMatch(playingTrackMeta.value, track);
    }
    function similarityScoreFor(track: PlaylistTrackItem): { score: number; sonic: number; dj: number } | null {
        const p = d.playingPath();
        if (!highlightSimilarity.value || !p || track.path === p) return null;
        if (simSourcePath.value !== p) return null;
        const entry = simScores.value[track.trackId];
        if (!entry) return null;
        return { score: similarityMode.value === 'dj' ? entry.dj : entry.sonic, sonic: entry.sonic, dj: entry.dj };
    }
    function similarityMatchFor(track: PlaylistTrackItem) {
        const s = similarityScoreFor(track);
        if (!s || s.score < similarityMinPct.value) return null;
        const tier: 'high' | 'mid' = s.score >= Math.max(similarityMinPct.value + 10, 88) ? 'high' : 'mid';
        return { ...s, tier };
    }

    return {
        highlightHarmony, highlightSimilarity, similarityMinPct, similarityMode, simLoading, simSourceAnalyzed,
        toggleHighlightHarmony, saveSimilarityPrefs, setSimilarityPreset, setHighlightSimilarity,
        toggleHighlightSimilarity, receiveSimilarityScores, scheduleSimilarityScores, harmonicMatchFor,
        similarityScoreFor, similarityMatchFor, dispose,
    };
}
export type MatchHighlights = ReturnType<typeof useMatchHighlights>;
