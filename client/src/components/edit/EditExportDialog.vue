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

    <!-- The project's tags: a button that opens them in a dialog, and what they are now -->
    <div class='row items-center no-wrap wl-gap-sm exp-tags'>
        <q-btn
            outline no-caps dense
            color='wl-1'
            icon='mdi-tag-outline'
            :label='t("edit.exp.editTags")'
            data-test='export-tags'
            @click='tagsOpen = true'
        />
        <span class='text-caption wl-text-2 ellipsis' data-test='export-tags-summary'>
            {{ tagsSummary(exportOptions.tags) || t('edit.exp.noTags') }}
        </span>
    </div>
    <EditExportTagsDialog v-model='tagsOpen' :tags='exportOptions.tags' @save='saveTags' />

    <WlSection :title='t("edit.exp.render")'>
        <WlSegmented v-model='exportRange' :options='rangeOptions' />
        <WlSegmented
            v-model='renderTargets'
            :options='RENDER_TARGETS.map(v => ({ value: v, label: t("edit.exp.targets." + v) }))'
            data-test='export-targets'
        />
    </WlSection>

    <div class='text-caption wl-text-2 exp-dest'>
        <span>{{ t('edit.exportDest') }}:</span>
        <WlPathText :value='exportDestinationPreview' class='text-primary' />
    </div>
    <div class='text-caption wl-text-2'>
        {{ summaryLabel(exportOptions, t('edit.exp.sourceRate'), { mono: t('edit.exp.mono'), stereo: t('edit.exp.stereo') }) }}
    </div>
    <div class='text-caption wl-text-2'>
        {{ t('edit.duration') }}: <span class='monospace text-white'>{{ fmtTime(renderSeconds) }}</span> ·
        {{ t('edit.tracksLabel') }}: <span class='text-white'>{{ tracks.length }}</span> ·
        {{ t('edit.clipsLabel') }}: <span class='text-white'>{{ allClips.length }}</span>
    </div>
    <q-linear-progress
        v-if='exporting'
        :value='renderProgress'
        color='primary'
        track-color='raised'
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
        <q-btn v-else flat no-caps :label='t("common.cancel")' color='wl-2' v-close-popup />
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
import { computed, ref, watch } from 'vue';
import type { ExportTags } from '../../generated/protocol';
import { RENDER_TARGETS, summaryLabel, tagsSummary } from '../../logic/exportOptions';
import { exportOptions, renderProgress, renderTargets } from '../../stores/editExport';
import { WlDialog, WlPathText, WlSection, WlSegmented } from '../ui';
import EditExportOptions from './EditExportOptions.vue';
import EditExportTagsDialog from './EditExportTagsDialog.vue';
import { useEditor } from './context';

const {
    t, tracks, exporting, exportRange, exportFileName, exportDialog, allClips, rangeSelection, hasRange,
    arrangementEndSec, fmtTime, exportDestinationPreview, exportMixdown, stopExport, exportTags,
} = useEditor();

const tagsOpen = ref(false);

/** The tags given in their dialog: this export's, and the project's from now on */
function saveTags(tags: ExportTags) {
    exportOptions.value = { ...exportOptions.value, tags };
    exportTags.value = tags;
}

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
/* The tags button keeps its size; the summary after it takes the rest and ends in an ellipsis */
.exp-tags { min-width: 0; }
.exp-tags > :last-child { flex: 1 1 auto; min-width: 0; }
</style>
