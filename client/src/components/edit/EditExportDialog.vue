<!-- Mixdown export dialog (Edit screen): name, export options, what to render, progress and stop -->
<template>
<q-dialog v-model='exportDialog' :persistent='exporting'>
    <q-card class='bg-dark text-white edit-export-card'>
        <q-card-section class='row items-center justify-between q-pb-sm'>
            <div class='text-subtitle1 text-weight-bold'>{{ t('edit.exportMixdown') }}</div>
            <q-btn dense flat round icon='mdi-close' color='grey-5' :disable='exporting' v-close-popup />
        </q-card-section>
        <q-separator dark />
        <q-card-section class='edit-export-body'>
            <q-input
                v-model='exportFileName'
                dense
                filled
                autofocus
                :label='t("edit.exportName")'
            />
            <EditExportOptions v-model='exportOptions' />

            <div class='exp-render'>
                <div class='text-caption text-grey-5'>{{ t('edit.exp.render') }}</div>
                <q-btn-toggle
                    v-model='exportRange'
                    class='exp-toggle'
                    no-caps unelevated dense
                    toggle-color='primary' toggle-text-color='black' color='grey-9'
                    :options='rangeOptions'
                />
                <q-btn-toggle
                    v-model='renderTargets'
                    class='exp-toggle'
                    no-caps unelevated dense
                    toggle-color='primary' toggle-text-color='black' color='grey-9'
                    :options='RENDER_TARGETS.map(v => ({ value: v, label: t("edit.exp.targets." + v) }))'
                    data-test='export-targets'
                />
            </div>

            <div class='text-caption text-grey-5 exp-dest' :title='exportDestinationPreview'>
                {{ t('edit.exportDest') }}: <span class='monospace text-primary'>{{ shortDestination }}</span>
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
        </q-card-section>
        <q-card-actions align='right' class='q-px-md q-pb-md'>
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
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { computed, watch } from 'vue';
import { RENDER_TARGETS, summaryLabel } from '../../logic/exportOptions';
import { exportOptions, renderProgress, renderTargets } from '../../stores/editExport';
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

/** The end of the destination (the folder and the name), the full path is in the tooltip */
const shortDestination = computed(() => {
    const parts = exportDestinationPreview.value.split(/[/\\]/).filter(Boolean);
    return parts.length > 3 ? `…/${parts.slice(-3).join('/')}` : exportDestinationPreview.value;
});

const renderSeconds = computed(() => {
    const r = rangeSelection.value;
    return exportRange.value === 'loop' && r ? Math.max(0, r.endSec - r.startSec) : arrangementEndSec.value;
});
</script>

<style scoped src='../../views/Edit.css'></style>
<style scoped src='./exportToggle.css'></style>
<style scoped>
.edit-export-card { width: 460px; max-width: 92vw; }
.edit-export-body { display: flex; flex-direction: column; gap: 12px; max-height: 70vh; overflow-y: auto; overflow-x: hidden; }
.edit-export-body > * { min-width: 0; }
.exp-render { display: flex; flex-direction: column; gap: 6px; }
.exp-dest { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
