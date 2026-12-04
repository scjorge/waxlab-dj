<template>
    <div class='side-exp column no-wrap' style='min-height: 0; overflow: hidden;'>
        <!-- Nav bar -->
        <div class='side-exp-nav row items-center no-wrap q-px-xs q-py-xs' style='gap: var(--space-1); flex-shrink: 0;'>
            <q-btn flat dense round size='xs' icon='mdi-arrow-left' color='grey-4' :disable='specialView === "none" && tab.historyIndex <= 0' @click='goBack'>
                <q-tooltip>{{ t('exp.back') }}</q-tooltip>
            </q-btn>
            <q-btn flat dense round size='xs' icon='mdi-arrow-up' color='grey-4' :disable='specialView !== "none" || !tab.path || tab.path === "/"' @click='$1t.explorer.goUp("left")'>
                <q-tooltip>{{ t('exp.up') }}</q-tooltip>
            </q-btn>
            <q-btn flat dense round size='xs' icon='mdi-home-outline' :color='!tab.path && specialView === "none" ? "primary" : "grey-4"' @click='goHome'>
                <q-tooltip>{{ t('exp.homePlaces') }}</q-tooltip>
            </q-btn>
            <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-4' :loading='tab.loading || (specialView === "library" && libraryState.loading)' @click='refresh'>
                <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
            </q-btn>
            <span class='col text-caption text-grey-3 ellipsis q-px-xs' style='min-width: 0; font-size: var(--fs-xs);'>
                {{ headerLabel }}
                <q-tooltip v-if='tab.path || specialView !== "none"'>{{ specialView !== "none" ? headerLabel : tab.path }}</q-tooltip>
            </span>
            <q-btn
                flat dense round size='xs'
                :icon='audioOnly ? "mdi-music-note" : "mdi-music-note-off"'
                :color='audioOnly ? "primary" : "grey-5"'
                @click='audioOnly = !audioOnly'
            >
                <q-tooltip>{{ t('exp.toggleAudioOnly') }}</q-tooltip>
            </q-btn>
        </div>

        <!-- Filter input -->
        <div v-if='tab.path || specialView !== "none"' class='q-px-xs q-pb-xs' style='flex-shrink: 0;'>
            <q-input v-model='filter' dense filled clearable :placeholder='t("exp.filterPlaceholder")' class='side-exp-filter'
                @update:model-value='(v: string | number | null) => filter = v == null ? "" : String(v)'>
                <template #prepend><q-icon name='mdi-magnify' size='14px' color='grey-5' /></template>
            </q-input>
        </div>

        <!-- Home / Places -->
        <div v-if='!tab.path && specialView === "none"' class='col side-exp-scroll q-pa-xs'>
            <div class='column no-wrap' style='gap: var(--space-4);'>
                <div>
                    <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.oneTagger') }}</div>
                    <div class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openLibrary'>
                        <q-icon name='mdi-bookshelf' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('nav.library') }}</span>
                    </div>
                    <div class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='specialView = "saved"; filter = ""'>
                        <q-icon name='mdi-bookmark-music' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</span>
                    </div>
                    <div v-if='streamDownloadDir' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(streamDownloadDir)'>
                        <q-icon name='mdi-folder-download' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloadStream') }}</span>
                    </div>
                    <div v-if='editsExportDir' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(editsExportDir)'>
                        <q-icon name='mdi-content-cut' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.edits') }}</span>
                    </div>
                </div>

                <div>
                    <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.quickAccess') }}</div>
                    <div v-if='systemDirs.music' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(systemDirs.music)'>
                        <q-icon name='mdi-folder-music' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.music') }}</span>
                    </div>
                    <div v-if='systemDirs.downloads' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(systemDirs.downloads)'>
                        <q-icon name='mdi-download' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloads') }}</span>
                    </div>
                    <div v-if='systemDirs.documents' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(systemDirs.documents)'>
                        <q-icon name='mdi-file-document-outline' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.documents') }}</span>
                    </div>
                    <div v-if='systemDirs.desktop' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(systemDirs.desktop)'>
                        <q-icon name='mdi-monitor' size='15px' color='primary' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.desktop') }}</span>
                    </div>
                </div>

                <div v-if='explorerState.externalStorages.length > 0'>
                    <div class='row items-center justify-between q-px-xs q-mb-xs'>
                        <span class='text-caption text-grey-6 text-uppercase' style='font-size: var(--fs-2xs);'>{{ t('explorer.externalStorage') }}</span>
                        <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-6' @click='$1t.send("externalStorages")' />
                    </div>
                    <div v-for='drv in explorerState.externalStorages' :key='drv.path' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(drv.path)'>
                        <q-icon name='mdi-harddisk' size='15px' :color='drv.readOnly ? "amber-5" : "primary"' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ drv.name }}</span>
                    </div>
                </div>

                <div v-if='favorites.length > 0'>
                    <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.favorites') }}</div>
                    <div v-for='fav in favorites' :key='fav' class='side-exp-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='openDir(fav)'>
                        <q-icon name='mdi-star' size='15px' color='amber' class='q-mr-xs' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ filenameOf(fav) }}</span>
                        <q-tooltip>{{ fav }}</q-tooltip>
                    </div>
                </div>
            </div>
        </div>

        <!-- Library / Saved Tracks listing -->
        <div v-else-if='specialView !== "none"' class='col relative-position overflow-hidden'>
            <div v-if='specialView === "library" && libraryState.loading && filteredSpecial.length === 0' class='row flex-center q-pa-lg'>
                <q-spinner color='primary' size='24px' />
            </div>
            <div v-else-if='filteredSpecial.length === 0' class='q-pa-md text-center text-caption text-grey-6'>{{ t('exp.empty') }}</div>
            <q-virtual-scroll v-else class='full-height side-exp-scroll' :items='filteredSpecial' :virtual-scroll-item-size='32' v-slot='{ item }'>
                <div :key='item.path' class='side-exp-item side-exp-draggable row items-center no-wrap q-px-xs'
                    @mousedown.left='startDrag(item.path, item.label, $event)'
                    @dblclick='addToPlaylist([item.path])'>
                    <q-btn flat dense round size='xs'
                        :icon='$1t.player.value.path === item.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                        :color='$1t.player.value.path === item.path ? "primary" : "grey-5"'
                        style='flex-shrink: 0;' @click.stop='togglePreview(item.path)' />
                    <span class='col text-caption text-grey-3 ellipsis q-ml-xs' style='min-width: 0;'>
                        {{ item.label }}
                        <q-tooltip>{{ item.path }}</q-tooltip>
                    </span>
                    <q-btn flat dense round size='xs' icon='mdi-plus' color='primary' class='side-exp-add-btn' @click.stop='addToPlaylist([item.path])'>
                        <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                    </q-btn>
                </div>
            </q-virtual-scroll>
        </div>

        <!-- Directory listing -->
        <div v-else class='col relative-position overflow-hidden'>
            <div v-if='tab.loading && entries.length === 0' class='row flex-center q-pa-lg'>
                <q-spinner color='primary' size='24px' />
            </div>
            <div v-else-if='entries.length === 0' class='q-pa-md text-center text-caption text-grey-6'>{{ t('exp.empty') }}</div>
            <q-virtual-scroll v-else class='full-height side-exp-scroll' :items='entries' :virtual-scroll-item-size='30' v-slot='{ item }'>
                <div :key='item.path' class='side-exp-item row items-center no-wrap q-px-xs clickable'
                    :class='{ "side-exp-draggable": item.isAudio }'
                    @mousedown.left='item.isAudio && startDrag(item.path, item.filename, $event)'
                    @click='item.dir && openDir(item.path)'
                    @dblclick='item.isAudio && addToPlaylist([item.path])'>
                    <q-icon v-if='item.dir' name='mdi-folder' color='primary' size='15px' class='q-mx-xs' style='flex-shrink: 0;' />
                    <q-btn v-else-if='item.isAudio' flat dense round size='xs'
                        :icon='$1t.player.value.path === item.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                        :color='$1t.player.value.path === item.path ? "primary" : "grey-5"'
                        style='flex-shrink: 0;' @click.stop='togglePreview(item.path)' />
                    <q-icon v-else name='mdi-file-outline' color='grey-6' size='14px' class='q-mx-xs' style='flex-shrink: 0;' />
                    <span class='col text-caption ellipsis q-ml-xs'
                        :class='item.dir ? "text-grey-2 text-weight-medium" : (item.isAudio ? "text-grey-3" : "text-grey-6")'
                        style='min-width: 0;'>
                        {{ item.filename }}
                        <q-tooltip>{{ item.filename }}</q-tooltip>
                    </span>
                    <q-btn v-if='item.isAudio' flat dense round size='xs' icon='mdi-plus' color='primary' class='side-exp-add-btn' @click.stop='addToPlaylist([item.path])'>
                        <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                    </q-btn>
                </div>
            </q-virtual-scroll>
        </div>

        <!-- Drag ghost -->
        <div v-if='drag.active' class='side-exp-ghost row items-center no-wrap q-px-sm q-py-xs rounded-borders text-caption text-white'
            :style='{ left: `${drag.x + 12}px`, top: `${drag.y + 12}px` }'>
            <q-icon :name='overTarget ? "mdi-playlist-plus" : "mdi-drag"' size='xs' class='q-mr-xs text-primary' />
            {{ drag.name }}
        </div>
    </div>
</template>

<script lang='ts' setup>
import { computed, onMounted, onBeforeUnmount, reactive, ref } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { explorerState, getActiveTab, playlistDrop, PLAYLIST_DROP_TARGET, type ExplorerEntry } from '../scripts/explorer';
import { libraryState, loadLibraryTracks, registerLibraryEvents } from '../scripts/library';

const $1t = get1t();
const { t } = useI18n();

const tab = computed(() => getActiveTab('left'));
const systemDirs = computed(() => $1t.info.value.systemDirs || {});
const streamDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || systemDirs.value.defaultStreamDir || systemDirs.value.downloads || '');
const editsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || systemDirs.value.defaultEditsDir || '');
const favorites = computed<string[]>(() =>
    Array.isArray($1t.settings.value.quickTag.favoriteFolders) ? $1t.settings.value.quickTag.favoriteFolders : []
);
const audioOnly = ref(true);
const filter = ref('');
const specialView = ref<'none' | 'saved' | 'library'>('none');

function filenameOf(p: string): string {
    return p.split(/[/\\]/).filter(Boolean).pop() || p;
}

const headerLabel = computed(() => {
    if (specialView.value === 'library') return t('nav.library');
    if (specialView.value === 'saved') return t('explorer.savedTracks');
    if (!tab.value.path) return t('exp.homePlaces');
    return tab.value.title || filenameOf(tab.value.path);
});

const filteredSpecial = computed<{ path: string; label: string }[]>(() => {
    const q = (filter.value || '').trim().toLowerCase();
    if (specialView.value === 'library') {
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

const entries = computed<ExplorerEntry[]>(() => {
    const q = (filter.value || '').trim().toLowerCase();
    const list = tab.value.entries.filter(entry => {
        if (!entry.dir && audioOnly.value && !entry.isAudio) return false;
        if (q && !entry.filename.toLowerCase().includes(q)) return false;
        return true;
    });
    return [...list].sort((a, b) => {
        if (a.dir !== b.dir) return a.dir ? -1 : 1;
        return a.filename.localeCompare(b.filename, undefined, { sensitivity: 'base' });
    });
});

function openLibrary() {
    specialView.value = 'library';
    filter.value = '';
    if (libraryState.tracks.length === 0 && !libraryState.loading) {
        registerLibraryEvents();
        loadLibraryTracks();
    }
}

function openDir(path?: string) {
    if (!path) return;
    specialView.value = 'none';
    filter.value = '';
    $1t.explorer.openInActiveTab('left', path);
}

function goBack() {
    if (specialView.value !== 'none') {
        specialView.value = 'none';
        filter.value = '';
        return;
    }
    $1t.explorer.goBack('left');
}

function goHome() {
    specialView.value = 'none';
    filter.value = '';
    tab.value.path = '';
    tab.value.title = 'Explorer';
    tab.value.entries = [];
    tab.value.selected = [];
}

function refresh() {
    if (specialView.value === 'library') {
        registerLibraryEvents();
        loadLibraryTracks();
        return;
    }
    if (specialView.value === 'saved') return;
    $1t.explorer.refreshTab('left');
}

function togglePreview(path: string) {
    if ($1t.player.value.path === path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
        return;
    }
    $1t.player.value.loadTrack(path);
    $1t.player.value.play();
}

function addToPlaylist(paths: string[]) {
    playlistDrop.handler?.(paths);
}

// Pointer-based drag into the active playlist (any element with data-drop-playlist)
const drag = reactive({ active: false, x: 0, y: 0, name: '' });
const overTarget = ref(false);

function startDrag(path: string, name: string, e: MouseEvent) {
    const startX = e.clientX;
    const startY = e.clientY;
    let dragging = false;

    const reset = () => {
        drag.active = false;
        overTarget.value = false;
        explorerState.value.dragPayload = null;
        explorerState.value.dropTargetDir = '';
    };
    const cleanup = () => {
        window.removeEventListener('mousemove', onMove, true);
        window.removeEventListener('mouseup', onUp, true);
        window.removeEventListener('keydown', onKey, true);
    };
    const onKey = (ev: KeyboardEvent) => {
        if (ev.key === 'Escape') {
            cleanup();
            reset();
        }
    };
    const onMove = (ev: MouseEvent) => {
        if ((ev.buttons & 1) === 0) {
            onUp(ev);
            return;
        }
        if (!dragging && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
        dragging = true;
        drag.active = true;
        drag.x = ev.clientX;
        drag.y = ev.clientY;
        drag.name = name;
        const over = document.elementsFromPoint(ev.clientX, ev.clientY).some(el => el.hasAttribute('data-drop-playlist'));
        overTarget.value = over;
        explorerState.value.dragPayload = { paneId: 'left', paths: [path] };
        explorerState.value.dropTargetDir = over ? PLAYLIST_DROP_TARGET : '';
    };
    const onUp = (_ev: MouseEvent) => {
        cleanup();
        if (dragging && overTarget.value) addToPlaylist([path]);
        reset();
    };
    window.addEventListener('mousemove', onMove, true);
    window.addEventListener('mouseup', onUp, true);
    window.addEventListener('keydown', onKey, true);
}

onMounted(() => {
    if (explorerState.value.externalStorages.length === 0) $1t.send('externalStorages');
    const tb = getActiveTab('left');
    if (!tb.path && !tb.loading && tb.entries.length === 0) {
        const start = $1t.settings.value.path;
        if (start && !start.startsWith('__')) $1t.explorer.openInActiveTab('left', start);
    }
});

onBeforeUnmount(() => {
    drag.active = false;
});
</script>

<style lang='scss' scoped>
.side-exp {
    background: #141518;
}
.side-exp-nav {
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    background: #121316;
}
.side-exp-filter :deep(.q-field__control) {
    min-height: 28px;
    height: 28px;
    font-size: var(--fs-sm);
}
.side-exp-scroll {
    overflow-y: auto;
    overflow-x: hidden;
    min-height: 0;
    width: 100%;
}
.side-exp-item {
    height: 30px;
    border-radius: var(--radius-sm);
    overflow: hidden;
}
.side-exp-item:hover {
    background: rgba(255, 255, 255, 0.06);
}
.side-exp-draggable {
    cursor: grab;
}
.side-exp-draggable:active {
    cursor: grabbing;
}
.side-exp-add-btn {
    opacity: 0.55;
    flex-shrink: 0;
}
.side-exp-item:hover .side-exp-add-btn {
    opacity: 1;
}
.side-exp-ghost {
    position: fixed;
    z-index: 9999;
    pointer-events: none;
    background: rgba(20, 22, 28, 0.94);
    border: 1px solid rgba(0, 210, 191, 0.55);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.5);
}
</style>
