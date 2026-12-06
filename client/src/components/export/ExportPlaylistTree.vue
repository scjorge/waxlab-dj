<!-- The playlist choice of a destination: the playlist tree with tri-state checkboxes. A folder
     checked takes everything in it (playlists added to it later too); a smart playlist goes as a
     plain list of its tracks at sync time. -->
<template>
<div class='ept column no-wrap' data-test='export-tree'>
    <div v-if='rows.length === 0' class='text-caption text-grey-5 q-pa-sm'>{{ t('export.noPlaylists') }}</div>
    <div
        v-for='row in rows'
        :key='row.node.nodeId'
        class='ept__row row no-wrap items-center wl-gap-xs'
        :style='{ "--depth": row.depth }'
        data-test='export-tree-row'
    >
        <q-checkbox
            :model-value='checkValue(row.node.nodeId)'
            toggle-indeterminate
            dense
            size='sm'
            @update:model-value='emit("update:modelValue", toggle(row.node.nodeId, nodes, modelValue))'
        />
        <q-icon :name='icon(row.node)' :color='row.node.kind === "folder" ? "amber-4" : "grey-4"' size='16px' />
        <span class='ept__name text-caption text-grey-2 ellipsis'>{{ row.node.name }}</span>
        <span v-if='row.node.kind !== "folder" && row.node.itemCount != null' class='text-caption text-grey-6 monospace'>
            {{ row.node.itemCount }}
        </span>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { checkOf, childrenOf, toggle, type TreeNode } from '../../logic/export';
import { useI18n } from '../../scripts/i18n';

const props = defineProps<{ nodes: TreeNode[]; modelValue: string[] }>();
const emit = defineEmits<{ 'update:modelValue': [value: string[]] }>();
const { t } = useI18n();

/** The tree flattened in display order, with each node's depth */
const rows = computed(() => {
    const out: { node: TreeNode; depth: number }[] = [];
    const walk = (parent: string | null, depth: number) => {
        for (const node of childrenOf(props.nodes, parent)) {
            out.push({ node, depth });
            if (node.kind === 'folder') walk(node.nodeId, depth + 1);
        }
    };
    walk(null, 0);
    return out;
});

function checkValue(id: string): boolean | null {
    const c = checkOf(id, props.nodes, props.modelValue);
    return c === 'on' ? true : c === 'off' ? false : null;
}

function icon(n: TreeNode): string {
    if (n.kind === 'folder') return 'mdi-folder-outline';
    return n.kind === 'smart' ? 'mdi-playlist-star' : 'mdi-playlist-music';
}
</script>

<style scoped>
/* A list that scrolls on its own inside the dialog body, so the options below stay in reach */
.ept { max-height: 40vh; overflow-y: auto; border: 1px solid rgba(255, 255, 255, 0.08); border-radius: var(--radius-sm); padding: var(--space-1) 0; }
.ept__row { padding-left: calc(var(--space-2) + var(--depth) * var(--space-4)); padding-right: var(--space-2); min-height: var(--control-h-sm); }
.ept__name { min-width: 0; flex: 1 1 auto; }
</style>
