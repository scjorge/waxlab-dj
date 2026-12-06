<template>
<div class='edit-root column no-wrap'>
    <!-- Projects Start Screen (when no project is open) -->
    <EditProjectsHub v-if='!currentProjectId' />

    <template v-else>
    <EditToolbar />

    <!-- Main Arrangement View (Tracks / Explorer / Playlists + Resizable Left Panel + Multi-Track Timeline) -->
    <div class='edit-arrangement col row no-wrap' @wheel='onArrangementWheel'>
        <!-- Left Sidebar Column (Tracks | Explorer | Playlists) -->
        <div
            class='edit-track-headers column no-wrap'
            :style='{ width: leftPanelWidth + "px", minWidth: leftPanelWidth + "px", maxWidth: leftPanelWidth + "px" }'
        >
            <!-- Top Mode Switcher Corner (34px, aligned with timeline ruler) -->
            <div class='edit-ruler-corner row items-center justify-between no-wrap q-px-xs' style='gap: var(--space-2);'>
                <div class='edit-mode-strip col row items-center no-wrap' style='min-width: 0; gap: var(--space-1);'>
                    <button
                        type='button'
                        class='edit-mode-btn col row items-center justify-center no-wrap'
                        :class='{ "edit-mode-btn-active": leftPanelMode === "tracks" }'
                        @click='setLeftPanelMode("tracks")'
                    >
                        <q-icon name='mdi-tune-vertical' size='13px' />
                        <span v-if='leftPanelWidth >= 265' class='ellipsis q-ml-xs'>{{ t('edit.tracksLabel') }} ({{ tracks.length }})</span>
                        <span v-else class='q-ml-xs monospace' style='font-size: var(--fs-2xs);'>{{ tracks.length }}</span>
                        <q-tooltip>{{ t('edit.tracksLabel') }} ({{ tracks.length }})</q-tooltip>
                    </button>
                    <button
                        type='button'
                        class='edit-mode-btn col row items-center justify-center no-wrap'
                        :class='{ "edit-mode-btn-active": leftPanelMode === "explorer" }'
                        @click='setLeftPanelMode("explorer")'
                    >
                        <q-icon name='mdi-folder-outline' size='13px' />
                        <span v-if='leftPanelWidth >= 265' class='ellipsis q-ml-xs'>{{ t('nav.explorer') }}</span>
                        <q-tooltip>{{ t('nav.explorer') }}</q-tooltip>
                    </button>
                    <button
                        type='button'
                        class='edit-mode-btn col row items-center justify-center no-wrap'
                        :class='{ "edit-mode-btn-active": leftPanelMode === "playlists" }'
                        @click='setLeftPanelMode("playlists")'
                    >
                        <q-icon name='mdi-playlist-music-outline' size='13px' />
                        <span v-if='leftPanelWidth >= 265' class='ellipsis q-ml-xs'>{{ t('nav.playlists') }}</span>
                        <q-tooltip>{{ t('nav.playlists') }}</q-tooltip>
                    </button>
                </div>
                <q-spinner v-if='decodingCount > 0' color='primary' size='13px' style='flex-shrink: 0;' />
            </div>


            <!-- Mode 1: Tracks -->
            <EditSideTracks v-if='leftPanelMode === "tracks"' />
            <!-- Mode 2: Embedded Explorer -->
            <EditSideExplorer v-else-if='leftPanelMode === "explorer"' />
            <!-- Mode 3: Embedded Playlists -->
            <EditSidePlaylists v-else />
        </div>

        <!-- Mouse Resizer Handle -->
        <div
            class='edit-panel-resizer'
            :class='{ "edit-panel-resizer-active": resizingLeftPanel }'
            :title='t("edit.resizePanelTip")'
            @mousedown.prevent='startLeftPanelResize'
            @dblclick='resetLeftPanelWidth'
        ></div>

        <!-- Timeline Canvas Area + Vertical & Horizontal Scrollbars -->
        <div class='col column no-wrap' style='min-width: 0; overflow: hidden;'>
            <div class='col row no-wrap' style='min-height: 0; min-width: 0;'>
                <div class='col relative-position' ref='canvasWrap' style='min-width: 0; overflow: hidden;'>
                    <canvas
                        ref='canvasRef'
                        class='edit-canvas'
                        @mousedown='onCanvasMouseDown'
                        @contextmenu.prevent
                        @wheel.prevent.stop='onCanvasWheel'
                    ></canvas>
                </div>
                <div class='edit-vscroll column items-center q-py-xs'>
                    <div class='edit-vscroll-track col relative-position' ref='vscrollTrack' @mousedown='onVScrollMouseDown'>
                        <div class='edit-vscroll-thumb' :style='vscrollThumbStyle'></div>
                    </div>
                </div>
            </div>
            <div class='edit-hscroll row items-center q-px-xs'>
                <div class='edit-hscroll-track col relative-position' ref='hscrollTrack' @mousedown='onHScrollMouseDown'>
                    <div class='edit-hscroll-thumb' :style='hscrollThumbStyle'></div>
                </div>
            </div>
        </div>
    </div>

    <EditClipInspector />


    </template>

    <!-- Export Mixdown Modal -->
    <EditExportDialog />

    <!-- Floating Drag Ghost from Explorer / Playlists -->
    <div
        v-if='externalDrag?.active'
        class='edit-ext-drag-ghost row items-center no-wrap q-px-sm q-py-xs rounded-borders text-caption text-white'
        :style='{ left: `${externalDrag.clientX + 12}px`, top: `${externalDrag.clientY + 12}px` }'
    >
        <q-icon name='mdi-music-note' size='14px' color='primary' class='q-mr-xs' />
        <span class='ellipsis ev-drag-name'>{{ externalDrag.name }}</span>
        <span v-if='externalDrag.overCanvas' class='q-ml-xs text-primary monospace' style='font-size: var(--fs-xs);'>
            → {{ tracks[externalDrag.targetTrackIdx]?.name || t('edit.newTrackDrop') }} · {{ fmtTime(externalDrag.targetSec) }}
        </span>
    </div>
</div>
</template>

<script lang='ts' setup>
// The Edit (DAW) screen: layout and the timeline canvas. State and behaviour live in
// components/edit (see context.ts); the panels are components there.
import EditProjectsHub from '../components/edit/EditProjectsHub.vue';
import EditToolbar from '../components/edit/EditToolbar.vue';
import EditSideTracks from '../components/edit/EditSideTracks.vue';
import EditSideExplorer from '../components/edit/EditSideExplorer.vue';
import EditSidePlaylists from '../components/edit/EditSidePlaylists.vue';
import EditClipInspector from '../components/edit/EditClipInspector.vue';
import EditExportDialog from '../components/edit/EditExportDialog.vue';
import { provideEditor } from '../components/edit/context';

const {
    t, tracks, decodingCount, currentProjectId, canvasRef, canvasWrap, hscrollTrack, vscrollTrack,
    fmtTime, leftPanelWidth, resizingLeftPanel, leftPanelMode, startLeftPanelResize,
    resetLeftPanelWidth, setLeftPanelMode, externalDrag, hscrollThumbStyle, onHScrollMouseDown,
    vscrollThumbStyle, onArrangementWheel, onVScrollMouseDown, onCanvasWheel, onCanvasMouseDown,
} = provideEditor();
</script>

<style scoped src='./Edit.css'></style>

<style scoped>
/* The name of a file dragged over the timeline */
.ev-drag-name { max-width: 220px; }
</style>
