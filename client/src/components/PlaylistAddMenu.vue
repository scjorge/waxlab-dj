<template>
    <q-menu :anchor="anchor" :self="self" :class="menuClass" @before-show="$1t.playlists.loadTree()">
        <q-list class='wl-menu-md' dense style='overflow-y: auto;'>
            <q-item v-if="flatItems.length === 0" dense>
                <q-item-section class="text-grey-6 text-caption">{{ t('playlists.noManualPlaylists') }}</q-item-section>
            </q-item>
            <template v-for="entry in flatItems" :key="entry.node.nodeId">
                <q-item
                    v-if="entry.node.kind === 'folder'"
                    dense
                    clickable
                    :style="{ paddingLeft: `${10 + entry.depth * 14}px` }"
                    class="text-grey-4"
                    @click="toggleFolder(entry.node.nodeId)"
                >
                    <q-item-section class='wl-icon-slot' avatar>
                        <q-icon :name="expanded[entry.node.nodeId] !== false ? 'mdi-folder-open-outline' : 'mdi-folder-outline'" size="xs" color="grey-4" />
                    </q-item-section>
                    <q-item-section class="text-caption text-weight-bold ellipsis">
                        {{ entry.node.name }}
                    </q-item-section>
                    <q-item-section side>
                        <q-icon :name="expanded[entry.node.nodeId] !== false ? 'mdi-chevron-down' : 'mdi-chevron-right'" size="14px" color="grey-5" />
                    </q-item-section>
                </q-item>
                <q-item
                    v-else
                    dense
                    clickable
                    v-close-popup="closeDepth"
                    :style="{ paddingLeft: `${10 + entry.depth * 14}px` }"
                    @click="emit('select', entry.node.nodeId)"
                >
                    <q-item-section class='wl-icon-slot' avatar>
                        <q-icon
                            name="mdi-playlist-music"
                            size="xs"
                            :style="entry.node.color ? { color: entry.node.color } : {}"
                            :color="entry.node.color ? undefined : 'primary'"
                        />
                    </q-item-section>
                    <q-item-section class="ellipsis">{{ entry.node.name }}</q-item-section>
                    <q-item-section side v-if="entry.node.itemCount != null" class="text-caption text-grey-6">
                        {{ entry.node.itemCount }}
                    </q-item-section>
                </q-item>
            </template>
        </q-list>
    </q-menu>
</template>

<script lang="ts" setup>
import { computed, ref } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { PlaylistNode } from '../scripts/playlists';

withDefaults(
    defineProps<{ menuClass?: string; anchor?: any; self?: any; closeDepth?: number }>(),
    { anchor: 'top end', self: 'top start', closeDepth: 2 }
);
const emit = defineEmits<{ (e: 'select', playlistId: string): void }>();

const $1t = get1t();
const { t } = useI18n();
const expanded = ref<Record<string, boolean>>({});

function toggleFolder(id: string) {
    expanded.value[id] = expanded.value[id] === false;
}

const flatItems = computed(() => {
    const nodes = $1t.playlistState.value.nodes.filter(n => n.kind === 'folder' || n.kind === 'playlist');
    const byParent = new Map<string, PlaylistNode[]>();
    for (const n of nodes) {
        const key = n.parentId || '__root__';
        if (!byParent.has(key)) byParent.set(key, []);
        byParent.get(key)!.push(n);
    }

    function hasManualPlaylist(node: PlaylistNode): boolean {
        if (node.kind === 'playlist') return true;
        const children = byParent.get(node.nodeId) || [];
        return children.some(hasManualPlaylist);
    }

    const out: { node: PlaylistNode; depth: number }[] = [];
    function walk(parentKey: string, depth: number) {
        for (const node of byParent.get(parentKey) || []) {
            if (!hasManualPlaylist(node)) continue;
            out.push({ node, depth });
            if (node.kind === 'folder' && expanded.value[node.nodeId] !== false) {
                walk(node.nodeId, depth + 1);
            }
        }
    }
    walk('__root__', 0);
    return out;
});
</script>

<style scoped>
/* The list of playlists scrolls past this height */
.pam-list { max-height: 360px; }
</style>
