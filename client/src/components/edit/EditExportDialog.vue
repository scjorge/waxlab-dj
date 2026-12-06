<!-- Mixdown export dialog (Edit screen): name, export options, what to render, progress and stop -->
<template>
<WlDialog v-model='exportDialog' :title='t("edit.exportMixdown")' size='md' :persistent='exporting'>
    <q-input
        v-model='exportFileName'
        dense
        filled
        autofocus
        :label='t("edit.exportName")'
    />
    <EditExportOptions v-model='exportOptions' />

    <WlSection :title='t("edit.exp.render")'>
        <WlSegmented v-model='exportRange' :options='rangeOptions' />
        <WlSegmented
            v-model='renderTargets'
            :options='RENDER_TARGETS.map(v => ({ value: v, label: t("edit.exp.targets." + v) }))'
            data-test='export-targets'
        />
    </WlSection>

    <div class='text-caption text-grey-5 exp-dest'>
        <span>{{ t('edit.exportDest') }}:</span>
        <WlPathText :value='exportDestinationPreview' class='text-primary' />
    </div>
    <div class='text-caption text-grey-5'>
        {{ summaryLabel(exportOptions, t('edit.exp.sourceRate'), { mono: t('edit.exp.mono'), stereo: t('edit.exp.stereo') }) }}
    </div>
    <div class='text-caption text-grey-5'>
        {{ t('edit.duration') }}: <span class='monospace text-white'>{{ fmtTime(renderSeconds) }}</span> ·
        {{ t('edit.tracksLabel') }}: <span class='text-white'>{{ tracks.length }}</span> ·
        {{ t('edit.clipsLabel') }}: <span class='text-white'>{{ allClips.length }}</span>
    </div>
    <q-linear-progress
        v-if='exporting'
        :value='renderProgress'
        color='primary'
        track-color='grey-9'
        size='6px'
        rounded
        data-test='export-progress'
    />

    <template #actions>
        <q-btn
            v-if='exporting'
            flat no-caps
            icon='mdi-stop'
            color='negative'
            :label='t("edit.exp.stop")'
            @click='stopExport'
        />
        <q-btn v-else flat no-caps :label='t("common.cancel")' color='grey-5' v-close-popup />
        <q-btn
            unelevated
            no-caps
            color='primary'
            text-color='black'
            icon='mdi-export'
            :label='t("edit.exportMixdown")'
            class='text-weight-bold'
            :loading='exporting'
            :disable='allClips.length === 0'
            @click='exportMixdown()'
        />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { computed, watch } from 'vue';
import { RENDER_TARGETS, summaryLabel } from '../../logic/exportOptions';
import { exportOptions, renderProgress, renderTargets } from '../../stores/editExport';
import { WlDialog, WlPathText, WlSection, WlSegmented } from '../ui';
import EditExportOptions from './EditExportOptions.vue';
import { useEditor } from './context';

const {
    t, tracks, exporting, exportRange, exportFileName, exportDialog, allClips, rangeSelection, hasRange,
    arrangementEndSec, fmtTime, exportDestinationPreview, exportMixdown, stopExport,
} = useEditor();

const rangeOptions = computed(() => [
    { value: 'all', label: t('edit.exp.wholeArrangement') },
    { value: 'loop', label: t('edit.exp.loopRegion'), disable: !hasRange.value },
]);

// No loop region any more: render the whole arrangement
watch(hasRange, (has) => {
    if (!has) exportRange.value = 'all';
}, { immediate: true });

const renderSeconds = computed(() => {
    const r = rangeSelection.value;
    return exportRange.value === 'loop' && r ? Math.max(0, r.endSec - r.startSec) : arrangementEndSec.value;
});
</script>

<style scoped>
/* "Destination:" then the path, which takes the rest of the line and ends in an ellipsis */
.exp-dest { display: flex; gap: var(--space-2); min-width: 0; }
.exp-dest > :last-child { flex: 1 1 auto; }
</style>
