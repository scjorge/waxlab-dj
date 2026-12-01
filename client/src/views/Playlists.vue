<template>
<div class="playlists-page row no-wrap full-width" :class="{ 'pl-kbd-nav': keyboardNavActive }" :style="{ height: playlistsHeight }">
    <!-- Left Sidebar: Reusable Folders, Playlists & Smart Playlists Tree (resizable) -->
    <div
        class="playlists-sidebar column bg-darker"
        :class="{ 'playlists-sidebar-focused': focusArea === 'sidebar' }"
        :style="{ width: sidebarWidth + 'px' }"
        @mousedown="focusArea = 'sidebar'"
    >
        <div class="pl-side-tabs row items-center no-wrap q-px-xs" style="gap: 2px;">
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
            <!-- Top Toolbar -->
            <div class="column q-pa-sm playlists-toolbar" style="gap: 8px;">
                <div class="row items-center no-wrap" style="gap: 10px; min-width: 0;">
                    <q-icon
                        :name="nodeIcon(selectedNode)"
                        size="22px"
                        :style="selectedNode.color ? { color: selectedNode.color } : {}"
                        :color="selectedNode.color ? undefined : (selectedNode.kind === 'smart' ? 'amber-5' : 'primary')"
                    />
                    <div style="min-width: 0;">
                        <div class="text-subtitle1 text-weight-bold text-grey-1 ellipsis">{{ selectedNode.name }}</div>
                        <div class="text-caption text-grey-5 row items-center no-wrap" style="gap: 6px;" v-if="selectedNode.kind !== 'folder'">
                            <span>{{ displayedTracks.length }} {{ t('playlists.tracksCount') }} • {{ formatDuration(totalDurationSec) }}</span>
                            <span v-if="bpmRange" class="text-grey-4">
                                • {{ bpmRange.min === bpmRange.max ? `${bpmRange.min}` : `${bpmRange.min}–${bpmRange.max}` }} BPM
                            </span>
                            <span v-if="selectedNode.kind === 'smart'" class="text-amber-5">({{ t('playlists.smartBadge') }})</span>
                        </div>
                    </div>
                </div>

                <div v-if="selectedNode.kind !== 'folder'" class="row items-center justify-start wrap" style="gap: 6px;">
                    <q-input
                        :model-value="searchFilter"
                        @update:model-value="(v: string | number | null) => searchFilter = v == null ? '' : String(v)"
                        dense outlined clearable
                        :placeholder="t('playlists.filterPlaceholder')"
                        style="width: 270px;"
                    >
                        <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
                    </q-input>

                    <PlaybackOptionsBlock scope='playlist' />

                    <q-btn
                        flat dense no-caps size="sm"
                        :color="highlightHarmony ? 'primary' : 'grey-5'"
                        icon="mdi-music-clef-treble"
                        :label="t('playlists.harmony')"
                        @click="toggleHighlightHarmony"
                    >
                        <q-tooltip>{{ t('playlists.harmonyTip') }}</q-tooltip>
                    </q-btn>

                    <q-btn
                        v-if="selectedNode.kind === 'smart'"
                        flat dense no-caps size="sm" icon="mdi-tune" color="amber-5"
                        :label="t('playlists.editRules')"
                        @click="treePanelRef?.openSmartEditor(selectedNode)"
                    />

                    <q-btn
                        flat round dense size="sm"
                        :icon="selectedNode.kind === 'smart' ? 'mdi-playlist-check' : 'mdi-content-copy'"
                        :color="selectedNode.kind === 'smart' ? 'amber-5' : 'grey-4'"
                        @click="$1t.playlists.duplicateAsStatic(selectedNode)"
                    >
                        <q-tooltip>{{ selectedNode.kind === 'smart' ? t('playlists.snapshotSmart') : t('playlists.duplicate') }}</q-tooltip>
                    </q-btn>

                    <q-btn
                        flat round dense size="sm"
                        icon="mdi-music-box-multiple-outline"
                        color="grey-4"
                        @click="openPlaylistInLibrary"
                    >
                        <q-tooltip>{{ t('playlists.openInLibrary') }}</q-tooltip>
                    </q-btn>

                    <q-btn
                        flat round dense size="sm" icon="mdi-refresh" color="grey-4"
                        @click="$1t.playlists.selectNode(selectedNode.nodeId)"
                    />

                    <q-btn
                        v-if="sortBy !== 'manual' && !searchFilter.trim() && !reorderMode.active"
                        dense unelevated no-caps size="sm"
                        color="primary"
                        text-color="black"
                        icon="mdi-content-save-outline"
                        :label="t('playlists.applyOrder')"
                        @click="applyCurrentOrder"
                    >
                        <q-tooltip>{{ t('playlists.applyOrderTip') }}</q-tooltip>
                    </q-btn>

                    <template v-if="selectedNode.kind === 'playlist'">
                        <q-btn
                            v-if="duplicateItemIds.length > 0"
                            dense outline no-caps size="sm"
                            color="amber-5"
                            icon="mdi-content-duplicate"
                            :label="t('playlists.duplicatesBadge', { count: duplicateItemIds.length })"
                            @click="confirmRemoveDuplicates"
                        />
                        <q-btn
                            v-if="missingItemIds.length > 0"
                            dense outline no-caps size="sm"
                            color="negative"
                            icon="mdi-alert-circle-outline"
                            :label="t('playlists.missingBadge', { count: missingItemIds.length })"
                            @click="confirmRemoveMissing"
                        />
                    </template>
                </div>
            </div>

            <!-- Reorder Mode Banner -->
            <div
                v-if="selectedNode.kind !== 'folder' && reorderMode.active"
                class="row items-center justify-start wrap q-px-sm q-py-xs pl-reorder-bar"
                style="gap: 10px;"
            >
                <div class="row items-center q-gutter-xs">
                    <q-icon name="mdi-swap-vertical" size="xs" color="amber-5" />
                    <span class="text-caption text-weight-medium text-amber-2">
                        {{ t('playlists.reorderBanner') }}
                    </span>
                </div>
                <div class="row items-center q-gutter-xs">
                    <q-btn
                        dense unelevated no-caps size="xs"
                        color="amber-5" text-color="black"
                        icon="mdi-check"
                        :label="t('playlists.confirmOrder')"
                        @click="commitReorderMode"
                    />
                    <q-btn
                        dense flat no-caps size="xs"
                        color="grey-4"
                        icon="mdi-close"
                        :label="t('common.cancel')"
                        @click="cancelReorderMode"
                    />
                </div>
            </div>

            <!-- Batch Selection Bar -->
            <div
                v-if="selectedNode.kind !== 'folder' && selectedItemIds.length > 1 && !reorderMode.active"
                class="row items-center justify-start wrap q-px-sm q-py-xs pl-batch-bar"
                style="gap: 12px;"
            >
                <div class="row items-center q-gutter-xs">
                    <q-icon name="mdi-checkbox-multiple-marked-outline" size="xs" color="primary" />
                    <span class="text-caption text-weight-medium text-white">
                        {{ t('playlists.selectedCount', { count: selectedItemIds.length }) }}
                    </span>
                </div>
                <div class="row items-center wrap" style="gap: 4px;">
                    <q-btn flat dense no-caps size="sm" icon="mdi-playlist-plus" color="primary" :label="t('playlists.addToPlaylist')">
                        <PlaylistAddMenu :close-depth="1" @select="(pid) => addSelectedToPlaylist(pid)" />
                    </q-btn>
                    <q-btn
                        v-if="selectedNode.kind === 'playlist'"
                        flat dense no-caps size="sm" icon="mdi-playlist-edit" color="grey-3"
                        :label="t('playlists.moveToPlaylist')"
                    >
                        <PlaylistAddMenu :close-depth="1" @select="(pid) => moveSelectedToPlaylist(pid)" />
                    </q-btn>
                    <q-btn
                        v-if="selectedNode.kind === 'playlist'"
                        flat dense no-caps size="sm" icon="mdi-delete-outline" color="negative"
                        :label="t('playlists.removeSelected')"
                        @click="removeSelectedItems"
                    />
                    <q-btn flat round dense size="xs" icon="mdi-close" color="grey-5" @click="clearSelection">
                        <q-tooltip>{{ t('playlists.clearSelection') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>

            <!-- Folder summary -->
            <div v-if="selectedNode.kind === 'folder'" class="col column flex-center text-grey-5">
                <q-icon name="mdi-folder-music-outline" size="56px" class="q-mb-sm text-grey-6" />
                <div class="text-subtitle1">{{ selectedNode.name }}</div>
                <div class="row q-gutter-sm q-mt-md">
                    <q-btn outline no-caps color="primary" icon="mdi-playlist-plus" :label="t('playlists.newPlaylist')" @click="treePanelRef?.openCreateDialog('playlist', selectedNode.nodeId)" />
                    <q-btn outline no-caps color="amber-5" icon="mdi-auto-fix" :label="t('playlists.newSmart')" @click="treePanelRef?.openCreateDialog('smart', selectedNode.nodeId)" />
                </div>
            </div>

            <!-- Track List (virtualized for large playlists) -->
            <div v-else class="col column no-wrap" style="min-height: 0;">
                <div v-if="state.loadingTracks" class="row flex-center q-pa-xl">
                    <q-circular-progress indeterminate color="primary" size="36px" />
                </div>
                <div v-else-if="displayedTracks.length === 0" class="column flex-center text-grey-6 q-pa-xl">
                    <div class="text-body1">{{ t('playlists.noTracks') }}</div>
                    <div class="text-caption q-mt-xs" v-if="selectedNode.kind === 'playlist'">
                        {{ t('playlists.addHint') }}
                    </div>
                </div>
                <q-virtual-scroll
                    v-else
                    ref="virtualScrollRef"
                    type="table"
                    dense
                    flat
                    dark
                    class="col bg-transparent playlists-table"
                    :items="displayedTracks"
                    :virtual-scroll-item-size="36"
                    :virtual-scroll-sticky-size-start="32"
                >
                    <template v-slot:before>
                        <thead class="text-left">
                            <tr class="text-grey-5">
                                <th class="text-left" style="width: 36px;"></th>
                                <th class="text-left pl-th-sortable" style="width: 48px;" @click="sortBy = 'manual'">
                                    <span>#</span>
                                </th>
                                <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.title + 'px' }" @click="toggleSort('title')">
                                    <span class="ellipsis">{{ t('playlists.colTitle') }}</span>
                                    <q-icon v-if="sortBy === 'title'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('title', $event)"></div>
                                </th>
                                <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.artist + 'px' }" @click="toggleSort('artist')">
                                    <span class="ellipsis">{{ t('playlists.colArtist') }}</span>
                                    <q-icon v-if="sortBy === 'artist'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('artist', $event)"></div>
                                </th>
                                <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.genre + 'px' }" @click="toggleSort('genre')">
                                    <span class="ellipsis">{{ t('playlists.colGenre') }}</span>
                                    <q-icon v-if="sortBy === 'genre'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('genre', $event)"></div>
                                </th>
                                <th class="text-right pl-th-resizable pl-th-sortable" :style="{ width: colWidths.bpm + 'px' }" @click="toggleSort('bpm')">
                                    <q-icon v-if="sortBy === 'bpm'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-mr-xs" />
                                    <span>BPM</span>
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('bpm', $event)"></div>
                                </th>
                                <th class="text-center pl-th-resizable pl-th-sortable" :style="{ width: colWidths.key + 'px' }" @click="toggleSort('key')">
                                    <span>Key</span>
                                    <q-icon v-if="sortBy === 'key'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('key', $event)"></div>
                                </th>
                                <th class="text-center pl-th-resizable pl-th-sortable" :style="{ width: colWidths.energy + 'px' }" @click="toggleSort('energy')">
                                    <span class="ellipsis">{{ t('playlists.colEnergy') }}</span>
                                    <q-icon v-if="sortBy === 'energy'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('energy', $event)"></div>
                                </th>
                                <th class="text-center pl-th-resizable pl-th-sortable" :style="{ width: colWidths.mood + 'px' }" @click="toggleSort('mood')">
                                    <span class="ellipsis">{{ t('playlists.colMood') }}</span>
                                    <q-icon v-if="sortBy === 'mood'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('mood', $event)"></div>
                                </th>
                                <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.comments + 'px' }" @click="toggleSort('comments')">
                                    <span class="ellipsis">{{ t('playlists.colComments') }}</span>
                                    <q-icon v-if="sortBy === 'comments'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('comments', $event)"></div>
                                </th>
                                <th class="text-right pl-th-resizable pl-th-sortable" :style="{ width: colWidths.duration + 'px' }" @click="toggleSort('duration')">
                                    <q-icon v-if="sortBy === 'duration'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-mr-xs" />
                                    <span>{{ t('playlists.colDuration') }}</span>
                                    <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('duration', $event)"></div>
                                </th>
                                <th class="text-right" style="width: 120px;"></th>
                            </tr>
                        </thead>
                    </template>
                    <template v-slot="{ item: track, index: idx }">
                        <tr
                            :key="track.itemId"
                            :data-pl-track-idx="idx"
                            class="track-row"
                            :class="{
                                'track-missing': !track.available,
                                'track-selected': selectedSet.has(track.itemId),
                                'track-reordering': reorderMode.active && reorderMode.itemId === track.itemId,
                                'track-playing': $1t.player.value.path === track.path,
                                'track-match-perfect': harmonicMatchFor(track) === 'perfect',
                                'track-match-key': harmonicMatchFor(track) === 'key',
                                'track-dragging': trackDrag.active && trackDrag.draggedIds.includes(track.itemId),
                                'drop-before': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'before',
                                'drop-after': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'after',
                            }"
                            @mousedown.left="onTrackMouseDown(idx, track, $event)"
                            @click="onRowClick(idx, track, $event)"
                            @contextmenu="onRowContextMenu(idx, track)"
                            @dblclick="playTrack(track)"
                        >
                            <td>
                                <q-btn
                                    flat round dense size="xs"
                                    :icon="$1t.player.value.path === track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                                    :color="$1t.player.value.path === track.path ? 'primary' : 'grey-4'"
                                    :disable="!track.available"
                                    @click.stop="playTrack(track)"
                                />
                            </td>
                            <td class="text-grey-5 text-caption">
                                <div class="row items-center no-wrap">
                                    <q-icon
                                        v-if="reorderMode.active && reorderMode.itemId === track.itemId"
                                        name="mdi-swap-vertical"
                                        size="15px"
                                        class="text-amber-5 q-mr-xs"
                                    />
                                    <q-icon
                                        v-else
                                        name="mdi-drag-vertical"
                                        size="14px"
                                        class="text-grey-6 q-mr-xs cursor-grab"
                                    />
                                    <span>{{ idx + 1 }}</span>
                                </div>
                            </td>
                            <td>
                                <div class="row items-center no-wrap" style="gap: 6px; min-width: 0;">
                                    <div class="ellipsis" :class="$1t.player.value.path === track.path ? 'text-primary text-weight-medium' : 'text-grey-2'">
                                        {{ track.title || track.filename }}
                                    </div>
                                    <span
                                        v-if="harmonicMatchFor(track)"
                                        class="pl-harmony-dot"
                                        :class="harmonicMatchFor(track) === 'perfect' ? 'bg-positive' : 'bg-primary'"
                                    >
                                        <q-tooltip>{{ harmonicMatchFor(track) === 'perfect' ? t('playlists.matchPerfect') : t('playlists.matchKey') }}</q-tooltip>
                                    </span>
                                </div>
                                <div v-if="!track.available" class="text-caption text-negative">
                                    {{ t('playlists.missingFile') }}
                                </div>
                            </td>
                            <td class="text-grey-4 ellipsis">{{ track.artist || '—' }}</td>
                            <td class="text-grey-5 ellipsis">{{ track.genre || '—' }}</td>
                            <td class="text-right text-grey-3 monospace">{{ track.bpm ? Math.round(track.bpm) : '—' }}</td>
                            <td class="text-center monospace text-weight-bold" :style="track.key ? keyColor(track.key) : {}">{{ track.key || '—' }}</td>
                            <td class="text-center">
                                <q-rating
                                    v-if="track.rating && track.rating > 0"
                                    :model-value="track.rating"
                                    size="13px"
                                    color="amber-5"
                                    readonly
                                />
                                <span v-else-if="track.energy != null && track.energy > 0" class="text-grey-4 text-caption monospace">
                                    {{ Math.round(track.energy * 100) }}%
                                </span>
                                <span v-else class="text-grey-6">—</span>
                            </td>
                            <td class="text-center">
                                <q-chip
                                    v-if="track.mood && getMoodStyle(track.mood)"
                                    dense
                                    size="sm"
                                    class="q-ma-none"
                                    :color="getMoodStyle(track.mood).color"
                                    :outline="getMoodStyle(track.mood).outline"
                                    :label="getMoodStyle(track.mood).mood"
                                />
                                <span v-else class="text-grey-6">—</span>
                            </td>
                            <td>
                                <div class="ellipsis text-grey-4 text-caption">
                                    {{ track.comments || '—' }}
                                    <q-tooltip v-if="track.comments">{{ track.comments }}</q-tooltip>
                                </div>
                            </td>
                            <td class="text-right text-grey-5 monospace">{{ formatDuration(track.durationSec) }}</td>
                            <td class="text-right">
                                <div class="row no-wrap justify-end q-gutter-xs">
                                    <template v-if="canManualReorder">
                                        <q-btn flat round dense size="xs" icon="mdi-arrow-up" color="grey-5" :disable="idx === 0" @click.stop="moveItem(idx, -1)" />
                                        <q-btn flat round dense size="xs" icon="mdi-arrow-down" color="grey-5" :disable="idx === displayedTracks.length - 1" @click.stop="moveItem(idx, 1)" />
                                    </template>
                                    <q-btn flat round dense size="xs" icon="mdi-radar" color="grey-4" :disable="!track.available" @click.stop="openSimilar(track.path)">
                                        <q-tooltip>{{ t('similarity.findSimilar') }}</q-tooltip>
                                    </q-btn>
                                    <q-btn
                                        v-if="selectedNode.kind === 'playlist'"
                                        flat round dense size="xs" icon="mdi-close" color="negative"
                                        @click.stop="$1t.playlists.removeItems(selectedNode.nodeId, [track.itemId])"
                                    />
                                </div>
                            </td>

                            <q-menu context-menu>
                                <q-list dense style="min-width: 220px;">
                                    <q-item v-if="selectedItemIds.length <= 1" clickable v-close-popup :disable="!track.available" @click="playTrack(track)">
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-play" size="xs" /></q-item-section>
                                        <q-item-section>{{ $1t.player.value.path === track.path && $1t.player.value.playing ? t('player.pause') : t('player.play') }}</q-item-section>
                                    </q-item>
                                    <q-item clickable>
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-playlist-plus" size="xs" color="primary" /></q-item-section>
                                        <q-item-section>{{ t('playlists.addToPlaylist') }}</q-item-section>
                                        <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
                                        <PlaylistAddMenu @select="(pid) => addSelectedToPlaylist(pid)" />
                                    </q-item>
                                    <q-item v-if="selectedNode.kind === 'playlist'" clickable>
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-playlist-edit" size="xs" /></q-item-section>
                                        <q-item-section>{{ t('playlists.moveToPlaylist') }}</q-item-section>
                                        <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
                                        <PlaylistAddMenu @select="(pid) => moveSelectedToPlaylist(pid)" />
                                    </q-item>
                                    <q-item v-if="selectedNode.kind === 'playlist'" clickable v-close-popup @click="duplicateSelectedItems">
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-content-duplicate" size="xs" /></q-item-section>
                                        <q-item-section>{{ t('playlists.duplicateTrack') }} (D)</q-item-section>
                                    </q-item>
                                    <q-separator />
                                    <q-item clickable v-close-popup @click="openPlaylistInLibrary">
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-music-box-multiple-outline" size="xs" /></q-item-section>
                                        <q-item-section>{{ t('playlists.openInLibrary') }}</q-item-section>
                                    </q-item>
                                    <q-item
                                        v-if="selectedItemIds.length <= 1"
                                        clickable v-close-popup
                                        :disable="!track.available || !$1t.editProjectId.value"
                                        @click="sendToEdit(track)"
                                    >
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-content-cut" size="xs" /></q-item-section>
                                        <q-item-section>{{ t('playlists.sendToEdit') }}</q-item-section>
                                        <q-tooltip v-if="!$1t.editProjectId.value">{{ t('playlists.openEditProjectFirst') }}</q-tooltip>
                                    </q-item>
                                    <q-item
                                        v-if="selectedItemIds.length <= 1"
                                        clickable v-close-popup
                                        :disable="!track.available"
                                        @click="revealTrackInExplorer(track)"
                                    >
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-folder-open-outline" size="xs" /></q-item-section>
                                        <q-item-section>{{ t('playlists.revealInExplorer') }}</q-item-section>
                                    </q-item>
                                    <q-item
                                        v-if="selectedItemIds.length <= 1"
                                        clickable v-close-popup
                                        :disable="!track.available"
                                        @click="openSimilar(track.path)"
                                    >
                                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-radar" size="xs" /></q-item-section>
                                        <q-item-section>{{ t('similarity.findSimilar') }}</q-item-section>
                                    </q-item>
                                    <template v-if="selectedNode.kind === 'playlist'">
                                        <q-separator />
                                        <q-item clickable v-close-popup class="text-negative" @click="removeSelectedItems">
                                            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-delete-outline" size="xs" color="negative" /></q-item-section>
                                            <q-item-section>{{ t('playlists.removeSelected') }}<span v-if="selectedItemIds.length > 1"> ({{ selectedItemIds.length }})</span></q-item-section>
                                        </q-item>
                                    </template>
                                </q-list>
                            </q-menu>
                        </tr>
                    </template>
                </q-virtual-scroll>
            </div>
        </template>
    </div>

    <SimilarTracksDialog v-model="similarDialog.open" :track-path="similarDialog.path" />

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
import { playbackScope, playbackOpt } from '../scripts/playbackOptions';
import SideExplorer from '../components/SideExplorer.vue';
import { explorerState, playlistDrop, PLAYLIST_DROP_TARGET } from '../scripts/explorer';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { keyColor } from '../scripts/quicktag';
import { parseCamelot } from '../scripts/camelot';
import { PlaylistNode, PlaylistTrackItem, playlistState } from '../scripts/playlists';
import PlaylistTreePanel from '../components/PlaylistTreePanel.vue';
import PlaylistAddMenu from '../components/PlaylistAddMenu.vue';
import SimilarTracksDialog from '../components/SimilarTracksDialog.vue';
import PlaybackOptionsBlock from '../components/PlaybackOptionsBlock.vue';

const $1t = get1t();
const $q = useQuasar();
const router = useRouter();
const { t } = useI18n();
const state = playlistState;

const treePanelRef = ref<InstanceType<typeof PlaylistTreePanel> | null>(null);
const virtualScrollRef = ref<any>(null);
const searchFilter = ref('');
const similarDialog = ref({ open: false, path: '' });

// Sidebar resize
const sidebarWidth = ref<number>(loadSidebarWidth());
function loadSidebarWidth(): number {
    try {
        const raw = Number(localStorage.getItem('waxlab_pl_sidebar_width'));
        if (raw) return Math.max(200, Math.min(520, raw));
    } catch (_) {}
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
        try { localStorage.setItem('waxlab_pl_sidebar_width', String(sidebarWidth.value)); } catch (_) {}
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

// Column widths
type ResizableCol = 'title' | 'artist' | 'genre' | 'bpm' | 'key' | 'energy' | 'mood' | 'comments' | 'duration';
const colWidths = ref<Record<ResizableCol, number>>(loadPlColWidths());
function loadPlColWidths(): Record<ResizableCol, number> {
    try {
        const raw = localStorage.getItem('waxlab_pl_col_widths');
        if (raw) {
            const p = JSON.parse(raw);
            return {
                title: Math.max(100, Math.min(600, Number(p.title) || 260)),
                artist: Math.max(80, Math.min(450, Number(p.artist) || 190)),
                genre: Math.max(70, Math.min(300, Number(p.genre) || 120)),
                bpm: Math.max(52, Math.min(160, Number(p.bpm) || 72)),
                key: Math.max(52, Math.min(160, Number(p.key) || 68)),
                energy: Math.max(68, Math.min(160, Number(p.energy) || 96)),
                mood: Math.max(72, Math.min(200, Number(p.mood) || 105)),
                comments: Math.max(90, Math.min(450, Number(p.comments) || 180)),
                duration: Math.max(60, Math.min(180, Number(p.duration) || 80)),
            };
        }
    } catch (_) {}
    return { title: 260, artist: 190, genre: 120, bpm: 72, key: 68, energy: 96, mood: 105, comments: 180, duration: 80 };
}

function startColResize(col: ResizableCol, e: MouseEvent) {
    const startX = e.clientX;
    const startW = colWidths.value[col];
    const minW = ['bpm', 'key', 'duration', 'energy'].includes(col) ? 52 : 72;
    const onMove = (ev: MouseEvent) => {
        colWidths.value[col] = Math.max(minW, Math.min(600, startW + (ev.clientX - startX)));
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        try { localStorage.setItem('waxlab_pl_col_widths', JSON.stringify(colWidths.value)); } catch (_) {}
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

// Toggles (auto-play & harmony)
const highlightHarmony = ref<boolean>(localStorage.getItem('waxlab_pl_harmony') !== 'false');

// Explorer panel (drag files into the active playlist)
const sidebarTab = ref<'playlists' | 'explorer'>(localStorage.getItem('waxlab_pl_sidebar_tab') === 'explorer' ? 'explorer' : 'playlists');
const explorerDropActive = computed(() =>
    !!explorerState.value.dragPayload && explorerState.value.dropTargetDir === PLAYLIST_DROP_TARGET
);
const AUDIO_EXT = /\.(mp3|flac|wav|aiff?|m4a|aac|ogg|opus|wma|alac|mp4)$/i;

function isSidebarTab(tab: string) {
    return sidebarTab.value === tab;
}

function setSidebarTab(tab: 'playlists' | 'explorer') {
    sidebarTab.value = tab;
    try { localStorage.setItem('waxlab_pl_sidebar_tab', tab); } catch (_) {}
}

function onExplorerDrop(paths: string[]) {
    const node = selectedNode.value;
    if (!node || node.kind !== 'playlist') return;
    const files = paths.filter(p => AUDIO_EXT.test(p));
    if (files.length) $1t.playlists.addTracks(node.nodeId, files);
}

function toggleHighlightHarmony() {
    highlightHarmony.value = !highlightHarmony.value;
    try { localStorage.setItem('waxlab_pl_harmony', String(highlightHarmony.value)); } catch (_) {}
}

// Sorting
type SortCol = 'manual' | ResizableCol;
const sortBy = ref<SortCol>('manual');
const sortDir = ref<'asc' | 'desc'>('asc');

function toggleSort(col: ResizableCol) {
    if (sortBy.value !== col) {
        sortBy.value = col;
        sortDir.value = 'asc';
    } else if (sortDir.value === 'asc') {
        sortDir.value = 'desc';
    } else {
        sortBy.value = 'manual';
        sortDir.value = 'asc';
    }
}

function getMoodStyle(name: string) {
    const found = $1t.settings.value.quickTag.moods.find(m => m.mood.toLowerCase() === name.toLowerCase());
    if (found) return { mood: found.mood, color: found.color, outline: false };
    return { mood: name, color: 'white', outline: true };
}

function energyScore(tr: PlaylistTrackItem): number | null {
    if (tr.rating && tr.rating > 0) return tr.rating;
    if (tr.energy != null && tr.energy > 0) return tr.energy * 5;
    return null;
}

function camelotRank(key?: string | null): number {
    const p = parseCamelot(key || undefined);
    if (!p) return 9999;
    return p.num * 2 + (p.letter === 'B' ? 1 : 0);
}

const selectedNode = computed(() => state.value.nodes.find(n => n.nodeId === state.value.selectedNodeId) || null);

const filteredTracks = computed(() => {
    const q = searchFilter.value.trim().toLowerCase();
    if (!q) return state.value.tracks;
    return state.value.tracks.filter(tr =>
        tr.title.toLowerCase().includes(q)
        || tr.artist.toLowerCase().includes(q)
        || tr.genre.toLowerCase().includes(q)
        || (tr.key || '').toLowerCase().includes(q)
        || (tr.mood || '').toLowerCase().includes(q)
        || (tr.comments || '').toLowerCase().includes(q)
        || tr.filename.toLowerCase().includes(q)
    );
});

const displayedTracks = computed(() => {
    if (reorderMode.value.active) {
        const byId = new Map(state.value.tracks.map(tr => [tr.itemId, tr]));
        const out: PlaylistTrackItem[] = [];
        for (const id of reorderMode.value.draftIds) {
            const tr = byId.get(id);
            if (tr) out.push(tr);
        }
        return out;
    }
    const base = filteredTracks.value;
    if (sortBy.value === 'manual') return base;
    const list = base.slice();
    const dir = sortDir.value === 'asc' ? 1 : -1;
    list.sort((a, b) => {
        switch (sortBy.value) {
            case 'title':
                return (a.title || a.filename).localeCompare(b.title || b.filename, undefined, { sensitivity: 'base' }) * dir;
            case 'artist':
                return (a.artist || '').localeCompare(b.artist || '', undefined, { sensitivity: 'base' }) * dir;
            case 'genre':
                return (a.genre || '').localeCompare(b.genre || '', undefined, { sensitivity: 'base' }) * dir;
            case 'bpm': {
                const av = a.bpm && a.bpm > 0 ? a.bpm : (dir > 0 ? Number.POSITIVE_INFINITY : Number.NEGATIVE_INFINITY);
                const bv = b.bpm && b.bpm > 0 ? b.bpm : (dir > 0 ? Number.POSITIVE_INFINITY : Number.NEGATIVE_INFINITY);
                return (av - bv) * dir;
            }
            case 'key': {
                const ar = camelotRank(a.key);
                const br = camelotRank(b.key);
                if (ar !== br) return (ar - br) * dir;
                return (a.key || '').localeCompare(b.key || '') * dir;
            }
            case 'energy': {
                const ae = energyScore(a);
                const be = energyScore(b);
                const av = ae !== null ? ae : (dir > 0 ? Number.POSITIVE_INFINITY : Number.NEGATIVE_INFINITY);
                const bv = be !== null ? be : (dir > 0 ? Number.POSITIVE_INFINITY : Number.NEGATIVE_INFINITY);
                return (av - bv) * dir;
            }
            case 'mood':
                return (a.mood || '').localeCompare(b.mood || '', undefined, { sensitivity: 'base' }) * dir;
            case 'comments':
                return (a.comments || '').localeCompare(b.comments || '', undefined, { sensitivity: 'base' }) * dir;
            case 'duration':
                return ((a.durationSec || 0) - (b.durationSec || 0)) * dir;
            default:
                return 0;
        }
    });
    return list;
});

const canManualReorder = computed(() =>
    Boolean(selectedNode.value && selectedNode.value.kind !== 'folder' && !searchFilter.value.trim() && sortBy.value === 'manual' && !reorderMode.value.active)
);

const totalDurationSec = computed(() =>
    displayedTracks.value.reduce((acc, tr) => acc + (tr.durationSec || 0), 0)
);

const bpmRange = computed<{ min: number; max: number } | null>(() => {
    let min = Infinity;
    let max = -Infinity;
    for (const tr of displayedTracks.value) {
        if (tr.bpm && tr.bpm > 0) {
            const b = Math.round(tr.bpm);
            if (b < min) min = b;
            if (b > max) max = b;
        }
    }
    return min <= max ? { min, max } : null;
});

// Duplicates & Missing stats
const duplicateItemIds = computed<string[]>(() => {
    const seen = new Set<string>();
    const dups: string[] = [];
    for (const tr of state.value.tracks) {
        const norm = tr.path.trim();
        if (seen.has(norm)) dups.push(tr.itemId);
        else seen.add(norm);
    }
    return dups;
});

const missingItemIds = computed<string[]>(() =>
    state.value.tracks.filter(tr => !tr.available).map(tr => tr.itemId)
);

function confirmRemoveDuplicates() {
    if (!selectedNode.value || duplicateItemIds.value.length === 0) return;
    const count = duplicateItemIds.value.length;
    const nodeId = selectedNode.value.nodeId;
    const ids = duplicateItemIds.value.slice();
    $q.dialog({
        title: t('playlists.duplicatesBadge', { count }),
        message: t('playlists.removeDuplicatesConfirm', { count }),
        dark: true,
        class: 'bg-dark text-white',
        ok: { label: t('common.delete'), color: 'amber-5', textColor: 'black', unelevated: true, noCaps: true },
        cancel: { label: t('common.cancel'), flat: true, color: 'grey-4', noCaps: true },
    }).onOk(() => {
        $1t.playlists.removeItems(nodeId, ids);
        $q.notify({ message: t('playlists.duplicatesRemoved', { count }), color: 'positive', textColor: 'black', position: 'top-right', timeout: 2200 });
    });
}

function confirmRemoveMissing() {
    if (!selectedNode.value || missingItemIds.value.length === 0) return;
    const count = missingItemIds.value.length;
    const nodeId = selectedNode.value.nodeId;
    const ids = missingItemIds.value.slice();
    $q.dialog({
        title: t('playlists.missingBadge', { count }),
        message: t('playlists.removeMissingConfirm', { count }),
        dark: true,
        class: 'bg-dark text-white',
        ok: { label: t('common.delete'), color: 'negative', unelevated: true, noCaps: true },
        cancel: { label: t('common.cancel'), flat: true, color: 'grey-4', noCaps: true },
    }).onOk(() => {
        $1t.playlists.removeItems(nodeId, ids);
        $q.notify({ message: t('playlists.missingRemoved', { count }), color: 'positive', textColor: 'black', position: 'top-right', timeout: 2200 });
    });
}

function applyCurrentOrder() {
    if (!selectedNode.value || selectedNode.value.kind === 'folder') return;
    const orderedIds = displayedTracks.value.map(tr => tr.itemId);
    $1t.playlists.reorderItems(selectedNode.value.nodeId, orderedIds);
    sortBy.value = 'manual';
    sortDir.value = 'asc';
    $q.notify({ message: t('playlists.orderSaved'), color: 'positive', textColor: 'black', position: 'top-right', timeout: 2000 });
}

// Harmony highlight relative to playing track
const playingTrackMeta = computed<{ key?: string | null; bpm?: number | null } | null>(() => {
    const p = $1t.player.value.path;
    if (!p) return null;
    const pl = state.value.tracks.find(tr => tr.path === p);
    if (pl) return { key: pl.key, bpm: pl.bpm };
    const qt = $1t.quickTag.value.tracks.find(tr => tr.path === p);
    if (qt) return { key: qt.key, bpm: qt.bpm };
    return null;
});

function harmonicMatchFor(track: PlaylistTrackItem): 'perfect' | 'key' | null {
    if (!highlightHarmony.value || !$1t.player.value.path || track.path === $1t.player.value.path) return null;
    const refMeta = playingTrackMeta.value;
    if (!refMeta) return null;
    const refKey = parseCamelot(refMeta.key || undefined);
    const trKey = parseCamelot(track.key || undefined);
    if (!refKey || !trKey) return null;

    const sameNum = refKey.num === trKey.num;
    const sameLetter = refKey.letter === trKey.letter;
    const diff = (trKey.num - refKey.num + 12) % 12;
    const keyCompatible = sameNum || (sameLetter && (diff === 1 || diff === 11));
    if (!keyCompatible) return null;

    const refBpm = refMeta.bpm || 0;
    const trBpm = track.bpm || 0;
    if (refBpm > 0 && trBpm > 0) {
        const ratio = trBpm / refBpm;
        const bpmCompatible =
            Math.abs(ratio - 1) <= 0.06
            || Math.abs(ratio - 2) <= 0.06
            || Math.abs(ratio - 0.5) <= 0.06;
        if (bpmCompatible) return 'perfect';
    }
    return 'key';
}

// Focus area ('tracks' | 'sidebar'), keyboard hover suppression & Reorder Mode (C key)
const focusArea = ref<'tracks' | 'sidebar'>('tracks');
const keyboardNavActive = ref(false);
let autoSelectFirstOnLoad = false;
let pendingSelectIndexAfterRemove: number | null = null;
let lastMouseX = -1;
let lastMouseY = -1;

function onWindowMouseMove(ev: MouseEvent) {
    if (!keyboardNavActive.value) {
        lastMouseX = ev.clientX;
        lastMouseY = ev.clientY;
        return;
    }
    if (lastMouseX < 0 || Math.hypot(ev.clientX - lastMouseX, ev.clientY - lastMouseY) > 4) {
        keyboardNavActive.value = false;
        lastMouseX = ev.clientX;
        lastMouseY = ev.clientY;
    }
}

const reorderMode = ref<{
    active: boolean;
    itemId: string;
    originalIds: string[];
    draftIds: string[];
}>({ active: false, itemId: '', originalIds: [], draftIds: [] });

function onTreeNodeSelect(node: PlaylistNode) {
    $1t.playlists.selectNode(node.nodeId);
    if (node.kind !== 'folder') {
        autoSelectFirstOnLoad = true;
        focusArea.value = 'tracks';
    }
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
        const playingIdx = $1t.player.value.path ? list.findIndex(tr => tr.path === $1t.player.value.path) : -1;
        targetIdx = playingIdx >= 0 ? playingIdx : 0;
    }
    const target = list[targetIdx];
    if (!target) return;
    const ids = list.map(tr => tr.itemId);
    reorderMode.value = {
        active: true,
        itemId: target.itemId,
        originalIds: ids.slice(),
        draftIds: ids,
    };
    selectedItemIds.value = [target.itemId];
    lastSelectedIndex.value = targetIdx;
}

function stepReorderItem(delta: number) {
    if (!reorderMode.value.active) return;
    const ids = reorderMode.value.draftIds;
    const curIdx = ids.indexOf(reorderMode.value.itemId);
    if (curIdx === -1) return;
    const nextIdx = Math.max(0, Math.min(ids.length - 1, curIdx + delta));
    if (nextIdx === curIdx) return;
    const nextIds = ids.slice();
    const [moved] = nextIds.splice(curIdx, 1);
    nextIds.splice(nextIdx, 0, moved);
    reorderMode.value.draftIds = nextIds;
    selectedItemIds.value = [reorderMode.value.itemId];
    lastSelectedIndex.value = nextIdx;
    virtualScrollRef.value?.scrollTo?.(nextIdx, 'center');
}

function commitReorderMode() {
    if (!reorderMode.value.active || !selectedNode.value || selectedNode.value.kind === 'folder') {
        cancelReorderMode();
        return;
    }
    const orderedIds = reorderMode.value.draftIds.slice();
    const movedId = reorderMode.value.itemId;
    const finalIdx = orderedIds.indexOf(movedId);
    reorderMode.value = { active: false, itemId: '', originalIds: [], draftIds: [] };
    sortBy.value = 'manual';
    sortDir.value = 'asc';
    $1t.playlists.reorderItems(selectedNode.value.nodeId, orderedIds);
    selectedItemIds.value = movedId ? [movedId] : [];
    lastSelectedIndex.value = finalIdx >= 0 ? finalIdx : null;
    $q.notify({ message: t('playlists.orderSaved'), color: 'positive', textColor: 'black', position: 'top-right', timeout: 2000 });
}

function cancelReorderMode() {
    reorderMode.value = { active: false, itemId: '', originalIds: [], draftIds: [] };
}

// Multi-selection & actions
const selectedItemIds = ref<string[]>([]);
const selectedSet = computed(() => new Set(selectedItemIds.value));
const lastSelectedIndex = ref<number | null>(null);
let suppressNextRowClick = false;

watch(() => state.value.selectedNodeId, () => {
    cancelReorderMode();
    selectedItemIds.value = [];
    lastSelectedIndex.value = null;
    sortBy.value = 'manual';
    sortDir.value = 'asc';
});

watch(() => state.value.tracks, (tracks) => {
    const valid = new Set(tracks.map(tr => tr.itemId));
    selectedItemIds.value = selectedItemIds.value.filter(id => valid.has(id));
    if (pendingSelectIndexAfterRemove !== null) {
        const targetIdx = pendingSelectIndexAfterRemove;
        pendingSelectIndexAfterRemove = null;
        if (displayedTracks.value.length > 0) {
            const clamped = Math.max(0, Math.min(displayedTracks.value.length - 1, targetIdx));
            selectedItemIds.value = [displayedTracks.value[clamped].itemId];
            lastSelectedIndex.value = clamped;
            virtualScrollRef.value?.scrollTo?.(clamped, 'center');
        }
        autoSelectFirstOnLoad = false;
        return;
    }
    if (autoSelectFirstOnLoad && displayedTracks.value.length > 0) {
        autoSelectFirstOnLoad = false;
        selectedItemIds.value = [displayedTracks.value[0].itemId];
        lastSelectedIndex.value = 0;
        virtualScrollRef.value?.scrollTo?.(0, 'start');
    } else if (tracks.length === 0) {
        autoSelectFirstOnLoad = false;
    }
});

function clearSelection() {
    selectedItemIds.value = [];
    lastSelectedIndex.value = null;
}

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
    } else if (e.ctrlKey || e.metaKey) {
        if (selectedSet.value.has(track.itemId)) {
            selectedItemIds.value = selectedItemIds.value.filter(id => id !== track.itemId);
        } else {
            selectedItemIds.value = [...selectedItemIds.value, track.itemId];
        }
        lastSelectedIndex.value = idx;
    } else {
        selectedItemIds.value = [track.itemId];
        lastSelectedIndex.value = idx;
    }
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

function addSelectedToPlaylist(targetPlaylistId: string) {
    const paths = selectedTracksList().map(tr => tr.path).filter(Boolean);
    if (!paths.length) return;
    $1t.playlists.addTracks(targetPlaylistId, paths);
}

function moveSelectedToPlaylist(targetPlaylistId: string) {
    if (!selectedNode.value || selectedNode.value.kind !== 'playlist') return;
    const list = selectedTracksList();
    if (!list.length) return;
    if (targetPlaylistId === selectedNode.value.nodeId) return;
    const paths = list.map(tr => tr.path).filter(Boolean);
    const ids = list.map(tr => tr.itemId);
    if (paths.length) $1t.playlists.addTracks(targetPlaylistId, paths);
    $1t.playlists.removeItems(selectedNode.value.nodeId, ids);
    clearSelection();
    $q.notify({ message: t('playlists.tracksMoved', { count: ids.length }), color: 'positive', textColor: 'black', position: 'top-right', timeout: 2200 });
}

function removeSelectedItems() {
    if (!selectedNode.value || selectedNode.value.kind !== 'playlist' || selectedItemIds.value.length === 0) return;
    pendingSelectIndexAfterRemove = lastSelectedIndex.value;
    $1t.playlists.removeItems(selectedNode.value.nodeId, selectedItemIds.value.slice());
    clearSelection();
}

function duplicateSelectedItems() {
    if (!selectedNode.value) return;
    if (selectedNode.value.kind === 'playlist') {
        if (selectedItemIds.value.length === 0) return;
        $1t.playlists.duplicateItems(selectedNode.value.nodeId, selectedItemIds.value.slice());
        return;
    }
    if (selectedNode.value.kind === 'smart') {
        $1t.playlists.duplicateAsStatic(selectedNode.value);
    }
}

function openPlaylistInLibrary() {
    if (!selectedNode.value || selectedNode.value.kind === 'folder') return;
    $1t.loadPlaylistInQuickTag(selectedNode.value.nodeId);
    router.push('/library');
}

function sendToEdit(track: PlaylistTrackItem) {
    if (!track.available || !$1t.editProjectId.value) return;
    $1t.editPath.value = track.path;
    router.push('/edit');
}

function revealTrackInExplorer(track: PlaylistTrackItem) {
    if (!track.available) return;
    const norm = track.path.replace(/[\\/]+$/, '');
    const sepIdx = Math.max(norm.lastIndexOf('/'), norm.lastIndexOf('\\'));
    const parent = sepIdx > 0 ? norm.slice(0, sepIdx) : (norm.startsWith('/') ? '/' : '');
    if (parent) {
        $1t.explorer.openInActiveTab('left', parent);
        router.push('/explorer');
    }
}

// Drag-and-drop: reorder in manual mode OR drop onto another playlist in tree sidebar
const trackDrag = ref<{
    active: boolean;
    fromIdx: number;
    draggedIds: string[];
    draggedPaths: string[];
    name: string;
    x: number;
    y: number;
    overIdx: number | null;
    position: 'before' | 'after' | null;
    overTreeNodeId: string | null;
}>({ active: false, fromIdx: -1, draggedIds: [], draggedPaths: [], name: '', x: 0, y: 0, overIdx: null, position: null, overTreeNodeId: null });

function onTrackMouseDown(idx: number, track: PlaylistTrackItem, e: MouseEvent) {
    if (e.button !== 0 || !selectedNode.value || selectedNode.value.kind === 'folder') return;
    if ((e.target as HTMLElement)?.closest('button, .q-btn')) return;

    const useSelection = selectedSet.value.has(track.itemId) && selectedItemIds.value.length > 1;
    const draggedTracks = useSelection ? selectedTracksList() : [track];
    const draggedIds = draggedTracks.map(tr => tr.itemId);
    const draggedPaths = draggedTracks.map(tr => tr.path).filter(Boolean);
    const label = draggedTracks.length > 1
        ? t('playlists.dragTracksCount', { count: draggedTracks.length })
        : (track.title || track.filename);

    const startX = e.clientX;
    const startY = e.clientY;
    trackDrag.value = {
        active: false,
        fromIdx: idx,
        draggedIds,
        draggedPaths,
        name: label,
        x: startX,
        y: startY,
        overIdx: null,
        position: null,
        overTreeNodeId: null,
    };

    const onMove = (ev: MouseEvent) => {
        if (!trackDrag.value.active) {
            if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
            trackDrag.value.active = true;
            suppressNextRowClick = true;
        }
        trackDrag.value.x = ev.clientX;
        trackDrag.value.y = ev.clientY;

        const elAtPoint = document.elementFromPoint(ev.clientX, ev.clientY);
        const treeEl = elAtPoint?.closest('[data-pl-node-id]') as HTMLElement | null;
        if (treeEl && treeEl.dataset.plNodeId) {
            const targetNode = state.value.nodes.find(n => n.nodeId === treeEl.dataset.plNodeId);
            if (targetNode && targetNode.kind === 'playlist' && targetNode.nodeId !== selectedNode.value?.nodeId) {
                trackDrag.value.overTreeNodeId = targetNode.nodeId;
                trackDrag.value.overIdx = null;
                trackDrag.value.position = null;
                return;
            }
        }
        trackDrag.value.overTreeNodeId = null;

        if (!canManualReorder.value || trackDrag.value.draggedIds.length !== 1) {
            trackDrag.value.overIdx = null;
            trackDrag.value.position = null;
            return;
        }
        const rowEl = elAtPoint?.closest('[data-pl-track-idx]') as HTMLElement | null;
        if (!rowEl || rowEl.dataset.plTrackIdx === undefined) {
            trackDrag.value.overIdx = null;
            trackDrag.value.position = null;
            return;
        }
        const overIdx = Number(rowEl.dataset.plTrackIdx);
        if (Number.isNaN(overIdx) || overIdx === idx) {
            trackDrag.value.overIdx = null;
            trackDrag.value.position = null;
            return;
        }
        const rect = rowEl.getBoundingClientRect();
        trackDrag.value.overIdx = overIdx;
        trackDrag.value.position = (ev.clientY - rect.top) < rect.height * 0.5 ? 'before' : 'after';
    };

    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        if (trackDrag.value.active && selectedNode.value) {
            if (trackDrag.value.overTreeNodeId && trackDrag.value.draggedPaths.length > 0) {
                $1t.playlists.addTracks(trackDrag.value.overTreeNodeId, trackDrag.value.draggedPaths);
            } else if (canManualReorder.value && trackDrag.value.overIdx !== null && trackDrag.value.draggedIds.length === 1) {
                const ids = state.value.tracks.map(tr => tr.itemId);
                const [moved] = ids.splice(idx, 1);
                let insertAt = trackDrag.value.overIdx;
                if (idx < insertAt) insertAt -= 1;
                if (trackDrag.value.position === 'after') insertAt += 1;
                insertAt = Math.max(0, Math.min(ids.length, insertAt));
                ids.splice(insertAt, 0, moved);
                $1t.playlists.reorderItems(selectedNode.value.nodeId, ids);
            }
        }
        trackDrag.value = {
            active: false, fromIdx: -1, draggedIds: [], draggedPaths: [], name: '',
            x: 0, y: 0, overIdx: null, position: null, overTreeNodeId: null,
        };
    };

    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

function nodeIcon(node: PlaylistNode) {
    if (node.kind === 'folder') return 'mdi-folder-open';
    if (node.kind === 'smart') return 'mdi-auto-fix';
    return 'mdi-playlist-music';
}

function playTrack(track: PlaylistTrackItem) {
    if (!track.available) return;
    if ($1t.player.value.path === track.path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
        return;
    }
    $1t.player.value.loadTrack(track.path);
    $1t.player.value.play();
}

function moveItem(index: number, delta: number) {
    if (!selectedNode.value || !canManualReorder.value) return;
    const ids = state.value.tracks.map(tr => tr.itemId);
    const target = index + delta;
    if (target < 0 || target >= ids.length) return;
    const [moved] = ids.splice(index, 1);
    ids.splice(target, 0, moved);
    $1t.playlists.reorderItems(selectedNode.value.nodeId, ids);
}

function openSimilar(path: string) {
    similarDialog.value = { open: true, path };
}

function formatDuration(sec: number) {
    if (!sec || sec <= 0) return '0:00';
    const total = Math.round(sec);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    if (h > 0) return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
    return `${m}:${String(s).padStart(2, '0')}`;
}

function onKeyDown(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement | null)?.tagName;
    if (tag && ['INPUT', 'TEXTAREA', 'SELECT'].includes(tag)) return;
    if ((e.target as HTMLElement | null)?.isContentEditable) return;
    if (document.querySelector('.q-dialog')) return;

    const mod = e.metaKey || e.ctrlKey;
    const plain = !mod && !e.altKey;

    if (e.code === 'Space') {
        e.preventDefault();
        e.stopPropagation();
        if ($1t.player.value.path) {
            if ($1t.player.value.playing) $1t.player.value.pause();
            else $1t.player.value.play();
        } else if (lastSelectedIndex.value !== null) {
            const tr = displayedTracks.value[lastSelectedIndex.value];
            if (tr && tr.available) playTrack(tr);
        }
        return;
    }

    if (e.code === 'KeyP' && plain) {
        e.preventDefault();
        keyboardNavActive.value = true;
        if (reorderMode.value.active) cancelReorderMode();
        if (focusArea.value === 'sidebar') {
            focusArea.value = 'tracks';
        } else {
            setSidebarTab('playlists');
            focusArea.value = 'sidebar';
            treePanelRef.value?.focusCurrentOrFirst();
        }
        return;
    }

    // Sidebar playlist tree keyboard navigation
    if (focusArea.value === 'sidebar') {
        if (e.key === 'ArrowDown' || (e.code === 'KeyJ' && plain)) {
            e.preventDefault();
            keyboardNavActive.value = true;
            treePanelRef.value?.moveFocus(1);
            return;
        }
        if (e.key === 'ArrowUp' || (e.code === 'KeyK' && plain)) {
            e.preventDefault();
            keyboardNavActive.value = true;
            treePanelRef.value?.moveFocus(-1);
            return;
        }
        if (e.key === 'ArrowRight' || (e.code === 'KeyL' && plain)) {
            e.preventDefault();
            keyboardNavActive.value = true;
            treePanelRef.value?.expandFocused();
            return;
        }
        if (e.key === 'ArrowLeft' || (e.code === 'KeyH' && plain)) {
            e.preventDefault();
            keyboardNavActive.value = true;
            treePanelRef.value?.collapseFocused();
            return;
        }
        if (e.code === 'KeyD' && plain) {
            e.preventDefault();
            keyboardNavActive.value = true;
            treePanelRef.value?.duplicateFocused();
            return;
        }
        if (e.key === 'Enter') {
            e.preventDefault();
            keyboardNavActive.value = true;
            if (treePanelRef.value?.activateFocused()) {
                autoSelectFirstOnLoad = true;
                focusArea.value = 'tracks';
            }
            return;
        }
        if (e.key === 'Escape') {
            e.preventDefault();
            focusArea.value = 'tracks';
            return;
        }
        return;
    }

    if (!selectedNode.value || selectedNode.value.kind === 'folder' || displayedTracks.value.length === 0) return;

    // C toggles track reorder mode
    if (e.code === 'KeyC' && plain) {
        e.preventDefault();
        keyboardNavActive.value = true;
        if (reorderMode.value.active) commitReorderMode();
        else enterReorderMode();
        return;
    }

    if (reorderMode.value.active) {
        const step = (e.altKey || mod) ? 10 : 1;
        if (e.key === 'ArrowUp' || (e.code === 'KeyK' && !mod)) {
            e.preventDefault();
            keyboardNavActive.value = true;
            stepReorderItem(-step);
            return;
        }
        if (e.key === 'ArrowDown' || (e.code === 'KeyJ' && !mod)) {
            e.preventDefault();
            keyboardNavActive.value = true;
            stepReorderItem(step);
            return;
        }
        if (e.key === 'Enter') {
            e.preventDefault();
            commitReorderMode();
            return;
        }
        if (e.key === 'Escape') {
            e.preventDefault();
            cancelReorderMode();
            return;
        }
        return;
    }

    if (mod && e.code === 'KeyA') {
        e.preventDefault();
        selectedItemIds.value = displayedTracks.value.map(tr => tr.itemId);
        return;
    }
    if (e.key === 'Escape') {
        clearSelection();
        return;
    }

    // Audio seek Left/Right and H/L (matches Library)
    if (e.key === 'ArrowLeft' || (e.code === 'KeyH' && plain)) {
        e.preventDefault();
        const pos = $1t.player.value.position - 10000;
        $1t.player.value.seek(pos < 0 ? 0 : pos);
        return;
    }
    if (e.key === 'ArrowRight' || (e.code === 'KeyL' && plain)) {
        e.preventDefault();
        const pos = $1t.player.value.position + 30000;
        $1t.player.value.seek(pos > $1t.player.value.duration ? $1t.player.value.duration : pos);
        return;
    }

    // Track navigation Up/Down and K/J
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || (e.code === 'KeyJ' && !mod) || (e.code === 'KeyK' && !mod)) {
        e.preventDefault();
        keyboardNavActive.value = true;
        const step = (e.altKey || mod) ? 10 : 1;
        const delta = (e.key === 'ArrowDown' || e.code === 'KeyJ') ? step : -step;
        let nextIdx = 0;
        if (lastSelectedIndex.value !== null) {
            nextIdx = Math.max(0, Math.min(displayedTracks.value.length - 1, lastSelectedIndex.value + delta));
        } else if (delta < 0) {
            nextIdx = displayedTracks.value.length - 1;
        }
        const target = displayedTracks.value[nextIdx];
        if (!target) return;
        if (e.shiftKey && lastSelectedIndex.value !== null) {
            const from = Math.min(lastSelectedIndex.value, nextIdx);
            const to = Math.max(lastSelectedIndex.value, nextIdx);
            const merged = new Set(selectedItemIds.value);
            for (let i = from; i <= to; i++) {
                merged.add(displayedTracks.value[i].itemId);
            }
            selectedItemIds.value = Array.from(merged);
        } else {
            selectedItemIds.value = [target.itemId];
        }
        lastSelectedIndex.value = nextIdx;
        virtualScrollRef.value?.scrollTo?.(nextIdx, 'center');
        // Track switch via keyboard: load it and keep playing if the option is on
        if (!e.shiftKey && target.available && target.path !== $1t.player.value.path) {
            const keepPlaying = playbackOpt($1t.settings.value, 'continuePlayback') && $1t.player.value.playing;
            $1t.player.value.loadTrack(target.path);
            if (keepPlaying) $1t.player.value.play();
        }
        return;
    }
    if (e.key === 'Enter') {
        if (lastSelectedIndex.value !== null) {
            const tr = displayedTracks.value[lastSelectedIndex.value];
            if (tr && tr.available) {
                e.preventDefault();
                playTrack(tr);
            }
        }
        return;
    }
    if (e.code === 'KeyD' && plain) {
        e.preventDefault();
        keyboardNavActive.value = true;
        duplicateSelectedItems();
        return;
    }
    if (((e.code === 'KeyR' && plain) || e.key === 'Delete' || e.key === 'Backspace') && selectedNode.value.kind === 'playlist' && selectedItemIds.value.length > 0) {
        e.preventDefault();
        keyboardNavActive.value = true;
        removeSelectedItems();
    }
}

const playlistsHeight = ref('calc(100vh - 210px)');
let layoutResizeObserver: ResizeObserver | null = null;

function updatePlaylistsHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const headerH = header?.getBoundingClientRect().height ?? 66;
    const footerH = footer?.getBoundingClientRect().height ?? 0;
    const h = Math.max(320, Math.floor(window.innerHeight - headerH - footerH));
    playlistsHeight.value = `${h}px`;
}

onMounted(() => {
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

    $1t.onPlayerTrackEnded = () => {
        if (!playbackOpt($1t.settings.value, 'autoPlayNext') || !selectedNode.value || selectedNode.value.kind === 'folder') return false;
        const list = displayedTracks.value;
        if (list.length === 0) return false;
        const curIdx = list.findIndex(tr => tr.path === $1t.player.value.path);
        const start = curIdx >= 0 ? curIdx + 1 : 0;
        for (let i = start; i < list.length; i++) {
            const next = list[i];
            if (next.available) {
                selectedItemIds.value = [next.itemId];
                lastSelectedIndex.value = i;
                virtualScrollRef.value?.scrollTo?.(i, 'center');
                $1t.player.value.loadTrack(next.path);
                $1t.player.value.play();
                return true;
            }
        }
        return false;
    };
});

onUnmounted(() => {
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

<style scoped>
.playlists-page {
    overflow: hidden;
}
.playlists-sidebar {
    position: relative;
    flex-shrink: 0;
    overflow: hidden;
    min-width: 200px;
    min-height: 0;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
}
.playlists-sidebar-focused {
    box-shadow: inset 0 0 0 1px rgba(0, 210, 191, 0.45);
}
.pl-sidebar-resizer {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    width: 6px;
    cursor: col-resize;
    z-index: 5;
}
.pl-sidebar-resizer:hover {
    border-right: 2px solid var(--q-primary);
}
.playlists-sidebar :deep(.pl-tree-header) {
    justify-content: flex-start !important;
}
.playlists-sidebar :deep(.side-exp) {
    min-width: 0;
    width: 100%;
    overflow: hidden;
}
.playlists-main {
    position: relative;
    z-index: 0;
    overflow: hidden;
    min-width: 0;
    min-height: 0;
}
.pl-side-tabs {
    height: 34px;
    flex-shrink: 0;
    background: #121316;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.pl-side-tab {
    height: 22px;
    padding: 0 5px;
    border: 1px solid transparent;
    border-radius: 4px;
    background: transparent;
    color: #8f95a3;
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    min-width: 0;
}
.pl-side-tab:hover {
    color: #e5e7eb;
    background: rgba(255, 255, 255, 0.06);
}
.pl-side-tab-active {
    color: var(--q-primary);
    background: rgba(0, 210, 191, 0.12);
    border-color: rgba(0, 210, 191, 0.35);
}
.pl-drop-active {
    outline: 2px dashed var(--q-primary);
    outline-offset: -3px;
    background: color-mix(in srgb, var(--q-primary) 8%, transparent);
}
.playlists-toolbar {
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.pl-batch-bar {
    background: rgba(0, 210, 191, 0.08);
    border-bottom: 1px solid rgba(0, 210, 191, 0.2);
}
.pl-reorder-bar {
    background: rgba(255, 193, 7, 0.10);
    border-bottom: 1px solid rgba(255, 193, 7, 0.35);
}
.track-row {
    user-select: none;
}
.playlists-page:not(.pl-kbd-nav) .track-row:hover {
    background: rgba(255, 255, 255, 0.05);
}
.track-selected {
    background: rgba(0, 210, 191, 0.16) !important;
    box-shadow: inset 0 0 0 1px rgba(0, 210, 191, 0.45);
}
.track-reordering {
    background: rgba(255, 193, 7, 0.16) !important;
    outline: 1px solid rgba(255, 193, 7, 0.65);
}
.track-playing {
    background: rgba(0, 210, 191, 0.04);
}
.track-match-perfect {
    box-shadow: inset 3px 0 0 0 #21ba45;
}
.track-match-key {
    box-shadow: inset 3px 0 0 0 var(--q-primary);
}
.pl-harmony-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
}
.track-missing {
    opacity: 0.65;
}
.track-dragging {
    opacity: 0.45;
}
.drop-before {
    box-shadow: inset 0 2px 0 0 var(--q-primary);
}
.drop-after {
    box-shadow: inset 0 -2px 0 0 var(--q-primary);
}
.pl-drag-ghost {
    position: fixed;
    z-index: 9999;
    pointer-events: none;
    background: #1b1e24;
    border: 1px solid var(--q-primary);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
}
.playlists-table {
    min-height: 0;
}
.playlists-table :deep(table) {
    table-layout: fixed;
}
.playlists-table :deep(thead tr th) {
    position: sticky;
    top: 0;
    z-index: 1;
    background: #141518;
}
.pl-th-sortable {
    cursor: pointer;
    user-select: none;
}
.pl-th-sortable:hover {
    color: #ffffff;
}
.pl-th-resizable {
    position: relative;
    user-select: none;
}
.pl-col-resizer {
    position: absolute;
    right: 0;
    top: 4px;
    bottom: 4px;
    width: 6px;
    cursor: col-resize;
    border-right: 1px solid rgba(255, 255, 255, 0.14);
}
.pl-col-resizer:hover {
    border-right-color: var(--q-primary);
}
</style>
