<!-- Library → Export & Sync (spec docs/specs/library-export.md): the destinations (M3U folders,
     Apple Music on macOS) on the left, the open one in full on the right. Syncs run in the
     background and are followed in Background tasks. -->
<template>
<div class='lex row no-wrap full-width' data-test='library-export'>
    <div class='lex__side bg-darker'>
        <ExportDestinationList />
    </div>
    <div class='col lex__main'>
        <ExportDestinationDetail v-if='selectedView' :key='selectedView.destination.id' :view='selectedView' />
        <div v-else-if='state.loaded' class='column items-center justify-center full-height wl-gap-y-sm text-center q-pa-lg'>
            <q-icon name='mdi-export-variant' size='48px' color='grey-7' />
            <div class='text-subtitle1 text-grey-3'>{{ t('export.title') }}</div>
            <div class='text-caption text-grey-5 wl-empty-text'>{{ t('export.intro') }}</div>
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
.lex__side { width: 300px; flex-shrink: 0; border-right: 1px solid rgba(255, 255, 255, 0.06); }
.lex__main { min-width: 0; }
</style>
