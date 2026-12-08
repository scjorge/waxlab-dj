<template>
    <div ref="treeRootRef" class="pl-tree-root column no-wrap full-height" :class="{ 'pl-kbd-nav': kbdNav }" style="overflow: hidden;">
        <!-- Compact (Tag's left panel): its tab already says Playlists, so only the buttons, on the left -->
        <div class="row items-center q-pa-sm pl-tree-header" :class="compact ? 'justify-start' : 'justify-between'" style="flex-shrink: 0;">
            <slot v-if="!compact" name="title"><div class="text-subtitle2 text-weight-bold wl-text-1 ellipsis">{{ t('playlists.title') }}</div></slot>
            <div class="row no-wrap wl-gap-xs">
                <q-btn flat round dense size="sm" icon="mdi-folder-plus-outline" color="wl-1" @click="openCreateDialog('folder', null)">
                    <q-tooltip>{{ t('playlists.newFolder') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-playlist-plus" color="primary" @click="openCreateDialog('playlist', null)">
                    <q-tooltip>{{ t('playlists.newPlaylist') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-auto-fix" color="amber-5" @click="openCreateDialog('smart', null)">
                    <q-tooltip>{{ t('playlists.newSmart') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense size="sm" icon="mdi-pencil-outline" color="wl-1" :disable="!activeNode" @click="activeNode && openEditNodeDialog(activeNode)">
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
            <div v-if="treeNodes.length === 0" class="text-caption wl-text-2 q-pa-md text-center">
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
                    class="q-mr-xs wl-text-2"
                    @click.stop="toggleFolder(item.node.nodeId)"
                />
                <span class='ptp-indent' v-else></span>

                <q-icon
                    :name="nodeIcon(item.node)"
                    size="17px"
                    class="q-mr-xs"
                    style="flex-shrink: 0;"
                    :style="item.node.color ? { color: item.node.color } : {}"
                    :color="item.node.color ? undefined : (item.node.kind === 'smart' ? 'amber-5' : item.node.kind === 'folder' ? 'wl-1' : 'primary')"
                />

                <div class="col ellipsis text-body2 wl-text-1">{{ item.node.name }}</div>

                <q-badge
                    v-if="item.node.kind === 'playlist' && item.node.itemCount != null"
                    color="raised"
                    text-color="wl-1"
                    class="q-ml-xs"
                >
                    {{ item.node.itemCount }}
                </q-badge>

                <q-menu context-menu>
                    <q-list class='wl-menu-sm' dense>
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

        <PlaylistNodeDialog ref="nodeDialogRef" />
        <SmartRulesDialog ref="smartDialogRef" />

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
import { PlaylistNode, playlistState } from '../scripts/playlists';
import PlaylistNodeDialog from './playlists/PlaylistNodeDialog.vue';
import SmartRulesDialog from './playlists/SmartRulesDialog.vue';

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
const nodeDialogRef = ref<InstanceType<typeof PlaylistNodeDialog> | null>(null);
const smartDialogRef = ref<InstanceType<typeof SmartRulesDialog> | null>(null);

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
            smartDialogRef.value?.openNew(name.trim(), parentId);
        });
        return;
    }
    nodeDialogRef.value?.openCreate(kind, parentId);
}

function openEditNodeDialog(node: PlaylistNode) {
    nodeDialogRef.value?.openEdit(node);
}

function openSmartEditor(node: PlaylistNode) {
    smartDialogRef.value?.openFor(node);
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
            color: 'wl-1',
            noCaps: true,
        },
    }).onOk(() => $1t.playlists.deleteNode(node.nodeId));
}

defineExpose({
    openSmartEditor,
    openEditNodeDialog,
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

<style scoped src='./PlaylistTreePanel.css'></style>
<style scoped>
/* Stands in for the expand arrow, so leaves line up with folders */
.ptp-indent { width: 22px; display: inline-block; flex-shrink: 0; }
</style>
