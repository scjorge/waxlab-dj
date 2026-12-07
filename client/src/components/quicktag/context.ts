// State and actions shared by the Tag screen's parts (search bar, filter builder, load progress,
// batch bar, track list, tool dialogs). The view creates it once (`provideQuickTagView`); children
// use `useQuickTagView()`, tool dialogs `useQtToolHost()`.
import { computed, inject, InjectionKey, onBeforeUnmount, provide, ref, watch } from 'vue';
import { scroll, useQuasar } from 'quasar';
import { useRouter } from 'vue-router';
import type { TrackTableApi } from '../../logic/trackTable';
import { countPending, matchesPending, matchesQtSearch, sortQtTracks } from '../../logic/qtView';
import { countActiveRules, FILTER_OPS, matchGroups, type FilterGroup, type FilterOp } from '../../logic/columnFilter';
import { get1t } from '../../scripts/onetagger';
import { type LibraryQuickFilter } from '../../scripts/library';
import { useI18n, fieldLabel, opLabel } from '../../scripts/i18n';
import { QTTrack } from '../../scripts/quicktag';
import { columnVar, getColumnFilterValue, getFilterableColumns, orderedThinColumnIds, thinRowHeight } from '../../scripts/qtcolumns';
import { analyzedPaths, libraryState, recentlyAnalyzedPaths } from '../../scripts/library';
import { useQtPlaylistDrag } from './useQtPlaylistDrag';
import { useQtMatches } from './useQtMatches';
import { useQtLifecycle } from './useQtLifecycle';
import type QtAutoTagDialog from './tools/QtAutoTagDialog.vue';
import type QtRenameDialog from './tools/QtRenameDialog.vue';
import type QtLoudnessDialog from './tools/QtLoudnessDialog.vue';
import type QtAnalyzerDialog from './tools/QtAnalyzerDialog.vue';
import type QtRepairDialog from './tools/QtRepairDialog.vue';
import type QtBatchConvertDialog from './tools/QtBatchConvertDialog.vue';
import type QtConvertDialog from './tools/QtConvertDialog.vue';
import type SpectrogramDialog from '../SpectrogramDialog.vue';
import { notify } from '../../scripts/notify';

const { setVerticalScrollPosition } = scroll;

/// Non-reactive values kept between events (selection cursor, pending reload, timers)
function createRuntime() {
    return {
        selectionCursor: -1,
        selectionDirection: 0,
        pendingRestorePaths: [] as string[],
        afterSave: undefined as undefined | ((v?: unknown) => void),
        suppressNextTrackClick: false,
        streamFilterTimer: null as ReturnType<typeof setTimeout> | null,
        qtAutosaveTimer: undefined as number | undefined,
        layoutResizeObserver: null as ResizeObserver | null,
    };
}
export type QtRuntime = ReturnType<typeof createRuntime>;

function createQuickTagView() {
    const $1t = get1t();
    const $q = useQuasar();
    const router = useRouter();
    const { t } = useI18n();
    const rt = createRuntime();

    // Tool dialogs (components/quicktag/tools), opened from the batch bar, the row menu and other screens
    const autoTagTool = ref<InstanceType<typeof QtAutoTagDialog>>();
    const renameTool = ref<InstanceType<typeof QtRenameDialog>>();
    const loudnessTool = ref<InstanceType<typeof QtLoudnessDialog>>();
    const analyzerTool = ref<InstanceType<typeof QtAnalyzerDialog>>();
    const repairTool = ref<InstanceType<typeof QtRepairDialog>>();
    const batchConvertTool = ref<InstanceType<typeof QtBatchConvertDialog>>();
    const convertTool = ref<InstanceType<typeof QtConvertDialog>>();
    const spectrogramRef = ref<InstanceType<typeof SpectrogramDialog>>();
    function openAutoTagDialog(customPaths?: string[]) { autoTagTool.value?.open(customPaths); }
    /// Auto Tag for one or more tracks (single files too)
    function onManualTag(target: string | string[]) { autoTagTool.value?.openFor(target); }
    function openAutoRenameDialog(target?: string | string[]) { renameTool.value?.open(target); }
    function openLoudnessDialog(target?: string | string[]) { loudnessTool.value?.open(target); }
    function openAnalyzerDialog(target?: string | string[]) { analyzerTool.value?.open(target); }
    function openRepairDialog(target?: string | string[]) { repairTool.value?.open(target); }
    function openBatchConvertDialog(customPaths?: string[]) { batchConvertTool.value?.open(customPaths); }
    function onConvert(path: string) { convertTool.value?.open(path); }
    function onSpectrogram(path: string) { spectrogramRef.value?.show(path); }

    const toolsBatch = ref(false);
    // Batch tools shown in the single Tools dropdown of the batch bar
    const batchTools = computed(() => {
        const n = toolsTargetPaths.value.length;
        return [
            { label: 'Auto Tag', icon: 'mdi-tag-multiple', desc: t('qt.tool.autoTagDesc', { n }), run: () => runToolAutoTag() },
            { label: 'Auto Rename', icon: 'mdi-file-edit-outline', desc: t('qt.tool.renameDesc', { n }), run: () => openAutoRenameDialog(toolsTargetPaths.value) },
            { label: 'Loudness', icon: 'mdi-volume-high', desc: t('qt.tool.loudnessDesc', { n }), run: () => openLoudnessDialog(toolsTargetPaths.value) },
            { label: t('nav.converter'), icon: 'mdi-swap-horizontal', desc: n === 1 ? t('qt.convert.title') : t('qt.cvModal.desc', { count: n }), run: () => runToolConvert() },
            { label: t('nav.analyzer'), icon: 'mdi-sine-wave', desc: t('qt.anModal.desc', { count: n }), run: () => openAnalyzerDialog(toolsTargetPaths.value) },
            { label: t('nav.repair'), icon: 'mdi-auto-fix', desc: t('qt.rpModal.desc', { count: n }), run: () => openRepairDialog(toolsTargetPaths.value) },
        ];
    });

    const analyzedPathSet = computed(() => {
        const s = new Set<string>();
        for (const p of analyzedPaths) {
            s.add(p);
        }
        for (const tr of libraryState.tracks) {
            if (tr.analyzed) s.add(tr.path);
        }
        for (const p of recentlyAnalyzedPaths) {
            s.add(p);
        }
        return s;
    });

    // "To do" filter, shared with the Library dashboard cards (duplicates is only opened from there)
    const PENDING_OPTIONS: { value: LibraryQuickFilter; label: string; icon: string }[] = [
        { value: 'notAnalyzed', label: 'library.dash.notAnalyzed', icon: 'mdi-sine-wave' },
        { value: 'noGenre', label: 'library.dash.noGenre', icon: 'mdi-tag-off-outline' },
        { value: 'noBpm', label: 'library.dash.noBpm', icon: 'mdi-metronome' },
        { value: 'noKey', label: 'library.dash.noKey', icon: 'mdi-music-clef-treble' },
    ];
    const isLibraryLoaded = computed(() => $1t.quickTag.value.loadedPath === '__library__');
    const pendingFilter = computed<LibraryQuickFilter | null>(() => {
        const f = $1t.quickTag.value.pendingFilter as LibraryQuickFilter | null;
        // Duplicates is a library load: it no longer applies once another source is loaded
        if (f === 'duplicates' && !isLibraryLoaded.value) return null;
        return f;
    });

    // Only evaluated while the dropdown is open
    const pendingCounts = computed(() => countPending($1t.quickTag.value.tracks, analyzedPathSet.value));

    function setPendingFilter(f: LibraryQuickFilter | null) {
        // The duplicates list (opened from the Library dashboard) is left by loading the whole library
        const wasDuplicates = pendingFilter.value === 'duplicates';
        $1t.quickTag.value.pendingFilter = f;
        if (wasDuplicates) $1t.loadLibraryTracksInQuickTag(f);
        else filterTracks();
    }

    watch(() => $1t.quickTag.value.pendingFilter, () => filterTracks(true));
    watch(analyzedPathSet, () => {
        if (pendingFilter.value === 'notAnalyzed') filterTracks(true);
    });

    const isPlaylistLoaded = computed(() => ($1t.quickTag.value.loadedPath || '').startsWith('__playlist__:'));
    const isSpecialCollection = computed(() => isPlaylistLoaded.value || $1t.quickTag.value.loadedPath === '__saved__' || $1t.quickTag.value.loadedPath === '__library__');
    const activePlaylistNode = computed(() => {
        const lp = $1t.quickTag.value.loadedPath || '';
        if (!lp.startsWith('__playlist__:')) return null;
        const pid = lp.slice('__playlist__:'.length);
        return $1t.playlistState.value.nodes.find(n => n.nodeId === pid) || null;
    });
    const canReorderPlaylist = computed(() => activePlaylistNode.value?.kind === 'playlist' && !(filter.value || '').trim() && !sortOption.value);

    watch(() => $1t.quickTag.value.loadedPath, (lp) => {
        if ((lp || '').startsWith('__playlist__:')) {
            sortOption.value = '';
        }
    });

    function refreshActivePlaylist() {
        const lp = $1t.quickTag.value.loadedPath || '';
        if (lp.startsWith('__playlist__:')) {
            sortOption.value = '';
            sortDescending.value = false;
            $1t.loadPlaylistInQuickTag(lp.slice('__playlist__:'.length));
        }
    }

    function syncActivePlaylistWithState(): boolean {
        const lp = $1t.quickTag.value.loadedPath || '';
        if (!lp.startsWith('__playlist__:')) return false;
        const pid = lp.slice('__playlist__:'.length);
        if ($1t.playlistState.value.selectedNodeId !== pid) return false;
        const plTracks = $1t.playlistState.value.tracks.filter(t => t.available);
        const qtByPath = new Map($1t.quickTag.value.tracks.map(t => [t.path, t]));
        if (plTracks.length !== $1t.quickTag.value.tracks.length || plTracks.some(t => !qtByPath.has(t.path))) {
            refreshActivePlaylist();
            return true;
        }
        $1t.quickTag.value.tracks = plTracks.map(t => qtByPath.get(t.path)!);
        return false;
    }

    function reloadQuickTagKeepingSelection(preferredPaths?: string[]) {
        const current = $1t.quickTag.value.track.tracks.map(tr => tr.path);
        rt.pendingRestorePaths = preferredPaths && preferredPaths.length > 0 ? [...preferredPaths] : current;
        const lp = $1t.quickTag.value.loadedPath || '';
        if (lp.startsWith('__playlist__:')) {
            $1t.loadPlaylistInQuickTag(lp.slice('__playlist__:'.length));
        } else if (lp === '__saved__') {
            $1t.loadSavedTracks();
        } else if (lp === '__library__') {
            $1t.loadLibraryTracksInQuickTag(pendingFilter.value);
        } else {
            $1t.loadQuickTag();
        }
    }

    const selectedTrackPaths = computed(() => $1t.quickTag.value.track.tracks.map(t => t.path));
    const selectedTrackPath = computed(() => selectedTrackPaths.value.length === 1 ? selectedTrackPaths.value[0] : undefined);
    const toolsTargetPaths = computed(() => toolsBatch.value ? tracks.value.map(t => t.path) : selectedTrackPaths.value);

    function runToolAutoTag() {
        if (toolsTargetPaths.value.length === 1) onManualTag(toolsTargetPaths.value[0]);
        else if (toolsTargetPaths.value.length > 1) openAutoTagDialog(toolsTargetPaths.value);
    }

    function runToolConvert() {
        if (toolsTargetPaths.value.length === 1) onConvert(toolsTargetPaths.value[0]);
        else if (toolsTargetPaths.value.length > 1) openBatchConvertDialog(toolsTargetPaths.value);
    }

    function openInEdit(path: string) {
        $1t.editPath.value = path;
        router.push('/edit');
    }

    function openLocation(path: string) {
        const paneId = $1t.explorerState.value.activePaneId || 'left';
        $1t.explorer.revealFileInTab(paneId, path);
        router.push('/explorer');
    }

    const similarDialog = ref(false);
    const similarTrackPath = ref<string | null>(null);
    function openSimilarDialog(path: string) {
        similarTrackPath.value = path;
        similarDialog.value = true;
    }

    function toggleQuickTagLoadPause(jobId: string) {
        const job = $1t.quickTag.value.loadJobs.find(j => j.jobId === jobId);
        if (!job) return;
        const nextPaused = !job.paused;
        job.paused = nextPaused;
        $1t.send('quickTagLoadPause', { jobId, paused: nextPaused });
    }

    function cancelQuickTagLoad(jobId: string) {
        const job = $1t.quickTag.value.loadJobs.find(j => j.jobId === jobId);
        const isCurrent = job?.path === $1t.settings.value.path;
        $1t.send('quickTagLoadCancel', { jobId });
        $1t.quickTag.value.loadJobs = $1t.quickTag.value.loadJobs.filter(j => j.jobId !== jobId);
        if (isCurrent) {
            $1t.quickTag.value.wasLimited = true;
        }
    }

    function deleteSelectedFiles() {
        const paths = $1t.quickTag.value.track.tracks.map(tr => tr.path);
        if (paths.length === 0) return;
        $q.dialog({
            title: t('qt.ctx.delete'),
            message: t('qt.ctx.deleteConfirm'),
            persistent: false,
            ok: { color: 'red' },
            cancel: { color: '' },
        }).onOk(() => {
            if ($1t.player.value.path && paths.includes($1t.player.value.path)) {
                $1t.player.value.stop();
            }
            $1t.send('deleteFiles', { paths });
            setTimeout(() => {
                $1t.quickTag.value.track.removeAll();
                $1t.loadQuickTag();
            }, 50);
        });
    }

    function contextTargetPaths(clickedPath: string): string[] {
        const sel = $1t.quickTag.value.track.tracks.map(t => t.path);
        if (sel.length > 1 && sel.includes(clickedPath)) return sel;
        return [clickedPath];
    }

    function onConvertOrBatch(paths: string[]) {
        if (paths.length > 1) openBatchConvertDialog(paths);
        else onConvert(paths[0]);
    }

    /// Per file errors of the running/last tool (rename, loudness, convert) shown in its dialog
    const toolLog = ref<{ path: string, error: string }[]>([]);
    function logToolError(path: unknown, error: unknown) {
        toolLog.value.push({ path: String(path ?? ''), error: String(error ?? '') });
    }
    function stoppedSuffix(stopped: boolean, failed: number) {
        const parts: string[] = [];
        if (stopped) parts.push(t('qt.tool.stopped'));
        if (failed > 0) parts.push(t('qt.tool.failedCount', { count: failed }));
        return parts.length ? ` (${parts.join(', ')})` : '';
    }

    const saveDialog = ref(false);
    const noteDialog = ref(false);
    const filter = computed({
        get: () => $1t.quickTag.value.filterText,
        set: (v) => { $1t.quickTag.value.filterText = v; },
    });
    const sortDescending = ref(false);
    const sortOption = ref('title');
    const failedDialog = ref(false);
    // Listeners of the tools run from this screen: a new run of a tool replaces the previous run's
    // listener, and leaving the screen stops them all
    const runListeners = new Map<string, () => void>();
    function listen(key: string, off: () => void) {
        runListeners.get(key)?.();
        runListeners.set(key, off);
    }
    onBeforeUnmount(() => {
        runListeners.forEach((off) => off());
        runListeners.clear();
    });

    const editTagsPath = ref<string | undefined>(undefined);
    const noArtCacheList = ref<string[]>([]);

    // Click on track card
    function trackClick(track: QTTrack, event: MouseEvent) {
        const mod = event.ctrlKey || event.metaKey || ($1t.info.value.os == 'macos' && event.altKey);

        // Range selection: Shift+Click or Ctrl/Cmd+Shift+Click
        if (event.shiftKey) {
            event.preventDefault();
            event.stopPropagation();
            event.stopImmediatePropagation();

            if (rt.selectionCursor === -1 && $1t.quickTag.value.track.tracks.length > 0) {
                rt.selectionCursor = tracks.value.findIndex(t => t.path == $1t.quickTag.value.track.tracks[0].path);
            }
            const currentIndex = tracks.value.findIndex(t => t.path == track.path);
            if (currentIndex === -1) return;
            if (rt.selectionCursor === -1) {
                rt.selectionCursor = currentIndex;
                $1t.loadQTTrack(track);
                return;
            }

            const startIndex = Math.min(rt.selectionCursor, currentIndex);
            const endIndex = Math.max(rt.selectionCursor, currentIndex);

            if (!mod) {
                $1t.quickTag.value.track.removeAll();
            }
            for (let i = startIndex; i <= endIndex; i++) {
                $1t.addQTTrack(tracks.value[i]);
            }
            return;
        }

        // Add/remove single track with Ctrl/Cmd (or Option on macOS)
        if (mod) {
            event.preventDefault();
            event.stopPropagation();
            event.stopImmediatePropagation();

            rt.selectionCursor = tracks.value.findIndex(t => t.path == track.path);
            $1t.toggleQTTrack(track);
            return;
        }

        // Normal click: if only this track is selected, do nothing; if multiple are selected, collapse to this single track
        if ($1t.quickTag.value.track.tracks.length === 1 && $1t.quickTag.value.track.isSelected(track)) return;
        rt.selectionCursor = tracks.value.findIndex(t => t.path == track.path);
        $1t.loadQTTrack(track);
    }

    // Save dialog callback
    async function saveDialogCallback(save: boolean) {
        saveDialog.value = false;
        if (save) {
            const savedOk = await $1t.saveQTTrack();
            if (savedOk) {
                notify(t('qt.tagsSaved'), { tone: 'accent', timeout: 500 });
            }
        }
        $1t.loadQTTrack(undefined, true);
        // focus on custom tags fix
        setTimeout(() => { $1t.quickTagUnfocus(); }, 50);

        // Do after save action
        if (rt.afterSave) {
            rt.afterSave();
            rt.afterSave = undefined;
        }
    }

    // Select folder and load tracks
    function selectFolder() {
        $1t.browse('qt');
    }

    // Focus
    const noteDialogInput = ref<HTMLElement | undefined>();
    function onNoteDialogShow() {
        noteDialogInput.value?.focus();
    }

    // Sort by option
    function sort(option: string) {
        if (sortOption.value != option) {
            // reset sort direction
            sortDescending.value = false;
            sortOption.value = option;
        } else {
            sortDescending.value = !sortDescending.value;
        }
        // Unselect first
        $1t.quickTag.value.track.removeAll();
        filterTracks();
    }

    /// Filter tracks with search and sorting (grouped column filters: `logic/columnFilter`)
    const FILTER_OPERATORS = computed<{ label: string; value: FilterOp }[]>(() =>
        FILTER_OPS.map(value => ({ label: opLabel(value), value }))
    );

    const showFilterBuilder = computed({
        get: () => $1t.quickTag.value.showFilterBuilder,
        set: (v) => { $1t.quickTag.value.showFilterBuilder = v; },
    });
    const groupCombinator = computed<'and' | 'or'>({
        get: () => $1t.quickTag.value.groupCombinator,
        set: (v) => { $1t.quickTag.value.groupCombinator = v; },
    });
    const filterGroups = computed<FilterGroup[]>({
        get: () => $1t.quickTag.value.filterGroups,
        set: (v) => { $1t.quickTag.value.filterGroups = v; },
    });

    const filterColumnOptions = computed(() =>
        getFilterableColumns($1t.settings.value.quickTag.extraColumns ?? [])
            .map(c => ({ label: fieldLabel(c.id, c.label), value: c.id }))
    );

    const activeRuleCount = computed(() => countActiveRules(filterGroups.value));

    function filterTracks(keepSelection = false) {
        const result = (() => {
            let tracks = $1t.quickTag.value.tracks;

            const pf = pendingFilter.value;
            if (pf && pf !== 'duplicates') {
                const analyzedSet = analyzedPathSet.value;
                tracks = tracks.filter(t => matchesPending(t, pf, analyzedSet));
            }

            const search = filter.value;
            if (search) {
                tracks = tracks.filter((t) => matchesQtSearch(t, search));
            }

            // Apply grouped column filters
            if (countActiveRules(filterGroups.value) > 0) {
                tracks = tracks.filter((t) => matchGroups(t, filterGroups.value, groupCombinator.value, getColumnFilterValue));
            }
            if (!sortOption.value) return tracks;

            sortQtTracks(tracks, sortOption.value!, sortDescending.value);

            return tracks;
        })();

        // Unselect only when user-initiated filter changed list length, never on tab restore or streaming
        if (!keepSelection && tracks.value.length != result.length) {
            $1t.quickTag.value.track.removeAll();
        }
        tracks.value = result;

        // Only recompute scrollWidth on explicit filter/sort/initial load, not on every streaming chunk
        if (!keepSelection) {
            fixTracklistWidth();
        }
    }

    function scheduleStreamFilter() {
        if ($1t.quickTag.value.loadJobs.length === 0) {
            if (rt.streamFilterTimer) clearTimeout(rt.streamFilterTimer);
            rt.streamFilterTimer = null;
            filterTracks(true);
            return;
        }
        if (rt.streamFilterTimer) return;
        rt.streamFilterTimer = setTimeout(() => {
            rt.streamFilterTimer = null;
            filterTracks(true);
        }, 1000);
    }

    /// Find index of selected track in tracklist
    function findIndex(highest: boolean = true) {
        let finalIndex = -1;
        for (let i=0; i < $1t.quickTag.value.track.tracks.length; i++) {
            const index = tracks.value.findIndex(t => t.path == $1t.quickTag.value.track.tracks[i].path);
            // Get at least some index
            if (finalIndex == -1 && index != -1) {
                finalIndex = index;
                continue;
            }
            // Highest index
            if (highest && index > finalIndex) {
                finalIndex = index;
                continue;
            }
            // Lowest index
            if (!highest && index != -1 && index < finalIndex) {
                finalIndex = index;
                continue;
            }
        }
        return finalIndex;
    }

    // On scroll event (the header scrolls sideways with the rows inside the track table)
    function onScroll(e: Event) {
        const el = e.target as HTMLElement | null;
        if (el) {
            const st = el.scrollTop || 0;
            $1t.quickTag.value.scrollTop = st;
            $1t.quickTag.value.scrollIndex = Math.floor(st / qtRowHeight.value);
        }
        // Fix width
        fixTracklistWidth(true);
    }

    /// Save or discard pending Quick Tag changes and unselect, so its keybinds don't apply
    async function releaseTrack() {
        if ($1t.quickTag.value.track.isChanged()) {
            const promise = new Promise((res) => { rt.afterSave = res; });
            $1t.onQuickTagEvent('onUnsavedChanges');
            await promise;
        }
        $1t.quickTag.value.track.removeAll();
    }

    // Open tag editor
    async function onEditTags(path: string) {
        await releaseTrack();
        editTagsPath.value = path;
    }

    // Tag editor closed, reload to show the new tags
    function onEditTagsDone(saved: boolean) {
        const path = editTagsPath.value!;
        editTagsPath.value = undefined;
        if (!saved) {
            const tr = $1t.quickTag.value.tracks.find(t => t.path === path);
            if (tr) $1t.loadQTTrack(tr, true);
            return;
        }
        noArtCacheList.value.push(path);
        reloadQuickTagKeepingSelection([path]);
    }

    /// Export playlist from selected tracks or filtered
    function generatePlaylist() {
        let paths = $1t.quickTag.value.track.tracks.map(t => t.path);
        if (paths.length == 0) {
            paths = tracks.value.map(t => t.path);
        }
        $1t.send('generatePlaylist', { paths });
    }

    // Scroll to track index
    /** The track table (WlTrackTable) */
    const virtualScrollRef = ref<TrackTableApi | undefined>(undefined);
    /** The element of the table that scrolls (not cached: the table mounts and unmounts its body) */
    const tracklist = { get value() { return virtualScrollRef.value?.scrollEl(); } };
    function scrollToIndex(index: number) {
        if (virtualScrollRef.value?.scrollTo) {
            virtualScrollRef.value.scrollTo(index, 'center');
        } else if (tracklist.value) {
            setVerticalScrollPosition(tracklist.value, index * qtRowHeight.value - tracklist.value.clientHeight / 2, 250);
        }
    }

    /// Update tracklist width to fit
    const tracklistWidth = ref('100%');
    /// User resized column widths as CSS variables
    /** Rows are taller with the two-line Title / Artist column */
    const qtRowHeight = computed(() => thinRowHeight(orderedThinColumnIds($1t.settings.value.quickTag)));
    const columnWidthVars = computed(() => ({
        ...Object.fromEntries(
            Object.entries($1t.settings.value.quickTag.columnWidths ?? {}).map(([id, w]) => [columnVar(id), `${w}px`])
        ),
        // The row height and the art column's default width follow it (QuickTagTileThin, app.scss)
        '--qt-row-h': `${qtRowHeight.value}px`,
        '--qt-art-col': qtRowHeight.value > 32 ? '44px' : '32px',
    }));
    function fixTracklistWidth(force = false) {
        if (force) {
            if (tracklist.value) {
                tracklistWidth.value = `${tracklist.value!.scrollWidth}px`;
            }
            return;
        }
        tracklistWidth.value = '100%';
        setTimeout(() => {
            if (tracklist.value) {
                tracklistWidth.value = `${tracklist.value!.scrollWidth}px`;
            }
        }, 20);
    }
    const resizeListener = () => fixTracklistWidth();
    window.addEventListener('resize', resizeListener);
    // Side panel resized or hidden
    window.addEventListener('panelresize', resizeListener);

    // Update track list
    const tracks = ref<QTTrack[]>([]);
    // A new list of the same length is shown too. Bug: a playlist opened in Tag after a folder with
    // as many tracks kept the folder's sorted rows on screen, not the playlist's order
    watch(() => [$1t.quickTag.value.tracks, $1t.quickTag.value.tracks.length], () => scheduleStreamFilter());

    /// Index of track for selection cursor

    const saveButton = ref<any>();
    const qtRootHeight = ref('calc(100vh - 234px)');

    function updateQtRootHeight() {
        const header = document.querySelector('.q-header') as HTMLElement | null;
        const footer = document.querySelector('.q-footer') as HTMLElement | null;
        const used = (header?.offsetHeight ?? 58) + (footer?.offsetHeight ?? 176);
        qtRootHeight.value = `calc(100vh - ${Math.ceil(used)}px)`;
    }

    watch(
        () => $1t.quickTag.value.track.isChanged(),
        (changed) => {
            if (!changed || !$1t.settings.value.quickTag.autosave) return;
            if (rt.qtAutosaveTimer) window.clearTimeout(rt.qtAutosaveTimer);
            rt.qtAutosaveTimer = window.setTimeout(async () => {
                if ($1t.settings.value.quickTag.autosave && $1t.quickTag.value.track.isChanged()) {
                    await $1t.saveQTTrack();
                }
            }, 450);
        },
    );

    function onBeforeUnloadSave() {
        if ($1t.settings.value.quickTag.autosave && $1t.quickTag.value.track.isChanged()) {
            $1t.saveQTTrack();
        }
    }

    const matches = useQtMatches($1t, activePlaylistNode);
    const plEdit = useQtPlaylistDrag({ $1t, t, rt, canReorderPlaylist, activePlaylistNode, filterTracks, trackClick, refreshActivePlaylist, scrollToIndex, tracks });

    return {
        $1t, $q, router, t, rt, autoTagTool, renameTool, loudnessTool, analyzerTool, repairTool,
        batchConvertTool, convertTool, spectrogramRef, openAutoTagDialog, onManualTag, openAutoRenameDialog,
        openLoudnessDialog, openAnalyzerDialog, openRepairDialog, openBatchConvertDialog, onConvert,
        onSpectrogram, toolsBatch, batchTools, analyzedPathSet, PENDING_OPTIONS, isLibraryLoaded,
        pendingFilter, pendingCounts, setPendingFilter, isPlaylistLoaded, isSpecialCollection,
        activePlaylistNode, canReorderPlaylist, refreshActivePlaylist, syncActivePlaylistWithState,
        reloadQuickTagKeepingSelection, selectedTrackPaths, selectedTrackPath, toolsTargetPaths,
        runToolAutoTag, runToolConvert, openInEdit, openLocation, similarDialog, similarTrackPath,
        openSimilarDialog, toggleQuickTagLoadPause, cancelQuickTagLoad, deleteSelectedFiles,
        contextTargetPaths, onConvertOrBatch, toolLog, logToolError, stoppedSuffix, saveDialog, noteDialog,
        filter, sortDescending, sortOption, failedDialog, runListeners, listen, editTagsPath,
        noArtCacheList, trackClick, saveDialogCallback, selectFolder, noteDialogInput, onNoteDialogShow,
        sort, FILTER_OPERATORS, showFilterBuilder, groupCombinator, filterGroups, filterColumnOptions,
        activeRuleCount, filterTracks, scheduleStreamFilter, findIndex, onScroll,
        releaseTrack, onEditTags, onEditTagsDone, generatePlaylist, virtualScrollRef,
        tracklist, scrollToIndex, tracklistWidth, columnWidthVars, qtRowHeight, fixTracklistWidth, resizeListener,
        tracks, saveButton, qtRootHeight, updateQtRootHeight, onBeforeUnloadSave, ...plEdit, matches,
    };
}
export type QuickTagView = ReturnType<typeof createQuickTagView>;

const KEY: InjectionKey<QuickTagView> = Symbol('quickTagView');

export function provideQuickTagView(): QuickTagView {
    const view = createQuickTagView();
    useQtLifecycle(view);
    provide(KEY, view);
    return view;
}

export function useQuickTagView(): QuickTagView {
    const view = inject(KEY);
    if (!view) throw new Error('useQuickTagView() needs provideQuickTagView() in the Tag view');
    return view;
}

/// What the tool dialogs use: the listed tracks, the per-file error log, run listeners, reload
export const useQtToolHost = useQuickTagView;
