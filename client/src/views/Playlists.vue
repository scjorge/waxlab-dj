<template>
<div class="playlists-page row no-wrap full-width" :style="{ height: plRootHeight }">
    <!-- Left Sidebar: Folders, Playlists & Smart Playlists Tree -->
    <div class="playlists-sidebar column bg-darker">
        <div class="row items-center justify-between q-pa-sm sidebar-header">
            <div class="text-subtitle2 text-weight-bold text-grey-3">{{ t('playlists.title') }}</div>
            <div class="row q-gutter-xs">
                <q-btn flat round dense size="sm" icon="mdi-folder-plus-outline" color="grey-4" @click="openCreateDialog('folder', null)">
                    <q-tooltip>{{ t('playlists.newFolder') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-playlist-plus" color="primary" @click="openCreateDialog('playlist', null)">
                    <q-tooltip>{{ t('playlists.newPlaylist') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-auto-fix" color="amber-5" @click="openCreateDialog('smart', null)">
                    <q-tooltip>{{ t('playlists.newSmart') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-file-import-outline" color="grey-4" @click="openImportM3u">
                    <q-tooltip>{{ t('playlists.importM3u') }}</q-tooltip>
                </q-btn>
            </div>
        </div>

        <div
            v-if="dragState.active"
            data-pl-drop-id="__root__"
            class="root-drop-zone q-mx-xs q-mt-xs q-pa-xs rounded-borders text-caption text-center"
            :class="{ 'drop-target-active': dragState.overId === '__root__' }"
        >
            <q-icon name="mdi-home-outline" size="xs" class="q-mr-xs" />
            {{ t('playlists.rootFolder') }}
        </div>

        <q-scroll-area class="col q-pa-xs" data-pl-drop-id="__root__">
            <div v-if="treeNodes.length === 0" class="text-caption text-grey-6 q-pa-md text-center">
                {{ t('playlists.emptyTree') }}
            </div>

            <div
                v-for="item in flatTree"
                :key="item.node.nodeId"
                :data-pl-node-id="item.node.nodeId"
                class="tree-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                :class="{
                    'tree-row-active': state.selectedNodeId === item.node.nodeId,
                    'drop-target-active': dragState.active && dragState.overId === item.node.nodeId && dragState.position === 'inside',
                    'drop-before': dragState.active && dragState.overId === item.node.nodeId && dragState.position === 'before',
                    'drop-after': dragState.active && dragState.overId === item.node.nodeId && dragState.position === 'after',
                    'tree-row-dragging': dragState.active && dragState.nodeId === item.node.nodeId
                }"
                :style="{ paddingLeft: `${8 + item.depth * 16}px` }"
                @mousedown.left="onTreeMouseDown(item.node, $event)"
                @click="onSelectTreeNode(item.node)"
            >
                <q-btn
                    v-if="item.node.kind === 'folder'"
                    flat round dense size="xs"
                    :icon="expandedFolders[item.node.nodeId] ? 'mdi-chevron-down' : 'mdi-chevron-right'"
                    class="q-mr-xs text-grey-5"
                    @click.stop="toggleFolder(item.node.nodeId)"
                />
                <span v-else style="width: 22px; display: inline-block;"></span>

                <q-icon
                    :name="nodeIcon(item.node)"
                    size="17px"
                    class="q-mr-xs"
                    :style="item.node.color ? { color: item.node.color } : {}"
                    :color="item.node.color ? undefined : (item.node.kind === 'smart' ? 'amber-5' : item.node.kind === 'folder' ? 'grey-4' : 'primary')"
                />

                <div class="col ellipsis text-body2 text-grey-2">{{ item.node.name }}</div>

                <q-badge
                    v-if="item.node.kind === 'playlist' && item.node.itemCount != null"
                    color="grey-9"
                    text-color="grey-4"
                    class="q-ml-xs"
                >
                    {{ item.node.itemCount }}
                </q-badge>

                <q-menu context-menu>
                    <q-list dense style="min-width: 180px;">
                        <template v-if="item.node.kind === 'folder'">
                            <q-item clickable v-close-popup @click="openCreateDialog('playlist', item.node.nodeId)">
                                <q-item-section avatar><q-icon name="mdi-playlist-plus" size="xs" /></q-item-section>
                                <q-item-section>{{ t('playlists.newPlaylist') }}</q-item-section>
                            </q-item>
                            <q-item clickable v-close-popup @click="openCreateDialog('smart', item.node.nodeId)">
                                <q-item-section avatar><q-icon name="mdi-auto-fix" size="xs" /></q-item-section>
                                <q-item-section>{{ t('playlists.newSmart') }}</q-item-section>
                            </q-item>
                            <q-item clickable v-close-popup @click="openCreateDialog('folder', item.node.nodeId)">
                                <q-item-section avatar><q-icon name="mdi-folder-plus-outline" size="xs" /></q-item-section>
                                <q-item-section>{{ t('playlists.newFolder') }}</q-item-section>
                            </q-item>
                            <q-separator />
                        </template>
                        <q-item v-if="item.node.kind === 'smart'" clickable v-close-popup @click="openSmartEditor(item.node)">
                            <q-item-section avatar><q-icon name="mdi-tune" size="xs" /></q-item-section>
                            <q-item-section>{{ t('playlists.editRules') }}</q-item-section>
                        </q-item>
                        <q-item v-if="item.node.kind !== 'folder'" clickable v-close-popup @click="openExportM3u(item.node)">
                            <q-item-section avatar><q-icon name="mdi-file-export-outline" size="xs" /></q-item-section>
                            <q-item-section>{{ t('playlists.exportM3u') }}</q-item-section>
                        </q-item>
                        <q-item clickable v-close-popup @click="openEditNodeDialog(item.node)">
                            <q-item-section avatar><q-icon name="mdi-pencil-outline" size="xs" /></q-item-section>
                            <q-item-section>{{ t('playlists.renameMove') }}</q-item-section>
                        </q-item>
                        <q-separator />
                        <q-item clickable v-close-popup class="text-negative" @click="confirmDeleteNode(item.node)">
                            <q-item-section avatar><q-icon name="mdi-delete-outline" color="negative" size="xs" /></q-item-section>
                            <q-item-section>{{ t('playlists.delete') }}</q-item-section>
                        </q-item>
                    </q-list>
                </q-menu>
            </div>
        </q-scroll-area>
    </div>

    <!-- Main Content: Selected Playlist Tracks -->
    <div class="col column playlists-main">
        <div v-if="!selectedNode" class="col column flex-center text-grey-6 q-pa-xl">
            <q-icon name="mdi-playlist-music-outline" size="64px" class="q-mb-md text-grey-7" />
            <div class="text-h6 text-grey-5">{{ t('playlists.selectPrompt') }}</div>
            <div class="text-caption q-mt-xs">{{ t('playlists.selectHint') }}</div>
        </div>

        <template v-else>
            <!-- Top Toolbar -->
            <div class="row items-center justify-between q-pa-sm playlists-toolbar">
                <div class="row items-center q-gutter-sm">
                    <q-icon
                        :name="nodeIcon(selectedNode)"
                        size="22px"
                        :style="selectedNode.color ? { color: selectedNode.color } : {}"
                        :color="selectedNode.color ? undefined : (selectedNode.kind === 'smart' ? 'amber-5' : 'primary')"
                    />
                    <div>
                        <div class="text-subtitle1 text-weight-bold text-grey-1">{{ selectedNode.name }}</div>
                        <div class="text-caption text-grey-5" v-if="selectedNode.kind !== 'folder'">
                            {{ filteredTracks.length }} {{ t('playlists.tracksCount') }} • {{ formatDuration(totalDurationSec) }}
                            <span v-if="selectedNode.kind === 'smart'" class="text-amber-5 q-ml-xs">({{ t('playlists.smartBadge') }})</span>
                        </div>
                    </div>
                </div>

                <div class="row items-center q-gutter-xs">
                    <q-input
                        v-if="selectedNode.kind !== 'folder'"
                        v-model="searchFilter"
                        dense outlined clearable
                        :placeholder="t('playlists.filterPlaceholder')"
                        style="width: 220px;"
                    >
                        <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
                    </q-input>

                    <q-btn
                        v-if="selectedNode.kind === 'smart'"
                        flat dense no-caps icon="mdi-tune" color="amber-5"
                        :label="t('playlists.editRules')"
                        @click="openSmartEditor(selectedNode)"
                    />
                    <q-btn
                        v-if="selectedNode.kind !== 'folder'"
                        flat dense no-caps icon="mdi-file-export-outline" color="grey-3"
                        :label="t('playlists.exportM3u')"
                        @click="openExportM3u(selectedNode)"
                    />
                    <q-btn
                        v-if="selectedNode.kind !== 'folder'"
                        flat round dense icon="mdi-refresh" color="grey-4"
                        @click="$1t.playlists.selectNode(selectedNode.nodeId)"
                    />
                </div>
            </div>

            <!-- Folder summary -->
            <div v-if="selectedNode.kind === 'folder'" class="col column flex-center text-grey-5">
                <q-icon name="mdi-folder-music-outline" size="56px" class="q-mb-sm text-grey-6" />
                <div class="text-subtitle1">{{ selectedNode.name }}</div>
                <div class="row q-gutter-sm q-mt-md">
                    <q-btn outline no-caps color="primary" icon="mdi-playlist-plus" :label="t('playlists.newPlaylist')" @click="openCreateDialog('playlist', selectedNode.nodeId)" />
                    <q-btn outline no-caps color="amber-5" icon="mdi-auto-fix" :label="t('playlists.newSmart')" @click="openCreateDialog('smart', selectedNode.nodeId)" />
                </div>
            </div>

            <!-- Track List -->
            <q-scroll-area v-else class="col">
                <div v-if="state.loadingTracks" class="row flex-center q-pa-xl">
                    <q-circular-progress indeterminate color="primary" size="36px" />
                </div>
                <div v-else-if="filteredTracks.length === 0" class="column flex-center text-grey-6 q-pa-xl">
                    <div class="text-body1">{{ t('playlists.noTracks') }}</div>
                    <div class="text-caption q-mt-xs" v-if="selectedNode.kind === 'playlist'">
                        {{ t('playlists.addHint') }}
                    </div>
                </div>
                <q-markup-table v-else dense flat dark class="bg-transparent playlists-table">
                    <thead>
                        <tr class="text-grey-5">
                            <th class="text-left" style="width: 36px;"></th>
                            <th class="text-left" style="width: 44px;">#</th>
                            <th class="text-left pl-th-resizable" :style="{ width: colWidths.title + 'px' }">
                                <span class="ellipsis">{{ t('playlists.colTitle') }}</span>
                                <div class="pl-col-resizer" @mousedown.stop.prevent="startColResize('title', $event)"></div>
                            </th>
                            <th class="text-left pl-th-resizable" :style="{ width: colWidths.artist + 'px' }">
                                <span class="ellipsis">{{ t('playlists.colArtist') }}</span>
                                <div class="pl-col-resizer" @mousedown.stop.prevent="startColResize('artist', $event)"></div>
                            </th>
                            <th class="text-left pl-th-resizable" :style="{ width: colWidths.genre + 'px' }">
                                <span class="ellipsis">{{ t('playlists.colGenre') }}</span>
                                <div class="pl-col-resizer" @mousedown.stop.prevent="startColResize('genre', $event)"></div>
                            </th>
                            <th class="text-right pl-th-resizable" :style="{ width: colWidths.bpm + 'px' }">
                                <span>BPM</span>
                                <div class="pl-col-resizer" @mousedown.stop.prevent="startColResize('bpm', $event)"></div>
                            </th>
                            <th class="text-center pl-th-resizable" :style="{ width: colWidths.key + 'px' }">
                                <span>Key</span>
                                <div class="pl-col-resizer" @mousedown.stop.prevent="startColResize('key', $event)"></div>
                            </th>
                            <th class="text-right pl-th-resizable" :style="{ width: colWidths.duration + 'px' }">
                                <span>{{ t('playlists.colDuration') }}</span>
                                <div class="pl-col-resizer" @mousedown.stop.prevent="startColResize('duration', $event)"></div>
                            </th>
                            <th class="text-right" style="width: 120px;"></th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="(track, idx) in filteredTracks"
                            :key="track.itemId"
                            :data-pl-track-idx="idx"
                            class="track-row"
                            :class="{
                                'track-missing': !track.available,
                                'track-playing': $1t.player.value.path === track.path,
                                'track-dragging': trackDrag.active && trackDrag.fromIdx === idx,
                                'drop-before': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'before',
                                'drop-after': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'after',
                            }"
                            @mousedown.left="onTrackMouseDown(idx, track, $event)"
                            @dblclick="playTrack(track)"
                        >
                            <td>
                                <q-btn
                                    flat round dense size="xs"
                                    :icon="$1t.player.value.path === track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                                    :color="$1t.player.value.path === track.path ? 'primary' : 'grey-4'"
                                    :disable="!track.available"
                                    @click="playTrack(track)"
                                />
                            </td>
                            <td class="text-grey-5 text-caption">
                                <div class="row items-center no-wrap">
                                    <q-icon
                                        v-if="selectedNode.kind === 'playlist' && !searchFilter"
                                        name="mdi-drag-vertical"
                                        size="14px"
                                        class="text-grey-6 q-mr-xs cursor-grab"
                                    />
                                    <span>{{ idx + 1 }}</span>
                                </div>
                            </td>
                            <td>
                                <div class="ellipsis text-grey-2">
                                    {{ track.title || track.filename }}
                                </div>
                                <div v-if="!track.available" class="text-caption text-negative">
                                    {{ t('playlists.missingFile') }}
                                </div>
                            </td>
                            <td class="text-grey-4 ellipsis">{{ track.artist || '—' }}</td>
                            <td class="text-grey-5 ellipsis">{{ track.genre || '—' }}</td>
                            <td class="text-right text-grey-3">{{ track.bpm ? Math.round(track.bpm) : '—' }}</td>
                            <td class="text-center text-primary">{{ track.key || '—' }}</td>
                            <td class="text-right text-grey-5">{{ formatDuration(track.durationSec) }}</td>
                            <td class="text-right">
                                <div class="row no-wrap justify-end q-gutter-xs">
                                    <template v-if="selectedNode.kind === 'playlist' && !searchFilter">
                                        <q-btn flat round dense size="xs" icon="mdi-arrow-up" color="grey-5" :disable="idx === 0" @click="moveItem(idx, -1)" />
                                        <q-btn flat round dense size="xs" icon="mdi-arrow-down" color="grey-5" :disable="idx === filteredTracks.length - 1" @click="moveItem(idx, 1)" />
                                    </template>
                                    <q-btn flat round dense size="xs" icon="mdi-radar" color="grey-4" :disable="!track.available" @click="openSimilar(track.path)">
                                        <q-tooltip>{{ t('similarity.findSimilar') }}</q-tooltip>
                                    </q-btn>
                                    <q-btn
                                        v-if="selectedNode.kind === 'playlist'"
                                        flat round dense size="xs" icon="mdi-close" color="negative"
                                        @click="$1t.playlists.removeItems(selectedNode.nodeId, [track.itemId])"
                                    />
                                </div>
                            </td>
                        </tr>
                    </tbody>
                </q-markup-table>
            </q-scroll-area>
        </template>
    </div>

    <!-- Create / Edit Node Dialog -->
    <q-dialog v-model="nodeDialog.open">
        <q-card style="min-width: 380px;" class="bg-dark text-white">
            <q-card-section class="text-subtitle1 text-weight-bold">
                {{ nodeDialog.editingId ? t('playlists.renameMove') : t('playlists.createTitle') }}
            </q-card-section>
            <q-card-section class="q-gutter-sm">
                <q-input v-model="nodeDialog.name" dense outlined autofocus :label="t('playlists.nameLabel')" @keyup.enter="saveNodeDialog" />
                <q-select
                    v-model="nodeDialog.parentId"
                    :options="folderOptions"
                    emit-value map-options dense outlined clearable
                    :label="t('playlists.parentFolder')"
                />
                <q-input v-model="nodeDialog.color" dense outlined :label="t('playlists.colorLabel')" placeholder="#00d2bf" />
            </q-card-section>
            <q-card-actions align="right">
                <q-btn flat no-caps :label="t('common.cancel')" v-close-popup />
                <q-btn color="primary" text-color="black" no-caps :label="t('common.save')" @click="saveNodeDialog" />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Smart Playlist Rules Dialog -->
    <q-dialog v-model="smartDialog.open">
        <q-card style="min-width: 640px; max-width: 92vw;" class="bg-dark text-white">
            <q-card-section class="row items-center justify-between">
                <div class="text-subtitle1 text-weight-bold">
                    <q-icon name="mdi-auto-fix" color="amber-5" class="q-mr-xs" />
                    {{ t('playlists.smartRulesTitle') }} — {{ smartDialog.name }}
                </div>
                <q-select
                    v-model="smartDialog.matchMode"
                    :options="[{ label: t('playlists.matchAll'), value: 'all' }, { label: t('playlists.matchAny'), value: 'any' }]"
                    emit-value map-options dense outlined style="width: 180px;"
                />
            </q-card-section>

            <q-card-section class="q-gutter-sm" style="max-height: 55vh; overflow-y: auto;">
                <div v-for="(rule, i) in smartDialog.rules" :key="i" class="row items-center q-gutter-xs">
                    <q-select
                        v-model="rule.field"
                        :options="smartFieldOptions"
                        emit-value map-options dense outlined style="width: 140px;"
                    />
                    <q-select
                        v-model="rule.op"
                        :options="opsForField(rule.field)"
                        emit-value map-options dense outlined style="width: 150px;"
                    />
                    <q-input
                        v-if="!['is_empty', 'is_not_empty', 'is_true', 'is_false'].includes(rule.op) && rule.field !== 'analyzed'"
                        v-model="rule.value"
                        dense outlined class="col"
                        :placeholder="rule.op === 'between' ? 'Min' : t('playlists.value')"
                    />
                    <q-input
                        v-if="rule.op === 'between'"
                        v-model="rule.value2"
                        dense outlined style="width: 110px;"
                        placeholder="Max"
                    />
                    <q-btn flat round dense icon="mdi-delete-outline" color="negative" @click="smartDialog.rules.splice(i, 1)" />
                </div>

                <q-btn flat dense no-caps icon="mdi-plus" color="primary" :label="t('playlists.addRule')" @click="addSmartRule" />

                <q-separator class="q-my-sm" />

                <div class="row q-gutter-sm">
                    <q-select
                        v-model="smartDialog.sort"
                        :options="smartSortOptions"
                        emit-value map-options dense outlined class="col"
                        :label="t('playlists.sortBy')"
                    />
                    <q-input
                        v-model.number="smartDialog.limit"
                        type="number" dense outlined style="width: 140px;"
                        :label="t('playlists.limitLabel')"
                    />
                </div>
            </q-card-section>

            <q-card-actions align="right">
                <q-btn flat no-caps :label="t('common.cancel')" v-close-popup />
                <q-btn color="primary" text-color="black" no-caps :label="t('common.save')" @click="saveSmartDialog" />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <SimilarTracksDialog v-model="similarDialog.open" :track-path="similarDialog.path" />

    <!-- Floating drag badge -->
    <div
        v-if="dragState.active || trackDrag.active"
        class="pl-drag-ghost row items-center q-px-sm q-py-xs rounded-borders text-caption text-white"
        :style="{ left: `${(dragState.active ? dragState.x : trackDrag.x) + 12}px`, top: `${(dragState.active ? dragState.y : trackDrag.y) + 12}px` }"
    >
        <q-icon name="mdi-drag" size="xs" class="q-mr-xs text-primary" />
        {{ dragState.active ? dragState.name : trackDrag.name }}
    </div>
</div>
</template>

<script lang="ts" setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { PlaylistNode, PlaylistTrackItem, SmartRule, SmartRulesConfig, playlistState } from '../scripts/playlists';
import SimilarTracksDialog from '../components/SimilarTracksDialog.vue';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const state = playlistState;

const expandedFolders = ref<Record<string, boolean>>({});
const searchFilter = ref('');
const similarDialog = ref({ open: false, path: '' });
let suppressNextTreeClick = false;

const colWidths = ref<{ title: number; artist: number; genre: number; bpm: number; key: number; duration: number }>(loadPlColWidths());

function loadPlColWidths() {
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
                duration: Math.max(60, Math.min(180, Number(p.duration) || 80)),
            };
        }
    } catch (_) {}
    return { title: 260, artist: 190, genre: 120, bpm: 72, key: 68, duration: 80 };
}

function startColResize(col: 'title' | 'artist' | 'genre' | 'bpm' | 'key' | 'duration', e: MouseEvent) {
    const startX = e.clientX;
    const startW = colWidths.value[col];
    const minW = ['bpm', 'key', 'duration'].includes(col) ? 52 : 80;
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

const dragState = ref<{
    active: boolean;
    nodeId: string;
    name: string;
    x: number;
    y: number;
    overId: string | null;
    position: 'before' | 'inside' | 'after' | 'root' | null;
}>({
    active: false,
    nodeId: '',
    name: '',
    x: 0,
    y: 0,
    overId: null,
    position: null,
});

function isNodeDescendant(candidateParent: string, draggedId: string): boolean {
    let cur: string | null | undefined = candidateParent;
    const byId = new Map(state.value.nodes.map(n => [n.nodeId, n]));
    const seen = new Set<string>();
    while (cur) {
        if (cur === draggedId) return true;
        if (seen.has(cur)) break;
        seen.add(cur);
        cur = byId.get(cur)?.parentId;
    }
    return false;
}

function onTreeMouseDown(node: PlaylistNode, e: MouseEvent) {
    if (e.button !== 0 || (e.target as HTMLElement)?.closest('button, .q-btn')) return;
    const startX = e.clientX;
    const startY = e.clientY;
    dragState.value = { active: false, nodeId: node.nodeId, name: node.name, x: startX, y: startY, overId: null, position: null };

    const onMove = (ev: MouseEvent) => {
        if (!dragState.value.active) {
            if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
            dragState.value.active = true;
        }
        dragState.value.x = ev.clientX;
        dragState.value.y = ev.clientY;
        const under = document.elementFromPoint(ev.clientX, ev.clientY);
        const rowEl = under?.closest('[data-pl-node-id]') as HTMLElement | null;
        if (rowEl?.dataset?.plNodeId) {
            const targetId = rowEl.dataset.plNodeId;
            if (targetId === node.nodeId || isNodeDescendant(targetId, node.nodeId)) {
                dragState.value.overId = null;
                dragState.value.position = null;
                return;
            }
            const targetNode = state.value.nodes.find(n => n.nodeId === targetId);
            if (!targetNode) return;
            const rect = rowEl.getBoundingClientRect();
            const relY = (ev.clientY - rect.top) / Math.max(1, rect.height);
            dragState.value.overId = targetId;
            if (targetNode.kind === 'folder') {
                dragState.value.position = relY < 0.25 ? 'before' : relY > 0.75 ? 'after' : 'inside';
            } else {
                dragState.value.position = relY < 0.5 ? 'before' : 'after';
            }
            return;
        }
        const rootEl = under?.closest('[data-pl-drop-id="__root__"]') as HTMLElement | null;
        if (rootEl) {
            dragState.value.overId = '__root__';
            dragState.value.position = 'root';
        } else {
            dragState.value.overId = null;
            dragState.value.position = null;
        }
    };

    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        if (dragState.value.active) {
            suppressNextTreeClick = true;
            setTimeout(() => { suppressNextTreeClick = false; }, 60);
            const { overId, position } = dragState.value;
            if (overId === '__root__' && position === 'root') {
                if ((node.parentId || null) !== null) {
                    $1t.playlists.updateNode({ nodeId: node.nodeId, parentId: null });
                }
            } else if (overId && position === 'inside') {
                if ((node.parentId || null) !== overId) {
                    $1t.playlists.updateNode({ nodeId: node.nodeId, parentId: overId });
                }
            } else if (overId && (position === 'before' || position === 'after')) {
                const targetNode = state.value.nodes.find(n => n.nodeId === overId);
                if (targetNode) {
                    const targetParent = targetNode.parentId || null;
                    const siblings = state.value.nodes
                        .filter(n => (n.parentId || null) === targetParent && n.nodeId !== node.nodeId)
                        .map(n => n.nodeId);
                    const targetIdx = siblings.indexOf(overId);
                    if (targetIdx >= 0) {
                        const insertIdx = position === 'after' ? targetIdx + 1 : targetIdx;
                        siblings.splice(insertIdx, 0, node.nodeId);
                        $1t.playlists.reorderNodes(targetParent, siblings);
                    }
                }
            }
        }
        dragState.value = { active: false, nodeId: '', name: '', x: 0, y: 0, overId: null, position: null };
    };

    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const trackDrag = ref<{
    active: boolean;
    fromIdx: number;
    name: string;
    x: number;
    y: number;
    overIdx: number | null;
    position: 'before' | 'after' | null;
}>({
    active: false,
    fromIdx: -1,
    name: '',
    x: 0,
    y: 0,
    overIdx: null,
    position: null,
});

function onTrackMouseDown(idx: number, track: PlaylistTrackItem, e: MouseEvent) {
    if (e.button !== 0 || !selectedNode.value || selectedNode.value.kind !== 'playlist' || searchFilter.value) return;
    if ((e.target as HTMLElement)?.closest('button, .q-btn')) return;
    const startX = e.clientX;
    const startY = e.clientY;
    const label = track.title || track.filename;
    trackDrag.value = { active: false, fromIdx: idx, name: label, x: startX, y: startY, overIdx: null, position: null };

    const onMove = (ev: MouseEvent) => {
        if (!trackDrag.value.active) {
            if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
            trackDrag.value.active = true;
        }
        trackDrag.value.x = ev.clientX;
        trackDrag.value.y = ev.clientY;
        const rowEl = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('[data-pl-track-idx]') as HTMLElement | null;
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
        if (trackDrag.value.active && trackDrag.value.overIdx !== null && selectedNode.value) {
            const ids = state.value.tracks.map(t => t.itemId);
            const [moved] = ids.splice(idx, 1);
            let insertAt = trackDrag.value.overIdx;
            if (idx < insertAt) insertAt -= 1;
            if (trackDrag.value.position === 'after') insertAt += 1;
            insertAt = Math.max(0, Math.min(ids.length, insertAt));
            ids.splice(insertAt, 0, moved);
            $1t.playlists.reorderItems(selectedNode.value.nodeId, ids);
        }
        trackDrag.value = { active: false, fromIdx: -1, name: '', x: 0, y: 0, overIdx: null, position: null };
    };

    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const nodeDialog = ref<{
    open: boolean;
    editingId: string | null;
    kind: 'folder' | 'playlist' | 'smart';
    parentId: string | null;
    name: string;
    color: string;
}>({
    open: false,
    editingId: null,
    kind: 'playlist',
    parentId: null,
    name: '',
    color: '',
});

const smartDialog = ref<{
    open: boolean;
    nodeId: string | null;
    name: string;
    parentId: string | null;
    matchMode: 'all' | 'any';
    rules: SmartRule[];
    sort: string;
    limit: number | null;
}>({
    open: false,
    nodeId: null,
    name: '',
    parentId: null,
    matchMode: 'all',
    rules: [],
    sort: 'bpm_asc',
    limit: null,
});

const treeNodes = computed(() => state.value.nodes);
const selectedNode = computed(() => state.value.nodes.find(n => n.nodeId === state.value.selectedNodeId) || null);

const flatTree = computed(() => {
    const byParent = new Map<string, PlaylistNode[]>();
    for (const n of state.value.nodes) {
        const key = n.parentId || '__root__';
        if (!byParent.has(key)) byParent.set(key, []);
        byParent.get(key)!.push(n);
    }
    const result: { node: PlaylistNode; depth: number }[] = [];
    function walk(parentKey: string, depth: number) {
        const list = byParent.get(parentKey) || [];
        for (const node of list) {
            result.push({ node, depth });
            if (node.kind === 'folder' && expandedFolders.value[node.nodeId] !== false) {
                walk(node.nodeId, depth + 1);
            }
        }
    }
    walk('__root__', 0);
    return result;
});

const folderOptions = computed(() => [
    { label: t('playlists.rootFolder'), value: null },
    ...state.value.nodes
        .filter(n => n.kind === 'folder' && n.nodeId !== nodeDialog.value.editingId)
        .map(n => ({ label: n.name, value: n.nodeId })),
]);

const filteredTracks = computed(() => {
    const q = searchFilter.value.trim().toLowerCase();
    if (!q) return state.value.tracks;
    return state.value.tracks.filter(tr =>
        tr.title.toLowerCase().includes(q)
        || tr.artist.toLowerCase().includes(q)
        || tr.genre.toLowerCase().includes(q)
        || (tr.key || '').toLowerCase().includes(q)
        || tr.filename.toLowerCase().includes(q)
    );
});

const totalDurationSec = computed(() =>
    filteredTracks.value.reduce((acc, tr) => acc + (tr.durationSec || 0), 0)
);

const smartFieldOptions = [
    { label: 'BPM', value: 'bpm' },
    { label: 'Key', value: 'key' },
    { label: 'Genre', value: 'genre' },
    { label: 'Artist', value: 'artist' },
    { label: 'Title', value: 'title' },
    { label: 'Energy', value: 'energy' },
    { label: 'Year', value: 'year' },
    { label: 'Duration (s)', value: 'duration' },
    { label: 'Analyzed', value: 'analyzed' },
];

const smartSortOptions = [
    { label: 'BPM ↑', value: 'bpm_asc' },
    { label: 'BPM ↓', value: 'bpm_desc' },
    { label: 'Key ↑', value: 'key_asc' },
    { label: 'Energy ↓', value: 'energy_desc' },
    { label: 'Artist A-Z', value: 'artist_asc' },
    { label: 'Title A-Z', value: 'title_asc' },
    { label: 'Duration ↑', value: 'duration_asc' },
    { label: 'Recently Updated', value: 'updated_desc' },
];

function opsForField(field: string) {
    if (['bpm', 'year', 'duration', 'energy'].includes(field)) {
        return [
            { label: 'Between', value: 'between' },
            { label: '>=', value: 'gte' },
            { label: '<=', value: 'lte' },
            { label: '>', value: 'gt' },
            { label: '<', value: 'lt' },
            { label: '=', value: 'equals' },
        ];
    }
    if (field === 'analyzed') {
        return [
            { label: 'Yes', value: 'is_true' },
            { label: 'No', value: 'is_false' },
        ];
    }
    return [
        { label: 'Contains', value: 'contains' },
        { label: 'Not contains', value: 'not_contains' },
        { label: 'Equals', value: 'equals' },
        { label: 'Starts with', value: 'starts_with' },
        { label: 'Is empty', value: 'is_empty' },
        { label: 'Is not empty', value: 'is_not_empty' },
    ];
}

function nodeIcon(node: PlaylistNode) {
    if (node.kind === 'folder') return expandedFolders.value[node.nodeId] === false ? 'mdi-folder' : 'mdi-folder-open';
    if (node.kind === 'smart') return 'mdi-auto-fix';
    return 'mdi-playlist-music';
}

function toggleFolder(id: string) {
    expandedFolders.value[id] = expandedFolders.value[id] === false;
}

function onSelectTreeNode(node: PlaylistNode) {
    if (suppressNextTreeClick) return;
    $1t.playlists.selectNode(node.nodeId);
}

function openCreateDialog(kind: 'folder' | 'playlist' | 'smart', parentId: string | null) {
    if (kind === 'smart') {
        $q.dialog({
            title: t('playlists.newSmart'),
            prompt: { model: '', type: 'text', label: t('playlists.nameLabel') },
            cancel: true,
        }).onOk((name: string) => {
            if (!name?.trim()) return;
            smartDialog.value = {
                open: true,
                nodeId: null,
                name: name.trim(),
                parentId,
                matchMode: 'all',
                rules: [{ field: 'bpm', op: 'between', value: '118', value2: '126' }],
                sort: 'bpm_asc',
                limit: 100,
            };
        });
        return;
    }
    nodeDialog.value = {
        open: true,
        editingId: null,
        kind,
        parentId,
        name: '',
        color: '',
    };
}

function openEditNodeDialog(node: PlaylistNode) {
    nodeDialog.value = {
        open: true,
        editingId: node.nodeId,
        kind: node.kind,
        parentId: node.parentId || null,
        name: node.name,
        color: node.color || '',
    };
}

function saveNodeDialog() {
    const name = nodeDialog.value.name.trim();
    if (!name) return;
    if (nodeDialog.value.editingId) {
        $1t.playlists.updateNode({
            nodeId: nodeDialog.value.editingId,
            name,
            parentId: nodeDialog.value.parentId,
            color: nodeDialog.value.color,
        });
    } else {
        $1t.playlists.createNode({
            kind: nodeDialog.value.kind,
            parentId: nodeDialog.value.parentId,
            name,
            color: nodeDialog.value.color,
        });
    }
    nodeDialog.value.open = false;
}

function openSmartEditor(node: PlaylistNode) {
    let parsed: SmartRulesConfig = { matchMode: 'all', rules: [] };
    try {
        if (node.smartRulesJson) parsed = JSON.parse(node.smartRulesJson);
    } catch (_) {}
    smartDialog.value = {
        open: true,
        nodeId: node.nodeId,
        name: node.name,
        parentId: node.parentId || null,
        matchMode: parsed.matchMode || 'all',
        rules: (parsed.rules || []).map(r => ({ ...r })),
        sort: node.smartSort || 'bpm_asc',
        limit: node.smartLimit ?? null,
    };
}

function addSmartRule() {
    smartDialog.value.rules.push({ field: 'genre', op: 'contains', value: '', value2: '' });
}

function saveSmartDialog() {
    const rulesJson = JSON.stringify({
        matchMode: smartDialog.value.matchMode,
        rules: smartDialog.value.rules,
    });
    const limit = smartDialog.value.limit && smartDialog.value.limit > 0 ? smartDialog.value.limit : null;
    if (smartDialog.value.nodeId) {
        $1t.playlists.updateNode({
            nodeId: smartDialog.value.nodeId,
            smartRulesJson: rulesJson,
            smartSort: smartDialog.value.sort,
            smartLimit: limit,
        });
    } else {
        $1t.playlists.createNode({
            kind: 'smart',
            parentId: smartDialog.value.parentId,
            name: smartDialog.value.name,
            smartRulesJson: rulesJson,
            smartSort: smartDialog.value.sort,
            smartLimit: limit,
        });
    }
    smartDialog.value.open = false;
}

function confirmDeleteNode(node: PlaylistNode) {
    $q.dialog({
        title: t('playlists.delete'),
        message: `${t('playlists.deleteConfirm')} "${node.name}"?`,
        cancel: true,
    }).onOk(() => {
        $1t.playlists.deleteNode(node.nodeId);
    });
}

function playTrack(track: PlaylistTrackItem) {
    if (!track.available) return;
    if ($1t.player.value.path === track.path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
        return;
    }
    $1t.player.value.loadTrack(track.path);
}

function moveItem(index: number, delta: number) {
    if (!selectedNode.value) return;
    const ids = state.value.tracks.map(t => t.itemId);
    const target = index + delta;
    if (target < 0 || target >= ids.length) return;
    const [moved] = ids.splice(index, 1);
    ids.splice(target, 0, moved);
    $1t.playlists.reorderItems(selectedNode.value.nodeId, ids);
}

function openSimilar(path: string) {
    similarDialog.value = { open: true, path };
}

function openExportM3u(node: PlaylistNode) {
    $q.dialog({
        title: t('playlists.exportM3u'),
        prompt: {
            model: `${node.name.replace(/[/\\?%*:|"<>]/g, '_')}.m3u8`,
            type: 'text',
            label: t('playlists.exportPathLabel'),
        },
        cancel: true,
    }).onOk((dest: string) => {
        if (!dest?.trim()) return;
        $1t.playlists.exportM3u(node.nodeId, dest.trim());
    });
}

function openImportM3u() {
    $q.dialog({
        title: t('playlists.importM3u'),
        prompt: {
            model: '',
            type: 'text',
            label: t('playlists.importPathLabel'),
        },
        cancel: true,
    }).onOk((src: string) => {
        if (!src?.trim()) return;
        $1t.playlists.importM3u(src.trim());
    });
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

const plRootHeight = ref('calc(100vh - 210px)');
let layoutResizeObserver: ResizeObserver | null = null;

function updatePlRootHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const headerH = header?.getBoundingClientRect().height ?? 66;
    const footerH = footer?.getBoundingClientRect().height ?? 0;
    const h = Math.max(320, Math.floor(window.innerHeight - headerH - footerH));
    plRootHeight.value = `${h}px`;
}

onMounted(() => {
    updatePlRootHeight();
    layoutResizeObserver = new ResizeObserver(updatePlRootHeight);
    const header = document.querySelector('.q-header');
    const footer = document.querySelector('.q-footer');
    if (header) layoutResizeObserver.observe(header);
    if (footer) layoutResizeObserver.observe(footer);
    window.addEventListener('resize', updatePlRootHeight);

    $1t.playlists.loadTree();
});

onUnmounted(() => {
    layoutResizeObserver?.disconnect();
    layoutResizeObserver = null;
    window.removeEventListener('resize', updatePlRootHeight);
});
</script>

<style scoped>
.playlists-page {
    overflow: hidden;
    min-height: 0;
}
.playlists-sidebar {
    width: 280px;
    min-width: 240px;
    min-height: 0;
    overflow: hidden;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
}
.playlists-main {
    min-width: 0;
    min-height: 0;
    overflow: hidden;
}
.sidebar-header,
.playlists-toolbar {
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.tree-row {
    min-height: 32px;
    user-select: none;
    transition: background 0.12s;
}
.tree-row:hover {
    background: rgba(255, 255, 255, 0.06);
}
.tree-row-active {
    background: rgba(0, 210, 191, 0.14);
}
.tree-row-dragging {
    opacity: 0.45;
}
.drop-target-active {
    background: rgba(0, 210, 191, 0.25) !important;
    outline: 1px dashed var(--q-primary);
}
.drop-before {
    box-shadow: inset 0 2px 0 0 var(--q-primary);
}
.drop-after {
    box-shadow: inset 0 -2px 0 0 var(--q-primary);
}
.track-row {
    user-select: none;
}
.track-dragging {
    opacity: 0.45;
}
.root-drop-zone {
    border: 1px dashed rgba(255, 255, 255, 0.2);
    color: rgba(255, 255, 255, 0.7);
}
.pl-drag-ghost {
    position: fixed;
    z-index: 9999;
    pointer-events: none;
    background: #1b1e24;
    border: 1px solid var(--q-primary);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
}
.playlists-table :deep(table) {
    table-layout: fixed;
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
.track-row:hover {
    background: rgba(255, 255, 255, 0.05);
}
.track-playing {
    background: rgba(0, 210, 191, 0.10);
}
.track-missing {
    opacity: 0.65;
}
</style>
