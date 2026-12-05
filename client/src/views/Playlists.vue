<template>
<div class="playlists-page row no-wrap full-width" :class="{ 'pl-kbd-nav': keyboardNavActive }" :style="{ height: playlistsHeight }">
    <!-- Left Sidebar: Reusable Folders, Playlists & Smart Playlists Tree (resizable) -->
    <div
        class="playlists-sidebar column bg-darker"
        :class="{ 'playlists-sidebar-focused': focusArea === 'sidebar' }"
        :style="{ width: sidebarWidth + 'px' }"
        @mousedown="focusArea = 'sidebar'"
    >
        <div class="pl-side-tabs row items-center no-wrap q-px-xs" style="gap: var(--space-1);">
            <button type="button" class="pl-side-tab col row items-center justify-center no-wrap"
                :class="{ 'pl-side-tab-active': isSidebarTab('playlists') }" @click="setSidebarTab('playlists')">
                <q-icon name="mdi-playlist-music-outline" size="13px" />
                <span class="ellipsis q-ml-xs">{{ t('nav.playlists') }}</span>
            </button>
            <button type="button" class="pl-side-tab col row items-center justify-center no-wrap"
                :class="{ 'pl-side-tab-active': isSidebarTab('explorer') }" @click="setSidebarTab('explorer')">
                <q-icon name="mdi-folder-outline" size="13px" />
                <span class="ellipsis q-ml-xs">{{ t('nav.explorer') }}</span>
            </button>
        </div>
        <SideExplorer v-if="sidebarTab === 'explorer'" class="col" />
        <PlaylistTreePanel
            v-show="sidebarTab === 'playlists'"
            ref="treePanelRef"
            class="col"
            :external-drop-node-id="trackDrag.overTreeNodeId"
            :focused="focusArea === 'sidebar'"
            :kbd-nav="keyboardNavActive"
            @select-node="onTreeNodeSelect"
        >
            <template #title><span style="display: none;"></span></template>
        </PlaylistTreePanel>
        <div class="pl-sidebar-resizer" @mousedown.stop.prevent="startSidebarResize"></div>
    </div>

    <!-- Main Content: Selected Playlist Tracks -->
    <div
        class="col column playlists-main"
        :class="{ 'pl-drop-active': explorerDropActive }"
        :data-drop-playlist="selectedNode && selectedNode.kind === 'playlist' ? '1' : undefined"
        @mousedown="focusArea = 'tracks'"
    >
        <div v-if="!selectedNode" class="col column flex-center text-grey-6 q-pa-xl">
            <q-icon name="mdi-playlist-music-outline" size="64px" class="q-mb-md text-grey-7" />
            <div class="text-h6 text-grey-5">{{ t('playlists.selectPrompt') }}</div>
            <div class="text-caption q-mt-xs">{{ t('playlists.selectHint') }}</div>
        </div>

        <template v-else>
            <PlaylistToolbar />
            <PlaylistSelectionBars />

            <!-- Folder summary -->
            <div v-if="selectedNode.kind === 'folder'" class="col column flex-center text-grey-5">
                <q-icon name="mdi-folder-music-outline" size="56px" class="q-mb-sm text-grey-6" />
                <div class="text-subtitle1">{{ selectedNode.name }}</div>
                <div class="row q-gutter-sm q-mt-md">
                    <q-btn outline no-caps color="primary" icon="mdi-playlist-plus" :label="t('playlists.newPlaylist')" @click="treePanelRef?.openCreateDialog('playlist', selectedNode.nodeId)" />
                    <q-btn outline no-caps color="amber-5" icon="mdi-auto-fix" :label="t('playlists.newSmart')" @click="treePanelRef?.openCreateDialog('smart', selectedNode.nodeId)" />
                </div>
            </div>

            <PlaylistTrackTable v-else />
        </template>
    </div>

    <SimilarTracksDialog v-model="similarDialog.open" :track-path="similarDialog.path" />

    <SpectrogramDialog ref="spectrogramRef" default-scale="log" />

    <div
        v-if="trackDrag.active"
        class="pl-drag-ghost row items-center q-px-sm q-py-xs rounded-borders text-caption text-white"
        :style="{ left: `${trackDrag.x + 12}px`, top: `${trackDrag.y + 12}px` }"
    >
        <q-icon name="mdi-drag" size="xs" class="q-mr-xs text-primary" />
        {{ trackDrag.name }}
    </div>
</div>
</template>
<script lang="ts" setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { playbackScope, playbackOpt } from '../scripts/playbackOptions';
import { explorerState, playlistDrop, PLAYLIST_DROP_TARGET } from '../scripts/explorer';
import { useServerEvent } from '../scripts/events';
import { analyzedPaths, loadAnalyzedPaths, registerLibraryEvents } from '../scripts/library';
import SideExplorer from '../components/SideExplorer.vue';
import PlaylistTreePanel from '../components/PlaylistTreePanel.vue';
import SimilarTracksDialog from '../components/SimilarTracksDialog.vue';
import SpectrogramDialog from '../components/SpectrogramDialog.vue';
import PlaylistToolbar from '../components/playlists/PlaylistToolbar.vue';
import PlaylistSelectionBars from '../components/playlists/PlaylistSelectionBars.vue';
import PlaylistTrackTable from '../components/playlists/PlaylistTrackTable.vue';
import { providePlaylistsView } from '../components/playlists/context';
import { usePlaylistKeys } from '../components/playlists/usePlaylistKeys';

const view = providePlaylistsView();
const {
    $1t, t, treePanelRef, spectrogramRef, similarDialog, sidebarTab, setSidebarTab, selectedNode, trackDrag,
    focusArea, keyboardNavActive, onTreeNodeSelect,
} = view;
const onKeyDown = usePlaylistKeys(view);

const isSidebarTab = (tab: string) => sidebarTab.value === tab;
const explorerDropActive = computed(() =>
    !!explorerState.value.dragPayload && explorerState.value.dropTargetDir === PLAYLIST_DROP_TARGET,
);
const AUDIO_EXT = /\.(mp3|flac|wav|aiff?|m4a|aac|ogg|opus|wma|alac|mp4)$/i;

/** Files dragged from the side explorer go into the open playlist */
function onExplorerDrop(paths: string[]) {
    const node = selectedNode.value;
    if (!node || node.kind !== 'playlist') return;
    const files = paths.filter(p => AUDIO_EXT.test(p));
    if (files.length) $1t.playlists.addTracks(node.nodeId, files);
}

// ---- Layout: resizable sidebar, page fills the window between header and player ----
const SIDEBAR_KEY = 'waxlab_pl_sidebar_width';
const sidebarWidth = ref<number>(loadSidebarWidth());
function loadSidebarWidth(): number {
    try {
        const raw = Number(localStorage.getItem(SIDEBAR_KEY));
        if (raw) return Math.max(200, Math.min(520, raw));
    } catch { /* storage unavailable */ }
    return 280;
}
function startSidebarResize(e: MouseEvent) {
    const startX = e.clientX;
    const startW = sidebarWidth.value;
    const onMove = (ev: MouseEvent) => {
        sidebarWidth.value = Math.max(200, Math.min(520, startW + (ev.clientX - startX)));
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        try { localStorage.setItem(SIDEBAR_KEY, String(sidebarWidth.value)); } catch { /* storage unavailable */ }
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const playlistsHeight = ref('calc(100vh - 210px)');
let layoutResizeObserver: ResizeObserver | null = null;
function updatePlaylistsHeight() {
    const headerH = document.querySelector('.q-header')?.getBoundingClientRect().height ?? 66;
    const footerH = document.querySelector('.q-footer')?.getBoundingClientRect().height ?? 0;
    playlistsHeight.value = `${Math.max(320, Math.floor(window.innerHeight - headerH - footerH))}px`;
}

// The keyboard look (no hover highlight) ends when the mouse really moves
let lastMouseX = -1;
let lastMouseY = -1;
function onWindowMouseMove(ev: MouseEvent) {
    const moved = lastMouseX < 0 || Math.hypot(ev.clientX - lastMouseX, ev.clientY - lastMouseY) > 4;
    if (!keyboardNavActive.value || moved) {
        keyboardNavActive.value = false;
        lastMouseX = ev.clientX;
        lastMouseY = ev.clientY;
    }
}

useServerEvent('similarityTrackScores', (json) => view.receiveSimilarityScores(json.data, json.ok));

onMounted(() => {
    if (analyzedPaths.size === 0) {
        registerLibraryEvents();
        loadAnalyzedPaths();
    }
    playbackScope.value = 'playlist';
    playlistDrop.handler = onExplorerDrop;
    updatePlaylistsHeight();
    layoutResizeObserver = new ResizeObserver(updatePlaylistsHeight);
    const header = document.querySelector('.q-header');
    const footer = document.querySelector('.q-footer');
    if (header) layoutResizeObserver.observe(header);
    if (footer) layoutResizeObserver.observe(footer);
    window.addEventListener('resize', updatePlaylistsHeight);
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('mousemove', onWindowMouseMove);
    $1t.onPlayerTrackEnded = () => view.playNextInList(playbackOpt($1t.settings.value, 'autoPlayNext'));
});

onUnmounted(() => {
    view.dispose();
    playbackScope.value = 'library';
    playlistDrop.handler = null;
    $1t.onPlayerTrackEnded = null;
    layoutResizeObserver?.disconnect();
    layoutResizeObserver = null;
    window.removeEventListener('resize', updatePlaylistsHeight);
    window.removeEventListener('keydown', onKeyDown, true);
    window.removeEventListener('mousemove', onWindowMouseMove);
});
</script>

<style scoped src='./Playlists.css'></style>
