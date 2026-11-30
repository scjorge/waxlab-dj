<template>
    <div class='full-height column no-wrap q-pa-xs' style='overflow: hidden; padding-right: 18px;'>
        <div class='col' style='min-height: 0;'>
            <ExplorerPaneView pane-id='left' compact />
        </div>
    </div>
</template>

<script lang='ts' setup>
import { onMounted } from 'vue';
import { get1t } from '../scripts/onetagger.js';
import ExplorerPaneView from './ExplorerPaneView.vue';
import { getActiveTab } from '../scripts/explorer';

const $1t = get1t();

onMounted(() => {
    $1t.send('externalStorages');
    const tab = getActiveTab('left');
    if (!tab.path && tab.entries.length === 0) {
        $1t.explorer.openInActiveTab('left', $1t.settings.value.path || undefined);
    }
});
</script>
