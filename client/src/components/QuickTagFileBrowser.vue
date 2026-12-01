<template>
    <div class='full-height column no-wrap q-pa-xs' style='overflow: hidden; padding-right: 18px;'>
        <!-- Mode switch: Explorer vs Playlists -->
        <div class='q-mb-xs' style='flex-shrink: 0;'>
            <q-btn-toggle
                v-model='mode'
                spread
                no-caps
                dense
                unelevated
                size='sm'
                toggle-color='primary'
                toggle-text-color='black'
                color='grey-10'
                text-color='grey-4'
                :options='[
                    { label: t("nav.explorer"), value: "explorer", icon: "mdi-folder-outline" },
                    { label: t("nav.playlists"), value: "playlists", icon: "mdi-playlist-music" }
                ]'
            />
        </div>

        <div class='col' style='min-height: 0;'>
            <ExplorerPaneView v-if='mode === "explorer"' pane-id='left' compact />
            <PlaylistTreePanel v-else compact @select-node='onSelectPlaylist' />
        </div>
    </div>
</template>

<script lang='ts' setup>
import { onMounted, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger.js';
import { useI18n } from '../scripts/i18n';
import ExplorerPaneView from './ExplorerPaneView.vue';
import PlaylistTreePanel from './PlaylistTreePanel.vue';
import { getActiveTab } from '../scripts/explorer';
import { PlaylistNode } from '../scripts/playlists';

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
    const tab = getActiveTab('left');
    if (!tab.path && !tab.loading && tab.entries.length === 0) {
        $1t.explorer.openInActiveTab('left', $1t.settings.value.path || undefined);
    }
});
</script>
