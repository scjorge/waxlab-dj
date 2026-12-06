// State and actions shared by the Discovery screen's panels and result lists. The view creates it
// once (`provideDiscovery`); its children read it with `useDiscovery()`.
import { computed, inject, InjectionKey, nextTick, provide, reactive, ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { playlistState } from '../../scripts/playlists';
import { playbackOpt } from '../../scripts/playbackOptions';
import {
    discoveryState as state,
    DiscoveryTrackResult,
    DiscoveryTrackSummary,
    JourneyAlternative,
    VibeCluster,
} from '../../scripts/discovery';
import {
    alternativesQuery, clusterLabel, journeyQuery, mapKey, mapReference, seedsQuery, summaryOf, withAlternative,
} from '../../logic/discoveryView';
import { notify } from '../../scripts/notify';

export type SearchMode = 'seeds' | 'journey' | 'galaxy';

function createDiscoveryContext() {
    const $1t = get1t();
    const $q = useQuasar();
    const { t } = useI18n();
    const player = () => $1t.player.value;

    // ---- Track search (one box per mode; the backend answers the latest query) ----
    const queries = reactive<Record<SearchMode, string>>({ seeds: '', journey: '', galaxy: '' });
    const suggestions = reactive<Record<SearchMode, DiscoveryTrackSummary[]>>({ seeds: [], journey: [], galaxy: [] });
    let searchMode: SearchMode = 'seeds';
    let searchTimer: ReturnType<typeof setTimeout> | undefined;

    function onSearchInput(mode: SearchMode, val: string | number | null) {
        searchMode = mode;
        clearTimeout(searchTimer);
        const q = String(val || '').trim();
        if (q.length < 2) {
            suggestions[mode] = [];
            return;
        }
        searchTimer = setTimeout(() => $1t.send('discoveryTrackSearch', { query: q, limit: 15 }), 180);
    }
    function receiveSuggestions(tracks: DiscoveryTrackSummary[]) {
        suggestions[searchMode] = tracks;
    }
    function clearSuggestions(mode?: SearchMode) {
        clearTimeout(searchTimer);
        for (const m of mode ? [mode] : (['seeds', 'journey', 'galaxy'] as const)) suggestions[m] = [];
    }
    function clearSearch(mode: SearchMode) {
        clearSuggestions(mode);
        queries[mode] = '';
    }

    // ---- Selection, focus and dialogs ----
    const selectedPaths = ref<string[]>([]);
    const focusedIndex = ref(0);
    const playlistTreeDialog = ref(false);
    const trackPickerDialog = ref(false);
    const trackPickerMode = ref<SearchMode>('seeds');

    function openTrackPicker(m: SearchMode) {
        trackPickerMode.value = m;
        trackPickerDialog.value = true;
    }

    function playerTrackSummary(): DiscoveryTrackSummary | null {
        const p = player().path;
        if (!p) return null;
        const plTrack = playlistState.value.tracks.find(x => x.path === p);
        const qtTrack = $1t.quickTag.value.tracks.find(x => x.path === p);
        const filename = p.split(/[\\/]/).pop() || p;
        return {
            trackId: plTrack?.trackId || p,
            path: p,
            filename,
            artist: plTrack?.artist || qtTrack?.artists?.join(', ') || player().artists?.join(', ') || '',
            title: plTrack?.title || qtTrack?.title || player().title || filename,
            genre: plTrack?.genre || qtTrack?.genres?.[0] || '',
            bpm: plTrack?.bpm ?? qtTrack?.bpm ?? null,
            key: plTrack?.key ?? qtTrack?.key ?? null,
            energy: null,
            durationSec: plTrack?.durationSec ?? 0,
        };
    }

    function useCurrentPlayerTrack(m: SearchMode) {
        const tr = playerTrackSummary();
        if (!tr) return;
        if (m === 'seeds') addSeed(tr, 'pos');
        else if (m === 'journey') setJourneyEndpoint(tr, state.startTrack ? 'end' : 'start');
        else setGalaxyRefTrack(tr);
    }

    // ---- Seeds ----
    function addSeed(tr: DiscoveryTrackSummary, kind: 'pos' | 'neg') {
        const target = kind === 'pos' ? state.positiveSeeds : state.negativeSeeds;
        if (!target.some(x => x.trackId === tr.trackId)) target.push(tr);
        clearSearch('seeds');
    }
    function removeSeed(trackId: string, kind: 'pos' | 'neg') {
        if (kind === 'pos') state.positiveSeeds = state.positiveSeeds.filter(x => x.trackId !== trackId);
        else state.negativeSeeds = state.negativeSeeds.filter(x => x.trackId !== trackId);
    }
    function addResultAsSeed(item: DiscoveryTrackResult) {
        addSeed(summaryOf(item), 'pos');
    }
    function refineResultSeed(item: DiscoveryTrackResult, kind: 'pos' | 'neg') {
        removeSeed(item.trackId, kind === 'pos' ? 'neg' : 'pos');
        addSeed(summaryOf(item), kind);
        runDiscoverySeeds();
    }
    function applyPreset(preset: 'sonic' | 'dj' | 'custom') {
        if (preset === 'sonic') {
            state.weights = { sonic: 100, bpm: 0, key: 0, energy: 0 };
            state.minSimilarity = 70;
            state.sortBy = 'sonic';
        } else if (preset === 'dj') {
            state.weights = { sonic: 55, bpm: 20, key: 17, energy: 8 };
            state.minSimilarity = 0;
            state.sortBy = 'score';
        }
    }
    function toggleCamelotKey(k: string) {
        const idx = state.allowedKeys.indexOf(k);
        if (idx >= 0) state.allowedKeys.splice(idx, 1);
        else state.allowedKeys.push(k);
    }
    function runDiscoverySeeds() {
        state.loading = true;
        state.error = null;
        selectedPaths.value = [];
        $1t.send('discoveryBySeeds', { query: seedsQuery(state) });
    }
    function selectTop20() {
        selectedPaths.value = state.results.slice(0, 20).map(r => r.path);
    }

    // ---- Journey ----
    function setJourneyEndpoint(tr: DiscoveryTrackSummary, which: 'start' | 'end') {
        if (which === 'start') state.startTrack = tr;
        else state.endTrack = tr;
        clearSearch('journey');
    }
    function runJourney() {
        const startTrack = state.startTrack;
        if (!startTrack) return;
        state.loading = true;
        state.error = null;
        state.journeyAlternativesSlot = null;
        $1t.send('discoveryJourney', { query: journeyQuery({ ...state, startTrack }) });
    }
    function toggleJourneyLock(idx: number, path: string) {
        if (state.journeyLocked[idx]) delete state.journeyLocked[idx];
        else state.journeyLocked[idx] = path;
    }
    function openJourneyAlternatives(idx: number) {
        if (state.journeyAlternativesSlot === idx) {
            state.journeyAlternativesSlot = null;
            return;
        }
        state.journeyAlternativesSlot = idx;
        state.journeyAlternativesLoading = true;
        state.journeyAlternatives = [];
        $1t.send('discoveryJourneyAlternatives', { query: alternativesQuery(state, idx) });
    }
    function applyJourneyAlternative(idx: number, alt: JourneyAlternative) {
        if (!state.journeySteps[idx]) return;
        state.journeySteps = withAlternative(state.journeySteps, idx, alt);
        if (state.journeyLocked[idx]) state.journeyLocked[idx] = alt.track.path;
        state.journeyAlternativesSlot = null;
    }

    // ---- Galaxy map ----
    const mapRef = computed(() => mapReference(state, player().path));
    const effectiveMapSeeds = computed(() => mapRef.value.seeds);
    let lastMapKey = '';
    function loadGalaxyMap() {
        state.mapLoading = true;
        const { seeds, negatives } = mapRef.value;
        lastMapKey = mapKey(mapRef.value, state);
        $1t.send('discoveryGalaxyMap', {
            query: {
                maxPoints: 2500,
                genreFilter: state.genreFilter,
                seedPaths: seeds,
                negativePaths: negatives,
                playlistNodeId: state.seedPlaylistId || null,
                minSimilarity: state.mapMinSimilarity > 0 ? state.mapMinSimilarity : null,
            },
        });
    }
    function setGalaxyRefTrack(tr: DiscoveryTrackSummary) {
        state.mapRefTrack = tr;
        state.mapColorBy = 'similarity';
        clearSearch('galaxy');
        loadGalaxyMap();
    }
    function clearGalaxyRefTrack() {
        state.mapRefTrack = null;
        loadGalaxyMap();
    }
    /** Coloring by similarity needs a map loaded with seeds; other colorings just redraw. */
    function onMapColorChange() {
        if (state.mapColorBy === 'similarity' && state.mapPoints.every(p => p.similarity == null)) loadGalaxyMap();
    }
    function clearLasso() {
        state.lassoPaths = [];
    }

    // ---- Clusters ----
    const selectedCluster = computed<VibeCluster | null>(() => {
        if (state.clusters.length === 0) return null;
        return state.clusters.find(c => c.clusterId === state.selectedClusterId) || state.clusters[0];
    });
    function runClusters() {
        state.clustersLoading = true;
        state.error = null;
        $1t.send('discoveryClusters', {
            query: { numClusters: state.clustersNum > 0 ? state.clustersNum : null, genreFilter: state.genreFilter },
        });
    }

    function onModeChange(m: string) {
        if (m === 'galaxy') {
            if (state.mapPoints.length === 0 || mapKey(mapRef.value, state) !== lastMapKey) loadGalaxyMap();
        } else if (m === 'clusters' && state.clusters.length === 0 && !state.clustersLoading) {
            runClusters();
        }
    }

    // ---- Playlists ----
    function notifySaved(name: string, count: number) {
        notify(`${name} (${count})`, { tone: 'accent', timeout: 2200 });
    }
    function clusterName(cl: VibeCluster) {
        return clusterLabel(cl.label, cl.trackCount, n => t('disc.clusterTracks', { n }));
    }
    function saveClusterAsPlaylist(cl: VibeCluster) {
        const paths = cl.tracks.map(x => x.path);
        if (!paths.length) return;
        const name = `Cluster ${cl.clusterId}: ${clusterName(cl)}`;
        $1t.playlists.createPlaylistWithTracks({ name }, paths);
        notifySaved(name, paths.length);
    }
    function savePathsAsPlaylist(paths: string[]) {
        if (!paths.length) return;
        $q.dialog({
            title: t('discovery.savePlaylist'),
            dark: true,
            color: 'primary',
            class: 'bg-darker text-grey-2',
            prompt: {
                model: `Discovery ${new Date().toLocaleDateString()}`,
                type: 'text',
                label: t('discovery.newPlaylistPrompt'),
                outlined: true,
                dark: true,
                color: 'primary',
            },
            ok: { color: 'primary', textColor: 'black', noCaps: true },
            cancel: { flat: true, color: 'grey-4', noCaps: true },
        }).onOk((name: string) => {
            if (!name?.trim()) return;
            $1t.playlists.createPlaylistWithTracks({ name: name.trim() }, paths);
            notifySaved(name.trim(), paths.length);
        });
    }

    // ---- Playback ----
    let mixTimer: ReturnType<typeof setTimeout> | undefined;
    function togglePause() {
        if (player().playing) player().pause();
        else player().play();
    }
    function togglePlay(path: string) {
        if (player().path === path) togglePause();
        else player().loadTrack(path);
    }
    function playTrackNow(path: string) {
        if (player().path === path) {
            togglePause();
            return;
        }
        player().wasPlaying = true;
        player().loadTrack(path);
        setTimeout(() => {
            if (player().path === path && !player().playing) player().play();
        }, 120);
    }
    function loadTrackWithAutoplayState(path: string) {
        if (playbackOpt($1t.settings.value, 'continuePlayback') && player().playing) playTrackNow(path);
        else player().loadTrack(path);
    }
    /** Plays the last 22 s of `fromPath`, then `toPath` from 0:15. */
    function testMix(fromPath: string, toPath: string) {
        clearTimeout(mixTimer);
        player().loadTrack(fromPath);
        setTimeout(() => player().seek(Math.max(0, (player().duration || 180) - 22000)), 350);
        mixTimer = setTimeout(() => {
            player().loadTrack(toPath);
            setTimeout(() => player().seek(15000), 350);
        }, 8000);
    }

    /** The tracks the keyboard and auto-play walk through in the current mode. */
    function currentList(): DiscoveryTrackResult[] {
        if (state.mode === 'seeds') return state.results;
        if (state.mode === 'journey') return state.journeySteps.map(s => s.track);
        return selectedCluster.value?.tracks || [];
    }
    function scrollFocusedIntoView(idx: number) {
        nextTick(() => {
            document.querySelector<HTMLElement>(`[data-disc-idx="${idx}"]`)?.scrollIntoView({ block: 'nearest' });
        });
    }
    /** Auto-play: the next available track of the list, or false to let the player decide. */
    function playNextInList(): boolean {
        if (!playbackOpt($1t.settings.value, 'autoPlayNext')) return false;
        const list = currentList();
        const curIdx = list.findIndex(tr => tr.path === player().path);
        for (let i = curIdx >= 0 ? curIdx + 1 : 0; i < list.length; i++) {
            if (list[i].available) {
                focusedIndex.value = i;
                scrollFocusedIntoView(i);
                playTrackNow(list[i].path);
                return true;
            }
        }
        return false;
    }

    function dispose() {
        clearTimeout(mixTimer);
        clearTimeout(searchTimer);
    }

    return {
        state, $1t, t,
        queries, suggestions, onSearchInput, receiveSuggestions, clearSuggestions, clearSearch,
        selectedPaths, focusedIndex, playlistTreeDialog, trackPickerDialog, trackPickerMode, openTrackPicker,
        useCurrentPlayerTrack,
        addSeed, removeSeed, addResultAsSeed, refineResultSeed, applyPreset, toggleCamelotKey, runDiscoverySeeds, selectTop20,
        setJourneyEndpoint, runJourney, toggleJourneyLock, openJourneyAlternatives, applyJourneyAlternative,
        effectiveMapSeeds, loadGalaxyMap, setGalaxyRefTrack, clearGalaxyRefTrack, onMapColorChange, clearLasso,
        selectedCluster, runClusters, clusterName, saveClusterAsPlaylist, savePathsAsPlaylist, onModeChange,
        togglePause, togglePlay, playTrackNow, loadTrackWithAutoplayState, testMix,
        currentList, scrollFocusedIntoView, playNextInList, dispose,
    };
}

export type DiscoveryContext = ReturnType<typeof createDiscoveryContext>;
const KEY: InjectionKey<DiscoveryContext> = Symbol('discovery');

export function provideDiscovery(): DiscoveryContext {
    const ctx = createDiscoveryContext();
    provide(KEY, ctx);
    return ctx;
}

export function useDiscovery(): DiscoveryContext {
    const ctx = inject(KEY);
    if (!ctx) throw new Error('useDiscovery() outside the Discovery view');
    return ctx;
}
