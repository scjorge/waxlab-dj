<template>
<q-dialog :model-value="modelValue" @update:model-value="emit('update:modelValue', $event)">
    <q-card class="bg-darker text-grey-2" style="min-width: 420px; max-width: 90vw; border: 1px solid rgba(255,255,255,0.1);">
        <q-card-section class="row items-center justify-between q-py-sm" style="border-bottom: 1px solid rgba(255,255,255,0.08);">
            <div class="row items-center q-gutter-xs">
                <q-icon name="mdi-folder-music-outline" color="primary" size="20px" />
                <span class="text-subtitle2 text-weight-bold">{{ t('discovery.fromPlaylist') }}</span>
            </div>
            <q-btn flat round dense icon="mdi-close" color="grey-5" v-close-popup />
        </q-card-section>

        <q-card-section class="q-py-sm">
            <q-input
                v-model="filterText"
                dense
                outlined
                dark
                clearable
                autofocus
                :placeholder="t('playlists.filterPlaceholder')"
                @keydown.esc.stop.prevent="emit('update:modelValue', false)"
            >
                <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
            </q-input>
        </q-card-section>

        <q-scroll-area style="height: 360px;">
            <div class="q-px-sm q-pb-sm">
                <div v-if="flatVisible.length === 0" class="text-caption text-grey-6 q-pa-md text-center">
                    {{ t('playlists.emptyTree') }}
                </div>
                <div
                    v-for="item in flatVisible"
                    :key="item.node.nodeId"
                    class="tree-pick-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                    :class="{
                        'tree-pick-active': selectedId === item.node.nodeId,
                        'tree-pick-folder': item.node.kind === 'folder',
                    }"
                    :style="{ paddingLeft: `${8 + item.depth * 18}px` }"
                    @click="onClickNode(item.node)"
                >
                    <q-btn
                        v-if="item.node.kind === 'folder'"
                        flat round dense size="xs"
                        :icon="isExpanded(item.node.nodeId) ? 'mdi-chevron-down' : 'mdi-chevron-right'"
                        class="q-mr-xs text-grey-5"
                        @click.stop="toggleFolder(item.node.nodeId)"
                    />
                    <span v-else style="width: 22px; display: inline-block;"></span>

                    <q-icon
                        :name="item.node.kind === 'folder' ? (isExpanded(item.node.nodeId) ? 'mdi-folder-open' : 'mdi-folder') : item.node.kind === 'smart' ? 'mdi-auto-fix' : 'mdi-playlist-music'"
                        size="17px"
                        class="q-mr-xs"
                        :style="item.node.color ? { color: item.node.color } : {}"
                        :color="item.node.color ? undefined : (item.node.kind === 'smart' ? 'amber-5' : item.node.kind === 'folder' ? 'grey-4' : 'primary')"
                    />
                    <div class="col ellipsis text-body2" :class="item.node.kind === 'folder' ? 'text-grey-4 text-weight-medium' : 'text-grey-2'">
                        {{ item.node.name }}
                    </div>
                    <q-badge v-if="item.node.kind === 'playlist' && item.node.itemCount != null" color="grey-9" text-color="grey-4" class="q-ml-xs">
                        {{ item.node.itemCount }}
                    </q-badge>
                </div>
            </div>
        </q-scroll-area>

        <q-card-actions align="between" class="q-px-md q-py-sm" style="border-top: 1px solid rgba(255,255,255,0.08);">
            <q-btn v-if="selectedId" flat no-caps color="grey-4" :label="t('discovery.clearSel')" @click="selectNode(null)" />
            <span v-else></span>
            <q-btn flat no-caps color="grey-4" :label="t('common.close')" v-close-popup />
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang="ts" setup>
import { computed, ref } from 'vue';
import { useI18n } from '../scripts/i18n';
import { playlistState, PlaylistNode } from '../scripts/playlists';

const props = defineProps<{
    modelValue: boolean;
    selectedId: string | null;
}>();

const emit = defineEmits<{
    (e: 'update:modelValue', v: boolean): void;
    (e: 'select', nodeId: string | null): void;
}>();

const { t } = useI18n();
const filterText = ref('');
const expanded = ref<Record<string, boolean>>({});

function isExpanded(id: string): boolean {
    if (filterText.value.trim().length > 0) return true;
    return expanded.value[id] !== false; // default expanded so folders are immediately visible
}

function toggleFolder(id: string) {
    expanded.value[id] = !isExpanded(id);
}

const flatVisible = computed(() => {
    const nodes = playlistState.value.nodes;
    const q = filterText.value.trim().toLowerCase();
    const byParent = new Map<string, PlaylistNode[]>();
    for (const n of nodes) {
        const key = n.parentId || '__root__';
        const arr = byParent.get(key) || [];
        arr.push(n);
        byParent.set(key, arr);
    }
    for (const arr of byParent.values()) {
        arr.sort((a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name));
    }

    const matchingIds = new Set<string>();
    if (q) {
        const byId = new Map(nodes.map(n => [n.nodeId, n]));
        for (const n of nodes) {
            if (n.name.toLowerCase().includes(q)) {
                let cur: PlaylistNode | undefined = n;
                let g = 0;
                while (cur && g < 16) {
                    matchingIds.add(cur.nodeId);
                    cur = cur.parentId ? byId.get(cur.parentId) : undefined;
                    g++;
                }
            }
        }
    }

    const out: { node: PlaylistNode; depth: number }[] = [];
    function walk(parentKey: string, depth: number) {
        const children = byParent.get(parentKey) || [];
        for (const child of children) {
            if (q && !matchingIds.has(child.nodeId)) continue;
            out.push({ node: child, depth });
            if (child.kind === 'folder' && isExpanded(child.nodeId)) {
                walk(child.nodeId, depth + 1);
            }
        }
    }
    walk('__root__', 0);
    return out;
});

function selectNode(id: string | null) {
    emit('select', id);
    emit('update:modelValue', false);
}

function onClickNode(node: PlaylistNode) {
    if (node.kind === 'folder') {
        toggleFolder(node.nodeId);
        return;
    }
    selectNode(node.nodeId);
}
</script>

<style scoped>
.tree-pick-row {
    min-height: 32px;
    user-select: none;
}
.tree-pick-row:hover {
    background: rgba(255, 255, 255, 0.06);
}
.tree-pick-active {
    background: rgba(0, 210, 191, 0.16);
}
</style>
