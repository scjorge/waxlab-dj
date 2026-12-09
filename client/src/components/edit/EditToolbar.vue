<!-- Project title, transport / edit / grid / zoom toolbar, stem separation progress (Edit screen) -->
<template>
<!-- Project title row -->
<div class='edit-project-title row items-center no-wrap q-px-md'>
    <q-icon name='mdi-music-box-multiple-outline' color='primary' size='18px' class='q-mr-sm' />
    <span class='text-white text-weight-bold ellipsis'>{{ currentProjectName || t('edit.projects') }}</span>
    <q-icon v-if='savingProject' name='mdi-content-save-outline' color='amber-5' size='14px' class='q-ml-sm'>
        <q-tooltip>{{ t('edit.saving') }}</q-tooltip>
    </q-icon>
</div>
<!-- Pro-DJ style top transport, edit & grid bar -->
<div class='edit-toolbar row items-center no-wrap q-px-md q-py-xs' style='gap: var(--space-3); overflow-x: auto;'>
    <!-- Project pill: back to the projects, save, export (icons, the names in tooltips) -->
    <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
        <q-btn dense round flat size='sm' color='wl-1' icon='mdi-folder-music-outline' :aria-label='t("edit.projects")' data-test='edit-projects' @click='closeProjectToHub'>
            <q-tooltip>{{ t('edit.backToProjects') }}</q-tooltip>
        </q-btn>
        <q-btn
            v-if='currentProjectId'
            dense round flat size='sm'
            :color='savingProject ? "amber-5" : "wl-1"'
            icon='mdi-content-save-outline'
            :aria-label='t("edit.saveProject")'
            data-test='edit-save'
            @click='saveCurrentProject'
        >
            <q-tooltip>{{ savingProject ? t("edit.saving") : t("edit.saveProject") }}</q-tooltip>
        </q-btn>
        <q-btn
            dense round flat size='sm' color='wl-1' icon='mdi-export'
            :aria-label='t("edit.export")'
            :loading='exporting'
            :disable='allClips.length === 0'
            data-test='edit-export'
            @click='openExportDialog'
        >
            <q-tooltip>{{ t('edit.export') }}</q-tooltip>
        </q-btn>
    </div>

    <!-- Tracks pill: a new track, a clip from a file -->
    <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
        <q-btn dense round flat size='sm' color='wl-1' icon='mdi-plus' :aria-label='t("edit.addTrack")' data-test='edit-add-track' @click='addTrack'>
            <q-tooltip>{{ t('edit.addTrack') }}</q-tooltip>
        </q-btn>
        <q-btn dense round flat size='sm' color='wl-1' icon='mdi-folder-open-outline' :aria-label='t("edit.addClip")' :disable='pickingFile' data-test='edit-add-clip' @click='pickFileForTrack(activeTrackId)'>
            <q-tooltip>{{ t('edit.addClip') }}</q-tooltip>
        </q-btn>
    </div>

    <!-- Transport & Time Pill -->
    <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
        <q-btn
            dense
            round
            unelevated
            size='xs'
            :color='playing ? "primary" : "white"'
            text-color='black'
            :icon='playing ? "mdi-pause" : "mdi-play"'
            :disable='allClips.length === 0'
            @click='togglePlay'
        >
            <q-tooltip>{{ t('edit.playPause') }}</q-tooltip>
        </q-btn>
        <q-btn dense round flat size='xs' color='wl-1' icon='mdi-stop' :disable='allClips.length === 0' @click='stopPlayback'>
            <q-tooltip>{{ t('common.stop') }}</q-tooltip>
        </q-btn>
        <q-btn
            dense
            round
            flat
            size='xs'
            :color='loop ? "primary" : "wl-2"'
            icon='mdi-repeat'
            :disable='allClips.length === 0'
            @click='loop = !loop; draw()'
        >
            <q-tooltip>{{ t('edit.loop') }}</q-tooltip>
        </q-btn>
        <div class='edit-lcd monospace q-px-sm q-py-xs' :class='{ "edit-lcd-hours": showHours }'>
            <span ref='lcdTimeEl' class='edit-lcd-time text-white'></span>
            <span class='edit-lcd-sep wl-text-2'>/</span>
            <span class='edit-lcd-time edit-lcd-total wl-text-2'>{{ fmtTime(arrangementEndSec, showHours) }}</span>
            <span ref='lcdBarEl' class='edit-lcd-bar wl-text-1'></span>
        </div>
    </div>

    <!-- History & Clip Edit Pill -->
    <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-undo' :disable='undoStack.length === 0' @click='undo'>
            <q-tooltip>{{ t('edit.undo') }}</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-redo' :disable='redoStack.length === 0' @click='redo'>
            <q-tooltip>{{ t('edit.redo') }}</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-select-all' :disable='allClips.length === 0' @click='selectAllClips'>
            <q-tooltip>{{ t('edit.selectAll') }} (Cmd/Ctrl+A)</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-content-copy' :disable='!canCopyOrCut' @click='copySelection'>
            <q-tooltip>{{ t('edit.copy') }} (Cmd/Ctrl+C)</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-content-cut' :disable='!canCopyOrCut' @click='cutSelection'>
            <q-tooltip>{{ t('edit.cut') }} (Cmd/Ctrl+X)</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-content-paste' :disable='clipboardClips.length === 0' @click='pasteClipboard'>
            <q-tooltip>{{ t('edit.paste') }} (Cmd/Ctrl+V)</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-content-duplicate' :disable='!selectedClip' @click='duplicateSelectedClip'>
            <q-tooltip>{{ t('edit.dup') }} (Cmd/Ctrl+D)</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='xs' color='wl-1' icon='mdi-arrow-split-vertical' :disable='!canSplit' @click='splitAtPlayheadOrSelection'>
            <q-tooltip>{{ t('edit.split') }} (Cmd/Ctrl+E)</q-tooltip>
        </q-btn>
        <q-btn
            v-if='joining'
            dense flat round size='xs' color='primary'
            :aria-label='t("edit.join.stop")'
            data-test='edit-join-stop'
            @click='stopJoin'
        >
            <q-circular-progress :value='renderProgress * 100' size='14px' color='primary' track-color='wl-3' />
            <q-tooltip>{{ t('edit.join.stop') }} ({{ Math.round(renderProgress * 100) }}%)</q-tooltip>
        </q-btn>
        <q-btn
            v-else
            dense flat round size='xs' color='wl-1' icon='mdi-vector-union'
            :aria-label='t("edit.join.title")'
            :disable='!canJoin'
            data-test='edit-join'
            @click='joinSelectedClips'
        >
            <q-tooltip>{{ canJoin ? t('edit.join.title') : t('edit.join.selectTwo') }} (Cmd/Ctrl+J)</q-tooltip>
        </q-btn>
        <q-btn
            dense
            flat
            round
            size='xs'
            :color='editStemsJob?.running ? "primary" : "wl-1"'
            :icon='editStemsJob?.running ? undefined : "mdi-layers-triple"'
            :disable='!canRunEditStems'
        >
            <q-spinner v-if='editStemsJob?.running' size='14px' color='primary' />
            <q-tooltip>{{ t('stems.title') }} · {{ selectedClipIds.length === 1 && selectedClip ? t('stems.separate') : t('stems.editSelectClip') }}</q-tooltip>
            <q-menu class='etb-menu' dark>
                <q-list dense>
                    <q-item
                        v-for='m in stemsState.models'
                        :key='m.id'
                        clickable
                        v-close-popup
                        @click='startEditStems(m.id)'
                    >
                        <q-item-section class='wl-icon-slot' avatar style='padding-right: var(--space-3);'>
                            <q-icon :name='m.downloaded ? "mdi-check-circle-outline" : "mdi-download-outline"' size='xs' :color='m.downloaded ? "positive" : "amber-5"' />
                        </q-item-section>
                        <q-item-section>
                            <q-item-label class='text-caption text-white'>{{ m.name }}</q-item-label>
                            <q-item-label caption class='wl-text-2'>{{ m.description }} · {{ formatModelSize(m.bytes) }}</q-item-label>
                        </q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
        </q-btn>
        <q-btn dense flat round size='xs' color='red-4' icon='mdi-delete-outline' :disable='!canCopyOrCut' @click='deleteSelectionOrClip'>
            <q-tooltip>{{ t('common.delete') }} (Del)</q-tooltip>
        </q-btn>
    </div>

    <!-- Zoom pill: out, fit, in (icons, the names in tooltips) -->
    <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
        <q-btn
            v-for='z in zoomButtons' :key='z.icon'
            dense round flat size='xs' color='wl-1' :icon='z.icon' :aria-label='t(z.label)' :data-test='z.test'
            @click='z.run'
        >
            <q-tooltip>{{ t(z.label) }}</q-tooltip>
        </q-btn>
    </div>

    <q-space />

    <!-- Tempo / Grid Pill -->
    <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
        <q-input class='etb-zoom'
            v-model.number='bpm'
            type='number'
            :min='20'
            :max='300'
            dense
            filled
            suffix='BPM'
            @update:model-value='draw'
            @change='draw'
        />
        <q-btn
            dense
            flat
            no-caps
            size='sm'
            :color='tapPulse ? "primary" : "wl-1"'
            label='TAP'
            class='q-px-xs text-weight-bold'
            @pointerdown.prevent='tapBpm'
        >
            <q-tooltip>{{ t('edit.tapBpmTip') }}</q-tooltip>
        </q-btn>
        <q-btn
            dense
            round
            flat
            size='xs'
            :color='metronome ? "primary" : "wl-2"'
            icon='mdi-metronome'
            @click='metronome = !metronome'
        >
            <q-tooltip>{{ t('edit.metronome') }}</q-tooltip>
        </q-btn>
        <q-btn
            dense round flat size='xs'
            :color='snapToGrid ? "primary" : "wl-2"'
            :icon='snapToGrid ? "mdi-grid" : "mdi-grid-off"'
            :aria-label='t("edit.snap")'
            data-test='edit-snap'
            @click='snapToGrid = !snapToGrid'
        >
            <q-tooltip>{{ t('edit.snap') }}</q-tooltip>
        </q-btn>
        <q-select class='etb-snap'
            v-model='gridDiv'
            dense
            filled
            emit-value
            map-options
            :options='GRID_OPTIONS'
            @update:model-value='draw'
        />
    </div>

</div>

<!-- Stem separation progress bar -->
<div v-if='editStemsJob?.running' class='row items-center no-wrap q-px-md q-py-xs wl-bg-1' style='gap: var(--space-4); border-bottom: 1px solid rgba(255,255,255,0.08);'>
    <q-spinner size='14px' color='primary' />
    <span class='text-caption wl-text-1 text-no-wrap'>{{ editStemsProgressLabel }}</span>
    <q-linear-progress
        :value='editStemsJob.progress'
        :indeterminate='editStemsJob.stage === "starting" || editStemsJob.stage === "decoding" || editStemsJob.stage === "saving"'
        color='primary'
        track-color='raised'
        rounded
        size='6px'
        class='col'
    />
    <q-btn dense flat no-caps size='xs' color='wl-1' icon='mdi-close' :label='t("stems.cancel")' @click='cancelEditStems' />
</div>
</template>

<script lang='ts' setup>
import { formatModelSize } from '../../scripts/stems';
import { stemsState } from '../../scripts/stems';
import { GRID_OPTIONS } from '../../logic/editModel';
import { renderProgress } from '../../stores/editExport';
import { useEditor } from './context';

const {
    t, activeTrackId, selectedClipIds, clipboardClips, undoStack, redoStack, undo, redo, pickingFile,
    exporting, playing, loop, metronome, bpm, tapPulse, snapToGrid, gridDiv, currentProjectId,
    currentProjectName, savingProject, editStemsJob, editStemsProgressLabel, canRunEditStems, allClips,
    selectedClip, arrangementEndSec, canCopyOrCut, canSplit, showHours, lcdTimeEl, lcdBarEl, fmtTime,
    togglePlay, stopPlayback, tapBpm, addTrack, pickFileForTrack, splitAtPlayheadOrSelection,
    copySelection, cutSelection, pasteClipboard, deleteSelectionOrClip, duplicateSelectedClip,
    startEditStems, cancelEditStems, openExportDialog, zoomIn, zoomOut, zoomFit, draw,
    closeProjectToHub, saveCurrentProject, selectAllClips, joining, canJoin, joinSelectedClips, stopJoin,
} = useEditor();

/** The zoom buttons, as data */
const zoomButtons = [
    { icon: 'mdi-magnify-minus-outline', label: 'edit.zoomOut', test: 'edit-zoom-out', run: () => zoomOut() },
    { icon: 'mdi-fit-to-page-outline', label: 'edit.fit', test: 'edit-zoom-fit', run: () => zoomFit() },
    { icon: 'mdi-magnify-plus-outline', label: 'edit.zoomIn', test: 'edit-zoom-in', run: () => zoomIn() },
];
</script>

<style scoped src='../../views/Edit.css'></style>

<style scoped>
/* The zoom and snap controls of the toolbar */
.etb-zoom { width: 118px; }
.etb-snap { width: 80px; }
</style>

<style>
/* The toolbar menus: the dark of the Edit screen, wide enough for shortcuts. Global because
   q-menu teleports its element out of this component, where scoped rules don't reach */
.etb-menu { background: var(--bg-2); border: 1px solid rgba(255, 255, 255, 0.12); min-width: 280px; }
</style>
