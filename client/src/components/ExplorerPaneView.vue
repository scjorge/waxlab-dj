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
            <div ref='tabsScrollRef' class='row items-center no-wrap overflow-auto exp-tabs-scroll' style='max-width: calc(100% - 28px);' @wheel.prevent='onTabsWheel'>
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
        <div class='exp-nav-bar row items-center no-wrap q-px-xs q-py-xs q-gutter-x-xs'>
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
            <div class='row items-center no-wrap q-gutter-x-xs'>
                <q-btn flat dense no-caps size='sm' icon='mdi-folder-plus-outline' color='primary' :label='compact ? "" : t("exp.newFolder")' @click='promptNewFolder'>
                    <q-tooltip>{{ t('exp.newFolder') }}</q-tooltip>
                </q-btn>
                <q-separator vertical dark class='q-mx-xs' />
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
            <div class='row items-center no-wrap q-gutter-x-xs'>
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
            <div class='col row items-center clickable' style='min-width: 80px;' @click='toggleSort("name")'>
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
        <div v-if='!activeTab.path && !activeTab.loading' class='col overflow-auto q-pa-sm' style='min-height: 0;'>
            <div class='q-gutter-y-md'>
            <!-- WaxLab DJ -->
            <div>
                <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.oneTagger') }}</div>
                <div class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='openLibraryFromTab'>
                    <q-icon name='mdi-bookshelf' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('nav.library') }}</span>
                </div>
                <div class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='openSavedTracksFromTab'>
                    <q-icon name='mdi-bookmark-music' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</span>
                </div>
                <div v-if='oneTaggerDownloadDir' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, oneTaggerDownloadDir)'>
                    <q-icon name='mdi-folder-download' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.downloadStream') }}</span>
                </div>
                <div v-if='editsExportDir' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, editsExportDir)'>
                    <q-icon name='mdi-content-cut' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.edits') }}</span>
                </div>
            </div>

            <!-- Quick Access -->
            <div>
                <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.quickAccess') }}</div>
                <div class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.music || undefined)'>
                    <q-icon name='mdi-folder-music' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.music') }}</span>
                </div>
                <div v-if='systemDirs.downloads' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.downloads)'>
                    <q-icon name='mdi-download' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.downloads') }}</span>
                </div>
                <div v-if='systemDirs.documents' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.documents)'>
                    <q-icon name='mdi-file-document-outline' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.documents') }}</span>
                </div>
                <div v-if='systemDirs.desktop' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.desktop)'>
                    <q-icon name='mdi-monitor' size='16px' color='primary' class='q-mr-sm' />
                    <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.desktop') }}</span>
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
                <div v-else class='exp-home-drives-grid'>
                    <div
                        v-for='drv in explorerState.externalStorages'
                        :key='drv.path'
                        class='exp-home-drive clickable q-pa-sm rounded-borders'
                        @click='$1t.explorer.openInActiveTab(paneId, drv.path)'
                    >
                        <div class='row items-center no-wrap justify-between'>
                            <div class='row items-center no-wrap ellipsis'>
                                <q-icon name='mdi-harddisk' size='16px' color='primary' class='q-mr-xs' />
                                <span class='text-caption text-grey-2 text-weight-bold ellipsis'>{{ drv.name }}</span>
                            </div>
                            <q-badge v-if='drv.fsType' dense :color='drv.readOnly ? "amber-9" : "grey-8"' :text-color='drv.readOnly ? "white" : "grey-2"' style='font-size: var(--fs-2xs);'>
                                {{ drv.fsType }}{{ drv.readOnly ? ' · RO' : '' }}
                            </q-badge>
                        </div>
                        <div v-if='drv.totalBytes' class='q-mt-xs'>
                            <q-linear-progress :value='(drv.totalBytes - (drv.freeBytes || 0)) / drv.totalBytes' :color='drv.readOnly ? "amber-5" : "primary"' track-color='grey-9' size='5px' rounded />
                            <div class='text-grey-3 monospace q-mt-xs' style='font-size: var(--fs-sm);'>
                                <span class='text-weight-bold text-white'>{{ formatBytes(drv.freeBytes) }}</span> {{ t('exp.freeOf') }} {{ formatBytes(drv.totalBytes) }}
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Favorites -->
            <div>
                <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.favorites') }}</div>
                <div v-if='favorites.length === 0' class='text-caption text-grey-7 q-px-xs'>{{ t('explorer.favoritesEmpty') }}</div>
                <div
                    v-for='fav in favorites'
                    :key='fav'
                    class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders'
                    @click='$1t.explorer.openInActiveTab(paneId, fav)'
                >
                    <q-icon name='mdi-star' size='15px' color='amber' class='q-mr-sm' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ fav.split(/[/\\]/).filter(Boolean).pop() || fav }}</span>
                </div>
            </div>
            </div>
        </div>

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
                    @dblclick='onRowDblClick(item)'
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
            <q-menu ref='ctxMenuRef' v-model='ctxMenuOpen' touch-position no-parent-event>
                <q-list v-if='ctxMenuItem' dense style='min-width: 210px;'>
                    <q-item v-if='ctxMenuItem.dir' clickable v-close-popup @click='$1t.explorer.openInActiveTab(paneId, ctxMenuItem.path)'>
                        <q-item-section avatar><q-icon name='mdi-folder-open' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.open') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.dir' clickable v-close-popup @click='$1t.explorer.addTab(paneId, ctxMenuItem.path)'>
                        <q-item-section avatar><q-icon name='mdi-tab-plus' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.openInNewTab') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.dir || ctxMenuItem.playlist' clickable v-close-popup @click='openInQuickTag(ctxMenuItem.path, ctxMenuItem.dir)'>
                        <q-item-section avatar><q-icon name='mdi-tag-multiple' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.openInQuickTag') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.dir' clickable v-close-popup @click='toggleFavorite(ctxMenuItem.path)'>
                        <q-item-section avatar>
                            <q-icon :name='isFavorite(ctxMenuItem.path) ? "mdi-star" : "mdi-star-outline"' color='amber' size='xs' />
                        </q-item-section>
                        <q-item-section>{{ isFavorite(ctxMenuItem.path) ? t('explorer.removeFav') : t('explorer.addFav') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.dir' clickable v-close-popup @click='toggleLibraryRootFromExplorer(ctxMenuItem.path)'>
                        <q-item-section avatar>
                            <q-icon :name='isExactLibraryRoot(ctxMenuItem.path) ? "mdi-bookshelf" : "mdi-folder-plus-outline"' color='primary' size='xs' />
                        </q-item-section>
                        <q-item-section>{{ isExactLibraryRoot(ctxMenuItem.path) ? t('explorer.removeFromLibrary') : t('explorer.addToLibrary') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.dir' clickable v-close-popup @click='toggleLibraryExcludeFromExplorer(ctxMenuItem.path)'>
                        <q-item-section avatar>
                            <q-icon name='mdi-folder-off-outline' color='amber-5' size='xs' />
                        </q-item-section>
                        <q-item-section>{{ isExactLibraryExclusion(ctxMenuItem.path) ? t('library.removeExcluded') : t('explorer.excludeFromLibrary') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.isAudio' clickable v-close-popup @click='playTrack(ctxMenuItem.path)'>
                        <q-item-section avatar><q-icon name='mdi-play' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.play') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.isAudio' clickable v-close-popup @click='$1t.toggleSavedTrack(ctxMenuItem.path)'>
                        <q-item-section avatar>
                            <q-icon :name='$1t.isTrackSaved(ctxMenuItem.path) ? "mdi-bookmark" : "mdi-bookmark-outline"' color='primary' size='xs' />
                        </q-item-section>
                        <q-item-section>{{ $1t.isTrackSaved(ctxMenuItem.path) ? t('player.unsaveTrack') : t('player.saveTrack') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.isAudio' clickable>
                        <q-item-section avatar><q-icon name='mdi-playlist-plus' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('playlists.addToPlaylist') }}</q-item-section>
                        <q-item-section side><q-icon name='mdi-chevron-right' size='xs' /></q-item-section>
                        <PlaylistAddMenu @select='(pid) => ctxMenuItem && addSelectionToPlaylist(pid, ctxMenuItem.path)' />
                    </q-item>
                    <q-item v-if='ctxMenuItem.isAudio' clickable v-close-popup @click='ctxMenuItem && sendExplorerToDiscovery(ctxMenuItem.path)'>
                        <q-item-section avatar><q-icon name='mdi-compass-outline' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('discovery.sendToDiscovery') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.isAudio' clickable v-close-popup @click='ctxMenuItem && sendExplorerToJourney(ctxMenuItem.path, "start")'>
                        <q-item-section avatar><q-icon name='mdi-flag-outline' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('discovery.sendJourneyStart') }}</q-item-section>
                    </q-item>
                    <q-item v-if='ctxMenuItem.isAudio' clickable v-close-popup @click='ctxMenuItem && sendExplorerToJourney(ctxMenuItem.path, "end")'>
                        <q-item-section avatar><q-icon name='mdi-flag-checkered' color='amber-5' size='xs' /></q-item-section>
                        <q-item-section>{{ t('discovery.sendJourneyEnd') }}</q-item-section>
                    </q-item>
                    <q-separator />
                    <q-item clickable v-close-popup @click='ensureSelected(ctxMenuItem.path); $1t.explorer.copySelected(paneId)'>
                        <q-item-section avatar><q-icon name='mdi-content-copy' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.copy') }}</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup @click='ensureSelected(ctxMenuItem.path); $1t.explorer.cutSelected(paneId)'>
                        <q-item-section avatar><q-icon name='mdi-content-cut' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.cut') }}</q-item-section>
                    </q-item>
                    <q-item v-if='explorerState.clipboard' clickable v-close-popup @click='$1t.explorer.pasteTo(paneId, ctxMenuItem.dir ? ctxMenuItem.path : activeTab.path)'>
                        <q-item-section avatar><q-icon name='mdi-content-paste' color='primary' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.paste') }}</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup @click='ensureSelected(ctxMenuItem.path); $1t.explorer.duplicatePaths(activeTab.selected, paneId)'>
                        <q-item-section avatar><q-icon name='mdi-content-duplicate' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.duplicate') }}</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup @click='promptRename(ctxMenuItem.path)'>
                        <q-item-section avatar><q-icon name='mdi-rename-box' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.rename') }}</q-item-section>
                    </q-item>
                    <q-separator />
                    <q-item clickable v-close-popup @click='$1t.explorer.revealInOS(ctxMenuItem.path)'>
                        <q-item-section avatar><q-icon name='mdi-open-in-new' size='xs' /></q-item-section>
                        <q-item-section>{{ t('exp.revealOS') }}</q-item-section>
                    </q-item>
                    <q-separator />
                    <q-item clickable v-close-popup @click='ensureSelected(ctxMenuItem.path); confirmDelete(false)'>
                        <q-item-section avatar><q-icon name='mdi-delete-outline' color='red-4' size='xs' /></q-item-section>
                        <q-item-section class='text-red-4'>{{ t('exp.moveToTrash') }}</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup @click='ensureSelected(ctxMenuItem.path); confirmDelete(true)'>
                        <q-item-section avatar><q-icon name='mdi-delete-forever' color='red' size='xs' /></q-item-section>
                        <q-item-section class='text-red'>{{ t('exp.deletePermanent') }}</q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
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
import { useQuasar } from 'quasar';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import PlaylistAddMenu from './PlaylistAddMenu.vue';
import { useI18n } from '../scripts/i18n';
import {
    ExplorerEntry,
    explorerState,
    formatBytes,
    formatDate,
    getActiveTab,
    playlistDrop,
    PLAYLIST_DROP_TARGET,
} from '../scripts/explorer';
import { addTracksToDiscoverySeeds, setDiscoveryJourneyTrack } from '../scripts/discovery';
import {
    addLibraryExclusion,
    addLibraryRoot,
    cancelLibraryScan,
    isExactLibraryExclusion,
    isExactLibraryRoot,
    libraryState as libState,
    removeLibraryExclusion,
    removeLibraryRoot,
} from '../scripts/library';

const props = defineProps<{
    paneId: 'left' | 'right';
    dualPane?: boolean;
    compact?: boolean;
}>();

const $1t = get1t();
const $q = useQuasar();
const router = useRouter();
const { t } = useI18n();

const pane = computed(() => explorerState.value.panes[props.paneId]);
const activeTab = computed(() => getActiveTab(props.paneId));
const isActivePane = computed(() => explorerState.value.activePaneId === props.paneId);
const systemDirs = computed(() => $1t.info.value.systemDirs || {});
const oneTaggerDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || systemDirs.value.defaultStreamDir || systemDirs.value.downloads || '');
const editsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || systemDirs.value.defaultEditsDir || '');
const favorites = computed(() => {
    if (!Array.isArray($1t.settings.value.quickTag.favoriteFolders)) {
        $1t.settings.value.quickTag.favoriteFolders = [];
    }
    return $1t.settings.value.quickTag.favoriteFolders;
});
const qtLoadedPath = computed(() => $1t.quickTag.value.loadedPath || $1t.settings.value.path || '');

function isFavorite(p?: string): boolean {
    if (!p) return false;
    const norm = normalizePath(p);
    return favorites.value.some((f: string) => normalizePath(f) === norm);
}

function toggleLibraryRootFromExplorer(path: string) {
    if (isExactLibraryRoot(path)) {
        removeLibraryRoot(path);
        $q.notify({ message: t('explorer.removeFromLibrary'), color: 'grey-8', timeout: 1600, position: 'top-right' });
    } else {
        addLibraryRoot(path);
        $q.notify({ message: t('explorer.addToLibrary'), color: 'primary', textColor: 'black', timeout: 1800, position: 'top-right' });
    }
}

function toggleLibraryExcludeFromExplorer(path: string) {
    if (isExactLibraryExclusion(path)) {
        removeLibraryExclusion(path);
        $q.notify({ message: t('library.removeExcluded'), color: 'primary', textColor: 'black', timeout: 1600, position: 'top-right' });
    } else {
        addLibraryExclusion(path);
        $q.notify({ message: t('explorer.excludeFromLibrary'), color: 'amber-6', textColor: 'black', timeout: 1600, position: 'top-right' });
    }
}

function toggleFavorite(p?: string) {
    if (!p) return;
    const list = favorites.value;
    const norm = normalizePath(p);
    const idx = list.findIndex((f: string) => normalizePath(f) === norm);
    if (idx >= 0) {
        list.splice(idx, 1);
    } else {
        list.push(p);
    }
    $1t.saveSettings(false);
}

const ctxMenuRef = ref<any>(null);
const ctxMenuOpen = ref(false);
const ctxMenuItem = ref<ExplorerEntry | null>(null);

function openContextMenu(item: ExplorerEntry, e: MouseEvent) {
    ctxMenuItem.value = item;
    ensureSelected(item.path);
    ctxMenuRef.value?.show(e);
}

function addSelectionToPlaylist(playlistId: string, fallbackPath: string) {
    const selected = activeTab.value.selected.length > 0 && activeTab.value.selected.includes(fallbackPath)
        ? activeTab.value.selected
        : [fallbackPath];
    const audioMap = new Set(activeTab.value.entries.filter(e => e.isAudio).map(e => e.path));
    const paths = selected.filter(p => audioMap.has(p));
    $1t.playlists.addTracks(playlistId, paths.length ? paths : [fallbackPath]);
}

function pathToDiscoverySummary(p: string) {
    const filename = p.split(/[\\/]/).pop() || p;
    return {
        trackId: p,
        path: p,
        filename,
        artist: '',
        title: filename,
        genre: '',
        bpm: null,
        key: null,
        energy: null,
        durationSec: 0,
    };
}

function sendExplorerToDiscovery(fallbackPath: string) {
    const selected = activeTab.value.selected.length > 0 && activeTab.value.selected.includes(fallbackPath)
        ? activeTab.value.selected
        : [fallbackPath];
    const audioMap = new Set(activeTab.value.entries.filter(e => e.isAudio).map(e => e.path));
    const paths = selected.filter(p => audioMap.has(p));
    const finalPaths = paths.length ? paths : [fallbackPath];
    addTracksToDiscoverySeeds(finalPaths.map(pathToDiscoverySummary), 'pos');
    $q.notify({ message: `${t('discovery.sendToDiscovery')} (${finalPaths.length})`, color: 'primary', textColor: 'black', timeout: 1800, position: 'top-right' });
}

function sendExplorerToJourney(path: string, which: 'start' | 'end') {
    setDiscoveryJourneyTrack(pathToDiscoverySummary(path), which);
    $q.notify({
        message: which === 'start' ? t('discovery.sendJourneyStart') : t('discovery.sendJourneyEnd'),
        color: which === 'start' ? 'primary' : 'amber-5',
        textColor: 'black',
        timeout: 1800,
        position: 'top-right',
    });
}

function normalizePath(p?: string): string {
    return (p || '').replace(/[/\\]+$/, '');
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

function openLibraryFromTab() {
    $1t.loadLibraryTracksInQuickTag();
    if (!props.compact) {
        router.push('/tag');
    }
}

function openSavedTracksFromTab() {
    $1t.loadSavedTracks();
    if (!props.compact) {
        router.push('/tag');
    }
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
const colWidths = ref<{ ext: number; size: number; date: number }>(loadExpColWidths());

function loadExpColWidths() {
    try {
        const raw = localStorage.getItem('waxlab_exp_col_widths');
        if (raw) {
            const p = JSON.parse(raw);
            return {
                ext: Math.max(48, Math.min(260, Number(p.ext) || 72)),
                size: Math.max(56, Math.min(260, Number(p.size) || 82)),
                date: Math.max(80, Math.min(320, Number(p.date) || 120)),
            };
        }
    } catch (_) {}
    return { ext: 72, size: 82, date: 120 };
}

function startColResize(col: 'ext' | 'size' | 'date', e: MouseEvent) {
    const startX = e.clientX;
    const startW = colWidths.value[col];
    const minW = col === 'date' ? 80 : 48;
    const onMove = (ev: MouseEvent) => {
        const next = Math.max(minW, Math.min(340, startW + (startX - ev.clientX)));
        colWidths.value[col] = next;
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        try { localStorage.setItem('waxlab_exp_col_widths', JSON.stringify(colWidths.value)); } catch (_) {}
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}
const pathDraft = ref('');
const draggingTabId = ref('');
const tabsScrollRef = ref<HTMLElement | null>(null);
const bcScrollRef = ref<HTMLElement | null>(null);
let lastClickedPath = '';
let suppressNextClick = false;
let suppressNextTabClick = false;

watch(() => [pane.value.tabs.length, pane.value.activeTabId], async () => {
    await nextTick();
    const container = tabsScrollRef.value;
    if (!container) return;
    const activeEl = container.querySelector('.exp-tab-active') as HTMLElement | null;
    activeEl?.scrollIntoView({ behavior: 'smooth', inline: 'nearest', block: 'nearest' });
});

watch(() => activeTab.value.path, async () => {
    await nextTick();
    if (bcScrollRef.value) {
        bcScrollRef.value.scrollLeft = bcScrollRef.value.scrollWidth;
    }
});

const breadcrumbs = computed(() => {
    const p = activeTab.value.path;
    if (!p) return [];
    const isWin = /^[A-Za-z]:/.test(p);
    const parts = p.split(/[/\\]/).filter(Boolean);
    const out: { label: string; path: string }[] = [];
    if (!isWin) {
        out.push({ label: '/', path: '/' });
    }
    let acc = isWin ? '' : '';
    for (let i = 0; i < parts.length; i++) {
        if (isWin && i === 0) {
            acc = `${parts[0]}\\`;
        } else {
            acc = acc.endsWith('/') || acc.endsWith('\\') ? `${acc}${parts[i]}` : `${acc}/${parts[i]}`;
        }
        out.push({ label: parts[i], path: acc });
    }
    return out;
});

// One collator for all comparisons: per-comparison toLowerCase()+localeCompare() allocates
// two strings each time and was the main cost of sorting folders with tens of thousands of files.
const nameCollator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

const sortedEntries = computed(() => {
    const tab = activeTab.value;
    const q = tab.filter.trim().toLowerCase();
    let list = explorerState.value.audioOnly
        ? tab.entries.filter(e => e.dir || e.isAudio)
        : tab.entries.slice();
    if (q) {
        list = list.filter(e => e.filename.toLowerCase().includes(q));
    }

    const dirMult = tab.sortDesc ? -1 : 1;
    const by = tab.sortBy;
    list.sort((a, b) => {
        if (a.dir !== b.dir) return a.dir ? -1 : 1;
        if (by === 'size') return (a.size - b.size) * dirMult;
        if (by === 'date') return (a.mtimeSec - b.mtimeSec) * dirMult;
        if (by === 'ext') return nameCollator.compare(a.ext, b.ext) * dirMult;
        return nameCollator.compare(a.filename, b.filename) * dirMult;
    });
    return list;
});

function onTabsWheel(e: WheelEvent) {
    const el = e.currentTarget as HTMLElement | null;
    if (!el) return;
    el.scrollLeft += Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
}

function selectTab(tabId: string) {
    if (suppressNextTabClick) {
        suppressNextTabClick = false;
        return;
    }
    pane.value.activeTabId = tabId;
    const tab = pane.value.tabs.find(t => t.id === tabId);
    if (tab && tab.path && (tab.dirty || (tab.entries.length === 0 && !tab.loading))) {
        tab.dirty = false;
        $1t.explorer.refreshTab(props.paneId, tab.id);
    }
}

function onTabMouseDown(tabId: string, idx: number, e: MouseEvent) {
    if (e.button !== 0 || pane.value.tabs.length <= 1) return;
    if ((e.target as HTMLElement | null)?.closest('.q-btn')) return;
    const startX = e.clientX;
    let currentIdx = idx;
    let dragging = false;

    const cleanup = () => {
        window.removeEventListener('mousemove', onMove, true);
        window.removeEventListener('mouseup', onUp, true);
        window.removeEventListener('pointerup', onUp, true);
    };

    const onMove = (ev: MouseEvent) => {
        if ((ev.buttons & 1) === 0) {
            onUp();
            return;
        }
        if (!dragging && Math.abs(ev.clientX - startX) < 6) return;
        if (!dragging) {
            dragging = true;
            draggingTabId.value = tabId;
        }
        const els = document.elementsFromPoint(ev.clientX, ev.clientY);
        for (const el of els) {
            const idxAttr = el.getAttribute('data-tab-index');
            if (idxAttr !== null) {
                const targetIdx = Number(idxAttr);
                if (Number.isInteger(targetIdx) && targetIdx !== currentIdx) {
                    $1t.explorer.reorderTab(props.paneId, currentIdx, targetIdx);
                    currentIdx = targetIdx;
                }
                break;
            }
        }
    };

    const onUp = () => {
        cleanup();
        if (dragging) {
            suppressNextTabClick = true;
            setTimeout(() => { suppressNextTabClick = false; }, 50);
        }
        draggingTabId.value = '';
    };

    window.addEventListener('mousemove', onMove, true);
    window.addEventListener('mouseup', onUp, true);
    window.addEventListener('pointerup', onUp, true);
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

// Set lookup: with "select all" on a big folder, includes() made every visible row O(n)
const selectedSet = computed(() => new Set(activeTab.value.selected));
function isSelected(path: string): boolean {
    return selectedSet.value.has(path);
}

function isCut(path: string): boolean {
    return explorerState.value.clipboard?.mode === 'cut' && explorerState.value.clipboard.paths.includes(path);
}

function ensureSelected(path: string) {
    if (!isSelected(path)) {
        activeTab.value.selected = [path];
    }
}

function onRowClick(item: ExplorerEntry, e: MouseEvent) {
    if (suppressNextClick) {
        suppressNextClick = false;
        return;
    }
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
        if (isSelected(item.path)) {
            activeTab.value.selected = activeTab.value.selected.filter(p => p !== item.path);
        } else {
            activeTab.value.selected = [...activeTab.value.selected, item.path];
        }
    } else {
        activeTab.value.selected = [item.path];
    }
    lastClickedPath = item.path;
}

function onRowDblClick(item: ExplorerEntry) {
    if (item.dir) {
        $1t.explorer.openInActiveTab(props.paneId, item.path);
    } else if (item.isAudio) {
        playTrack(item.path);
    } else if (item.playlist) {
        openInQuickTag(item.path, false);
    }
}

function playTrack(path: string) {
    $1t.player.value.loadTrack(path);
    setTimeout(() => $1t.player.value.play(), 150);
}

function openInQuickTag(path: string, isDir = false) {
    if (!path) return;
    $1t.settings.value.path = path;
    $1t.quickTag.value.loadedPath = path;
    $1t.saveSettings(false);
    $1t.loadQuickTag();
    if (isDir) {
        const normTarget = normalizePath(path);
        if (normalizePath(activeTab.value.path) !== normTarget) {
            $1t.explorer.openInActiveTab(props.paneId, path);
        }
        if (!props.compact && props.paneId !== 'left') {
            const leftTab = getActiveTab('left');
            if (normalizePath(leftTab.path) !== normTarget) {
                $1t.explorer.openInActiveTab('left', path);
            }
        }
    }
    if (!props.compact) {
        try { localStorage.setItem('waxlab_qt_browser_mode', 'explorer'); } catch (_) {}
        router.push('/tag');
    }
}

function entryIcon(item: ExplorerEntry): string {
    if (item.dir) return 'mdi-folder';
    if (item.playlist) return 'mdi-playlist-music';
    if (item.isAudio) return 'mdi-music-note';
    return 'mdi-file-outline';
}

function entryColor(item: ExplorerEntry): string {
    if (item.dir) return 'primary';
    if (item.playlist) return 'cyan-4';
    if (item.isAudio) return 'grey-3';
    return 'grey-6';
}

function promptNewFolder() {
    $q.dialog({
        title: t('exp.newFolder'),
        message: t('exp.newFolderPrompt'),
        prompt: { model: '', type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
        ok: { color: 'primary', flat: true },
        cancel: { color: 'grey-5', flat: true },
        persistent: false,
    }).onOk((name: string) => {
        $1t.explorer.createDir(activeTab.value.path, name, props.paneId);
    });
}

function promptRename(path?: string) {
    if (!path) return;
    const currentName = path.split(/[/\\]/).pop() || '';
    $q.dialog({
        title: t('exp.rename'),
        prompt: { model: currentName, type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
        ok: { color: 'primary', flat: true },
        cancel: { color: 'grey-5', flat: true },
    }).onOk((newName: string) => {
        $1t.explorer.renamePath(path, newName, props.paneId);
    });
}

function confirmDelete(permanent: boolean) {
    const count = activeTab.value.selected.length;
    if (!count) return;
    $q.dialog({
        title: permanent ? t('exp.deletePermanent') : t('exp.moveToTrash'),
        message: permanent
            ? t('exp.confirmDeletePermanent', { count })
            : t('exp.confirmDeleteTrash', { count }),
        cancel: { color: 'grey-5', flat: true },
        ok: { color: permanent ? 'red' : 'primary', flat: true, label: t('common.delete') },
    }).onOk(() => {
        $1t.explorer.deletePaths([...activeTab.value.selected], permanent, props.paneId);
    });
}

function onPaneKeyDown(e: KeyboardEvent) {
    const target = e.target as HTMLElement | null;
    if (target && (target.nodeName === 'INPUT' || target.nodeName === 'TEXTAREA' || target.isContentEditable)) {
        return;
    }
    const mod = e.ctrlKey || e.metaKey;
    if (e.key === 'Escape') {
        if (explorerState.value.clipboard) {
            explorerState.value.clipboard = null;
            e.preventDefault();
            e.stopPropagation();
            return;
        }
        if (activeTab.value.selected.length > 0) {
            activeTab.value.selected = [];
            e.preventDefault();
            e.stopPropagation();
        }
        return;
    }
    if (e.key === 'F2' && activeTab.value.selected.length === 1) {
        e.preventDefault();
        promptRename(activeTab.value.selected[0]);
        return;
    }
    if (e.key === 'Enter' && activeTab.value.selected.length === 1) {
        const item = sortedEntries.value.find(x => x.path === activeTab.value.selected[0]);
        if (item) {
            e.preventDefault();
            onRowDblClick(item);
        }
        return;
    }
    if (e.key === 'Backspace' && !mod && !e.altKey) {
        e.preventDefault();
        $1t.explorer.goBack(props.paneId);
        return;
    }
    if (mod && e.code === 'KeyA') {
        e.preventDefault();
        activeTab.value.selected = sortedEntries.value.map(x => x.path);
        return;
    }
    if (mod && e.code === 'KeyC') {
        e.preventDefault();
        $1t.explorer.copySelected(props.paneId);
        return;
    }
    if (mod && e.code === 'KeyX') {
        e.preventDefault();
        $1t.explorer.cutSelected(props.paneId);
        return;
    }
    if (mod && e.code === 'KeyV') {
        e.preventDefault();
        $1t.explorer.pasteTo(props.paneId);
        return;
    }
    if (mod && e.code === 'KeyD' && activeTab.value.selected.length > 0) {
        e.preventDefault();
        $1t.explorer.duplicatePaths([...activeTab.value.selected], props.paneId);
        return;
    }
    if (mod && e.code === 'KeyT') {
        e.preventDefault();
        $1t.explorer.addTab(props.paneId);
        return;
    }
    if (mod && e.code === 'KeyW' && pane.value.tabs.length > 1) {
        e.preventDefault();
        $1t.explorer.closeTab(props.paneId, activeTab.value.id);
        return;
    }
    if (e.key === 'Delete' || (e.metaKey && e.key === 'Backspace')) {
        if (activeTab.value.selected.length > 0) {
            e.preventDefault();
            confirmDelete(e.shiftKey);
        }
    }
}

function parentDirOf(p: string): string {
    const clean = p.replace(/[/\\]+$/, '');
    if (/^[A-Za-z]:$/.test(clean)) return `${clean}\\`;
    const idx = Math.max(clean.lastIndexOf('/'), clean.lastIndexOf('\\'));
    const parent = idx <= 0 ? '/' : clean.slice(0, idx);
    return /^[A-Za-z]:$/.test(parent) ? `${parent}\\` : parent;
}

function onRowMouseDown(item: ExplorerEntry, e: MouseEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as HTMLElement | null)?.closest<HTMLElement>('.exp-pane')?.focus({ preventScroll: true });
    const startX = e.clientX;
    const startY = e.clientY;
    let dragging = false;
    let finished = false;

    const paths = isSelected(item.path) ? [...activeTab.value.selected] : [item.path];

    const cleanup = () => {
        window.removeEventListener('mousemove', onMove, true);
        window.removeEventListener('mouseup', onUp, true);
        window.removeEventListener('pointerup', onUp, true);
        window.removeEventListener('keydown', onKeyDown, true);
        window.removeEventListener('blur', onCancel);
    };

    const resetDragState = () => {
        explorerState.value.dragPayload = null;
        explorerState.value.dragCursor = null;
        explorerState.value.dropTargetDir = '';
        explorerState.value.dropTargetPaneId = '';
    };

    const onCancel = () => {
        if (finished) return;
        finished = true;
        cleanup();
        if (dragging) {
            suppressNextClick = true;
            setTimeout(() => { suppressNextClick = false; }, 50);
        }
        resetDragState();
    };

    const onKeyDown = (ev: KeyboardEvent) => {
        if (ev.key === 'Escape') {
            ev.preventDefault();
            ev.stopPropagation();
            onCancel();
        }
    };

    const onMove = (ev: MouseEvent) => {
        if (finished) return;
        if ((ev.buttons & 1) === 0) {
            onUp(ev);
            return;
        }
        if (!dragging && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) {
            return;
        }
        if (!dragging) {
            dragging = true;
            if (!isSelected(item.path)) {
                activeTab.value.selected = [item.path];
            }
            explorerState.value.dragPayload = {
                paneId: props.paneId,
                paths,
            };
        }
        explorerState.value.dragCursor = {
            x: ev.clientX,
            y: ev.clientY,
            count: paths.length,
            copy: ev.altKey,
        };

        const els = document.elementsFromPoint(ev.clientX, ev.clientY);
        let foundDir = '';
        let foundPane: 'left' | 'right' | '' = '';
        for (const el of els) {
            if (playlistDrop.handler && el.hasAttribute('data-drop-playlist')) {
                foundDir = PLAYLIST_DROP_TARGET;
                break;
            }
            const d = el.getAttribute('data-drop-dir');
            if (d) {
                foundDir = d;
                const pAttr = el.getAttribute('data-drop-pane');
                foundPane = pAttr === 'right' ? 'right' : pAttr === 'left' ? 'left' : '';
                break;
            }
        }
        explorerState.value.dropTargetDir = foundDir;
        explorerState.value.dropTargetPaneId = foundPane;
    };

    const onUp = (ev: MouseEvent) => {
        if (finished) return;
        finished = true;
        cleanup();

        if (dragging) {
            suppressNextClick = true;
            setTimeout(() => { suppressNextClick = false; }, 50);

            const payload = explorerState.value.dragPayload;
            const destDir = explorerState.value.dropTargetDir;
            const destPane = explorerState.value.dropTargetPaneId || props.paneId;
            const mode: 'copy' | 'move' = ev.altKey ? 'copy' : 'move';

            if (payload?.paths.length && destDir === PLAYLIST_DROP_TARGET) {
                playlistDrop.handler?.(payload.paths);
            } else if (payload?.paths.length && destDir) {
                const isNoopMove = mode === 'move' && payload.paths.every(p => parentDirOf(p) === destDir.replace(/[/\\]+$/, ''));
                const isSelfDrop = payload.paths.some(p => destDir === p || destDir.startsWith(`${p}/`) || destDir.startsWith(`${p}\\`));
                if (!isNoopMove && !isSelfDrop) {
                    $1t.explorer.moveOrCopyTo(mode, payload.paths, destDir, destPane);
                }
            }
        }

        resetDragState();
    };

    window.addEventListener('mousemove', onMove, true);
    window.addEventListener('mouseup', onUp, true);
    window.addEventListener('pointerup', onUp, true);
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('blur', onCancel);
}
</script>

<style lang='scss' scoped>
.exp-pane {
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: var(--radius-md);
    overflow: hidden;
    outline: none;
}
.exp-pane-active {
    border-color: color-mix(in srgb, var(--q-primary) 45%, transparent);
}
.exp-tabs-bar {
    background: #101114;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    min-height: 32px;
    flex-shrink: 0;
    overflow: hidden;
}
.exp-tabs-scroll {
    gap: var(--space-2);
    overflow-x: auto;
    overflow-y: hidden !important;
    scrollbar-width: none;
    -ms-overflow-style: none;
}
.exp-tabs-scroll::-webkit-scrollbar {
    display: none;
    width: 0;
    height: 0;
}
.exp-tab {
    max-width: 170px;
    flex-shrink: 0;
    border-radius: 4px 4px 0 0;
    color: #9e9e9e;
    border: 1px solid transparent;
}
.exp-tab-active {
    background: #181a1f;
    color: #ffffff;
    border-color: rgba(255, 255, 255, 0.08);
    border-top: 2px solid var(--q-primary) !important;
    border-bottom-color: transparent;
}
.exp-tab-qt-loaded {
    color: var(--q-primary);
}
.exp-tab-dragging {
    opacity: 0.65;
}
.exp-tab-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--q-primary);
    flex-shrink: 0;
}
.exp-qt-active-bar {
    background: color-mix(in srgb, var(--q-primary) 8%, #101114);
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}
.exp-load-qt-btn {
    opacity: 0.75;
}
.exp-row:hover .exp-load-qt-btn {
    opacity: 1;
}
.exp-fav-btn {
    opacity: 0;
    transition: opacity 0.12s;
}
.exp-row:hover .exp-fav-btn,
.exp-fav-btn-active {
    opacity: 1;
}
.exp-tab-title {
    max-width: 115px;
}
.exp-nav-bar {
    background: #181a1f;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}
.exp-breadcrumbs {
    background: rgba(255, 255, 255, 0.04);
    border-radius: var(--radius-sm);
    height: 28px;
    min-width: 0;
}
.exp-bc-scroll {
    white-space: nowrap;
    min-width: 0;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
}
.exp-bc-scroll::-webkit-scrollbar {
    display: none;
}
.exp-crumb:hover {
    background: rgba(255, 255, 255, 0.08);
}
.exp-filter-bar {
    background: #181a1f;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}
.exp-filter-input {
    width: 100%;
}
.exp-toolbar {
    background: #141518;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}
.exp-cols-header {
    height: 26px;
    background: #101114;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    user-select: none;
}
.exp-col-ext {
    width: 72px;
    flex-shrink: 0;
}
.exp-col-size {
    width: 82px;
    flex-shrink: 0;
}
.exp-col-date {
    width: 120px;
    flex-shrink: 0;
}
.exp-col-resizable {
    position: relative;
    padding-left: 6px;
}
.exp-col-resizer {
    position: absolute;
    left: 0;
    top: 3px;
    bottom: 3px;
    width: 6px;
    cursor: col-resize;
    border-left: 1px solid rgba(255, 255, 255, 0.14);
}
.exp-col-resizer:hover {
    border-left-color: var(--q-primary);
}
.exp-row {
    height: 30px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.02);
    user-select: none;
    -webkit-user-drag: none;
}
.exp-row:hover {
    background: rgba(255, 255, 255, 0.05);
}
.exp-row-selected {
    background: color-mix(in srgb, var(--q-primary) 20%, transparent) !important;
}
.exp-row-qt-loaded {
    background: color-mix(in srgb, var(--q-primary) 12%, transparent);
    box-shadow: inset 3px 0 0 0 var(--q-primary);
}
.exp-row-cut {
    opacity: 0.45;
}
.exp-row-drop, .exp-drop-target {
    outline: 1px dashed var(--q-primary);
    background: color-mix(in srgb, var(--q-primary) 10%, transparent);
}
.exp-status {
    height: 24px;
    background: #101114;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
}
.exp-drag-ghost {
    position: fixed;
    z-index: 9999;
    pointer-events: none;
    background: var(--q-primary);
    color: #0b0c0e;
    border-radius: var(--radius-md);
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.45);
}
.exp-home-drives-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 260px));
    gap: var(--space-3);
}
.exp-home-item {
    max-width: 280px;
}
.exp-home-item:hover, .exp-home-drive:hover {
    background: rgba(255, 255, 255, 0.06);
}
.exp-home-drive {
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(255, 255, 255, 0.05);
}
</style>
