<template>
    <div class='full-height column no-wrap q-pa-xs qfb-root'>
        <!-- Mode switch: Explorer vs Playlists -->
        <div class='q-mb-xs' style='flex-shrink: 0;'>
            <WlSegmented
                dense
                v-model='mode'
                :options='[
                    { label: t("nav.playlists"), value: "playlists", icon: "mdi-playlist-music" },
                    { label: t("nav.explorer"), value: "explorer", icon: "mdi-folder-outline" }
                ]'
            />
        </div>

        <div class='col' style='min-height: 0;'>
            <ExplorerPaneView v-if='mode === "explorer"' pane-id='left' compact />
            <PlaylistTreePanel v-else compact :external-drop-node-id='qtTreeDropNodeId' @select-node='onSelectPlaylist' />
        </div>
    </div>
</template>

<script lang='ts' setup>
import { WlSegmented } from './ui';
import { onMounted, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger.js';
import { useI18n } from '../scripts/i18n';
import ExplorerPaneView from './ExplorerPaneView.vue';
import PlaylistTreePanel from './PlaylistTreePanel.vue';
import { PlaylistNode } from '../scripts/playlists';
import { qtTreeDropNodeId } from './quicktag/useQtPlaylistDrag';

const $1t = get1t();
const { t } = useI18n();
const mode = ref<'explorer' | 'playlists'>(
    (localStorage.getItem('waxlab_qt_browser_mode') as 'explorer' | 'playlists') || 'explorer'
);

watch(mode, (val) => {
    try { localStorage.setItem('waxlab_qt_browser_mode', val); } catch (_) {}
    if (val === 'playlists') $1t.playlists.loadTree();
});

function onSelectPlaylist(node: PlaylistNode) {
    if (node.kind === 'folder') return;
    $1t.loadPlaylistInQuickTag(node.nodeId);
}

onMounted(() => {
    $1t.send('externalStorages');
});
</script>

<style scoped>
/* Room for the scrollbar of the list */
.qfb-root { overflow: hidden; padding-right: 18px; }
</style>
