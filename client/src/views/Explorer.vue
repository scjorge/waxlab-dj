<template>
    <div class='exp-root row no-wrap q-pa-sm q-gutter-x-sm' :style='{ height: expRootHeight }'>
        <!-- Left Sidebar: Quick Access, External Drives (with capacity/FS badges), WaxLab DJ -->
        <div
            class='exp-sidebar column no-wrap'
            :class='sidebarCollapsed ? "exp-sidebar-collapsed q-py-sm items-center" : "q-pa-sm"'
        >
            <template v-if='sidebarCollapsed'>
                <q-btn flat dense round size='sm' icon='mdi-chevron-right' color='primary' @click='toggleSidebar'>
                    <q-tooltip>{{ t('nav.explorer') }}</q-tooltip>
                </q-btn>
                <q-btn
                    flat
                    dense
                    round
                    size='sm'
                    :icon='explorerState.dualPane ? "mdi-view-split-vertical" : "mdi-dock-left"'
                    :color='explorerState.dualPane ? "primary" : "grey-4"'
                    @click='toggleDualPane'
                >
                    <q-tooltip>{{ t('exp.dualPaneTip') }}</q-tooltip>
                </q-btn>

                <div class='col full-width overflow-auto column items-center no-wrap exp-collapsed-scroll'>
                    <!-- WaxLab DJ -->
                    <q-separator dark class='q-my-xs' style='width: 22px;' />
                    <q-btn flat dense round size='sm' icon='mdi-bookshelf' color='grey-4' @click='openLibraryInQuickTag()'>
                        <q-tooltip>{{ t('nav.library') }}</q-tooltip>
                    </q-btn>
                    <q-btn flat dense round size='sm' icon='mdi-bookmark-music' color='grey-4' @click='openSavedTracksInQuickTag()'>
                        <q-tooltip>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</q-tooltip>
                    </q-btn>
                    <q-btn v-if='oneTaggerDownloadDir' flat dense round size='sm' icon='mdi-folder-download' color='grey-4' @click='openInFocusedPane(oneTaggerDownloadDir)'>
                        <q-tooltip>{{ t('explorer.downloadStream') }}</q-tooltip>
                    </q-btn>
                    <q-btn v-if='editsExportDir' flat dense round size='sm' icon='mdi-content-cut' color='grey-4' @click='openInFocusedPane(editsExportDir)'>
                        <q-tooltip>{{ t('explorer.edits') }}</q-tooltip>
                    </q-btn>

                    <!-- Quick Access -->
                    <q-separator dark class='q-my-xs' style='width: 22px;' />
                    <q-btn flat dense round size='sm' icon='mdi-folder-music' color='grey-4' @click='openInFocusedPane(systemDirs.music || undefined)'>
                        <q-tooltip>{{ t('explorer.music') }}</q-tooltip>
                    </q-btn>
                    <q-btn v-if='systemDirs.downloads' flat dense round size='sm' icon='mdi-download' color='grey-4' @click='openInFocusedPane(systemDirs.downloads)'>
                        <q-tooltip>{{ t('explorer.downloads') }}</q-tooltip>
                    </q-btn>
                    <q-btn v-if='systemDirs.documents' flat dense round size='sm' icon='mdi-file-document-outline' color='grey-4' @click='openInFocusedPane(systemDirs.documents)'>
                        <q-tooltip>{{ t('explorer.documents') }}</q-tooltip>
                    </q-btn>
                    <q-btn v-if='systemDirs.desktop' flat dense round size='sm' icon='mdi-monitor' color='grey-4' @click='openInFocusedPane(systemDirs.desktop)'>
                        <q-tooltip>{{ t('explorer.desktop') }}</q-tooltip>
                    </q-btn>

                    <!-- External Storage -->
                    <q-separator dark class='q-my-xs' style='width: 22px;' />
                    <q-btn
                        v-for='drv in explorerState.externalStorages'
                        :key='drv.path'
                        flat
                        dense
                        round
                        size='sm'
                        icon='mdi-harddisk'
                        :color='drv.readOnly ? "amber-5" : "primary"'
                        @click='openInFocusedPane(drv.path)'
                    >
                        <q-tooltip>{{ drv.name }}{{ drv.fsType ? ` (${drv.fsType}${drv.readOnly ? ' · RO' : ''})` : '' }}</q-tooltip>
                    </q-btn>
                    <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-6' @click='$1t.send("externalStorages")'>
                        <q-tooltip>{{ t('explorer.refreshStorages') }}</q-tooltip>
                    </q-btn>

                    <!-- Favorites -->
                    <q-separator dark class='q-my-xs' style='width: 22px;' />
                    <q-btn
                        v-if='focusedPath'
                        flat
                        dense
                        round
                        size='sm'
                        :icon='isFavorite(focusedPath) ? "mdi-star" : "mdi-star-outline"'
                        :color='isFavorite(focusedPath) ? "amber" : "grey-5"'
                        @click='toggleFavorite(focusedPath)'
                    >
                        <q-tooltip>{{ isFavorite(focusedPath) ? t('explorer.removeFav') : t('explorer.addFav') }}</q-tooltip>
                    </q-btn>
                    <q-btn
                        v-for='fav in favorites'
                        :key='fav'
                        flat
                        dense
                        round
                        size='sm'
                        icon='mdi-star'
                        color='amber'
                        @click='openInFocusedPane(fav)'
                    >
                        <q-tooltip>{{ folderName(fav) }}</q-tooltip>
                    </q-btn>
                </div>
            </template>

            <template v-else>
            <div class='row items-center justify-between q-mb-sm' style='flex-shrink: 0;'>
                <span class='text-caption text-weight-bold text-primary text-uppercase'>{{ t('nav.explorer') }}</span>
                <div class='row items-center no-wrap q-gutter-x-xs'>
                    <q-btn
                        flat
                        dense
                        no-caps
                        size='xs'
                        :icon='explorerState.dualPane ? "mdi-view-split-vertical" : "mdi-dock-left"'
                        :color='explorerState.dualPane ? "primary" : "grey-4"'
                        :label='t("exp.dualPane")'
                        @click='toggleDualPane'
                    >
                        <q-tooltip>{{ t('exp.dualPaneTip') }}</q-tooltip>
                    </q-btn>
                    <q-btn flat dense round size='xs' icon='mdi-chevron-left' color='grey-5' @click='toggleSidebar'>
                        <q-tooltip>{{ t('exp.compact') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>

            <div class='col overflow-auto q-pr-xs' style='min-height: 0;'>
                <div class='column no-wrap' style='gap: var(--space-5);'>
                <!-- WaxLab DJ -->
                <div>
                    <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.oneTagger') }}</div>
                    <div
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openLibraryInQuickTag()'
                    >
                        <q-icon name='mdi-bookshelf' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('nav.library') }}</span>
                    </div>
                    <div
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openSavedTracksInQuickTag()'
                    >
                        <q-icon name='mdi-bookmark-music' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</span>
                    </div>
                    <div
                        v-if='oneTaggerDownloadDir'
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openInFocusedPane(oneTaggerDownloadDir)'
                    >
                        <q-icon name='mdi-folder-download' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.downloadStream') }}</span>
                        <q-tooltip>{{ oneTaggerDownloadDir }}</q-tooltip>
                    </div>
                    <div
                        v-if='editsExportDir'
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openInFocusedPane(editsExportDir)'
                    >
                        <q-icon name='mdi-content-cut' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.edits') }}</span>
                        <q-tooltip>{{ editsExportDir }}</q-tooltip>
                    </div>
                </div>

                <!-- Quick Access -->
                <div>
                    <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.quickAccess') }}</div>
                    <div
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openInFocusedPane(systemDirs.music || undefined)'
                    >
                        <q-icon name='mdi-folder-music' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.music') }}</span>
                        <q-tooltip>{{ systemDirs.music || t('explorer.musicTooltip') }}</q-tooltip>
                    </div>
                    <div
                        v-if='systemDirs.downloads'
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openInFocusedPane(systemDirs.downloads)'
                    >
                        <q-icon name='mdi-download' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.downloads') }}</span>
                        <q-tooltip>{{ systemDirs.downloads }}</q-tooltip>
                    </div>
                    <div
                        v-if='systemDirs.documents'
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openInFocusedPane(systemDirs.documents)'
                    >
                        <q-icon name='mdi-file-document-outline' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.documents') }}</span>
                        <q-tooltip>{{ systemDirs.documents }}</q-tooltip>
                    </div>
                    <div
                        v-if='systemDirs.desktop'
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openInFocusedPane(systemDirs.desktop)'
                    >
                        <q-icon name='mdi-monitor' size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.desktop') }}</span>
                        <q-tooltip>{{ systemDirs.desktop }}</q-tooltip>
                    </div>
                </div>

                <!-- External Storage -->
                <div>
                    <div class='row items-center q-gutter-x-xs q-mb-xs'>
                        <span class='text-caption text-grey-6 text-uppercase'>{{ t('explorer.externalStorage') }}</span>
                        <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-5' @click='$1t.send("externalStorages")' />
                    </div>
                    <div v-if='explorerState.externalStorages.length === 0' class='text-caption text-grey-7 q-px-xs'>
                        {{ t('explorer.externalEmpty') }}
                    </div>
                    <div
                        v-for='drv in explorerState.externalStorages'
                        :key='drv.path'
                        class='exp-drive-card clickable q-pa-xs rounded-borders q-mb-xs'
                        @click='openInFocusedPane(drv.path)'
                    >
                        <div class='row items-center no-wrap justify-between'>
                            <div class='row items-center no-wrap ellipsis'>
                                <q-icon name='mdi-harddisk' size='16px' color='primary' class='q-mr-xs' />
                                <span class='text-caption text-grey-2 text-weight-medium ellipsis'>{{ drv.name }}</span>
                            </div>
                            <q-badge
                                v-if='drv.fsType'
                                dense
                                :color='drv.readOnly ? "amber-9" : "grey-8"'
                                :text-color='drv.readOnly ? "white" : "grey-3"'
                                class='q-ml-xs'
                                style='font-size: var(--fs-2xs);'
                            >
                                {{ drv.fsType }}{{ drv.readOnly ? ' · RO' : '' }}
                            </q-badge>
                        </div>
                        <div v-if='drv.totalBytes' class='q-mt-xs'>
                            <q-linear-progress
                                :value='(drv.totalBytes - (drv.freeBytes || 0)) / drv.totalBytes'
                                :color='drv.readOnly ? "amber-5" : "primary"'
                                track-color='grey-9'
                                size='5px'
                                rounded
                            />
                            <div class='text-grey-3 monospace q-mt-xs' style='font-size: var(--fs-sm);'>
                                <span class='text-weight-bold text-white'>{{ formatBytes(drv.freeBytes) }}</span> {{ t('exp.freeOf') }} {{ formatBytes(drv.totalBytes) }}
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Favorites (shared with Quick Tag) -->
                <div>
                    <div class='row items-center justify-between q-mb-xs'>
                        <span class='text-caption text-grey-6 text-uppercase'>{{ t('explorer.favorites') }}</span>
                        <q-btn
                            v-if='focusedPath'
                            flat
                            dense
                            round
                            size='xs'
                            :icon='isFavorite(focusedPath) ? "mdi-star" : "mdi-star-outline"'
                            :color='isFavorite(focusedPath) ? "amber" : "grey-5"'
                            @click='toggleFavorite(focusedPath)'
                        >
                            <q-tooltip>{{ isFavorite(focusedPath) ? t('explorer.removeFav') : t('explorer.addFav') }}</q-tooltip>
                        </q-btn>
                    </div>
                    <div v-if='favorites.length === 0' class='text-caption text-grey-7 q-px-xs'>
                        {{ t('explorer.favoritesEmpty') }}
                    </div>
                    <div
                        v-for='fav in favorites'
                        :key='fav'
                        class='exp-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders'
                        @click='openInFocusedPane(fav)'
                    >
                        <q-icon name='mdi-star' size='15px' color='amber' class='q-mr-sm' />
                        <span class='col text-caption text-grey-3 ellipsis'>{{ folderName(fav) }}</span>
                        <q-btn flat round dense size='xs' icon='mdi-close' color='grey-6' @click.stop='toggleFavorite(fav)'>
                            <q-tooltip>{{ t('explorer.removeFav') }}</q-tooltip>
                        </q-btn>
                        <q-tooltip>{{ fav }}</q-tooltip>
                    </div>
                </div>
                </div>
            </div>
            </template>
        </div>

        <!-- Panes -->
        <div class='col row no-wrap q-gutter-x-sm full-height' style='min-width: 0;'>
            <div class='col full-height' style='min-width: 0;'>
                <ExplorerPaneView pane-id='left' :dual-pane='explorerState.dualPane' />
            </div>
            <div v-if='explorerState.dualPane' class='col full-height' style='min-width: 0;'>
                <ExplorerPaneView pane-id='right' :dual-pane='explorerState.dualPane' />
            </div>
        </div>
    </div>
</template>

<script lang='ts' setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { explorerState, formatBytes, getActiveTab } from '../scripts/explorer';
import ExplorerPaneView from '../components/ExplorerPaneView.vue';

const $1t = get1t();
const router = useRouter();
const { t } = useI18n();

const systemDirs = computed(() => $1t.info.value.systemDirs || {});
const oneTaggerDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || systemDirs.value.defaultStreamDir || systemDirs.value.downloads || '');
const editsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || systemDirs.value.defaultEditsDir || '');
const favorites = computed(() => {
    if (!Array.isArray($1t.settings.value.quickTag.favoriteFolders)) {
        $1t.settings.value.quickTag.favoriteFolders = [];
    }
    return $1t.settings.value.quickTag.favoriteFolders;
});
const focusedPath = computed(() => getActiveTab(explorerState.value.activePaneId)?.path || '');

function folderName(p: string): string {
    return p.split(/[/\\]/).filter(Boolean).pop() || p;
}

function isFavorite(p?: string): boolean {
    if (!p) return false;
    return favorites.value.includes(p);
}

function toggleFavorite(p?: string) {
    if (!p) return;
    const list = favorites.value;
    const idx = list.indexOf(p);
    if (idx >= 0) {
        list.splice(idx, 1);
    } else {
        list.push(p);
    }
    $1t.saveSettings(false);
}

function openInFocusedPane(path?: string) {
    $1t.explorer.openInActiveTab(explorerState.value.activePaneId, path);
}

function toggleDualPane() {
    explorerState.value.dualPane = !explorerState.value.dualPane;
    if (explorerState.value.dualPane) {
        const rightTab = getActiveTab('right');
        if (!rightTab.path) {
            const fallback = getActiveTab('left').path || $1t.settings.value.path;
            $1t.explorer.openInActiveTab('right', fallback || undefined);
        } else if (!rightTab.loading && (rightTab.dirty || rightTab.entries.length === 0)) {
            rightTab.dirty = false;
            $1t.explorer.refreshTab('right', rightTab.id);
        }
    }
}

function openLibraryInQuickTag() {
    $1t.loadLibraryTracksInQuickTag();
    router.push('/tag');
}

function openSavedTracksInQuickTag() {
    $1t.loadSavedTracks();
    router.push('/tag');
}

function onKeyDown(e: KeyboardEvent) {
    const target = e.target as HTMLElement | null;
    if (target && (target.nodeName === 'INPUT' || target.nodeName === 'TEXTAREA' || target.isContentEditable)) {
        return;
    }
    const pid = explorerState.value.activePaneId;
    const mod = e.ctrlKey || e.metaKey;
    if (e.key === 'Escape') {
        if (explorerState.value.clipboard) {
            explorerState.value.clipboard = null;
            e.preventDefault();
        }
        return;
    }
    if (mod && e.code === 'KeyC') {
        e.preventDefault();
        $1t.explorer.copySelected(pid);
    } else if (mod && e.code === 'KeyX') {
        e.preventDefault();
        $1t.explorer.cutSelected(pid);
    } else if (mod && e.code === 'KeyV') {
        e.preventDefault();
        $1t.explorer.pasteTo(pid);
    } else if (e.key === 'Delete' || (e.metaKey && e.key === 'Backspace')) {
        const tab = getActiveTab(pid);
        if (tab.selected.length > 0) {
            e.preventDefault();
            $1t.explorer.deletePaths([...tab.selected], e.shiftKey, pid);
        }
    }
}

const sidebarCollapsed = ref(localStorage.getItem('waxlab_explorer_sidebar_collapsed') === '1');
function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value;
    try { localStorage.setItem('waxlab_explorer_sidebar_collapsed', sidebarCollapsed.value ? '1' : '0'); } catch {}
}

const expRootHeight = ref('calc(100vh - 210px)');
let layoutResizeObserver: ResizeObserver | null = null;

function updateExpRootHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const headerH = header?.getBoundingClientRect().height ?? 66;
    const footerH = footer?.getBoundingClientRect().height ?? 0;
    const h = Math.max(320, Math.floor(window.innerHeight - headerH - footerH));
    expRootHeight.value = `${h}px`;
}

onMounted(() => {
    updateExpRootHeight();
    layoutResizeObserver = new ResizeObserver(updateExpRootHeight);
    const header = document.querySelector('.q-header');
    const footer = document.querySelector('.q-footer');
    if (header) layoutResizeObserver.observe(header);
    if (footer) layoutResizeObserver.observe(footer);
    window.addEventListener('resize', updateExpRootHeight);

    $1t.send('externalStorages');
    const leftTab = getActiveTab('left');
    if (!leftTab.path) {
        $1t.explorer.openInActiveTab('left', $1t.settings.value.path || undefined);
    }
    // Tabs restored from the saved session (or marked dirty by file operations) load when shown
    const panesToShow: ('left' | 'right')[] = explorerState.value.dualPane ? ['left', 'right'] : ['left'];
    for (const pid of panesToShow) {
        const tab = getActiveTab(pid);
        if (tab.path && !tab.loading && (tab.dirty || tab.entries.length === 0)) {
            tab.dirty = false;
            $1t.explorer.refreshTab(pid, tab.id);
        }
    }
    window.addEventListener('keydown', onKeyDown);
});

onUnmounted(() => {
    layoutResizeObserver?.disconnect();
    layoutResizeObserver = null;
    window.removeEventListener('resize', updateExpRootHeight);
    window.removeEventListener('keydown', onKeyDown);
});
</script>

<style lang='scss' scoped>
.exp-root {
    overflow: hidden;
    min-height: 0;
}
.exp-sidebar {
    width: 235px;
    flex-shrink: 0;
    min-height: 0;
    overflow: hidden;
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-md);
    transition: width 0.15s ease;
}
.exp-sidebar-collapsed {
    width: 40px;
}
.exp-collapsed-scroll {
    scrollbar-width: none;
}
.exp-collapsed-scroll::-webkit-scrollbar {
    display: none;
}
.exp-side-item:hover, .exp-drive-card:hover {
    background: rgba(255, 255, 255, 0.06);
}
.exp-drive-card {
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(255, 255, 255, 0.05);
}
</style>
