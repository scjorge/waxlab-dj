<template>
    <WlDialog v-model="dlg.open" size="sm" :title="dlg.editingId ? t('playlists.renameMove') : t('playlists.createTitle')">
        <q-input v-model="dlg.name" dense outlined autofocus :label="t('playlists.nameLabel')" @keyup.enter="save" />
        <q-select
            v-model="dlg.parentId"
            :options="folderOptions"
            emit-value map-options dense outlined clearable
            :label="t('playlists.parentFolder')"
        />
        <div>
            <div class="text-caption text-grey-4 q-mb-xs">{{ t('playlists.colorLabel') }}</div>
            <div class="row items-center pl-swatches">
                <button
                    type="button"
                    class="pl-color-swatch row flex-center"
                    :class="{ 'pl-color-swatch-active': !dlg.color }"
                    @click="dlg.color = ''"
                    :title="t('common.default')"
                >
                    <q-icon name="mdi-close" size="12px" color="grey-4" />
                </button>
                <button
                    v-for="c in colorSuggestions"
                    :key="c"
                    type="button"
                    class="pl-color-swatch"
                    :class="{ 'pl-color-swatch-active': dlg.color.toLowerCase() === c.toLowerCase() }"
                    :style="{ backgroundColor: c }"
                    @click="dlg.color = c"
                />
                <q-btn
                    flat round dense size="sm"
                    icon="mdi-palette"
                    :style="dlg.color ? { color: dlg.color } : {}"
                    :color="dlg.color ? undefined : 'grey-4'"
                >
                    <q-popup-proxy cover transition-show="scale" transition-hide="scale">
                        <q-color v-model="dlg.color" no-header-tabs dark format-model="hex" />
                    </q-popup-proxy>
                </q-btn>
            </div>
        </div>
        <template #actions>
            <q-btn flat no-caps :label="t('common.cancel')" v-close-popup />
            <q-btn color="primary" text-color="black" no-caps :label="t('common.save')" @click="save" />
        </template>
    </WlDialog>
</template>

<script lang="ts" setup>
// Create a folder or playlist, or rename / move / recolor one (6.3, from PlaylistTreePanel)
import { computed, ref } from 'vue';
import { WlDialog } from '../ui';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { PlaylistNode, playlistState } from '../../scripts/playlists';

const $1t = get1t();
const { t } = useI18n();
const colorSuggestions = ['#00d2bf', '#ff6b6b', '#ffd166', '#4ea8de', '#b388eb', '#52b788'];

const dlg = ref<{
    open: boolean;
    editingId: string | null;
    kind: 'folder' | 'playlist' | 'smart';
    parentId: string | null;
    name: string;
    color: string;
}>({ open: false, editingId: null, kind: 'playlist', parentId: null, name: '', color: '' });

const folderOptions = computed(() => [
    { label: t('playlists.rootFolder'), value: null },
    ...playlistState.value.nodes
        .filter(n => n.kind === 'folder' && n.nodeId !== dlg.value.editingId)
        .map(n => ({ label: n.name, value: n.nodeId })),
]);

function openCreate(kind: 'folder' | 'playlist', parentId: string | null) {
    dlg.value = { open: true, editingId: null, kind, parentId, name: '', color: '' };
}

function openEdit(node: PlaylistNode) {
    dlg.value = {
        open: true, editingId: node.nodeId, kind: node.kind,
        parentId: node.parentId || null, name: node.name, color: node.color || '',
    };
}

function save() {
    const name = dlg.value.name.trim();
    if (!name) return;
    if (dlg.value.editingId) {
        $1t.playlists.updateNode({
            nodeId: dlg.value.editingId, name, parentId: dlg.value.parentId, color: dlg.value.color,
        });
    } else {
        $1t.playlists.createNode({
            kind: dlg.value.kind, parentId: dlg.value.parentId, name, color: dlg.value.color,
        });
    }
    dlg.value.open = false;
}

defineExpose({ openCreate, openEdit });
</script>

<style scoped>
.pl-swatches { gap: var(--space-2); }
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
</style>
