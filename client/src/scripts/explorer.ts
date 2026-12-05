import { markRaw, ref, watch } from 'vue';
import { Notify } from 'quasar';
import { t, translateError } from './i18n';
import { transferState } from './transfers';
import type { Send , EventOf } from './protocol';

export interface ExplorerEntry {
    path: string;
    filename: string;
    dir: boolean;
    playlist: boolean;
    isAudio: boolean;
    ext: string;
    size: number;
    mtimeSec: number;
    readonly: boolean;
}

export interface ExternalStorageInfo {
    name: string;
    path: string;
    fsType?: string;
    readOnly?: boolean;
    totalBytes?: number;
    freeBytes?: number;
}

export interface LibraryRootInfo {
    rootId: string;
    volumeUuid: string;
    label: string;
    lastMountPath: string;
    kind: string;
    trackCount: number;
    missingCount: number;
    mounted: boolean;
}

export interface ExplorerTab {
    id: string;
    path: string;
    title: string;
    history: string[];
    historyIndex: number;
    entries: ExplorerEntry[];
    loading: boolean;
    filter: string;
    sortBy: 'name' | 'size' | 'date' | 'ext';
    sortDesc: boolean;
    selected: string[];
    dirty?: boolean;
    /// Sequence of the latest list request; older responses are ignored
    reqSeq?: number;
}

export interface ExplorerPane {
    id: 'left' | 'right';
    tabs: ExplorerTab[];
    activeTabId: string;
}

export interface ExplorerClipboard {
    mode: 'copy' | 'cut';
    paths: string[];
}

let tabCounter = 1;
function nextTabId(): string {
    return `tab-${tabCounter++}`;
}

function folderTitle(path: string): string {
    if (!path) return 'Explorer';
    if (path === '/') return '/';
    const parts = path.split(/[/\\]/).filter(Boolean);
    return parts.pop() || path;
}

function makeTab(initialPath = ''): ExplorerTab {
    return {
        id: nextTabId(),
        path: initialPath,
        title: folderTitle(initialPath),
        history: initialPath ? [initialPath] : [],
        historyIndex: initialPath ? 0 : -1,
        entries: [],
        loading: false,
        filter: '',
        sortBy: 'name',
        sortDesc: false,
        selected: [],
    };
}

// ---- Session persistence: open tabs survive closing the app, a crash or a power cut ----
const SESSION_KEY = 'waxlab_explorer_session_v1';

interface SavedTab { path: string; sortBy: ExplorerTab['sortBy']; sortDesc: boolean }
interface SavedPane { tabs: SavedTab[]; activeIndex: number }
interface SavedSession {
    left: SavedPane;
    right: SavedPane;
    activePaneId: 'left' | 'right';
    dualPane: boolean;
    showHidden: boolean;
    audioOnly: boolean;
}

function loadSession(): SavedSession | null {
    try {
        const raw = localStorage.getItem(SESSION_KEY);
        if (!raw) return null;
        const data = JSON.parse(raw);
        if (!data || !data.left || !Array.isArray(data.left.tabs)) return null;
        return data as SavedSession;
    } catch {
        // Corrupt/partial entry (e.g. power loss mid-write): start clean instead of failing
        return null;
    }
}

const SORT_KEYS: ExplorerTab['sortBy'][] = ['name', 'size', 'date', 'ext'];
function restorePane(id: 'left' | 'right', saved?: SavedPane) {
    const tabs = (saved?.tabs || [])
        .filter(t => t && typeof t.path === 'string')
        .slice(0, 30)
        .map(t => {
            const tab = makeTab(t.path);
            tab.sortBy = SORT_KEYS.includes(t.sortBy) ? t.sortBy : 'name';
            tab.sortDesc = !!t.sortDesc;
            // Restored tabs list their folder lazily, when shown
            tab.dirty = !!t.path;
            return tab;
        });
    if (tabs.length === 0) tabs.push(makeTab());
    const idx = Math.max(0, Math.min(tabs.length - 1, Number(saved?.activeIndex) || 0));
    return { id, tabs, activeTabId: tabs[idx].id };
}

const savedSession = loadSession();

export const explorerState = ref({
    panes: {
        left: restorePane('left', savedSession?.left) as ExplorerPane & { id: 'left' },
        right: restorePane('right', savedSession?.right) as ExplorerPane & { id: 'right' },
    },
    picker: makeTab(),
    activePaneId: (savedSession?.activePaneId === 'right' ? 'right' : 'left') as 'left' | 'right',
    dualPane: !!savedSession?.dualPane,
    showHidden: !!savedSession?.showHidden,
    audioOnly: !!savedSession?.audioOnly,
    clipboard: null as ExplorerClipboard | null,
    dragPayload: null as { paneId: 'left' | 'right'; paths: string[] } | null,
    dragCursor: null as { x: number; y: number; count: number; copy: boolean } | null,
    dropTargetDir: '',
    dropTargetPaneId: '' as 'left' | 'right' | '',
    externalStorages: [] as ExternalStorageInfo[],
    libraryRoots: [] as LibraryRootInfo[],
    pendingReveal: null as { paneId: 'left' | 'right'; path: string } | null,
    revealTick: 0,
    missingSamples: [] as string[],
});

function snapshotSession(): string {
    const st = explorerState.value;
    const pane = (p: ExplorerPane): SavedPane => ({
        tabs: p.tabs.map(t => ({ path: t.path, sortBy: t.sortBy, sortDesc: t.sortDesc })),
        activeIndex: Math.max(0, p.tabs.findIndex(t => t.id === p.activeTabId)),
    });
    const data: SavedSession = {
        left: pane(st.panes.left),
        right: pane(st.panes.right),
        activePaneId: st.activePaneId,
        dualPane: st.dualPane,
        showHidden: st.showHidden,
        audioOnly: st.audioOnly,
    };
    return JSON.stringify(data);
}

let sessionSaveTimer: number | undefined;
function persistSessionNow() {
    if (sessionSaveTimer) {
        window.clearTimeout(sessionSaveTimer);
        sessionSaveTimer = undefined;
    }
    try { localStorage.setItem(SESSION_KEY, snapshotSession()); } catch {}
}
// Only the small session shape is watched (not the entry lists), and writes are debounced
watch(snapshotSession, () => {
    if (sessionSaveTimer) window.clearTimeout(sessionSaveTimer);
    sessionSaveTimer = window.setTimeout(persistSessionNow, 400);
});
if (typeof window !== 'undefined') {
    window.addEventListener('beforeunload', persistSessionNow);
    window.addEventListener('pagehide', persistSessionNow);
}

export function getActiveTab(paneId: 'left' | 'right'): ExplorerTab {
    const pane = explorerState.value.panes[paneId];
    return pane.tabs.find(t => t.id === pane.activeTabId) || pane.tabs[0];
}

/// Set by the Playlists screen: receives file paths dropped from the Explorer onto the active playlist
export const playlistDrop = { handler: null as ((paths: string[]) => void) | null };
export const PLAYLIST_DROP_TARGET = '__playlist_drop__';

export function formatBytes(bytes?: number): string {
    if (!bytes || bytes <= 0) return '';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let val = bytes;
    let u = 0;
    while (val >= 1024 && u < units.length - 1) {
        val /= 1024;
        u++;
    }
    return `${val >= 100 || u === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[u]}`;
}

export function formatDate(mtimeSec?: number): string {
    if (!mtimeSec) return '—';
    const d = new Date(mtimeSec * 1000);
    return d.toLocaleDateString(undefined, { year: '2-digit', month: '2-digit', day: '2-digit' })
        + ' ' + d.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
}

function parentDirPath(path: string): string | null {
    if (!path) return null;
    const normalized = path.replace(/[/\\]+$/, '');
    if (!normalized || normalized === '/' || /^[A-Za-z]:$/.test(normalized)) return null;
    const idx = Math.max(normalized.lastIndexOf('/'), normalized.lastIndexOf('\\'));
    let parent = idx <= 0 ? '/' : normalized.slice(0, idx);
    if (/^[A-Za-z]:$/.test(parent)) {
        parent = `${parent}\\`;
    }
    return parent;
}

export function useExplorerActions(send: Send, onSavedPathsSync?: (op: string, pairs: [string, string][], deleted: string[]) => void) {
    function loadTabDir(tab: ExplorerTab, paneKey: string, path?: string, pushHistory = true) {
        if (path === '__library__') {
            tab.loading = false;
            tab.path = '';
            tab.title = '';
            tab.entries = [];
            tab.selected = [];
            return;
        }
        tab.loading = true;
        tab.selected = [];
        tab.reqSeq = (tab.reqSeq || 0) + 1;
        if (path && pushHistory) {
            if (tab.history[tab.historyIndex] !== path) {
                tab.history = tab.history.slice(0, tab.historyIndex + 1);
                tab.history.push(path);
                tab.historyIndex = tab.history.length - 1;
            }
        }
        send('explorerList', {
            path: path || undefined,
            showHidden: explorerState.value.showHidden,
            paneId: `${paneKey}#${tab.reqSeq}`,
        });
    }

    function navigateTab(paneId: 'left' | 'right', tabId: string, path?: string, pushHistory = true) {
        const pane = explorerState.value.panes[paneId];
        const tab = pane.tabs.find(t => t.id === tabId);
        if (!tab) return;
        loadTabDir(tab, `${paneId}:${tab.id}`, path, pushHistory);
    }

    function navigatePicker(path?: string, pushHistory = true) {
        loadTabDir(explorerState.value.picker, 'picker:main', path, pushHistory);
    }

    function pickerGoBack() {
        const tab = explorerState.value.picker;
        if (tab.historyIndex <= 0) return;
        tab.historyIndex -= 1;
        loadTabDir(tab, 'picker:main', tab.history[tab.historyIndex], false);
    }

    function pickerGoUp() {
        const parent = parentDirPath(explorerState.value.picker.path);
        if (!parent) return;
        navigatePicker(parent, true);
    }

    function pickerRefresh() {
        const tab = explorerState.value.picker;
        navigatePicker(tab.path || undefined, false);
    }

    function openInActiveTab(paneId: 'left' | 'right', path?: string) {
        const tab = getActiveTab(paneId);
        navigateTab(paneId, tab.id, path, true);
    }

    function revealFileInTab(paneId: 'left' | 'right', filePath: string) {
        const parent = parentDirPath(filePath);
        if (!parent) return;
        explorerState.value.activePaneId = paneId;
        explorerState.value.pendingReveal = { paneId, path: filePath };
        openInActiveTab(paneId, parent);
    }

    function refreshTab(paneId: 'left' | 'right', tabId?: string) {
        const tab = tabId
            ? explorerState.value.panes[paneId].tabs.find(t => t.id === tabId)
            : getActiveTab(paneId);
        if (!tab) return;
        if (!tab.path) {
            send('externalStorages');
            return;
        }
        navigateTab(paneId, tab.id, tab.path, false);
    }

    function goBack(paneId: 'left' | 'right') {
        const tab = getActiveTab(paneId);
        if (tab.historyIndex <= 0) return;
        tab.historyIndex -= 1;
        navigateTab(paneId, tab.id, tab.history[tab.historyIndex], false);
    }

    function goForward(paneId: 'left' | 'right') {
        const tab = getActiveTab(paneId);
        if (tab.historyIndex >= tab.history.length - 1) return;
        tab.historyIndex += 1;
        navigateTab(paneId, tab.id, tab.history[tab.historyIndex], false);
    }

    function goUp(paneId: 'left' | 'right') {
        const tab = getActiveTab(paneId);
        const parent = parentDirPath(tab.path);
        if (!parent) return;
        navigateTab(paneId, tab.id, parent, true);
    }

    function addTab(paneId: 'left' | 'right', path?: string) {
        const pane = explorerState.value.panes[paneId];
        const newTab = makeTab(path || '');
        pane.tabs.push(newTab);
        pane.activeTabId = newTab.id;
        if (path) {
            navigateTab(paneId, newTab.id, path, false);
        }
    }

    function closeTab(paneId: 'left' | 'right', tabId: string) {
        const pane = explorerState.value.panes[paneId];
        if (pane.tabs.length <= 1) return;
        const idx = pane.tabs.findIndex(t => t.id === tabId);
        if (idx === -1) return;
        pane.tabs.splice(idx, 1);
        if (pane.activeTabId === tabId) {
            pane.activeTabId = pane.tabs[Math.max(0, idx - 1)].id;
        }
    }

    function reorderTab(paneId: 'left' | 'right', fromIdx: number, toIdx: number) {
        const pane = explorerState.value.panes[paneId];
        if (fromIdx === toIdx || fromIdx < 0 || toIdx < 0 || fromIdx >= pane.tabs.length || toIdx >= pane.tabs.length) {
            return;
        }
        const [moved] = pane.tabs.splice(fromIdx, 1);
        pane.tabs.splice(toIdx, 0, moved);
    }

    function copySelected(paneId: 'left' | 'right') {
        const tab = getActiveTab(paneId);
        if (!tab.selected.length) return;
        explorerState.value.clipboard = { mode: 'copy', paths: [...tab.selected] };
    }

    function cutSelected(paneId: 'left' | 'right') {
        const tab = getActiveTab(paneId);
        if (!tab.selected.length) return;
        explorerState.value.clipboard = { mode: 'cut', paths: [...tab.selected] };
    }

    function pasteTo(paneId: 'left' | 'right', destDir?: string) {
        const clip = explorerState.value.clipboard;
        if (!clip || !clip.paths.length) return;
        const target = destDir || getActiveTab(paneId).path;
        if (!target) return;
        const action = clip.mode === 'cut' ? 'explorerMove' : 'explorerCopy';
        const prefs = transferState.value.preferences;
        send(action, {
            sources: clip.paths,
            destDir: target,
            conflictPolicy: prefs.conflictPolicy,
            verifyChecksum: prefs.verifyChecksum,
            sanitizeFatNames: prefs.sanitizeFatNames,
            paneId,
        });
        explorerState.value.clipboard = null;
    }

    function moveOrCopyTo(mode: 'copy' | 'move', sources: string[], destDir: string, paneId?: 'left' | 'right') {
        if (!sources.length || !destDir) return;
        const prefs = transferState.value.preferences;
        send(mode === 'move' ? 'explorerMove' : 'explorerCopy', {
            sources,
            destDir,
            conflictPolicy: prefs.conflictPolicy,
            verifyChecksum: prefs.verifyChecksum,
            sanitizeFatNames: prefs.sanitizeFatNames,
            paneId: paneId || explorerState.value.activePaneId,
        });
    }

    function deletePaths(paths: string[], permanent = false, paneId?: 'left' | 'right') {
        if (!paths.length) return;
        send('explorerDelete', {
            paths,
            permanent,
            paneId: paneId || explorerState.value.activePaneId,
        });
    }

    function renamePath(path: string, newName: string, paneId?: 'left' | 'right') {
        if (!path || !newName.trim()) return;
        send('explorerRename', {
            path,
            newName: newName.trim(),
            paneId: paneId || explorerState.value.activePaneId,
        });
    }

    function createDir(parent: string, name: string, paneId?: 'left' | 'right') {
        if (!parent || !name.trim()) return;
        send('explorerMkdir', {
            parent,
            name: name.trim(),
            paneId: paneId || explorerState.value.activePaneId,
        });
    }

    function duplicatePaths(sources: string[], paneId?: 'left' | 'right') {
        if (!sources.length) return;
        const prefs = transferState.value.preferences;
        send('explorerDuplicate', {
            sources,
            conflictPolicy: prefs.conflictPolicy,
            verifyChecksum: prefs.verifyChecksum,
            sanitizeFatNames: prefs.sanitizeFatNames,
            paneId: paneId || explorerState.value.activePaneId,
        });
    }

    function refreshVisiblePanes() {
        (['left', 'right'] as const).forEach((pid) => {
            const pane = explorerState.value.panes[pid];
            const isVisiblePane = pid === 'left' || explorerState.value.dualPane;
            for (const tab of pane.tabs) {
                if (!tab.path) continue;
                if (isVisiblePane && tab.id === pane.activeTabId) {
                    tab.dirty = false;
                    refreshTab(pid, tab.id);
                } else {
                    tab.dirty = true;
                }
            }
        });
        send('externalStorages');
    }

    function revealInOS(path: string) {
        if (!path) return;
        send('explorerReveal', { path });
    }

    function handleExplorerEvent(json: EventOf<'externalStorages' | 'explorerList' | 'explorerOpDone' | 'similarityRoots' | 'similarityRootRelinked' | 'similarityMissingRelocated'>) {
        if (json.action === 'externalStorages' && Array.isArray(json.storages)) {
            explorerState.value.externalStorages = json.storages;
            return;
        }

        if (json.action === 'similarityRoots' || json.action === 'similarityRootRelinked' || json.action === 'similarityMissingRelocated') {
            if (Array.isArray(json.roots)) {
                explorerState.value.libraryRoots = json.roots;
            }
            if (Array.isArray(json.missingSamples)) {
                explorerState.value.missingSamples = json.missingSamples;
            }
            if ((json.action === 'similarityRootRelinked' || json.action === 'similarityMissingRelocated') && (json.updated ?? 0) > 0) {
                Notify.create({
                    message: t('notify.relinked', { count: json.updated }),
                    color: 'primary',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 2400,
                });
            }
            return;
        }

        if (json.action === 'explorerList') {
            const [rawId, seqPart] = String(json.paneId || '').split('#');
            const seq = seqPart ? Number(seqPart) : undefined;
            let tab: ExplorerTab | undefined;
            if (rawId.startsWith('picker:')) {
                tab = explorerState.value.picker;
            } else {
                const [panePart, tabPart] = rawId.split(':');
                const paneId: 'left' | 'right' = panePart === 'right' ? 'right' : 'left';
                const pane = explorerState.value.panes[paneId];
                tab = pane.tabs.find(t => t.id === tabPart) || getActiveTab(paneId);
            }
            if (!tab) return;
            // A slow folder (sleeping drive, network share) answering after the user already
            // navigated elsewhere must not overwrite the newer listing
            if (seq !== undefined && tab.reqSeq !== undefined && seq !== tab.reqSeq) return;
            tab.loading = false;
            if ('error' in json) {
                Notify.create({
                    message: t('notify.explorerError', { error: translateError(json.error) }),
                    color: 'warning',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 3500,
                });
                // Keep showing the last good listing; drop a failed history step
                if (tab.historyIndex > 0 && tab.history[tab.historyIndex] === json.path && tab.path !== json.path) {
                    tab.history.splice(tab.historyIndex, 1);
                    tab.historyIndex -= 1;
                }
                return;
            }
            tab.path = json.path || tab.path;
            tab.title = folderTitle(tab.path);
            // Entries are read-only data: skip deep reactivity (big folders have tens of thousands)
            tab.entries = markRaw(json.entries);
            if (tab.history.length === 0 && tab.path) {
                tab.history = [tab.path];
                tab.historyIndex = 0;
            } else if (tab.historyIndex >= 0 && tab.path && tab.history[tab.historyIndex] !== tab.path) {
                tab.history[tab.historyIndex] = tab.path;
            }
            const rev = explorerState.value.pendingReveal;
            if (rev && !rawId.startsWith('picker:')) {
                const [panePart] = rawId.split(':');
                const paneId: 'left' | 'right' = panePart === 'right' ? 'right' : 'left';
                if (rev.paneId === paneId && tab.entries.some(e => e.path === rev.path)) {
                    tab.selected = [rev.path];
                    explorerState.value.pendingReveal = null;
                    explorerState.value.revealTick += 1;
                }
            }
            return;
        }

        if (json.action === 'explorerOpDone') {
            const op: string = json.op || '';
            const pairs: [string, string][] = Array.isArray(json.pairs) ? json.pairs : [];
            // Deletes run as transfer jobs; their saved-path sync comes with the job batches
            onSavedPathsSync?.(op, pairs, []);

            refreshVisiblePanes();

            const count = pairs.length || (json.createdPath ? 1 : 0);
            if (count > 0) {
                Notify.create({
                    message: t('notify.explorerSynced', { op: (t(`transfer.op.${op}`) !== `transfer.op.${op}` ? t(`transfer.op.${op}`) : op), count }),
                    color: 'primary',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 1800,
                });
            }
        }
    }

    return {
        navigateTab,
        openInActiveTab,
        revealFileInTab,
        refreshTab,
        refreshVisiblePanes,
        goBack,
        goForward,
        goUp,
        navigatePicker,
        pickerGoBack,
        pickerGoUp,
        pickerRefresh,
        addTab,
        closeTab,
        reorderTab,
        copySelected,
        cutSelected,
        pasteTo,
        moveOrCopyTo,
        deletePaths,
        renamePath,
        createDir,
        duplicatePaths,
        revealInOS,
        handleExplorerEvent,
    };
}
