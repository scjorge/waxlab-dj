// State and actions shared by the Playlists screen's parts (toolbar, selection bars, track table,
// row menu, keyboard). The view creates it once (`providePlaylistsView`); children use
// `usePlaylistsView()`.
import { computed, inject, InjectionKey, provide, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { useRouter } from 'vue-router';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { PlaylistNode, PlaylistTrackItem, playlistState as state } from '../../scripts/playlists';
import { analyzedPaths, recentlyAnalyzedPaths } from '../../scripts/library';
import { addTracksToDiscoverySeeds, DiscoveryTrackSummary, setDiscoveryJourneyTrack } from '../../scripts/discovery';
import {
    bpmRangeOf, comparePlaylistTracks, dropAt, duplicateItemIds as findDuplicates, harmonicMatch,
    matchesPlaylistSearch, moveTo,
} from '../../logic/playlistView';
import type PlaylistTreePanel from '../PlaylistTreePanel.vue';
import type SpectrogramDialog from '../SpectrogramDialog.vue';

export type ResizableCol = 'title' | 'artist' | 'genre' | 'bpm' | 'key' | 'energy' | 'mood' | 'comments' | 'duration';
type SortCol = 'manual' | 'similarity' | 'status' | ResizableCol;
export type PlaylistTool = 'manual-tag' | 'auto-rename' | 'loudness' | 'convert' | 'analyzer' | 'repair';

function stored(key: string): string | null {
    try { return localStorage.getItem(key); } catch { return null; }
}
function store(key: string, value: string) {
    try { localStorage.setItem(key, value); } catch { /* storage unavailable */ }
}

const NO_DRAG = {
    active: false, fromIdx: -1, draggedIds: [] as string[], draggedPaths: [] as string[], name: '',
    x: 0, y: 0, overIdx: null as number | null, position: null as 'before' | 'after' | null,
    overTreeNodeId: null as string | null,
};
const NO_REORDER = { active: false, itemId: '', originalIds: [] as string[], draftIds: [] as string[] };

function createPlaylistsView() {
    const $1t = get1t();
    const $q = useQuasar();
    const router = useRouter();
    const { t } = useI18n();
    const player = () => $1t.player.value;
    const notifyOk = (message: string, timeout = 2200) =>
        $q.notify({ message, color: 'positive', textColor: 'black', position: 'top-right', timeout });

    const treePanelRef = ref<InstanceType<typeof PlaylistTreePanel> | null>(null);
    const virtualScrollRef = ref<{ scrollTo?: (i: number, align?: string) => void } | null>(null);
    const spectrogramRef = ref<InstanceType<typeof SpectrogramDialog> | null>(null);
    const scrollTo = (i: number, align = 'center') => virtualScrollRef.value?.scrollTo?.(i, align);
    const searchFilter = ref('');
    const similarDialog = ref({ open: false, path: '' });

    // ---- Sidebar tab ----
    const sidebarTab = ref<'playlists' | 'explorer'>(stored('waxlab_pl_sidebar_tab') === 'explorer' ? 'explorer' : 'playlists');
    function setSidebarTab(tab: 'playlists' | 'explorer') {
        sidebarTab.value = tab;
        store('waxlab_pl_sidebar_tab', tab);
    }

    // ---- Sorting ----
    const sortBy = ref<SortCol>('manual');
    const sortDir = ref<'asc' | 'desc'>('asc');
    function resetSort() {
        sortBy.value = 'manual';
        sortDir.value = 'asc';
    }
    /** asc → desc → back to the manual order */
    function toggleSort(col: ResizableCol | 'status') {
        if (sortBy.value !== col) {
            sortBy.value = col;
            sortDir.value = 'asc';
        } else if (sortDir.value === 'asc') {
            sortDir.value = 'desc';
        } else {
            resetSort();
        }
    }

    // ---- Harmony & similarity highlights (relative to the playing track) ----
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
    function toggleHighlightSimilarity() {
        highlightSimilarity.value = !highlightSimilarity.value;
        saveSimilarityPrefs();
        if (!highlightSimilarity.value) {
            clearSimilarityState();
            if (sortBy.value === 'similarity') resetSort();
        }
    }
    /** desc → asc → back to the manual order; turns the highlight on first */
    function toggleSimilaritySort() {
        if (!highlightSimilarity.value) {
            highlightSimilarity.value = true;
            saveSimilarityPrefs();
        }
        if (sortBy.value !== 'similarity') {
            sortBy.value = 'similarity';
            sortDir.value = 'desc';
        } else if (sortDir.value === 'desc') {
            sortDir.value = 'asc';
        } else {
            resetSort();
        }
    }

    let simRequestTimer: ReturnType<typeof setTimeout> | null = null;
    function requestSimilarityScores() {
        if (!highlightSimilarity.value) return;
        const src = player().path;
        const targetTrackIds = Array.from(new Set(state.value.tracks.map(tr => tr.trackId).filter(Boolean)));
        if (!src || targetTrackIds.length === 0) {
            clearSimilarityState();
            return;
        }
        simLoading.value = true;
        $1t.send('similarityScoreTracks', { sourcePath: src, targetTrackIds });
    }
    function scheduleSimilarityScores() {
        if (simRequestTimer !== null) clearTimeout(simRequestTimer);
        simRequestTimer = setTimeout(() => {
            simRequestTimer = null;
            requestSimilarityScores();
        }, 30);
    }
    function receiveSimilarityScores(data: { sourcePath: string; sourceAnalyzed?: boolean; scores?: Record<string, { sonic: number; dj: number }> } | undefined, ok: boolean) {
        simLoading.value = false;
        if (!ok || !data || data.sourcePath !== player().path) return;
        simSourcePath.value = data.sourcePath;
        simSourceAnalyzed.value = Boolean(data.sourceAnalyzed);
        simScores.value = data.scores || {};
    }
    watch(
        [highlightSimilarity, () => player().path, () => state.value.tracks],
        ([enabled]) => {
            if (enabled) scheduleSimilarityScores();
            else clearSimilarityState();
        },
        { immediate: true },
    );

    const playingTrackMeta = computed(() => {
        const p = player().path;
        if (!p) return null;
        const pl = state.value.tracks.find(tr => tr.path === p);
        if (pl) return { key: pl.key, bpm: pl.bpm };
        const qt = $1t.quickTag.value.tracks.find(tr => tr.path === p);
        if (qt) return { key: qt.key, bpm: qt.bpm };
        return null;
    });
    function harmonicMatchFor(track: PlaylistTrackItem): 'perfect' | 'key' | null {
        if (!highlightHarmony.value || !player().path || track.path === player().path || !playingTrackMeta.value) return null;
        return harmonicMatch(playingTrackMeta.value, track);
    }
    function similarityScoreFor(track: PlaylistTrackItem): { score: number; sonic: number; dj: number } | null {
        if (!highlightSimilarity.value || !player().path || track.path === player().path) return null;
        if (simSourcePath.value !== player().path) return null;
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

    /** Same source of truth as the Tag status column: DB flag + paths analyzed (startup / this session) */
    function isTrackAnalyzed(tr: PlaylistTrackItem): boolean {
        return Boolean(tr.analyzed) || analyzedPaths.has(tr.path) || recentlyAnalyzedPaths.has(tr.path);
    }

    // ---- What the table shows ----
    const reorderMode = ref({ ...NO_REORDER });
    const selectedNode = computed(() => state.value.nodes.find(n => n.nodeId === state.value.selectedNodeId) || null);
    const filteredTracks = computed(() => {
        const q = searchFilter.value;
        if (!q.trim()) return state.value.tracks;
        return state.value.tracks.filter(tr => matchesPlaylistSearch(tr, q));
    });
    const displayedTracks = computed(() => {
        if (reorderMode.value.active) {
            const byId = new Map(state.value.tracks.map(tr => [tr.itemId, tr]));
            return reorderMode.value.draftIds.map(id => byId.get(id)).filter((tr): tr is PlaylistTrackItem => !!tr);
        }
        const base = filteredTracks.value;
        if (sortBy.value === 'manual') return base;
        return base.slice().sort(comparePlaylistTracks(sortBy.value, sortDir.value, {
            isAnalyzed: isTrackAnalyzed,
            playingPath: player().path,
            similarityScore: similarityScoreFor,
        }));
    });
    const canManualReorder = computed(() => Boolean(
        selectedNode.value && selectedNode.value.kind !== 'folder' && !searchFilter.value.trim()
        && sortBy.value === 'manual' && !reorderMode.value.active,
    ));
    const totalDurationSec = computed(() => displayedTracks.value.reduce((acc, tr) => acc + (tr.durationSec || 0), 0));
    const bpmRange = computed(() => bpmRangeOf(displayedTracks.value));
    const duplicateItemIds = computed(() => findDuplicates(state.value.tracks));
    const missingItemIds = computed(() => state.value.tracks.filter(tr => !tr.available).map(tr => tr.itemId));
    const similarityMatchCount = computed(() => filteredTracks.value.filter(tr => similarityMatchFor(tr) !== null).length);

    function confirmRemove(ids: string[], title: string, message: string, done: string, ok: Record<string, unknown>) {
        if (!selectedNode.value || ids.length === 0) return;
        const nodeId = selectedNode.value.nodeId;
        const list = ids.slice();
        $q.dialog({
            title,
            message,
            dark: true,
            class: 'bg-dark text-white',
            ok: { label: t('common.delete'), unelevated: true, noCaps: true, ...ok },
            cancel: { label: t('common.cancel'), flat: true, color: 'grey-4', noCaps: true },
        }).onOk(() => {
            $1t.playlists.removeItems(nodeId, list);
            notifyOk(done);
        });
    }
    function confirmRemoveDuplicates() {
        const count = duplicateItemIds.value.length;
        confirmRemove(duplicateItemIds.value, t('playlists.duplicatesBadge', { count }), t('playlists.removeDuplicatesConfirm', { count }),
            t('playlists.duplicatesRemoved', { count }), { color: 'amber-5', textColor: 'black' });
    }
    function confirmRemoveMissing() {
        const count = missingItemIds.value.length;
        confirmRemove(missingItemIds.value, t('playlists.missingBadge', { count }), t('playlists.removeMissingConfirm', { count }),
            t('playlists.missingRemoved', { count }), { color: 'negative' });
    }
    /** Saves the sorted order shown as the playlist's manual order */
    function applyCurrentOrder() {
        if (!selectedNode.value || selectedNode.value.kind === 'folder') return;
        $1t.playlists.reorderItems(selectedNode.value.nodeId, displayedTracks.value.map(tr => tr.itemId));
        resetSort();
        notifyOk(t('playlists.orderSaved'), 2000);
    }

    // ---- Selection ----
    const selectedItemIds = ref<string[]>([]);
    const selectedSet = computed(() => new Set(selectedItemIds.value));
    const lastSelectedIndex = ref<number | null>(null);
    let autoSelectFirstOnLoad = false;
    let pendingSelectIndexAfterRemove: number | null = null;
    let suppressNextRowClick = false;

    function selectOnly(idx: number, align = 'center') {
        const tr = displayedTracks.value[idx];
        if (!tr) return;
        selectedItemIds.value = [tr.itemId];
        lastSelectedIndex.value = idx;
        scrollTo(idx, align);
    }
    function clearSelection() {
        selectedItemIds.value = [];
        lastSelectedIndex.value = null;
    }

    watch(() => state.value.selectedNodeId, () => {
        cancelReorderMode();
        clearSelection();
        resetSort();
    });
    // After a removal select the row that took the removed one's place; after opening a playlist, the first row
    watch(() => state.value.tracks, (tracks) => {
        const valid = new Set(tracks.map(tr => tr.itemId));
        selectedItemIds.value = selectedItemIds.value.filter(id => valid.has(id));
        const shown = displayedTracks.value.length;
        if (pendingSelectIndexAfterRemove !== null) {
            const targetIdx = pendingSelectIndexAfterRemove;
            pendingSelectIndexAfterRemove = null;
            autoSelectFirstOnLoad = false;
            if (shown > 0) selectOnly(Math.max(0, Math.min(shown - 1, targetIdx)));
            return;
        }
        if (autoSelectFirstOnLoad && shown > 0) {
            autoSelectFirstOnLoad = false;
            selectOnly(0, 'start');
        } else if (tracks.length === 0) {
            autoSelectFirstOnLoad = false;
        }
    });

    function onRowClick(idx: number, track: PlaylistTrackItem, e: MouseEvent) {
        if (suppressNextRowClick) {
            suppressNextRowClick = false;
            return;
        }
        if ((e.target as HTMLElement)?.closest('button, .q-btn')) return;
        if (e.shiftKey && lastSelectedIndex.value !== null) {
            const from = Math.min(lastSelectedIndex.value, idx);
            const to = Math.max(lastSelectedIndex.value, idx);
            selectedItemIds.value = displayedTracks.value.slice(from, to + 1).map(tr => tr.itemId);
            return;
        }
        if (e.ctrlKey || e.metaKey) {
            selectedItemIds.value = selectedSet.value.has(track.itemId)
                ? selectedItemIds.value.filter(id => id !== track.itemId)
                : [...selectedItemIds.value, track.itemId];
        } else {
            selectedItemIds.value = [track.itemId];
        }
        lastSelectedIndex.value = idx;
    }
    function onRowContextMenu(idx: number, track: PlaylistTrackItem) {
        if (!selectedSet.value.has(track.itemId)) {
            selectedItemIds.value = [track.itemId];
            lastSelectedIndex.value = idx;
        }
    }
    function selectedTracksList(): PlaylistTrackItem[] {
        if (selectedItemIds.value.length === 0) return [];
        const sel = selectedSet.value;
        return displayedTracks.value.filter(tr => sel.has(tr.itemId));
    }

    // ---- Actions on the selection ----
    function addSelectedToPlaylist(targetPlaylistId: string) {
        const paths = selectedTracksList().map(tr => tr.path).filter(Boolean);
        if (paths.length) $1t.playlists.addTracks(targetPlaylistId, paths);
    }
    function moveSelectedToPlaylist(targetPlaylistId: string) {
        const node = selectedNode.value;
        if (!node || node.kind !== 'playlist' || targetPlaylistId === node.nodeId) return;
        const list = selectedTracksList();
        if (!list.length) return;
        const paths = list.map(tr => tr.path).filter(Boolean);
        const ids = list.map(tr => tr.itemId);
        if (paths.length) $1t.playlists.addTracks(targetPlaylistId, paths);
        $1t.playlists.removeItems(node.nodeId, ids);
        clearSelection();
        notifyOk(t('playlists.tracksMoved', { count: ids.length }));
    }
    function removeSelectedItems() {
        const node = selectedNode.value;
        if (!node || node.kind !== 'playlist' || selectedItemIds.value.length === 0) return;
        pendingSelectIndexAfterRemove = lastSelectedIndex.value;
        $1t.playlists.removeItems(node.nodeId, selectedItemIds.value.slice());
        clearSelection();
    }
    function duplicateSelectedItems() {
        const node = selectedNode.value;
        if (node?.kind === 'playlist' && selectedItemIds.value.length > 0) {
            $1t.playlists.duplicateItems(node.nodeId, selectedItemIds.value.slice());
        } else if (node?.kind === 'smart') {
            $1t.playlists.duplicateAsStatic(node);
        }
    }
    function openPlaylistInLibrary() {
        if (!selectedNode.value || selectedNode.value.kind === 'folder') return;
        $1t.loadPlaylistInQuickTag(selectedNode.value.nodeId);
        router.push('/tag');
    }
    function sendToEdit(track: PlaylistTrackItem) {
        if (!track.available || !$1t.editProjectId.value) return;
        $1t.editPath.value = track.path;
        router.push('/edit');
    }
    function revealTrackInExplorer(track: PlaylistTrackItem) {
        if (!track.available) return;
        $1t.explorer.revealFileInTab('left', track.path);
        router.push('/explorer');
    }
    function openSpectrogram(p: string) {
        spectrogramRef.value?.show(p);
    }
    function openSimilar(path: string) {
        similarDialog.value = { open: true, path };
    }
    /** Opens the playlist in Tag with a tool ready for the selected (or clicked) tracks */
    function runToolFromPlaylist(tool: PlaylistTool, clickedTrack: PlaylistTrackItem) {
        if (!selectedNode.value || selectedNode.value.kind === 'folder') return;
        const paths = selectedItemIds.value.length > 1
            ? displayedTracks.value.filter(x => selectedSet.value.has(x.itemId) && x.available).map(x => x.path)
            : [clickedTrack.path];
        if (paths.length === 0) return;
        $1t.pendingQuickTagTool = { tool, paths };
        $1t.loadPlaylistInQuickTag(selectedNode.value.nodeId);
        router.push('/tag');
    }
    function toDiscoverySummary(tr: PlaylistTrackItem): DiscoveryTrackSummary {
        return {
            trackId: tr.trackId || tr.path, path: tr.path, filename: tr.filename, artist: tr.artist, title: tr.title,
            genre: tr.genre, bpm: tr.bpm ?? null, key: tr.key ?? null, energy: null, durationSec: tr.durationSec,
        };
    }
    function sendPlaylistTracksToDiscovery(fallback: PlaylistTrackItem) {
        const items = selectedItemIds.value.length > 1
            ? filteredTracks.value.filter(tr => selectedSet.value.has(tr.itemId) && tr.available)
            : [fallback];
        if (items.length === 0) return;
        addTracksToDiscoverySeeds(items.map(toDiscoverySummary), 'pos');
        $q.notify({ message: `${t('discovery.sendToDiscovery')} (${items.length})`, color: 'primary', textColor: 'black', timeout: 1800, position: 'top-right' });
    }
    function sendPlaylistTrackToJourney(tr: PlaylistTrackItem, which: 'start' | 'end') {
        setDiscoveryJourneyTrack(toDiscoverySummary(tr), which);
        $q.notify({ message: which === 'start' ? t('discovery.sendJourneyStart') : t('discovery.sendJourneyEnd'), color: 'primary', textColor: 'black', timeout: 1800, position: 'top-right' });
    }

    // ---- Manual order: arrows, reorder mode (C key), drag ----
    function moveItem(index: number, delta: number) {
        if (!selectedNode.value || !canManualReorder.value) return;
        const target = index + delta;
        const ids = state.value.tracks.map(tr => tr.itemId);
        if (target < 0 || target >= ids.length) return;
        $1t.playlists.reorderItems(selectedNode.value.nodeId, moveTo(ids, index, target));
    }
    function enterReorderMode() {
        if (!selectedNode.value || selectedNode.value.kind === 'folder') return;
        if (searchFilter.value.trim()) {
            $q.notify({ message: t('playlists.clearFilterToReorder'), color: 'warning', textColor: 'black', position: 'top-right', timeout: 2200 });
            return;
        }
        const list = displayedTracks.value;
        if (list.length < 2) return;
        let targetIdx = lastSelectedIndex.value;
        if (targetIdx === null || targetIdx < 0 || targetIdx >= list.length) {
            const playingIdx = player().path ? list.findIndex(tr => tr.path === player().path) : -1;
            targetIdx = Math.max(0, playingIdx);
        }
        const target = list[targetIdx];
        const ids = list.map(tr => tr.itemId);
        reorderMode.value = { active: true, itemId: target.itemId, originalIds: ids.slice(), draftIds: ids };
        selectedItemIds.value = [target.itemId];
        lastSelectedIndex.value = targetIdx;
    }
    function stepReorderItem(delta: number) {
        if (!reorderMode.value.active) return;
        const ids = reorderMode.value.draftIds;
        const curIdx = ids.indexOf(reorderMode.value.itemId);
        const next = moveTo(ids, curIdx, curIdx + delta);
        if (curIdx === -1 || next === ids) return;
        const nextIdx = next.indexOf(reorderMode.value.itemId);
        reorderMode.value.draftIds = next;
        selectedItemIds.value = [reorderMode.value.itemId];
        lastSelectedIndex.value = nextIdx;
        scrollTo(nextIdx);
    }
    function cancelReorderMode() {
        reorderMode.value = { ...NO_REORDER };
    }
    function commitReorderMode() {
        const node = selectedNode.value;
        if (!reorderMode.value.active || !node || node.kind === 'folder') {
            cancelReorderMode();
            return;
        }
        const orderedIds = reorderMode.value.draftIds.slice();
        const movedId = reorderMode.value.itemId;
        const finalIdx = orderedIds.indexOf(movedId);
        cancelReorderMode();
        resetSort();
        $1t.playlists.reorderItems(node.nodeId, orderedIds);
        selectedItemIds.value = movedId ? [movedId] : [];
        lastSelectedIndex.value = finalIdx >= 0 ? finalIdx : null;
        notifyOk(t('playlists.orderSaved'), 2000);
    }

    // Drag a row: reorder (manual order, one row) or drop onto another playlist in the tree
    const trackDrag = ref({ ...NO_DRAG });
    function dragTarget(ev: MouseEvent, fromIdx: number) {
        const el = document.elementFromPoint(ev.clientX, ev.clientY);
        const treeEl = el?.closest<HTMLElement>('[data-pl-node-id]');
        const treeNode = treeEl?.dataset.plNodeId ? state.value.nodes.find(n => n.nodeId === treeEl.dataset.plNodeId) : undefined;
        if (treeNode && treeNode.kind === 'playlist' && treeNode.nodeId !== selectedNode.value?.nodeId) {
            return { overTreeNodeId: treeNode.nodeId, overIdx: null, position: null };
        }
        const none = { overTreeNodeId: null, overIdx: null, position: null };
        if (!canManualReorder.value || trackDrag.value.draggedIds.length !== 1) return none;
        const rowEl = el?.closest<HTMLElement>('[data-pl-track-idx]');
        const overIdx = Number(rowEl?.dataset.plTrackIdx);
        if (!rowEl || Number.isNaN(overIdx) || overIdx === fromIdx) return none;
        const rect = rowEl.getBoundingClientRect();
        return { overTreeNodeId: null, overIdx, position: (ev.clientY - rect.top) < rect.height * 0.5 ? 'before' as const : 'after' as const };
    }
    function onTrackMouseDown(idx: number, track: PlaylistTrackItem, e: MouseEvent) {
        if (e.button !== 0 || !selectedNode.value || selectedNode.value.kind === 'folder') return;
        if ((e.target as HTMLElement)?.closest('button, .q-btn')) return;
        const useSelection = selectedSet.value.has(track.itemId) && selectedItemIds.value.length > 1;
        const dragged = useSelection ? selectedTracksList() : [track];
        const startX = e.clientX;
        const startY = e.clientY;
        trackDrag.value = {
            ...NO_DRAG,
            fromIdx: idx,
            draggedIds: dragged.map(tr => tr.itemId),
            draggedPaths: dragged.map(tr => tr.path).filter(Boolean),
            name: dragged.length > 1 ? t('playlists.dragTracksCount', { count: dragged.length }) : (track.title || track.filename),
            x: startX,
            y: startY,
        };
        const onMove = (ev: MouseEvent) => {
            if (!trackDrag.value.active) {
                if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
                trackDrag.value.active = true;
                suppressNextRowClick = true;
            }
            Object.assign(trackDrag.value, { x: ev.clientX, y: ev.clientY }, dragTarget(ev, idx));
        };
        const onUp = () => {
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
            const d = trackDrag.value;
            if (d.active && selectedNode.value) {
                if (d.overTreeNodeId && d.draggedPaths.length > 0) {
                    $1t.playlists.addTracks(d.overTreeNodeId, d.draggedPaths);
                } else if (canManualReorder.value && d.overIdx !== null && d.position && d.draggedIds.length === 1) {
                    const ids = state.value.tracks.map(tr => tr.itemId);
                    $1t.playlists.reorderItems(selectedNode.value.nodeId, dropAt(ids, idx, d.overIdx, d.position));
                }
            }
            trackDrag.value = { ...NO_DRAG };
        };
        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    // ---- Playback ----
    function playTrack(track: PlaylistTrackItem) {
        if (!track.available) return;
        if (player().path === track.path) {
            if (player().playing) player().pause();
            else player().play();
            return;
        }
        player().loadTrack(track.path);
        player().play();
    }
    /** Auto-play: the next available track of the list, or false to let the player decide */
    function playNextInList(autoPlayNext: boolean): boolean {
        if (!autoPlayNext || !selectedNode.value || selectedNode.value.kind === 'folder') return false;
        const list = displayedTracks.value;
        const curIdx = list.findIndex(tr => tr.path === player().path);
        for (let i = curIdx >= 0 ? curIdx + 1 : 0; i < list.length; i++) {
            if (list[i].available) {
                selectOnly(i);
                player().loadTrack(list[i].path);
                player().play();
                return true;
            }
        }
        return false;
    }

    // ---- Focus area & keyboard-navigation look (hover is off until the mouse moves) ----
    const focusArea = ref<'tracks' | 'sidebar'>('tracks');
    const keyboardNavActive = ref(false);
    function onTreeNodeSelect(node: PlaylistNode) {
        $1t.playlists.selectNode(node.nodeId);
        if (node.kind !== 'folder') openTracksOnLoad();
    }
    /** The next track list that loads gets its first row selected and the focus */
    function openTracksOnLoad() {
        autoSelectFirstOnLoad = true;
        focusArea.value = 'tracks';
    }

    function dispose() {
        if (simRequestTimer !== null) clearTimeout(simRequestTimer);
        simRequestTimer = null;
    }

    return {
        $1t, t, state, treePanelRef, virtualScrollRef, spectrogramRef, scrollTo, searchFilter, similarDialog,
        sidebarTab, setSidebarTab, sortBy, sortDir, resetSort, toggleSort,
        highlightHarmony, highlightSimilarity, similarityMinPct, similarityMode, simLoading, simSourceAnalyzed,
        toggleHighlightHarmony, saveSimilarityPrefs, setSimilarityPreset, toggleHighlightSimilarity, toggleSimilaritySort,
        receiveSimilarityScores, scheduleSimilarityScores, harmonicMatchFor, similarityMatchFor, isTrackAnalyzed,
        reorderMode, selectedNode, filteredTracks, displayedTracks, canManualReorder, totalDurationSec, bpmRange,
        duplicateItemIds, missingItemIds, similarityMatchCount, confirmRemoveDuplicates, confirmRemoveMissing, applyCurrentOrder,
        selectedItemIds, selectedSet, lastSelectedIndex, selectOnly, clearSelection, onRowClick, onRowContextMenu,
        addSelectedToPlaylist, moveSelectedToPlaylist, removeSelectedItems, duplicateSelectedItems, openPlaylistInLibrary,
        sendToEdit, revealTrackInExplorer, openSpectrogram, openSimilar, runToolFromPlaylist,
        sendPlaylistTracksToDiscovery, sendPlaylistTrackToJourney,
        moveItem, enterReorderMode, stepReorderItem, cancelReorderMode, commitReorderMode, trackDrag, onTrackMouseDown,
        playTrack, playNextInList, focusArea, keyboardNavActive, onTreeNodeSelect, openTracksOnLoad, dispose,
    };
}

export type PlaylistsView = ReturnType<typeof createPlaylistsView>;
const KEY: InjectionKey<PlaylistsView> = Symbol('playlists-view');

export function providePlaylistsView(): PlaylistsView {
    const view = createPlaylistsView();
    provide(KEY, view);
    return view;
}

export function usePlaylistsView(): PlaylistsView {
    const view = inject(KEY);
    if (!view) throw new Error('usePlaylistsView() outside the Playlists view');
    return view;
}
