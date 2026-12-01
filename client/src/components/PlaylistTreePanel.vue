<template>
    <div ref="treeRootRef" class="pl-tree-root column no-wrap full-height" :class="{ 'pl-kbd-nav': kbdNav }" style="overflow: hidden;">
        <div class="row items-center justify-between q-pa-sm pl-tree-header" style="flex-shrink: 0;">
            <slot name="title"><div class="text-subtitle2 text-weight-bold text-grey-3 ellipsis">{{ t('playlists.title') }}</div></slot>
            <div class="row no-wrap q-gutter-xs">
                <q-btn flat round dense size="sm" icon="mdi-folder-plus-outline" color="grey-4" @click="openCreateDialog('folder', null)">
                    <q-tooltip>{{ t('playlists.newFolder') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-playlist-plus" color="primary" @click="openCreateDialog('playlist', null)">
                    <q-tooltip>{{ t('playlists.newPlaylist') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-auto-fix" color="amber-5" @click="openCreateDialog('smart', null)">
                    <q-tooltip>{{ t('playlists.newSmart') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-pencil-outline" color="grey-4" :disable="!activeNode" @click="activeNode && openEditNodeDialog(activeNode)">
                    <q-tooltip>{{ t('playlists.renameMove') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-delete-outline" color="negative" :disable="!activeNode" @click="activeNode && confirmDeleteNode(activeNode)">
                    <q-tooltip>{{ t('playlists.delete') }}</q-tooltip>
                </q-btn>
            </div>
        </div>

        <div class="q-px-xs q-pt-xs q-pb-none" style="flex-shrink: 0;">
            <q-input
                v-model="treeFilter"
                dense
                outlined
                clearable
                :placeholder="t('playlists.searchTree')"
            >
                <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
            </q-input>
        </div>

        <div
            v-if="dragState.active"
            data-pl-drop-id="__root__"
            class="root-drop-zone q-mx-xs q-mt-xs q-pa-xs rounded-borders text-caption text-center"
            :class="{ 'drop-target-active': dragState.overId === '__root__' }"
            style="flex-shrink: 0;"
        >
            <q-icon name="mdi-home-outline" size="xs" class="q-mr-xs" />
            {{ t('playlists.rootFolder') }}
        </div>

        <q-scroll-area class="col q-pa-xs" data-pl-drop-id="__root__" style="min-height: 0;">
            <div v-if="treeNodes.length === 0" class="text-caption text-grey-6 q-pa-md text-center">
                {{ t('playlists.emptyTree') }}
            </div>

            <div
                v-for="item in flatTree"
                :key="item.node.nodeId"
                :data-pl-node-id="item.node.nodeId"
                class="tree-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                :class="{
                    'tree-row-active': isNodeActive(item.node),
                    'tree-row-focused': Boolean(props.focused && focusedNodeId === item.node.nodeId),
                    'drop-target-active': (dragState.active && dragState.overId === item.node.nodeId && dragState.position === 'inside') || (externalDropNodeId === item.node.nodeId && item.node.kind === 'playlist'),
                    'drop-before': dragState.active && dragState.overId === item.node.nodeId && dragState.position === 'before',
                    'drop-after': dragState.active && dragState.overId === item.node.nodeId && dragState.position === 'after',
                    'tree-row-dragging': dragState.active && dragState.nodeId === item.node.nodeId
                }"
                :style="{ paddingLeft: `${8 + item.depth * 14}px` }"
                @mousedown.left="onTreeMouseDown(item.node, $event)"
                @click="onSelectTreeNode(item.node)"
            >
                <q-btn
                    v-if="item.node.kind === 'folder'"
                    flat round dense size="xs"
                    :icon="expandedFolders[item.node.nodeId] !== false ? 'mdi-chevron-down' : 'mdi-chevron-right'"
                    class="q-mr-xs text-grey-5"
                    @click.stop="toggleFolder(item.node.nodeId)"
                />
                <span v-else style="width: 22px; display: inline-block; flex-shrink: 0;"></span>

                <q-icon
                    :name="nodeIcon(item.node)"
                    size="17px"
                    class="q-mr-xs"
                    style="flex-shrink: 0;"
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
                        <q-item v-if="item.node.kind === 'smart'" clickable v-close-popup @click="$1t.playlists.duplicateAsStatic(item.node)">
                            <q-item-section avatar><q-icon name="mdi-playlist-check" size="xs" color="amber-5" /></q-item-section>
                            <q-item-section>{{ t('playlists.snapshotSmart') }}</q-item-section>
                        </q-item>
                        <q-item v-if="item.node.kind === 'playlist'" clickable v-close-popup @click="$1t.playlists.duplicateAsStatic(item.node)">
                            <q-item-section avatar><q-icon name="mdi-content-copy" size="xs" /></q-item-section>
                            <q-item-section>{{ t('playlists.duplicate') }}</q-item-section>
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
                    <div>
                        <div class="text-caption text-grey-4 q-mb-xs">{{ t('playlists.colorLabel') }}</div>
                        <div class="row items-center q-gutter-xs">
                            <button
                                type="button"
                                class="pl-color-swatch row flex-center"
                                :class="{ 'pl-color-swatch-active': !nodeDialog.color }"
                                @click="nodeDialog.color = ''"
                                title="Default"
                            >
                                <q-icon name="mdi-close" size="12px" color="grey-4" />
                            </button>
                            <button
                                v-for="c in colorSuggestions"
                                :key="c"
                                type="button"
                                class="pl-color-swatch"
                                :class="{ 'pl-color-swatch-active': nodeDialog.color.toLowerCase() === c.toLowerCase() }"
                                :style="{ backgroundColor: c }"
                                @click="nodeDialog.color = c"
                            />
                            <q-btn
                                flat round dense size="sm"
                                icon="mdi-palette"
                                :style="nodeDialog.color ? { color: nodeDialog.color } : {}"
                                :color="nodeDialog.color ? undefined : 'grey-4'"
                            >
                                <q-popup-proxy cover transition-show="scale" transition-hide="scale">
                                    <q-color v-model="nodeDialog.color" no-header-tabs dark format-model="hex" />
                                </q-popup-proxy>
                            </q-btn>
                        </div>
                    </div>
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
                        <q-select v-model="rule.field" :options="smartFieldOptions" emit-value map-options dense outlined style="width: 140px;" />
                        <q-select v-model="rule.op" :options="opsForField(rule.field)" emit-value map-options dense outlined style="width: 150px;" />
                        <q-input
                            v-if="!['is_empty', 'is_not_empty', 'is_true', 'is_false'].includes(rule.op) && rule.field !== 'analyzed'"
                            v-model="rule.value" dense outlined class="col"
                            :placeholder="rule.op === 'between' ? 'Min' : t('playlists.value')"
                        />
                        <q-input v-if="rule.op === 'between'" v-model="rule.value2" dense outlined style="width: 110px;" placeholder="Max" />
                        <q-btn flat round dense icon="mdi-delete-outline" color="negative" @click="smartDialog.rules.splice(i, 1)" />
                    </div>

                    <q-btn flat dense no-caps icon="mdi-plus" color="primary" :label="t('playlists.addRule')" @click="addSmartRule" />
                    <q-separator class="q-my-sm" />

                    <div class="row q-gutter-sm">
                        <q-select v-model="smartDialog.sort" :options="smartSortOptions" emit-value map-options dense outlined class="col" :label="t('playlists.sortBy')" />
                        <q-input v-model.number="smartDialog.limit" type="number" dense outlined style="width: 140px;" :label="t('playlists.limitLabel')" />
                    </div>
                </q-card-section>

                <q-card-actions align="right">
                    <q-btn flat no-caps :label="t('common.cancel')" v-close-popup />
                    <q-btn color="primary" text-color="black" no-caps :label="t('common.save')" @click="saveSmartDialog" />
                </q-card-actions>
            </q-card>
        </q-dialog>

        <div
            v-if="dragState.active"
            class="pl-drag-ghost row items-center q-px-sm q-py-xs rounded-borders text-caption text-white"
            :style="{ left: `${dragState.x + 12}px`, top: `${dragState.y + 12}px` }"
        >
            <q-icon name="mdi-drag" size="xs" class="q-mr-xs text-primary" />
            {{ dragState.name }}
        </div>
    </div>
</template>

<script lang="ts" setup>
import { computed, onMounted, ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { PlaylistNode, SmartRule, SmartRulesConfig, playlistState } from '../scripts/playlists';

const props = defineProps<{ compact?: boolean; externalDropNodeId?: string | null; focused?: boolean; kbdNav?: boolean }>();
const emit = defineEmits<{ (e: 'select-node', node: PlaylistNode): void }>();

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const state = playlistState;

const treeRootRef = ref<HTMLElement | null>(null);
const focusedNodeId = ref<string | null>(null);
const treeFilter = ref('');
const expandedFolders = ref<Record<string, boolean>>({});
let suppressNextTreeClick = false;
const colorSuggestions = ['#00d2bf', '#ff6b6b', '#ffd166', '#4ea8de', '#b388eb', '#52b788'];

const nodeDialog = ref<{
    open: boolean;
    editingId: string | null;
    kind: 'folder' | 'playlist' | 'smart';
    parentId: string | null;
    name: string;
    color: string;
}>({ open: false, editingId: null, kind: 'playlist', parentId: null, name: '', color: '' });

const smartDialog = ref<{
    open: boolean;
    nodeId: string | null;
    name: string;
    parentId: string | null;
    matchMode: 'all' | 'any';
    rules: SmartRule[];
    sort: string;
    limit: number | null;
}>({ open: false, nodeId: null, name: '', parentId: null, matchMode: 'all', rules: [], sort: 'bpm_asc', limit: null });

const treeNodes = computed(() => state.value.nodes);
const activeNode = computed(() => {
    if (props.compact && $1t.quickTag.value.loadedPath?.startsWith('__playlist__:')) {
        const pid = $1t.quickTag.value.loadedPath.slice('__playlist__:'.length);
        return state.value.nodes.find(n => n.nodeId === pid) || null;
    }
    return state.value.nodes.find(n => n.nodeId === state.value.selectedNodeId) || null;
});

const flatTree = computed(() => {
    const q = (treeFilter.value || '').trim().toLowerCase();
    const byId = new Map<string, PlaylistNode>();
    const byParent = new Map<string, PlaylistNode[]>();
    for (const n of state.value.nodes) {
        byId.set(n.nodeId, n);
        const key = n.parentId || '__root__';
        if (!byParent.has(key)) byParent.set(key, []);
        byParent.get(key)!.push(n);
    }

    let includedIds: Set<string> | null = null;
    if (q) {
        includedIds = new Set<string>();
        for (const n of state.value.nodes) {
            if (n.name.toLowerCase().includes(q)) {
                let cur: PlaylistNode | undefined = n;
                while (cur) {
                    includedIds.add(cur.nodeId);
                    cur = cur.parentId ? byId.get(cur.parentId) : undefined;
                }
            }
        }
    }

    const result: { node: PlaylistNode; depth: number }[] = [];
    function walk(parentKey: string, depth: number) {
        for (const node of byParent.get(parentKey) || []) {
            if (includedIds && !includedIds.has(node.nodeId)) continue;
            result.push({ node, depth });
            if (node.kind === 'folder' && (includedIds || expandedFolders.value[node.nodeId] !== false)) {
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
        return [{ label: 'Yes', value: 'is_true' }, { label: 'No', value: 'is_false' }];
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

function isNodeActive(node: PlaylistNode) {
    if (props.compact) {
        return $1t.quickTag.value.loadedPath === `__playlist__:${node.nodeId}`;
    }
    return state.value.selectedNodeId === node.nodeId;
}

function nodeIcon(node: PlaylistNode) {
    if (node.kind === 'folder') return expandedFolders.value[node.nodeId] === false ? 'mdi-folder' : 'mdi-folder-open';
    if (node.kind === 'smart') return 'mdi-auto-fix';
    return 'mdi-playlist-music';
}

function toggleFolder(id: string) {
    expandedFolders.value[id] = expandedFolders.value[id] === false;
}

function scrollFocusedIntoView() {
    if (!focusedNodeId.value || !treeRootRef.value) return;
    const el = treeRootRef.value.querySelector(`[data-pl-node-id="${focusedNodeId.value}"]`) as HTMLElement | null;
    el?.scrollIntoView({ block: 'nearest' });
}

function focusCurrentOrFirst() {
    const list = flatTree.value;
    if (list.length === 0) return;
    const preferred = activeNode.value?.nodeId || focusedNodeId.value;
    if (preferred && list.some(it => it.node.nodeId === preferred)) {
        focusedNodeId.value = preferred;
    } else {
        focusedNodeId.value = list[0].node.nodeId;
    }
    setTimeout(scrollFocusedIntoView, 0);
}

function moveFocus(delta: number) {
    const list = flatTree.value;
    if (list.length === 0) return;
    const curIdx = focusedNodeId.value ? list.findIndex(it => it.node.nodeId === focusedNodeId.value) : -1;
    let nextIdx = curIdx === -1 ? (delta > 0 ? 0 : list.length - 1) : curIdx + delta;
    nextIdx = Math.max(0, Math.min(list.length - 1, nextIdx));
    focusedNodeId.value = list[nextIdx].node.nodeId;
    scrollFocusedIntoView();
}

function expandFocused() {
    const list = flatTree.value;
    if (!focusedNodeId.value || list.length === 0) return;
    const idx = list.findIndex(it => it.node.nodeId === focusedNodeId.value);
    if (idx === -1) return;
    const item = list[idx];
    if (item.node.kind === 'folder') {
        if (expandedFolders.value[item.node.nodeId] === false) {
            expandedFolders.value[item.node.nodeId] = true;
            return;
        }
        const next = list[idx + 1];
        if (next && next.depth > item.depth) {
            focusedNodeId.value = next.node.nodeId;
            scrollFocusedIntoView();
        }
    }
}

function collapseFocused() {
    const list = flatTree.value;
    if (!focusedNodeId.value || list.length === 0) return;
    const idx = list.findIndex(it => it.node.nodeId === focusedNodeId.value);
    if (idx === -1) return;
    const item = list[idx];
    if (item.node.kind === 'folder' && expandedFolders.value[item.node.nodeId] !== false) {
        expandedFolders.value[item.node.nodeId] = false;
        return;
    }
    if (item.node.parentId && list.some(it => it.node.nodeId === item.node.parentId)) {
        focusedNodeId.value = item.node.parentId;
        scrollFocusedIntoView();
    }
}

function activateFocused(): boolean {
    const list = flatTree.value;
    if (!focusedNodeId.value) return false;
    const item = list.find(it => it.node.nodeId === focusedNodeId.value);
    if (!item) return false;
    if (item.node.kind === 'folder') {
        toggleFolder(item.node.nodeId);
        return false;
    }
    emit('select-node', item.node);
    return true;
}

function duplicateFocused(): boolean {
    const list = flatTree.value;
    if (!focusedNodeId.value) return false;
    const item = list.find(it => it.node.nodeId === focusedNodeId.value);
    if (!item || item.node.kind === 'folder') return false;
    $1t.playlists.duplicateAsStatic(item.node);
    return true;
}

function onSelectTreeNode(node: PlaylistNode) {
    if (suppressNextTreeClick) return;
    focusedNodeId.value = node.nodeId;
    if (props.compact && node.kind === 'folder') {
        toggleFolder(node.nodeId);
        return;
    }
    emit('select-node', node);
}

const dragState = ref<{
    active: boolean;
    nodeId: string;
    name: string;
    x: number;
    y: number;
    overId: string | null;
    position: 'before' | 'inside' | 'after' | 'root' | null;
}>({ active: false, nodeId: '', name: '', x: 0, y: 0, overId: null, position: null });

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
            dragState.value.position = targetNode.kind === 'folder'
                ? (relY < 0.25 ? 'before' : relY > 0.75 ? 'after' : 'inside')
                : (relY < 0.5 ? 'before' : 'after');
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

function openCreateDialog(kind: 'folder' | 'playlist' | 'smart', parentId: string | null) {
    if (kind === 'smart') {
        $q.dialog({
            title: t('playlists.newSmart'),
            prompt: { model: '', type: 'text', label: t('playlists.nameLabel') },
            cancel: true,
        }).onOk((name: string) => {
            if (!name?.trim()) return;
            smartDialog.value = {
                open: true, nodeId: null, name: name.trim(), parentId, matchMode: 'all',
                rules: [{ field: 'bpm', op: 'between', value: '118', value2: '126' }],
                sort: 'bpm_asc', limit: 100,
            };
        });
        return;
    }
    nodeDialog.value = { open: true, editingId: null, kind, parentId, name: '', color: '' };
}

function openEditNodeDialog(node: PlaylistNode) {
    nodeDialog.value = {
        open: true, editingId: node.nodeId, kind: node.kind,
        parentId: node.parentId || null, name: node.name, color: node.color || '',
    };
}

function saveNodeDialog() {
    const name = nodeDialog.value.name.trim();
    if (!name) return;
    if (nodeDialog.value.editingId) {
        $1t.playlists.updateNode({
            nodeId: nodeDialog.value.editingId, name, parentId: nodeDialog.value.parentId, color: nodeDialog.value.color,
        });
    } else {
        $1t.playlists.createNode({
            kind: nodeDialog.value.kind, parentId: nodeDialog.value.parentId, name, color: nodeDialog.value.color,
        });
    }
    nodeDialog.value.open = false;
}

function openSmartEditor(node: PlaylistNode) {
    let parsed: SmartRulesConfig = { matchMode: 'all', rules: [] };
    try { if (node.smartRulesJson) parsed = JSON.parse(node.smartRulesJson); } catch (_) {}
    smartDialog.value = {
        open: true, nodeId: node.nodeId, name: node.name, parentId: node.parentId || null,
        matchMode: parsed.matchMode || 'all', rules: (parsed.rules || []).map(r => ({ ...r })),
        sort: node.smartSort || 'bpm_asc', limit: node.smartLimit ?? null,
    };
}

function addSmartRule() {
    smartDialog.value.rules.push({ field: 'genre', op: 'contains', value: '', value2: '' });
}

function saveSmartDialog() {
    const rulesJson = JSON.stringify({ matchMode: smartDialog.value.matchMode, rules: smartDialog.value.rules });
    const limit = smartDialog.value.limit && smartDialog.value.limit > 0 ? smartDialog.value.limit : null;
    if (smartDialog.value.nodeId) {
        $1t.playlists.updateNode({ nodeId: smartDialog.value.nodeId, smartRulesJson: rulesJson, smartSort: smartDialog.value.sort, smartLimit: limit });
    } else {
        $1t.playlists.createNode({
            kind: 'smart', parentId: smartDialog.value.parentId, name: smartDialog.value.name,
            smartRulesJson: rulesJson, smartSort: smartDialog.value.sort, smartLimit: limit,
        });
    }
    smartDialog.value.open = false;
}

function confirmDeleteNode(node: PlaylistNode) {
    $q.dialog({
        title: t('playlists.delete'),
        message: `${t('playlists.deleteConfirm')} "${node.name}"?`,
        dark: true,
        class: 'bg-dark text-white',
        ok: {
            label: t('playlists.delete'),
            color: 'negative',
            unelevated: true,
            noCaps: true,
        },
        cancel: {
            label: t('common.cancel'),
            flat: true,
            color: 'grey-4',
            noCaps: true,
        },
    }).onOk(() => $1t.playlists.deleteNode(node.nodeId));
}

defineExpose({
    openSmartEditor,
    openCreateDialog,
    focusCurrentOrFirst,
    moveFocus,
    expandFocused,
    collapseFocused,
    activateFocused,
    duplicateFocused,
});

onMounted(() => {
    $1t.playlists.loadTree();
});
</script>

<style scoped>
.pl-tree-header {
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.pl-nav-bar {
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    background: rgba(255, 255, 255, 0.02);
}
.pl-color-swatch {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: 2px solid rgba(255, 255, 255, 0.16);
    background: rgba(255, 255, 255, 0.06);
    cursor: pointer;
    padding: 0;
    transition: transform 0.12s, border-color 0.12s;
}
.pl-color-swatch:hover {
    transform: scale(1.1);
}
.pl-color-swatch-active {
    border-color: #ffffff;
    box-shadow: 0 0 0 2px var(--q-primary);
}
.tree-row {
    min-height: 32px;
    user-select: none;
    transition: background 0.12s;
}
.pl-tree-root:not(.pl-kbd-nav) .tree-row:hover {
    background: rgba(255, 255, 255, 0.06);
}
.tree-row-active {
    background: rgba(0, 210, 191, 0.14);
}
.tree-row-focused {
    outline: 1px solid var(--q-primary);
    background: rgba(0, 210, 191, 0.22);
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
</style>
