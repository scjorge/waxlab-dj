// Left panel: resizing, the Tracks / Explorer / Playlists modes, the embedded explorer and playlists,
// and dragging a file from them onto the timeline.
import { computed, nextTick, ref } from 'vue';
import { explorerState, getActiveTab, type ExplorerEntry } from '../../scripts/explorer';
import { libraryState, loadLibraryTracks, registerLibraryEvents } from '../../scripts/library';
import { playlistState, type PlaylistNode, type PlaylistTrackItem } from '../../scripts/playlists';
import { RULER_H, TRACK_H, filenameOf } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditSidebar(d: EditState & EditorLinks) {
    const {
        tracks, activeTrackId, exportFormat, exportFileName, exportDialog, currentProjectName, canvasRef,
        trackScrollRef, scrollY, allClips, $1t, t, rt,
    } = d;

    // Resizable Left Sidebar & Track / Explorer / Playlists Switcher
    const MIN_LEFT_PANEL_W = 200;

    const MAX_LEFT_PANEL_W = 560;

    const DEFAULT_LEFT_PANEL_W = 240;

    const LEFT_PANEL_WIDTH_KEY = 'waxlab_edit_left_panel_width';

    function loadLeftPanelWidth(): number {
        try {
            const raw = localStorage.getItem(LEFT_PANEL_WIDTH_KEY);
            if (raw) {
                const val = Number(raw);
                if (Number.isFinite(val)) {
                    return Math.max(MIN_LEFT_PANEL_W, Math.min(MAX_LEFT_PANEL_W, Math.round(val)));
                }
            }
        } catch { /* not available: keep the default */ }
        return DEFAULT_LEFT_PANEL_W;
    }

    const leftPanelWidth = ref<number>(loadLeftPanelWidth());

    const resizingLeftPanel = ref(false);

    const leftPanelMode = ref<'tracks' | 'explorer' | 'playlists'>('tracks');

    function formatTrackDisplayName(name: string): string {
        const maxChars = Math.max(8, Math.floor((leftPanelWidth.value - 126) / 7.5));
        if (name.length <= maxChars) return name;
        return `${name.slice(0, Math.max(1, maxChars - 1)).trimEnd()}…`;
    }

    function startLeftPanelResize(e: MouseEvent) {
        if (e.button !== 0) return;
        rt.leftResizeCleanup?.();
        const startX = e.clientX;
        const startW = leftPanelWidth.value;
        resizingLeftPanel.value = true;
        document.body.style.cursor = 'col-resize';

        const onMove = (ev: MouseEvent) => {
            const nextW = Math.max(MIN_LEFT_PANEL_W, Math.min(MAX_LEFT_PANEL_W, Math.round(startW + (ev.clientX - startX))));
            if (nextW !== leftPanelWidth.value) {
                leftPanelWidth.value = nextW;
                requestAnimationFrame(() => d.draw());
            }
        };
        const cleanup = () => {
            window.removeEventListener('mousemove', onMove, true);
            window.removeEventListener('mouseup', onUp, true);
            window.removeEventListener('blur', onUp);
            resizingLeftPanel.value = false;
            document.body.style.cursor = '';
            rt.leftResizeCleanup = null;
        };
        const onUp = () => {
            cleanup();
            try {
                localStorage.setItem(LEFT_PANEL_WIDTH_KEY, String(leftPanelWidth.value));
            } catch { /* not available: keep the default */ }
            d.draw();
        };
        rt.leftResizeCleanup = cleanup;
        window.addEventListener('mousemove', onMove, true);
        window.addEventListener('mouseup', onUp, true);
        window.addEventListener('blur', onUp);
    }

    function resetLeftPanelWidth() {
        leftPanelWidth.value = DEFAULT_LEFT_PANEL_W;
        try {
            localStorage.setItem(LEFT_PANEL_WIDTH_KEY, String(DEFAULT_LEFT_PANEL_W));
        } catch { /* not available: keep the default */ }
        nextTick(() => d.draw());
    }

    function setLeftPanelMode(mode: 'tracks' | 'explorer' | 'playlists') {
        leftPanelMode.value = mode;
        if (mode === 'tracks') {
            nextTick(() => {
                if (trackScrollRef.value) {
                    trackScrollRef.value.scrollTop = scrollY.value;
                }
                d.draw();
            });
            return;
        }
        if (mode === 'explorer') {
            if (explorerState.value.externalStorages.length === 0) {
                $1t.send('externalStorages');
            }
            d.draw();
            return;
        }
        if (playlistState.value.nodes.length === 0) {
            $1t.playlists.loadTree();
        }
        d.draw();
    }

    
    function togglePreviewTrack(path: string) {
        if ($1t.player.value.path === path) {
            if ($1t.player.value.playing) $1t.player.value.pause();
            else $1t.player.value.play();
            return;
        }
        $1t.player.value.loadTrack(path);
        $1t.player.value.play();
    }

    // Embedded Explorer state
    const editExpTab = computed(() => getActiveTab('left'));

    const editSystemDirs = computed(() => $1t.info.value.systemDirs || {});

    const editStreamDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || editSystemDirs.value.defaultStreamDir || editSystemDirs.value.downloads || '');

    const editEditsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || editSystemDirs.value.defaultEditsDir || '');

    const resolvedEditsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || editSystemDirs.value.defaultEditsDir || '~/Music/waxlab/edits');

    const exportExt = computed(() => {
        const f = exportFormat.value;
        if (f.startsWith('mp3')) return 'mp3';
        if (f.startsWith('m4a')) return 'm4a';
        return f || 'wav';
    });

    const exportDestinationPreview = computed(() => {
        const base = resolvedEditsExportDir.value.replace(/[/\\]+$/, '');
        const name = (exportFileName.value || 'mixdown').trim() || 'mixdown';
        return `${base}/${name}.${exportExt.value}`;
    });

    function openExportDialog() {
        if (!exportFileName.value.trim()) {
            const firstClip = allClips.value[0];
            const clipStem = firstClip?.name
                ? firstClip.name.replace(/\.[^.]+$/, '')
                : '';
            exportFileName.value = currentProjectName.value.trim() || clipStem || 'mixdown';
        }
        exportDialog.value = true;
    }

    const editExpFavorites = computed<string[]>(() =>
        Array.isArray($1t.settings.value.quickTag.favoriteFolders) ? $1t.settings.value.quickTag.favoriteFolders : []
    );

    const editExpAudioOnly = ref(true);

    const editExpFilter = ref('');

    const editExpSpecialView = ref<'none' | 'saved' | 'library'>('none');

    const editExpHeaderLabel = computed(() => {
        if (editExpSpecialView.value === 'library') return t('nav.library');
        if (editExpSpecialView.value === 'saved') return t('explorer.savedTracks');
        if (!editExpTab.value.path) return t('exp.homePlaces');
        return editExpTab.value.title || filenameOf(editExpTab.value.path);
    });

    const editExpFilteredSpecialTracks = computed<{ path: string; label: string }[]>(() => {
        const q = editExpFilter.value.trim().toLowerCase();
        if (editExpSpecialView.value === 'library') {
            return libraryState.tracks
                .filter(item => {
                    if (!item.available) return false;
                    if (!q) return true;
                    return (
                        item.title.toLowerCase().includes(q) ||
                        item.artist.toLowerCase().includes(q) ||
                        item.filename.toLowerCase().includes(q) ||
                        item.path.toLowerCase().includes(q)
                    );
                })
                .map(item => ({
                    path: item.path,
                    label: item.artist && item.title ? `${item.artist} - ${item.title}` : filenameOf(item.path),
                }));
        }
        const list: string[] = Array.isArray($1t.settings.value.savedTracks) ? $1t.settings.value.savedTracks : [];
        const filtered = q ? list.filter(p => filenameOf(p).toLowerCase().includes(q) || p.toLowerCase().includes(q)) : list;
        return filtered.map(p => ({ path: p, label: filenameOf(p) }));
    });

    const editExpEntries = computed<ExplorerEntry[]>(() => {
        const q = editExpFilter.value.trim().toLowerCase();
        const list = editExpTab.value.entries.filter(entry => {
            if (!entry.dir && editExpAudioOnly.value && !entry.isAudio) return false;
            if (q && !entry.filename.toLowerCase().includes(q)) return false;
            return true;
        });
        return [...list].sort((a, b) => {
            if (a.dir !== b.dir) return a.dir ? -1 : 1;
            return a.filename.localeCompare(b.filename, undefined, { sensitivity: 'base' });
        });
    });

    function editExpOpenLibrary() {
        editExpSpecialView.value = 'library';
        editExpFilter.value = '';
        if (libraryState.tracks.length === 0 && !libraryState.loading) {
            registerLibraryEvents();
            loadLibraryTracks();
        }
    }

    function editExpOpenDir(path?: string) {
        if (!path) return;
        editExpSpecialView.value = 'none';
        editExpFilter.value = '';
        $1t.explorer.openInActiveTab('left', path);
    }

    function editExpGoBack() {
        if (editExpSpecialView.value !== 'none') {
            editExpSpecialView.value = 'none';
            editExpFilter.value = '';
            return;
        }
        $1t.explorer.goBack('left');
    }

    function editExpGoHome() {
        editExpSpecialView.value = 'none';
        editExpFilter.value = '';
        editExpTab.value.path = '';
        editExpTab.value.title = 'Explorer';
        editExpTab.value.entries = [];
        editExpTab.value.selected = [];
    }

    function editExpRefresh() {
        if (editExpSpecialView.value === 'library') {
            registerLibraryEvents();
            loadLibraryTracks();
            return;
        }
        if (editExpSpecialView.value === 'saved') return;
        $1t.explorer.refreshTab('left');
    }

    // Embedded Playlists state
    const editPlTreeCollapsed = ref(false);

    const editPlExpandedFolders = ref<Record<string, boolean>>({});

    const editPlFilter = ref('');

    const editPlFlatTree = computed(() => {
        const byParent = new Map<string, PlaylistNode[]>();
        for (const node of playlistState.value.nodes) {
            const key = node.parentId || '';
            if (!byParent.has(key)) byParent.set(key, []);
            byParent.get(key)!.push(node);
        }
        for (const arr of byParent.values()) {
            arr.sort((a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name));
        }
        const result: Array<{ node: PlaylistNode; depth: number }> = [];
        const visit = (parentId: string, depth: number) => {
            const children = byParent.get(parentId) || [];
            for (const node of children) {
                result.push({ node, depth });
                if (node.kind === 'folder' && editPlExpandedFolders.value[node.nodeId] !== false) {
                    visit(node.nodeId, depth + 1);
                }
            }
        };
        visit('', 0);
        return result;
    });

    const editPlSelectedNode = computed<PlaylistNode | null>(() => {
        if (!playlistState.value.selectedNodeId) return null;
        return playlistState.value.nodes.find(n => n.nodeId === playlistState.value.selectedNodeId) || null;
    });

    const editPlFilteredTracks = computed<PlaylistTrackItem[]>(() => {
        const q = editPlFilter.value.trim().toLowerCase();
        const list = playlistState.value.tracks;
        if (!q) return list;
        return list.filter(tr =>
            (tr.title && tr.title.toLowerCase().includes(q)) ||
            (tr.artist && tr.artist.toLowerCase().includes(q)) ||
            (tr.genre && tr.genre.toLowerCase().includes(q)) ||
            (tr.key && tr.key.toLowerCase().includes(q)) ||
            tr.filename.toLowerCase().includes(q)
        );
    });

    function onSelectEditPlaylistNode(node: PlaylistNode) {
        if (node.kind === 'folder') {
            const cur = editPlExpandedFolders.value[node.nodeId] !== false;
            editPlExpandedFolders.value[node.nodeId] = !cur;
            return;
        }
        $1t.playlists.selectNode(node.nodeId);
    }

    // External Track Drag-and-Drop onto Edit Timeline
    const externalDrag = ref<{
        active: boolean;
        path: string;
        name: string;
        clientX: number;
        clientY: number;
        overCanvas: boolean;
        targetTrackIdx: number;
        targetSec: number;
    } | null>(null);

    function startExternalTrackDrag(path: string, name: string, e: MouseEvent) {
        if (e.button !== 0) return;
        const targetEl = e.target as HTMLElement | null;
        if (targetEl?.closest('button, .q-btn, input')) return;

        rt.externalDragCleanup?.();
        const startX = e.clientX;
        const startY = e.clientY;
        let dragging = false;
        let finished = false;

        const cleanup = () => {
            window.removeEventListener('mousemove', onMove, true);
            window.removeEventListener('mouseup', onUp, true);
            window.removeEventListener('pointerup', onUp, true);
            window.removeEventListener('keydown', onEsc, true);
            window.removeEventListener('blur', onCancel);
            rt.externalDragCleanup = null;
        };

        const onCancel = () => {
            if (finished) return;
            finished = true;
            cleanup();
            if (externalDrag.value) {
                externalDrag.value = null;
                d.draw();
            }
        };

        const onEsc = (ev: KeyboardEvent) => {
            if (ev.key === 'Escape') {
                ev.preventDefault();
                ev.stopPropagation();
                onCancel();
            }
        };

        const onMove = (ev: MouseEvent) => {
            if (finished) return;
            if ((ev.buttons & 1) === 0) {
                onUp();
                return;
            }
            if (!dragging && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) {
                return;
            }
            dragging = true;

            let overCanvas = false;
            let targetTrackIdx = Math.max(0, tracks.value.findIndex(tr => tr.id === activeTrackId.value));
            let targetSec = 0;

            const rect = canvasRef.value?.getBoundingClientRect();
            if (
                rect &&
                ev.clientX >= rect.left &&
                ev.clientX <= rect.right &&
                ev.clientY >= rect.top &&
                ev.clientY <= rect.bottom
            ) {
                overCanvas = true;
                const x = ev.clientX - rect.left;
                const y = ev.clientY - rect.top;
                const w = Math.max(1, rect.width);
                targetSec = Math.max(0, d.snap(d.secFromX(x, w)));
                const rawIdx = Math.floor((Math.max(RULER_H, y) - RULER_H + scrollY.value) / TRACK_H);
                targetTrackIdx = Math.max(0, Math.min(tracks.value.length, rawIdx));
            }

            externalDrag.value = {
                active: true,
                path,
                name,
                clientX: ev.clientX,
                clientY: ev.clientY,
                overCanvas,
                targetTrackIdx,
                targetSec,
            };
            if (overCanvas) d.draw();
        };

        const onUp = () => {
            if (finished) return;
            finished = true;
            cleanup();

            const state = externalDrag.value;
            externalDrag.value = null;
            if (dragging && state?.overCanvas) {
                if (state.targetTrackIdx >= tracks.value.length) {
                    d.addTrack();
                    d.addClipFromPath(activeTrackId.value, state.path, state.targetSec);
                } else {
                    const tr = tracks.value[state.targetTrackIdx];
                    if (tr) {
                        activeTrackId.value = tr.id;
                        d.addClipFromPath(tr.id, state.path, state.targetSec);
                    }
                }
            }
            d.draw();
        };

        rt.externalDragCleanup = cleanup;
        window.addEventListener('mousemove', onMove, true);
        window.addEventListener('mouseup', onUp, true);
        window.addEventListener('pointerup', onUp, true);
        window.addEventListener('keydown', onEsc, true);
        window.addEventListener('blur', onCancel);
    }

    return {
        MIN_LEFT_PANEL_W, MAX_LEFT_PANEL_W, DEFAULT_LEFT_PANEL_W, LEFT_PANEL_WIDTH_KEY, loadLeftPanelWidth,
        leftPanelWidth, resizingLeftPanel, leftPanelMode, formatTrackDisplayName, startLeftPanelResize,
        resetLeftPanelWidth, setLeftPanelMode, filenameOf, togglePreviewTrack, editExpTab, editSystemDirs,
        editStreamDownloadDir, editEditsExportDir, resolvedEditsExportDir, exportExt,
        exportDestinationPreview, openExportDialog, editExpFavorites, editExpAudioOnly, editExpFilter,
        editExpSpecialView, editExpHeaderLabel, editExpFilteredSpecialTracks, editExpEntries,
        editExpOpenLibrary, editExpOpenDir, editExpGoBack, editExpGoHome, editExpRefresh,
        editPlTreeCollapsed, editPlExpandedFolders, editPlFilter, editPlFlatTree, editPlSelectedNode,
        editPlFilteredTracks, onSelectEditPlaylistNode, externalDrag, startExternalTrackDrag,
    };
}
export type EditSidebar = ReturnType<typeof createEditSidebar>;
