<template>
    <div
        class='exp-pane column no-wrap full-height'
        tabindex='0'
        :class='{
            "exp-pane-active": isActivePane && dualPane,
            "exp-drop-target": !!explorerState.dragPayload && explorerState.dropTargetDir === activeTab.path && explorerState.dropTargetPaneId === paneId,
        }'
        :data-drop-dir='activeTab.path'
        :data-drop-pane='paneId'
        @mousedown='explorerState.activePaneId = paneId'
        @keydown='onPaneKeyDown'
    >
        <!-- Tabs bar (new tab button sits right after the last tab on the left) -->
        <div class='exp-tabs-bar row items-center no-wrap q-px-xs'>
            <div ref='tabsScrollRef' class='row items-center no-wrap overflow-auto exp-tabs-scroll epv-tabs' @wheel.prevent='onTabsWheel'>
                <div
                    v-for='(tab, idx) in pane.tabs'
                    :key='tab.id'
                    class='exp-tab row items-center no-wrap clickable q-px-sm q-py-xs'
                    :class='{
                        "exp-tab-active": tab.id === pane.activeTabId,
                        "exp-tab-qt-loaded": isQuickTagLoaded(tab.path),
                        "exp-tab-dragging": draggingTabId === tab.id,
                        "exp-row-drop": !!explorerState.dragPayload && tab.path && explorerState.dropTargetDir === tab.path,
                    }'
                    :data-tab-index='idx'
                    :data-drop-dir='tab.path || undefined'
                    :data-drop-pane='paneId'
                    @mousedown.left='onTabMouseDown(tab.id, idx, $event)'
                    @auxclick.middle.prevent.stop='$1t.explorer.closeTab(paneId, tab.id)'
                    @click='selectTab(tab.id)'
                >
                    <span v-if='isQuickTagLoaded(tab.path)' class='exp-tab-dot q-mr-xs' />
                    <q-icon :name='tab.path ? "mdi-folder" : "mdi-home-outline"' size='14px' class='q-mr-xs text-primary' />
                    <span class='text-caption ellipsis exp-tab-title'>{{ tab.path ? tab.title : t('exp.newTab') }}</span>
                    <q-btn
                        v-if='pane.tabs.length > 1'
                        flat
                        dense
                        round
                        size='10px'
                        icon='mdi-close'
                        class='q-ml-xs text-grey-5'
                        @click.stop='$1t.explorer.closeTab(paneId, tab.id)'
                    />
                    <q-tooltip>{{ tab.path || t('exp.newTab') }}</q-tooltip>
                </div>
            </div>
            <q-btn flat dense round size='xs' icon='mdi-plus' color='grey-4' class='q-ml-xs' style='flex-shrink: 0;' @click='$1t.explorer.addTab(paneId)'>
                <q-tooltip>{{ t('exp.newTab') }}</q-tooltip>
            </q-btn>
        </div>

        <!-- Navigation & Path bar -->
        <div class='exp-nav-bar row items-center no-wrap q-px-xs q-py-xs wl-gap-x-xs'>
            <q-btn flat dense round size='sm' icon='mdi-arrow-left' color='grey-4' :disable='activeTab.historyIndex <= 0' @click='$1t.explorer.goBack(paneId)'>
                <q-tooltip>{{ t('exp.back') }}</q-tooltip>
            </q-btn>
            <q-btn flat dense round size='sm' icon='mdi-arrow-right' color='grey-4' :disable='activeTab.historyIndex >= activeTab.history.length - 1' @click='$1t.explorer.goForward(paneId)'>
                <q-tooltip>{{ t('exp.forward') }}</q-tooltip>
            </q-btn>
            <q-btn flat dense round size='sm' icon='mdi-arrow-up' color='grey-4' :disable='!activeTab.path || activeTab.path === "/"' @click='$1t.explorer.goUp(paneId)'>
                <q-tooltip>{{ t('exp.up') }}</q-tooltip>
            </q-btn>
            <q-btn flat dense round size='sm' icon='mdi-refresh' color='grey-4' :loading='activeTab.loading' @click='$1t.explorer.refreshTab(paneId)'>
                <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
            </q-btn>
            <q-btn flat dense round size='sm' icon='mdi-home-outline' :color='!activeTab.path ? "primary" : "grey-4"' @click='goHomeTab'>
                <q-tooltip>{{ t('exp.homePlaces') }}</q-tooltip>
            </q-btn>
            <q-btn
                v-if='qtLoadedPath && !qtLoadedPath.startsWith("__")'
                flat
                dense
                round
                size='sm'
                icon='mdi-crosshairs-gps'
                :color='isQuickTagLoaded(activeTab.path) ? "primary" : "grey-4"'
                @click='$1t.explorer.openInActiveTab(paneId, qtLoadedPath)'
            >
                <q-tooltip>{{ t('exp.goToActiveFolder') }}</q-tooltip>
            </q-btn>
            <q-btn
                v-if='activeTab.path'
                flat
                dense
                round
                size='sm'
                :icon='isFavorite(activeTab.path) ? "mdi-star" : "mdi-star-outline"'
                :color='isFavorite(activeTab.path) ? "amber" : "grey-5"'
                @click='toggleFavorite(activeTab.path)'
            >
                <q-tooltip>{{ isFavorite(activeTab.path) ? t('explorer.removeFav') : t('explorer.addFav') }}</q-tooltip>
            </q-btn>

            <!-- Breadcrumbs or Editable path -->
            <div v-if='!editingPath' class='exp-breadcrumbs col row items-center no-wrap overflow-hidden q-px-xs' @dblclick='startEditPath'>
                <q-btn flat dense no-caps size='xs' icon='mdi-pencil-outline' color='grey-6' class='q-mr-xs' @click.stop='startEditPath'>
                    <q-tooltip>{{ t('exp.editPath') }}</q-tooltip>
                </q-btn>
                <div ref='bcScrollRef' class='col row items-center no-wrap exp-bc-scroll' @wheel.prevent='onTabsWheel'>
                    <template v-for='(crumb, idx) in breadcrumbs' :key='crumb.path'>
                        <q-icon v-if='idx > 0' name='mdi-chevron-right' size='13px' color='grey-6' />
                        <span
                            class='exp-crumb text-caption clickable q-px-xs rounded-borders'
                            :class='idx === breadcrumbs.length - 1 ? "text-primary text-weight-bold" : "text-grey-4"'
                            @click='$1t.explorer.openInActiveTab(paneId, crumb.path)'
                        >{{ crumb.label }}</span>
                    </template>
                </div>
            </div>
            <q-input
                v-else
                ref='pathInputRef'
                v-model='pathDraft'
                dense
                filled
                autofocus
                class='col exp-path-input'
                @keyup.enter='commitPathEdit'
                @keyup.esc='editingPath = false'
                @blur='editingPath = false'
            />
        </div>

        <!-- Quick filter (own row below breadcrumb) -->
        <div class='exp-filter-bar q-px-xs q-py-xs'>
            <q-input
                v-model='activeTab.filter'
                dense
                filled
                clearable
                :placeholder='t("exp.filterPlaceholder")'
                class='exp-filter-input'
            >
                <template #prepend><q-icon name='mdi-magnify' size='15px' color='grey-5' /></template>
            </q-input>
        </div>

        <!-- Action toolbar -->
        <div class='exp-toolbar row items-center no-wrap justify-between q-px-sm q-py-xs'>
            <div class='row items-center no-wrap wl-gap-x-xs'>
                <q-btn flat dense no-caps size='sm' icon='mdi-folder-plus-outline' color='primary' :label='compact ? "" : t("exp.newFolder")' @click='promptNewFolder'>
                    <q-tooltip>{{ t('exp.newFolder') }}</q-tooltip>
                </q-btn>
                <q-separator vertical dark class='q-mr-xs' />
                <q-btn flat dense no-caps size='sm' icon='mdi-content-copy' color='grey-3' :disable='activeTab.selected.length === 0' @click='$1t.explorer.copySelected(paneId)'>
                    <q-tooltip>{{ t('exp.copy') }} (Ctrl/Cmd+C)</q-tooltip>
                </q-btn>
                <q-btn flat dense no-caps size='sm' icon='mdi-content-cut' color='grey-3' :disable='activeTab.selected.length === 0' @click='$1t.explorer.cutSelected(paneId)'>
                    <q-tooltip>{{ t('exp.cut') }} (Ctrl/Cmd+X)</q-tooltip>
                </q-btn>
                <q-btn flat dense no-caps size='sm' icon='mdi-content-paste' :color='explorerState.clipboard ? "primary" : "grey-6"' :disable='!explorerState.clipboard' @click='$1t.explorer.pasteTo(paneId)'>
                    <q-tooltip>{{ t('exp.paste') }} (Ctrl/Cmd+V)</q-tooltip>
                </q-btn>
                <q-btn flat dense no-caps size='sm' icon='mdi-rename-box' color='grey-3' :disable='activeTab.selected.length !== 1' @click='promptRename(activeTab.selected[0])'>
                    <q-tooltip>{{ t('exp.rename') }} (F2)</q-tooltip>
                </q-btn>
                <q-btn flat dense no-caps size='sm' icon='mdi-delete-outline' color='red-4' :disable='activeTab.selected.length === 0' @click='confirmDelete(false)'>
                    <q-tooltip>{{ t('exp.moveToTrash') }} (Del)</q-tooltip>
                </q-btn>
            </div>
            <div class='row items-center no-wrap wl-gap-x-xs'>
                <q-btn
                    v-if='activeTab.path'
                    flat
                    dense
                    no-caps
                    size='sm'
                    icon='mdi-tag-multiple'
                    :color='isQuickTagLoaded(activeTab.path) ? "primary" : "grey-5"'
                    :label='compact ? "" : t("exp.openInQuickTag")'
                    @click='openInQuickTag(activeTab.path, true)'
                >
                    <q-tooltip>{{ t('exp.openInQuickTagTip') }}</q-tooltip>
                </q-btn>
                <q-btn
                    v-if='isQuickTagLoaded(activeTab.path)'
                    flat
                    dense
                    round
                    size='sm'
                    icon='mdi-file-tree'
                    :color='$1t.settings.value.quickTag.recursive ? "primary" : "grey-5"'
                    @click='toggleRecursive'
                >
                    <q-tooltip>{{ t('at.adv.includeSubfolders') }}</q-tooltip>
                </q-btn>
                <q-btn flat dense round size='sm' :icon='explorerState.audioOnly ? "mdi-music-note" : "mdi-music-note-off"' :color='explorerState.audioOnly ? "primary" : "grey-5"' @click='explorerState.audioOnly = !explorerState.audioOnly'>
                    <q-tooltip>{{ t('exp.toggleAudioOnly') }}</q-tooltip>
                </q-btn>
                <q-btn flat dense round size='sm' :icon='explorerState.showHidden ? "mdi-eye" : "mdi-eye-off-outline"' color='grey-5' @click='toggleHidden'>
                    <q-tooltip>{{ t('exp.toggleHidden') }}</q-tooltip>
                </q-btn>
            </div>
        </div>

        <!-- Active Scan Status Banner (Library or Tag) -->
        <div
            v-if='libState.scanning || $1t.quickTag.value.loadJobs.length > 0'
            class='row items-center justify-between q-px-sm q-py-xs text-caption'
            style='background: rgba(0, 210, 191, 0.08); border-bottom: 1px solid rgba(0, 210, 191, 0.25);'
        >
            <div class='row items-center no-wrap ellipsis' style='min-width: 0;'>
                <q-spinner-dots size='14px' color='primary' class='q-mr-xs' />
                <span v-if='libState.scanning' class='ellipsis text-grey-2'>
                    <strong class='text-primary'>{{ t('nav.library') }}:</strong>
                    {{ libState.scanProgress.stage === 'scanning' ? t('scan.step1') + ' · ' : t('scan.step2', { i: libState.scanProgress.folderIndex, n: libState.scanProgress.totalFolders }) + ' · ' }}
                    {{ (libState.scanProgress.currentSubdir || libState.scanProgress.folder).split(/[\\/]/).filter(Boolean).pop() }}
                    <span class='monospace text-primary q-ml-xs'>
                        <template v-if='libState.scanProgress.stage === "scanning"'>({{ t('scan.foldersTracks', { dirs: libState.scanProgress.dirsScanned, total: libState.scanProgress.total }) }})</template>
                        <template v-else-if='libState.scanProgress.total > 0'>({{ libState.scanProgress.loaded }}/{{ libState.scanProgress.total }})</template>
                    </span>
                </span>
                <span v-else-if='$1t.quickTag.value.loadJobs.length > 0' class='ellipsis text-grey-2'>
                    <strong class='text-amber-4'>{{ t('nav.tag') }}:</strong>
                    {{ $1t.quickTag.value.loadJobs[0].folderName }}
                    <span v-if='$1t.quickTag.value.loadJobs[0].total > 0' class='monospace text-amber-4 q-ml-xs'>
                        ({{ $1t.quickTag.value.loadJobs[0].loaded }}/{{ $1t.quickTag.value.loadJobs[0].total }})
                    </span>
                </span>
            </div>
            <q-btn
                v-if='libState.scanning'
                flat dense no-caps size='xs' color='red-4' icon='mdi-close' :label='t("common.cancel")'
                @click='cancelLibraryScan()'
            />
        </div>

        <!-- Column Headers (hidden on New Tab / Places page) -->
        <div v-if='activeTab.path' class='exp-cols-header row items-center no-wrap q-px-sm text-caption text-grey-5'>
            <div class='col row items-center clickable epv-col-name' @click='toggleSort("name")'>
                <span class='ellipsis'>{{ t('exp.colName') }}</span>
                <q-icon v-if='activeTab.sortBy === "name"' :name='activeTab.sortDesc ? "mdi-chevron-down" : "mdi-chevron-up"' size='14px' />
            </div>
            <div v-if='!compact' class='exp-col-ext exp-col-resizable row items-center clickable' :style='{ width: colWidths.ext + "px" }' @click='toggleSort("ext")'>
                <div class='exp-col-resizer' @mousedown.stop.prevent='startColResize("ext", $event)' @click.stop></div>
                <span class='ellipsis'>{{ t('exp.colType') }}</span>
                <q-icon v-if='activeTab.sortBy === "ext"' :name='activeTab.sortDesc ? "mdi-chevron-down" : "mdi-chevron-up"' size='14px' />
            </div>
            <div v-if='!compact' class='exp-col-size exp-col-resizable row items-center justify-end clickable' :style='{ width: colWidths.size + "px" }' @click='toggleSort("size")'>
                <div class='exp-col-resizer' @mousedown.stop.prevent='startColResize("size", $event)' @click.stop></div>
                <span class='ellipsis'>{{ t('exp.colSize') }}</span>
                <q-icon v-if='activeTab.sortBy === "size"' :name='activeTab.sortDesc ? "mdi-chevron-down" : "mdi-chevron-up"' size='14px' />
            </div>
            <div v-if='!compact' class='exp-col-date exp-col-resizable row items-center justify-end clickable' :style='{ width: colWidths.date + "px" }' @click='toggleSort("date")'>
                <div class='exp-col-resizer' @mousedown.stop.prevent='startColResize("date", $event)' @click.stop></div>
                <span class='ellipsis'>{{ t('exp.colModified') }}</span>
                <q-icon v-if='activeTab.sortBy === "date"' :name='activeTab.sortDesc ? "mdi-chevron-down" : "mdi-chevron-up"' size='14px' />
            </div>
        </div>

        <!-- New Tab Start Page (Places) OR Virtualized file list -->
        <ExplorerPlaces v-if='!activeTab.path && !activeTab.loading' :pane-id='paneId' :compact='compact' />
        <div v-else class='col relative-position overflow-hidden' @click.self='activeTab.selected = []'>
            <q-virtual-scroll
                ref='expScrollRef'
                class='full-height exp-scroll'
                :items='sortedEntries'
                :virtual-scroll-item-size='30'
                @click.self='activeTab.selected = []'
                v-slot='{ item }'
            >
                <div
                    :key='item.path'
                    class='exp-row row items-center no-wrap q-px-sm clickable'
                    :class='{
                        "exp-row-selected": isSelected(item.path),
                        "exp-row-qt-loaded": (item.dir || item.playlist) && isQuickTagLoaded(item.path),
                        "exp-row-cut": isCut(item.path),
                        "exp-row-drop": !!explorerState.dragPayload && item.dir && explorerState.dropTargetDir === item.path,
                    }'
                    :data-drop-dir='item.dir ? item.path : undefined'
                    :data-drop-pane='item.dir ? paneId : undefined'
                    @mousedown.left='onRowMouseDown(item, $event)'
                    @auxclick.middle.prevent.stop='item.dir ? $1t.explorer.addTab(paneId, item.path) : undefined'
                    @click='onRowClick(item, $event)'
                    @dblclick='openEntry(item)'
                    @contextmenu.prevent.stop='openContextMenu(item, $event)'
                >
                    <span v-if='(item.dir || item.playlist) && isQuickTagLoaded(item.path)' class='exp-tab-dot q-mr-xs'>
                        <q-tooltip>{{ t('exp.openInQuickTag') }}</q-tooltip>
                    </span>
                    <q-icon
                        :name='entryIcon(item)'
                        :color='entryColor(item)'
                        size='16px'
                        class='q-mr-xs'
                    />
                    <span class='col text-caption ellipsis' :class='item.dir ? "text-grey-2 text-weight-medium" : "text-grey-4"'>
                        {{ item.filename }}
                    </span>
                    <q-icon v-if='item.readonly && !item.dir' name='mdi-lock-outline' size='12px' color='amber-5' class='q-mr-xs'>
                        <q-tooltip>{{ t('exp.readOnly') }}</q-tooltip>
                    </q-icon>
                    <q-btn
                        v-if='item.dir'
                        flat
                        dense
                        round
                        size='xs'
                        :icon='isFavorite(item.path) ? "mdi-star" : "mdi-star-outline"'
                        :color='isFavorite(item.path) ? "amber" : "grey-6"'
                        class='exp-fav-btn q-ml-xs'
                        :class='{ "exp-fav-btn-active": isFavorite(item.path) }'
                        @mousedown.stop
                        @click.stop='toggleFavorite(item.path)'
                    >
                        <q-tooltip>{{ isFavorite(item.path) ? t('explorer.removeFav') : t('explorer.addFav') }}</q-tooltip>
                    </q-btn>
                    <q-btn
                        v-if='compact && (item.dir || item.playlist)'
                        flat
                        dense
                        round
                        size='xs'
                        icon='mdi-playlist-play'
                        :color='isQuickTagLoaded(item.path) ? "primary" : "grey-5"'
                        class='exp-load-qt-btn q-ml-xs'
                        @mousedown.stop
                        @click.stop='openInQuickTag(item.path, item.dir)'
                    >
                        <q-tooltip>{{ t('exp.openInQuickTagTip') }}</q-tooltip>
                    </q-btn>
                    <div v-if='!compact' class='exp-col-ext text-caption text-grey-6 ellipsis' :style='{ width: colWidths.ext + "px" }'>
                        {{ item.dir ? t('exp.folder') : (item.ext ? item.ext.toUpperCase() : '—') }}
                    </div>
                    <div v-if='!compact' class='exp-col-size text-caption monospace text-grey-5 text-right ellipsis' :style='{ width: colWidths.size + "px" }'>
                        {{ item.dir ? '—' : formatBytes(item.size) }}
                    </div>
                    <div v-if='!compact' class='exp-col-date text-caption monospace text-grey-6 text-right ellipsis' :style='{ width: colWidths.date + "px" }'>
                        {{ formatDate(item.mtimeSec) }}
                    </div>
                </div>
            </q-virtual-scroll>

            <!-- Shared context menu -->
            <ExplorerContextMenu ref='ctxMenuRef' :pane-id='paneId' :compact='compact' />
        </div>

        <!-- Status bar -->
        <div class='exp-status row items-center justify-between q-px-sm text-caption text-grey-6'>
            <span>{{ sortedEntries.length }} {{ t('exp.items') }} · {{ activeTab.selected.length }} {{ t('exp.selected') }}</span>
            <span v-if='explorerState.clipboard' class='text-primary'>
                {{ explorerState.clipboard.mode === 'cut' ? t('exp.cut') : t('exp.copy') }}: {{ explorerState.clipboard.paths.length }}
            </span>
        </div>

        <!-- Floating pointer drag ghost -->
        <div
            v-if='explorerState.dragCursor && explorerState.dragPayload?.paneId === paneId'
            class='exp-drag-ghost row items-center no-wrap q-px-sm q-py-xs text-caption text-weight-bold'
            :style='{ left: `${explorerState.dragCursor.x + 14}px`, top: `${explorerState.dragCursor.y + 14}px` }'
        >
            <q-icon :name='explorerState.dropTargetDir === PLAYLIST_DROP_TARGET ? "mdi-playlist-plus" : explorerState.dragCursor.copy ? "mdi-content-copy" : "mdi-file-move-outline"' size='15px' class='q-mr-xs' />
            <span>
                {{ explorerState.dropTargetDir === PLAYLIST_DROP_TARGET ? t('playlists.addToPlaylist') : explorerState.dragCursor.copy ? t('exp.copy') : t('exp.move') }}:
                {{ explorerState.dragCursor.count }}
            </span>
        </div>
    </div>
</template>

<script lang='ts' setup>
import { computed, nextTick, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { ExplorerEntry, explorerState, formatBytes, formatDate, PLAYLIST_DROP_TARGET } from '../scripts/explorer';
import { cancelLibraryScan, libraryState as libState } from '../scripts/library';
import { listEntries } from '../logic/explorerSort';
import { breadcrumbsOf, entryColor, entryIcon, normalizePath } from '../logic/explorerPaths';
import ExplorerPlaces from './explorer/ExplorerPlaces.vue';
import ExplorerContextMenu from './explorer/ExplorerContextMenu.vue';
import { usePaneActions } from './explorer/usePaneActions';
import { usePaneKeys } from './explorer/usePaneKeys';
import { useClickSuppressor, useRowDrag } from './explorer/useRowDrag';
import { useTabDrag } from './explorer/useTabDrag';
import { useColumnWidths } from './explorer/useColumnWidths';
import { useFavorites } from './explorer/useFavorites';

const props = defineProps<{
    paneId: 'left' | 'right';
    dualPane?: boolean;
    compact?: boolean;
}>();

const $1t = get1t();
const { t } = useI18n();

const actions = usePaneActions(props);
const { pane, activeTab, isSelected, openInQuickTag, openEntry, promptNewFolder, promptRename, confirmDelete } = actions;
const { isFavorite, toggleFavorite } = useFavorites();
const { colWidths, startColResize } = useColumnWidths();
const isActivePane = computed(() => explorerState.value.activePaneId === props.paneId);
const qtLoadedPath = computed(() => $1t.quickTag.value.loadedPath || $1t.settings.value.path || '');

const sortedEntries = computed(() => {
    const tab = activeTab.value;
    return listEntries(tab.entries, {
        audioOnly: explorerState.value.audioOnly,
        filter: tab.filter,
        sortBy: tab.sortBy,
        sortDesc: tab.sortDesc,
    });
});
const breadcrumbs = computed(() => breadcrumbsOf(activeTab.value.path));

const rowClicks = useClickSuppressor();
const onRowMouseDown = useRowDrag(() => props.paneId, actions, rowClicks);
const { draggingTabId, onTabMouseDown, tabClicks } = useTabDrag(() => props.paneId);
const onPaneKeyDown = usePaneKeys(() => props.paneId, actions, sortedEntries);

const ctxMenuRef = ref<InstanceType<typeof ExplorerContextMenu> | null>(null);
function openContextMenu(item: ExplorerEntry, e: MouseEvent) {
    ctxMenuRef.value?.show(item, e);
}

function isQuickTagLoaded(tabPath?: string): boolean {
    const a = normalizePath(tabPath);
    const b = normalizePath(qtLoadedPath.value);
    return !!a && !!b && a === b;
}

function toggleRecursive() {
    $1t.settings.value.quickTag.recursive = !$1t.settings.value.quickTag.recursive;
    $1t.saveSettings(false);
    $1t.loadQuickTag();
}

function goHomeTab() {
    const tab = activeTab.value;
    tab.path = '';
    tab.title = '';
    tab.entries = [];
    tab.selected = [];
}

const expScrollRef = ref<any>(null);
watch(() => explorerState.value.revealTick, () => {
    const sel = activeTab.value.selected[0];
    if (!sel) return;
    nextTick(() => {
        const idx = sortedEntries.value.findIndex(e => e.path === sel);
        if (idx >= 0) expScrollRef.value?.scrollTo?.(idx, 'center');
    });
});

const editingPath = ref(false);
const pathDraft = ref('');
const tabsScrollRef = ref<HTMLElement | null>(null);
const bcScrollRef = ref<HTMLElement | null>(null);
let lastClickedPath = '';

watch(() => [pane.value.tabs.length, pane.value.activeTabId], async () => {
    await nextTick();
    const activeEl = tabsScrollRef.value?.querySelector('.exp-tab-active') as HTMLElement | null;
    activeEl?.scrollIntoView({ behavior: 'smooth', inline: 'nearest', block: 'nearest' });
});

watch(() => activeTab.value.path, async () => {
    await nextTick();
    if (bcScrollRef.value) {
        bcScrollRef.value.scrollLeft = bcScrollRef.value.scrollWidth;
    }
});

function onTabsWheel(e: WheelEvent) {
    const el = e.currentTarget as HTMLElement | null;
    if (!el) return;
    el.scrollLeft += Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
}

function selectTab(tabId: string) {
    if (tabClicks.take()) return;
    pane.value.activeTabId = tabId;
    const tab = pane.value.tabs.find(t => t.id === tabId);
    if (tab && tab.path && (tab.dirty || (tab.entries.length === 0 && !tab.loading))) {
        tab.dirty = false;
        $1t.explorer.refreshTab(props.paneId, tab.id);
    }
}

function startEditPath() {
    pathDraft.value = activeTab.value.path;
    editingPath.value = true;
}

function commitPathEdit() {
    editingPath.value = false;
    const target = pathDraft.value.trim();
    if (target && target !== activeTab.value.path) {
        $1t.explorer.openInActiveTab(props.paneId, target);
    }
}

function toggleSort(col: 'name' | 'size' | 'date' | 'ext') {
    if (activeTab.value.sortBy === col) {
        activeTab.value.sortDesc = !activeTab.value.sortDesc;
    } else {
        activeTab.value.sortBy = col;
        activeTab.value.sortDesc = false;
    }
}

function toggleHidden() {
    explorerState.value.showHidden = !explorerState.value.showHidden;
    $1t.explorer.refreshTab('left');
    if (explorerState.value.dualPane) $1t.explorer.refreshTab('right');
}

function isCut(path: string): boolean {
    return explorerState.value.clipboard?.mode === 'cut' && explorerState.value.clipboard.paths.includes(path);
}

function onRowClick(item: ExplorerEntry, e: MouseEvent) {
    if (rowClicks.take()) return;
    if (e.shiftKey && lastClickedPath) {
        const idxA = sortedEntries.value.findIndex(x => x.path === lastClickedPath);
        const idxB = sortedEntries.value.findIndex(x => x.path === item.path);
        if (idxA !== -1 && idxB !== -1) {
            const [start, end] = idxA < idxB ? [idxA, idxB] : [idxB, idxA];
            activeTab.value.selected = sortedEntries.value.slice(start, end + 1).map(x => x.path);
            return;
        }
    }
    if (e.metaKey || e.ctrlKey) {
        activeTab.value.selected = isSelected(item.path)
            ? activeTab.value.selected.filter(p => p !== item.path)
            : [...activeTab.value.selected, item.path];
    } else {
        activeTab.value.selected = [item.path];
    }
    lastClickedPath = item.path;
}
</script>

<style lang='scss' scoped src='./ExplorerPaneView.scss'></style>

<style scoped>
/* Leaves room for the "new tab" button after the tabs */
.epv-tabs { max-width: calc(100% - 28px); }
/* The name column never collapses below a few letters */
.epv-col-name { min-width: 80px; }
</style>
