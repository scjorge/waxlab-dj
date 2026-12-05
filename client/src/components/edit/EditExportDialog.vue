<!-- Mixdown export dialog (Edit screen) -->
<template>
<q-dialog v-model='exportDialog'>
    <q-card class='bg-dark text-white' style='min-width: 360px;'>
        <q-card-section class='row items-center justify-between q-pb-sm'>
            <div class='text-subtitle1 text-weight-bold'>{{ t('edit.exportMixdown') }}</div>
            <q-btn dense flat round icon='mdi-close' color='grey-5' v-close-popup />
        </q-card-section>
        <q-separator dark />
        <q-card-section class='column q-gutter-md'>
            <q-input
                v-model='exportFileName'
                dense
                filled
                autofocus
                :label='t("edit.exportName")'
            />
            <q-select
                v-model='exportFormat'
                dense
                filled
                emit-value
                map-options
                :label='t("edit.outputFormat")'
                :options='EXPORT_FORMATS'
            />
            <q-toggle
                v-model='normalize'
                dense
                :label='t("edit.normalizeMaster")'
                color='primary'
            />
            <div class='text-caption text-grey-5 ellipsis'>
                {{ t('edit.exportDest') }}: <span class='monospace text-primary'>{{ exportDestinationPreview }}</span>
            </div>
            <div class='text-caption text-grey-5'>
                {{ t('edit.duration') }}: <span class='monospace text-white'>{{ fmtTime(arrangementEndSec) }}</span> ·
                {{ t('edit.tracksLabel') }}: <span class='text-white'>{{ tracks.length }}</span> ·
                {{ t('edit.clipsLabel') }}: <span class='text-white'>{{ allClips.length }}</span>
            </div>
        </q-card-section>
        <q-card-actions align='right' class='q-px-md q-pb-md'>
            <q-btn flat no-caps :label='t("common.cancel")' color='grey-5' v-close-popup />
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
                @click='exportDialog = false; exportMixdown()'
            />
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { EXPORT_FORMATS } from '../../logic/editModel';
import { useEditor } from './context';

const {
    t, tracks, exporting, exportFormat, exportFileName, normalize, exportDialog, allClips,
    arrangementEndSec, fmtTime, exportDestinationPreview, exportMixdown,
} = useEditor();
</script>

<style scoped src='../../views/Edit.css'></style>
