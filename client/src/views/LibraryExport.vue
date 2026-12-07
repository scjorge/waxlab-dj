<!-- Library → Export & Sync (spec docs/specs/library-export.md): the destinations (M3U folders,
     Apple Music on macOS) on the left, the open one in full on the right. Syncs run in the
     background and are followed in Background tasks. -->
<template>
<div class='lex row no-wrap full-width' data-test='library-export'>
    <div class='lex__side'>
        <ExportDestinationList />
    </div>
    <div class='col lex__main'>
        <ExportDestinationDetail v-if='selectedView' :key='selectedView.destination.id' :view='selectedView' />
        <div v-else-if='state.loaded' class='lex__empty'>
            <WlEmptyState icon='mdi-export-variant' :title='t("export.title")' :text='t("export.intro")' />
        </div>
    </div>
    <ExportEditor />
</div>
</template>

<script lang='ts' setup>
import { onMounted } from 'vue';
import ExportDestinationDetail from '../components/export/ExportDestinationDetail.vue';
import ExportDestinationList from '../components/export/ExportDestinationList.vue';
import ExportEditor from '../components/export/ExportEditor.vue';
import { WlEmptyState } from '../components/ui';
import { useI18n } from '../scripts/i18n';
import { useServerEvents } from '../scripts/events';
import { send } from '../stores/connection';
import { exportState as state, loadExport, selectedView } from '../stores/export';

const { t } = useI18n();

// The pending changes follow the playlists while the tab is open
useServerEvents('playlist', (e) => {
    if (e.action !== 'playlistTree' && e.action !== 'playlistTracks') send('exportList');
});

onMounted(loadExport);
</script>

<style scoped>
/* The page fills what the Library tabs leave (their parent is a flex column) */
.lex { flex: 1 1 0; min-height: 0; }
/* A fixed list width: destination names are short, the detail takes the rest */
.lex__side { width: 300px; flex-shrink: 0; background: var(--bg-1); border-right: 1px solid var(--line); }
.lex__main { min-width: 0; background: var(--bg-0); }
.lex__empty { display: flex; align-items: center; justify-content: center; height: 100%; }
</style>
