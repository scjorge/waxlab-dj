<template>
<div class='edit-root column no-wrap'>
    <!-- Projects Start Screen (when no project is open) -->
    <div v-if='!currentProjectId' class='edit-hub col row no-wrap'>
        <!-- Left Folders Sidebar -->
        <div class='edit-hub-sidebar column no-wrap q-pa-sm'>
            <div class='row items-center justify-between q-px-xs q-pb-sm'>
                <span class='text-caption text-weight-bold text-grey-4 text-uppercase'>{{ t('edit.folders') }}</span>
                <q-btn dense flat round size='xs' icon='mdi-folder-plus-outline' color='primary' @click='createProjectFolder'>
                    <q-tooltip>{{ t('edit.newFolder') }}</q-tooltip>
                </q-btn>
            </div>
            <q-list dense dark class='col scroll'>
                <q-item
                    clickable
                    :active='selectedFolderId === "all"'
                    active-class='edit-hub-folder-active'
                    class='rounded-borders q-mb-xs'
                    @click='selectedFolderId = "all"'
                >
                    <q-item-section avatar style='min-width: 26px; padding-right: 6px;'>
                        <q-icon name='mdi-folder-multiple-outline' size='18px' color='grey-4' />
                    </q-item-section>
                    <q-item-section class='text-caption text-white'>{{ t('edit.allProjects') }}</q-item-section>
                    <q-item-section side class='text-caption text-grey-5'>{{ projectsList.length }}</q-item-section>
                </q-item>

                <q-item
                    clickable
                    :active='selectedFolderId === "none"'
                    active-class='edit-hub-folder-active'
                    class='rounded-borders q-mb-xs'
                    @click='selectedFolderId = "none"'
                >
                    <q-item-section avatar style='min-width: 26px; padding-right: 6px;'>
                        <q-icon name='mdi-folder-outline' size='18px' color='grey-5' />
                    </q-item-section>
                    <q-item-section class='text-caption text-grey-3'>{{ t('edit.noFolder') }}</q-item-section>
                </q-item>

                <q-separator dark class='q-my-xs' />

                <q-item
                    v-for='folder in projectFolders'
                    :key='folder.id'
                    clickable
                    :active='selectedFolderId === folder.id'
                    active-class='edit-hub-folder-active'
                    class='rounded-borders q-mb-xs'
                    @click='selectedFolderId = folder.id'
                >
                    <q-item-section avatar style='min-width: 26px; padding-right: 6px;'>
                        <q-icon name='mdi-folder' size='18px' color='primary' />
                    </q-item-section>
                    <q-item-section class='text-caption text-white ellipsis'>{{ folder.name }}</q-item-section>
                    <q-item-section side>
                        <div class='row items-center no-wrap' style='gap: 2px;'>
                            <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='grey-6' @click.stop='renameProjectFolder(folder)' />
                            <q-btn dense flat round size='xs' icon='mdi-close' color='grey-6' @click.stop='deleteProjectFolder(folder)' />
                        </div>
                    </q-item-section>
                </q-item>
            </q-list>
        </div>

        <!-- Main Projects Area -->
        <div class='col column no-wrap q-pa-md' style='min-width: 0;'>
            <div class='row items-center justify-between q-mb-md' style='gap: 12px;'>
                <div class='row items-center' style='gap: 8px;'>
                    <q-icon name='mdi-folder-music-outline' color='primary' size='24px' />
                    <span class='text-h6 text-white text-weight-bold'>{{ t('edit.projectsTitle') }}</span>
                </div>
                <div class='row items-center no-wrap dj-pill-group' style='gap: 6px; padding: 4px 8px;'>
                    <q-input
                        v-model='newProjectName'
                        dense
                        filled
                        :label='t("edit.projectName")'
                        style='width: 220px;'
                        @keyup.enter='createProject'
                    />
                    <q-btn
                        unelevated
                        no-caps
                        color='primary'
                        text-color='black'
                        icon='mdi-plus'
                        :label='t("common.create")'
                        class='text-weight-bold'
                        :disable='!newProjectName.trim()'
                        @click='createProject'
                    />
                    <q-separator vertical dark class='q-mx-xs' />
                    <q-btn
                        dense
                        flat
                        round
                        size='sm'
                        icon='mdi-view-grid-outline'
                        :color='projectsViewMode === "grid" ? "primary" : "grey-5"'
                        @click='setProjectsViewMode("grid")'
                    >
                        <q-tooltip>{{ t('edit.gridView') }}</q-tooltip>
                    </q-btn>
                    <q-btn
                        dense
                        flat
                        round
                        size='sm'
                        icon='mdi-view-list'
                        :color='projectsViewMode === "list" ? "primary" : "grey-5"'
                        @click='setProjectsViewMode("list")'
                    >
                        <q-tooltip>{{ t('edit.listView') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>

            <div v-if='filteredHubProjects.length === 0' class='col column items-center justify-center text-grey-6'>
                <q-icon name='mdi-music-box-multiple-outline' size='48px' class='q-mb-sm' />
                <div class='text-body2'>{{ t('edit.noProjects') }}</div>
            </div>

            <div v-else class='col scroll'>
                <!-- Grid View -->
                <div v-if='projectsViewMode === "grid"' class='edit-hub-grid'>
                    <div
                        v-for='proj in filteredHubProjects'
                        :key='proj.id'
                        class='edit-hub-card column justify-between'
                        @click='openProjectById(proj.id)'
                    >
                        <div class='row items-start justify-between no-wrap'>
                            <div class='row items-center no-wrap ellipsis' style='gap: 8px; min-width: 0;'>
                                <q-icon name='mdi-waveform' color='primary' size='22px' />
                                <div class='column no-wrap ellipsis'>
                                    <span class='text-subtitle2 text-white text-weight-bold ellipsis'>{{ proj.name }}</span>
                                    <span class='text-caption text-grey-5'>
                                        {{ proj.trackCount }} {{ t('edit.tracksLabel').toLowerCase() }} · {{ proj.clipCount }} {{ t('edit.clipsLabel').toLowerCase() }}
                                    </span>
                                </div>
                            </div>
                        </div>
                        <div class='row items-center justify-between q-mt-sm'>
                            <div class='column no-wrap ellipsis' style='min-width: 0;'>
                                <span class='text-caption text-grey-5 ellipsis' style='font-size: 11px;'>
                                    {{ getProjectFolderName(proj.id) || t('edit.noFolder') }}
                                </span>
                                <span class='text-caption text-grey-6 monospace' style='font-size: 10px;'>
                                    {{ fmtProjectDate(proj.updatedAt) }}
                                </span>
                            </div>
                            <div class='row items-center no-wrap' style='gap: 2px;' @click.stop>
                                <q-btn dense flat round size='xs' icon='mdi-folder-move-outline' color='grey-4'>
                                    <q-tooltip>{{ t('edit.moveToFolder') }}</q-tooltip>
                                    <q-menu dark>
                                        <q-list dense style='min-width: 150px; background: #181a1f;'>
                                            <q-item clickable v-close-popup @click='moveProjectToFolder(proj.id, "none")'>
                                                <q-item-section class='text-caption'>{{ t('edit.noFolder') }}</q-item-section>
                                            </q-item>
                                            <q-item v-for='f in projectFolders' :key='f.id' clickable v-close-popup @click='moveProjectToFolder(proj.id, f.id)'>
                                                <q-item-section class='text-caption'>{{ f.name }}</q-item-section>
                                            </q-item>
                                        </q-list>
                                    </q-menu>
                                </q-btn>
                                <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='grey-4' @click='renameProject(proj)' />
                                <q-btn dense flat round size='xs' icon='mdi-delete-outline' color='red-4' @click='deleteProject(proj)' />
                            </div>
                        </div>
                    </div>
                </div>

                <!-- List View -->
                <div v-else class='column no-wrap' style='gap: 4px;'>
                    <div
                        v-for='proj in filteredHubProjects'
                        :key='proj.id'
                        class='edit-hub-list-row row items-center justify-between no-wrap'
                        @click='openProjectById(proj.id)'
                    >
                        <div class='row items-center no-wrap ellipsis' style='gap: 10px; min-width: 0; flex: 1;'>
                            <q-icon name='mdi-waveform' color='primary' size='18px' />
                            <span class='text-body2 text-white text-weight-medium ellipsis' style='min-width: 160px; max-width: 280px;'>
                                {{ proj.name }}
                            </span>
                            <span class='text-caption text-grey-5' style='min-width: 110px;'>
                                {{ getProjectFolderName(proj.id) || t('edit.noFolder') }}
                            </span>
                            <span class='text-caption text-grey-5' style='min-width: 120px;'>
                                {{ proj.trackCount }} {{ t('edit.tracksLabel').toLowerCase() }} · {{ proj.clipCount }} {{ t('edit.clipsLabel').toLowerCase() }}
                            </span>
                            <span class='text-caption text-grey-5 monospace'>
                                {{ fmtProjectDate(proj.updatedAt) }}
                            </span>
                        </div>
                        <div class='row items-center no-wrap' style='gap: 4px;' @click.stop>
                            <q-btn dense flat round size='xs' icon='mdi-folder-move-outline' color='grey-4'>
                                <q-tooltip>{{ t('edit.moveToFolder') }}</q-tooltip>
                                <q-menu dark>
                                    <q-list dense style='min-width: 150px; background: #181a1f;'>
                                        <q-item clickable v-close-popup @click='moveProjectToFolder(proj.id, "none")'>
                                            <q-item-section class='text-caption'>{{ t('edit.noFolder') }}</q-item-section>
                                        </q-item>
                                        <q-item v-for='f in projectFolders' :key='f.id' clickable v-close-popup @click='moveProjectToFolder(proj.id, f.id)'>
                                            <q-item-section class='text-caption'>{{ f.name }}</q-item-section>
                                        </q-item>
                                    </q-list>
                                </q-menu>
                            </q-btn>
                            <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='grey-4' @click='renameProject(proj)' />
                            <q-btn dense flat round size='xs' icon='mdi-delete-outline' color='red-4' @click='deleteProject(proj)' />
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </div>

    <template v-else>
    <!-- Pro-DJ style top transport, edit & grid bar -->
    <div class='edit-toolbar row items-center no-wrap q-px-md q-py-xs' style='gap: 8px; overflow-x: auto;'>
        <!-- Project & Tracks Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: 2px; padding: 2px 6px;'>
            <q-btn
                dense
                flat
                no-caps
                size='sm'
                color='grey-3'
                icon='mdi-folder-music-outline'
                :label='currentProjectName || t("edit.projects")'
                @click='closeProjectToHub'
            >
                <q-tooltip>{{ t('edit.backToProjects') }}</q-tooltip>
            </q-btn>
            <q-btn
                v-if='currentProjectId'
                dense
                round
                flat
                size='xs'
                :color='savingProject ? "amber-5" : "grey-4"'
                icon='mdi-content-save-outline'
                @click='saveCurrentProject'
            >
                <q-tooltip>{{ savingProject ? t("edit.saving") : t("edit.saveProject") }}</q-tooltip>
            </q-btn>
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-plus' :label='t("edit.addTrack")' @click='addTrack' />
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-folder-open-outline' :label='t("edit.addClip")' :disable='pickingFile' @click='pickFileForTrack(activeTrackId)' />
        </div>

        <!-- Transport & Time Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: 4px; padding: 2px 6px;'>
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
            <q-btn dense round flat size='xs' color='grey-4' icon='mdi-stop' :disable='allClips.length === 0' @click='stopPlayback'>
                <q-tooltip>{{ t('common.stop') }}</q-tooltip>
            </q-btn>
            <q-btn
                dense
                round
                flat
                size='xs'
                :color='loop ? "primary" : "grey-6"'
                icon='mdi-repeat'
                :disable='allClips.length === 0'
                @click='loop = !loop; draw()'
            >
                <q-tooltip>{{ t('edit.loop') }}</q-tooltip>
            </q-btn>
            <div class='edit-lcd monospace q-px-sm q-py-xs'>
                <span class='text-white'>{{ fmtTime(playheadSec) }}</span>
                <span class='text-grey-6'> / {{ fmtTime(arrangementEndSec) }}</span>
                <span class='text-grey-3 q-ml-sm'>{{ fmtBarBeat(playheadSec) }}</span>
            </div>
        </div>

        <!-- History & Clip Edit Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: 2px; padding: 2px 6px;'>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-undo' :disable='undoStack.length === 0' @click='undo'>
                <q-tooltip>{{ t('edit.undo') }}</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-redo' :disable='redoStack.length === 0' @click='redo'>
                <q-tooltip>{{ t('edit.redo') }}</q-tooltip>
            </q-btn>
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-select-all' :label='t("edit.selectAll")' :disable='allClips.length === 0' @click='selectAllClips'>
                <q-tooltip>{{ t('edit.selectAll') }} (Cmd/Ctrl+A)</q-tooltip>
            </q-btn>
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-content-copy' :label='t("edit.copy")' :disable='!canCopyOrCut' @click='copySelection'>
                <q-tooltip>{{ t('edit.copy') }} (Cmd/Ctrl+C)</q-tooltip>
            </q-btn>
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-content-cut' :label='t("edit.cut")' :disable='!canCopyOrCut' @click='cutSelection'>
                <q-tooltip>{{ t('edit.cut') }} (Cmd/Ctrl+X)</q-tooltip>
            </q-btn>
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-content-paste' :label='t("edit.paste")' :disable='clipboardClips.length === 0' @click='pasteClipboard'>
                <q-tooltip>{{ t('edit.paste') }} (Cmd/Ctrl+V)</q-tooltip>
            </q-btn>
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-arrow-split-vertical' :label='t("edit.split")' :disable='!canSplit' @click='splitAtPlayheadOrSelection'>
                <q-tooltip>{{ t('edit.split') }} (Cmd/Ctrl+E)</q-tooltip>
            </q-btn>
            <q-btn dense flat no-caps size='sm' color='grey-3' icon='mdi-content-duplicate' :label='t("edit.dup")' :disable='!selectedClip' @click='duplicateSelectedClip'>
                <q-tooltip>{{ t('edit.dup') }} (Cmd/Ctrl+D)</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='red-4' icon='mdi-delete-outline' :disable='!canCopyOrCut' @click='deleteSelectionOrClip'>
                <q-tooltip>{{ t('common.delete') }} (Del)</q-tooltip>
            </q-btn>
        </div>

        <q-space />

        <!-- Tempo / Grid Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: 4px; padding: 2px 6px;'>
            <q-input
                v-model.number='bpm'
                type='number'
                :min='20'
                :max='300'
                dense
                filled
                suffix='BPM'
                style='width: 96px;'
                @update:model-value='draw'
                @change='draw'
            />
            <q-btn
                dense
                round
                flat
                size='xs'
                :color='metronome ? "primary" : "grey-6"'
                icon='mdi-metronome'
                @click='metronome = !metronome'
            >
                <q-tooltip>{{ t('edit.metronome') }}</q-tooltip>
            </q-btn>
            <q-btn
                dense
                flat
                no-caps
                size='sm'
                :color='snapToGrid ? "grey-2" : "grey-6"'
                icon='mdi-grid'
                :label='t("edit.snap")'
                @click='snapToGrid = !snapToGrid'
            />
            <q-select
                v-model='gridDiv'
                dense
                filled
                emit-value
                map-options
                :options='GRID_OPTIONS'
                style='width: 80px;'
                @update:model-value='draw'
            />
        </div>

        <!-- Zoom & Export Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: 2px; padding: 2px 6px;'>
            <q-btn dense round flat size='xs' icon='mdi-magnify-minus-outline' color='grey-4' @click='zoomOut' />
            <q-btn dense flat no-caps size='sm' color='grey-4' :label='t("edit.fit")' @click='zoomFit' />
            <q-btn dense round flat size='xs' icon='mdi-magnify-plus-outline' color='grey-4' @click='zoomIn' />
            <q-btn
                dense
                flat
                no-caps
                size='sm'
                color='grey-2'
                icon='mdi-export'
                :label='t("edit.export")'
                :loading='exporting'
                :disable='allClips.length === 0'
                @click='exportDialog = true'
            />
        </div>
    </div>

    <!-- Main Arrangement View (Tracks + Multi-Track Timeline) -->
    <div class='edit-arrangement col row no-wrap'>
        <!-- Track Headers Column -->
        <div class='edit-track-headers column no-wrap'>
            <div class='edit-ruler-corner row items-center justify-between q-px-sm'>
                <span class='text-caption text-bold text-grey-5'>TRACKS ({{ tracks.length }})</span>
                <q-spinner v-if='decodingCount > 0' color='primary' size='14px' />
            </div>
            <div class='col scroll' ref='trackScrollRef' @scroll='onTrackScroll'>
                <div
                    v-for='(tr, ti) in tracks'
                    :key='tr.id'
                    class='edit-track-header column justify-between q-pa-xs'
                    :class='{ "edit-track-active": tr.id === activeTrackId }'
                    @click='activeTrackId = tr.id'
                >
                    <div class='row items-center justify-between no-wrap'>
                        <div class='row items-center no-wrap ellipsis'>
                            <div class='edit-track-color' :style='{ background: getTrackVerticalColor(tr) }'></div>
                            <span
                                class='text-caption text-bold text-white ellipsis q-ml-xs cursor-pointer'
                                @dblclick.stop='renameTrack(tr)'
                            >
                                {{ tr.name }}
                                <q-tooltip>Double-click to rename</q-tooltip>
                            </span>
                            <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='grey-6' class='q-ml-xs' @click.stop='renameTrack(tr)' />
                        </div>
                        <div class='row items-center no-wrap'>
                            <q-btn
                                dense
                                :flat='!tr.muted'
                                :unelevated='tr.muted'
                                round
                                size='xs'
                                :color='tr.muted ? "grey-3" : "grey-6"'
                                :text-color='tr.muted ? "black" : undefined'
                                label='M'
                                @click.stop='toggleMute(tr)'
                            >
                                <q-tooltip>Mute</q-tooltip>
                            </q-btn>
                            <q-btn
                                dense
                                :flat='!tr.solo'
                                :unelevated='tr.solo'
                                round
                                size='xs'
                                :color='tr.solo ? "grey-3" : "grey-6"'
                                :text-color='tr.solo ? "black" : undefined'
                                label='S'
                                @click.stop='toggleSolo(tr)'
                            >
                                <q-tooltip>Solo</q-tooltip>
                            </q-btn>
                            <q-btn
                                v-if='tracks.length > 1'
                                dense
                                flat
                                round
                                size='xs'
                                icon='mdi-close'
                                color='grey-6'
                                @click.stop='removeTrack(ti)'
                            />
                        </div>
                    </div>

                    <div class='row items-center q-gutter-xs q-px-xs'>
                        <span class='text-caption text-grey-5' style='font-size: 10px;'>Vol</span>
                        <q-slider
                            v-model='tr.volumeDb'
                            :min='-24'
                            :max='6'
                            :step='0.5'
                            dense
                            color='grey-4'
                            class='col'
                            @update:model-value='updateLiveTrackMix(); draw()'
                            @dblclick.stop='tr.volumeDb = 0; updateLiveTrackMix(); draw()'
                        />
                        <span class='monospace text-grey-4' style='font-size: 10px; width: 38px; text-align: right;'>
                            {{ tr.volumeDb >= 0 ? '+' : '' }}{{ tr.volumeDb.toFixed(0) }}dB
                        </span>
                    </div>

                    <div class='row items-center q-gutter-xs q-px-xs'>
                        <span class='text-caption text-grey-5' style='font-size: 10px;'>Pan</span>
                        <q-slider
                            v-model='tr.pan'
                            :min='-1'
                            :max='1'
                            :step='0.05'
                            dense
                            color='grey-4'
                            class='col'
                            @update:model-value='updateLiveTrackMix()'
                            @dblclick.stop='tr.pan = 0; updateLiveTrackMix()'
                        />
                        <span class='monospace text-grey-4' style='font-size: 10px; width: 38px; text-align: right;'>
                            {{ Math.abs(tr.pan) < 0.05 ? 'C' : (tr.pan < 0 ? `${Math.round(-tr.pan * 100)}L` : `${Math.round(tr.pan * 100)}R`) }}
                        </span>
                    </div>
                </div>
            </div>
        </div>

        <!-- Timeline Canvas Area + Vertical & Horizontal Scrollbars -->
        <div class='col column no-wrap'>
            <div class='col row no-wrap' style='min-height: 0;'>
                <div class='col relative-position' ref='canvasWrap'>
                    <canvas
                        ref='canvasRef'
                        class='edit-canvas'
                        @mousedown='onCanvasMouseDown'
                        @contextmenu.prevent
                        @wheel.prevent='onCanvasWheel'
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

    <!-- Bottom Pro-DJ Style Clip Inspector & Clip FX Rack (Fixed Height) -->
    <div class='edit-inspector column no-wrap'>
        <div class='edit-clip-row row items-center no-wrap' :style='{ visibility: selectedClip && selectedClipIds.length <= 1 ? "visible" : "hidden" }'>
            <!-- Identity Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 6px; padding: 3px 8px;'>
                <div class='edit-panel-label text-grey-4' style='margin-right: 2px;'>CLIP</div>
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    :disable='!selectedClip'
                    @click.stop
                >
                    <div class='edit-clip-color-dot' :style='{ background: selectedClip ? (selectedClip.color || tracks.find(t => t.id === selectedClip!.trackId)?.color || "#ff9d00") : "#666" }'></div>
                    <q-menu class='bg-darker q-pa-xs' style='border: 1px solid rgba(255,255,255,0.12);'>
                        <div class='row q-gutter-xs items-center' style='max-width: 170px;'>
                            <div
                                v-for='col in CLIP_COLORS'
                                :key='col'
                                class='edit-color-swatch cursor-pointer'
                                :style='{ background: col, outline: selectedClip?.color === col ? "2px solid #fff" : "none" }'
                                v-close-popup
                                @click='setSelectedClipColor(col)'
                            />
                            <q-btn
                                dense
                                flat
                                round
                                size='xs'
                                icon='mdi-restore'
                                color='grey-4'
                                v-close-popup
                                @click='setSelectedClipColor(undefined)'
                            >
                                <q-tooltip>Track color</q-tooltip>
                            </q-btn>
                        </div>
                    </q-menu>
                </q-btn>
                <span class='text-caption text-weight-medium text-white ellipsis' style='width: 120px;'>
                    {{ clipModel.name }}
                </span>
            </div>

            <!-- Timing & Trim Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 4px; padding: 2px 6px;'>
                <q-input v-model.number='clipModel.timelineStart' type='number' step='0.1' min='0' dense filled :label='t("edit.pos")' :disable='!selectedClip' style='width: 70px;' @update:model-value='draw' />
                <q-input v-model.number='clipModel.trimStart' type='number' step='0.05' min='0' dense filled :label='t("edit.in")' :disable='!selectedClip' style='width: 68px;' @update:model-value='clampSelectedClip(); draw()' />
                <q-input v-model.number='clipModel.trimEnd' type='number' step='0.05' min='0.05' dense filled :label='t("edit.out")' :disable='!selectedClip' style='width: 68px;' @update:model-value='clampSelectedClip(); draw()' />
                <q-input v-model.number='clipModel.fadeIn' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeIn")' :disable='!selectedClip' style='width: 66px;' @update:model-value='clampSelectedClip(); draw()' />
                <q-input v-model.number='clipModel.fadeOut' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeOut")' :disable='!selectedClip' style='width: 66px;' @update:model-value='clampSelectedClip(); draw()' />
            </div>

            <!-- Gain Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='padding: 2px 8px;'>
                <div class='column no-wrap' style='width: 96px;'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>{{ t('edit.gain') }}</span>
                        <span class='monospace text-grey-2'>{{ clipModel.gainDb >= 0 ? '+' : '' }}{{ clipModel.gainDb.toFixed(1) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.gainDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @update:model-value='draw' @dblclick.stop='if (selectedClip) { clipModel.gainDb = 0; draw(); }' />
                </div>
            </div>

            <!-- Tempo / BPM & Keep Pitch Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 4px; padding: 2px 6px;'>
                <q-input
                    v-model.number='clipModel.clipBpm'
                    type='number'
                    step='0.5'
                    min='30'
                    max='300'
                    dense
                    filled
                    :label='t("edit.clipBpm")'
                    :disable='!selectedClip'
                    style='width: 78px;'
                    @update:model-value='onClipBpmChange'
                />
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    :icon='clipModel.preservePitch ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"'
                    :color='clipModel.preservePitch ? "primary" : "grey-5"'
                    :disable='!selectedClip'
                    @click='if (selectedClip) { clipModel.preservePitch = !clipModel.preservePitch; restartIfPlaying(); }'
                >
                    <q-tooltip>{{ t('edit.keepPitch') }} — {{ t('edit.keepPitchTip') }}</q-tooltip>
                </q-btn>
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    icon='mdi-restore'
                    color='grey-4'
                    :disable='!selectedClip || Math.abs(clipModel.clipBpm - clipModel.origBpm) < 0.05'
                    @click='selectedClip && resetClipBpm(selectedClip)'
                >
                    <q-tooltip>{{ t('edit.resetBpmTip', { bpm: clipModel.origBpm }) }}</q-tooltip>
                </q-btn>
            </div>

            <!-- Key Transpose & Camelot Wheel Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 2px; padding: 2px 6px;'>
                <div class='column items-center cursor-pointer' style='width: 72px;' :title='t("edit.clickToChangeKey")'>
                    <div class='text-grey-6' style='font-size: 9px; line-height: 10px;'>KEY</div>
                    <div class='text-caption text-bold monospace ellipsis' style='line-height: 16px; max-width: 72px; white-space: nowrap;' :style='clipCurrentCamelot(clipModel) ? keyColor(clipCurrentCamelot(clipModel)) : { color: "#ffffff" }'>
                        {{ transposedKeyLabel(clipModel) }}
                    </div>
                    <CamelotWheelMenu
                        v-if='selectedClip'
                        :current-key='clipCurrentCamelot(clipModel)'
                        :can-reset='(clipModel.pitchSemitones || 0) !== 0'
                        @select='k => selectedClip && selectClipCamelotKey(selectedClip, k)'
                        @reset='selectedClip && resetClipPitch(selectedClip)'
                    />
                </div>
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    icon='mdi-minus'
                    color='grey-4'
                    :disable='!selectedClip || (clipModel.pitchSemitones || 0) <= -12'
                    @click='selectedClip && shiftClipPitch(selectedClip, -1)'
                />
                <span class='text-caption monospace text-grey-4' style='width: 34px; text-align: center; font-variant-numeric: tabular-nums;'>
                    {{ (clipModel.pitchSemitones || 0) > 0 ? `+${clipModel.pitchSemitones}` : (clipModel.pitchSemitones || 0) }}st
                </span>
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    icon='mdi-plus'
                    color='grey-4'
                    :disable='!selectedClip || (clipModel.pitchSemitones || 0) >= 12'
                    @click='selectedClip && shiftClipPitch(selectedClip, 1)'
                />
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    icon='mdi-restore'
                    color='grey-4'
                    :disable='!selectedClip || (clipModel.pitchSemitones || 0) === 0'
                    @click='selectedClip && resetClipPitch(selectedClip)'
                />
            </div>
        </div>

        <!-- Always-visible Per-Clip Effects Rack (Pro-DJ Pill Layout) -->
        <div class='edit-fx-rack row items-center no-wrap' :style='{ visibility: selectedClip ? "visible" : "hidden" }'>
            <!-- Dynamics Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 8px; padding: 3px 8px;'>
                <div class='edit-panel-label text-grey-4' style='margin-right: 0;'>FX</div>
                <div class='row items-center no-wrap cursor-pointer' style='gap: 3px;' @click='if (selectedClip) { clipModel.normalize = !clipModel.normalize; onFxUpdate("normalize"); }'>
                    <q-icon :name='clipModel.normalize ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"' size='16px' :color='clipModel.normalize ? "primary" : "grey-5"' />
                    <span class='text-caption text-grey-3' style='font-size: 11px;'>Loudness</span>
                </div>
                <q-input
                    :model-value='clipModel.loudnessLufs ?? -14'
                    type='number'
                    step='0.5'
                    min='-30'
                    max='-5'
                    dense
                    filled
                    suffix='LUFS'
                    :disable='!selectedClip'
                    style='width: 112px;'
                    @update:model-value='v => { clipModel.loudnessLufs = Number(v); onFxUpdate("loudnessLufs"); }'
                />
                <div class='row items-center no-wrap cursor-pointer' style='gap: 3px;' @click='if (selectedClip) { clipModel.comp = !clipModel.comp; onFxUpdate("comp"); }'>
                    <q-icon :name='clipModel.comp ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"' size='16px' :color='clipModel.comp ? "primary" : "grey-5"' />
                    <span class='text-caption text-grey-3' style='font-size: 11px;'>Comp</span>
                </div>
            </div>

            <!-- Filter Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 12px; padding: 2px 10px;'>
                <div class='edit-fx-knob'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>HPF</span>
                        <span class='monospace text-grey-2'>{{ clipModel.hpfHz <= 25 ? 'Off' : `${Math.round(clipModel.hpfHz)}Hz` }}</span>
                    </div>
                    <q-slider v-model='clipModel.hpfHz' :min='20' :max='1500' :step='10' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("hpfHz")' @dblclick.stop='resetClipFxField("hpfHz", 20)' />
                </div>

                <div class='edit-fx-knob'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>LPF</span>
                        <span class='monospace text-grey-2'>{{ clipModel.lpfHz >= 19500 ? 'Off' : `${(clipModel.lpfHz / 1000).toFixed(1)}k` }}</span>
                    </div>
                    <q-slider v-model='clipModel.lpfHz' :min='400' :max='20000' :step='100' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("lpfHz")' @dblclick.stop='resetClipFxField("lpfHz", 20000)' />
                </div>
            </div>

            <!-- 3-Band EQ Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 12px; padding: 2px 10px;'>
                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>Low</span>
                        <span class='monospace text-grey-2'>{{ clipModel.eqLowDb >= 0 ? '+' : '' }}{{ clipModel.eqLowDb.toFixed(0) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.eqLowDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqLowDb")' @dblclick.stop='resetClipFxField("eqLowDb", 0)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>Mid</span>
                        <span class='monospace text-grey-2'>{{ clipModel.eqMidDb >= 0 ? '+' : '' }}{{ clipModel.eqMidDb.toFixed(0) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.eqMidDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqMidDb")' @dblclick.stop='resetClipFxField("eqMidDb", 0)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>High</span>
                        <span class='monospace text-grey-2'>{{ clipModel.eqHighDb >= 0 ? '+' : '' }}{{ clipModel.eqHighDb.toFixed(0) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.eqHighDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqHighDb")' @dblclick.stop='resetClipFxField("eqHighDb", 0)' />
                </div>
            </div>

            <!-- Delay & Reverb Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: 12px; padding: 2px 10px;'>
                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>Delay</span>
                        <span class='monospace text-grey-2'>{{ Math.round(clipModel.delayMix * 100) }}%</span>
                    </div>
                    <q-slider v-model='clipModel.delayMix' :min='0' :max='0.8' :step='0.05' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("delayMix")' @dblclick.stop='resetClipFxField("delayMix", 0)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>Time</span>
                        <span class='monospace text-grey-2'>{{ Math.round(clipModel.delayMs) }}ms</span>
                    </div>
                    <q-slider v-model='clipModel.delayMs' :min='80' :max='750' :step='10' dense color='grey-4' :disable='!selectedClip || clipModel.delayMix <= 0.02' @change='onFxUpdate("delayMs")' @dblclick.stop='resetClipFxField("delayMs", 250)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: 10px; line-height: 11px;'>
                        <span>Reverb</span>
                        <span class='monospace text-grey-2'>{{ Math.round(clipModel.reverbMix * 100) }}%</span>
                    </div>
                    <q-slider v-model='clipModel.reverbMix' :min='0' :max='0.75' :step='0.05' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("reverbMix")' @dblclick.stop='resetClipFxField("reverbMix", 0)' />
                </div>

                <q-btn dense flat round size='xs' color='grey-4' icon='mdi-restore' :disable='!selectedClip' @click='selectedClip && resetSelectedClipsFx()'>
                    <q-tooltip>{{ t('common.reset') }}</q-tooltip>
                </q-btn>
            </div>
        </div>
    </div>

    </template>

    <!-- Export Mixdown Modal -->
    <q-dialog v-model='exportDialog'>
        <q-card class='bg-dark text-white' style='min-width: 360px;'>
            <q-card-section class='row items-center justify-between q-pb-sm'>
                <div class='text-subtitle1 text-weight-bold'>{{ t('edit.exportMixdown') }}</div>
                <q-btn dense flat round icon='mdi-close' color='grey-5' v-close-popup />
            </q-card-section>
            <q-separator dark />
            <q-card-section class='column q-gutter-md'>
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
                <div class='text-caption text-grey-5'>
                    {{ t('edit.duration') }}: <span class='monospace text-white'>{{ fmtTime(arrangementEndSec) }}</span> ·
                    {{ t('edit.tracksLabel') }}: <span class='text-white'>{{ tracks.length }}</span> ·
                    {{ t('edit.clipsLabel') }}: <span class='text-white'>{{ allClips.length }}</span>
                </div>
            </q-card-section>
            <q-card-actions align='right' class='q-px-md q-pb-md'>
                <q-btn flat no-caps :label='t("common.cancel")' color='grey-5' v-close-popup />
                <q-btn
                    push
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
</div>
</template>

<script lang='ts' setup>
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { httpUrl } from '../scripts/utils';
import { useI18n } from '../scripts/i18n';
import { keyColor } from '../scripts/quicktag';
import { semitonesBetweenCamelot, transposeCamelot } from '../scripts/camelot';
import { detectBpmFromBuffer } from '../scripts/bpm';
import CamelotWheelMenu from '../components/CamelotWheelMenu.vue';

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();

const RULER_H = 34;
const TRACK_H = 96;
const TRACK_COLORS = ['#ff9d00', '#00d2ff', '#a855f7', '#4ade80', '#f472b6', '#facc15'];
const CLIP_COLORS = [...TRACK_COLORS, '#ef4444', '#3b82f6', '#14b8a6', '#e5e7eb', '#f97316', '#6366f1', '#84cc16'];

const GRID_OPTIONS = [
    { label: '1 Bar', value: 4 },
    { label: '1/2', value: 2 },
    { label: '1/4', value: 1 },
    { label: '1/8', value: 0.5 },
    { label: '1/16', value: 0.25 },
    { label: '1/32', value: 0.125 },
];

const EXPORT_FORMATS = [
    { label: 'WAV (16-bit)', value: 'wav' },
    { label: 'FLAC (Lossless)', value: 'flac' },
    { label: 'MP3 (320 kbps)', value: 'mp3_320' },
    { label: 'MP3 (VBR V0)', value: 'mp3_v0' },
    { label: 'AIFF (16-bit)', value: 'aiff' },
    { label: 'M4A (256 kbps)', value: 'm4a_256' },
];

interface DawClip {
    id: string;
    trackId: string;
    path: string;
    name: string;
    duration: number;
    timelineStart: number;
    trimStart: number;
    trimEnd: number;
    fadeIn: number;
    fadeOut: number;
    gainDb: number;
    normalize: boolean;
    loudnessLufs?: number;
    comp: boolean;
    hpfHz: number;
    lpfHz: number;
    eqLowDb: number;
    eqMidDb: number;
    eqHighDb: number;
    delayMix: number;
    delayMs: number;
    reverbMix: number;
    origBpm: number;
    clipBpm: number;
    preservePitch: boolean;
    origCamelot?: string;
    origKey?: string;
    pitchSemitones?: number;
    color?: string;
}

function defaultClipFx(baseBpm = 120) {
    return {
        normalize: false,
        loudnessLufs: -14,
        comp: false,
        hpfHz: 20,
        lpfHz: 20000,
        eqLowDb: 0,
        eqMidDb: 0,
        eqHighDb: 0,
        delayMix: 0,
        delayMs: 250,
        reverbMix: 0,
        origBpm: baseBpm,
        clipBpm: baseBpm,
        preservePitch: true,
        pitchSemitones: 0,
    };
}

function clipTempoRatio(c: DawClip): number {
    if (c.origBpm > 0 && c.clipBpm > 0) {
        return Math.max(0.25, Math.min(4.0, c.clipBpm / c.origBpm));
    }
    return 1;
}

function clipTimelineDuration(c: DawClip): number {
    return Math.max(0.05, (c.trimEnd - c.trimStart) / clipTempoRatio(c));
}

interface DawTrack {
    id: string;
    name: string;
    color: string;
    muted: boolean;
    solo: boolean;
    volumeDb: number;
    pan: number;
}

let nextId = 1;
const uid = (p: string) => `${p}-${Date.now().toString(36)}-${nextId++}`;

const tracks = ref<DawTrack[]>([
    { id: uid('tr'), name: 'Audio 1', color: TRACK_COLORS[0], muted: false, solo: false, volumeDb: 0, pan: 0 },
    { id: uid('tr'), name: 'Audio 2', color: TRACK_COLORS[1], muted: false, solo: false, volumeDb: 0, pan: 0 },
]);
const clips = ref<DawClip[]>([]);
const activeTrackId = ref<string>(tracks.value[0].id);
const selectedClipIds = ref<string[]>([]);
const selectedClipId = computed({
    get: () => selectedClipIds.value[0],
    set: (v: string | undefined) => {
        selectedClipIds.value = v ? [v] : [];
    },
});
const rangeSelection = ref<{ trackId: string; startSec: number; endSec: number } | undefined>(undefined);
const marqueeBox = ref<{ x0: number; y0: number; x1: number; y1: number } | undefined>(undefined);
const clipboardClips = ref<(Omit<DawClip, 'id' | 'trackId'> & { trackOffset?: number })[]>([]);
let pendingPickTrackId: string = tracks.value[0].id;

interface EditSnapshot {
    tracks: DawTrack[];
    clips: DawClip[];
    selectedClipIds: string[];
}
const undoStack = ref<EditSnapshot[]>([]);
const redoStack = ref<EditSnapshot[]>([]);

function cloneSnapshot(): EditSnapshot {
    return {
        tracks: tracks.value.map(t => ({ ...t })),
        clips: clips.value.map(c => ({ ...c })),
        selectedClipIds: [...selectedClipIds.value],
    };
}

function pushHistory(snap?: EditSnapshot) {
    undoStack.value.push(snap ?? cloneSnapshot());
    if (undoStack.value.length > 50) undoStack.value.shift();
    redoStack.value = [];
}

function applySnapshot(snap: EditSnapshot) {
    tracks.value = snap.tracks.map(t => ({ ...t }));
    clips.value = snap.clips.map(c => ({ ...c }));
    selectedClipIds.value = [...snap.selectedClipIds];
    rangeSelection.value = undefined;
    if (!tracks.value.some(t => t.id === activeTrackId.value) && tracks.value[0]) {
        activeTrackId.value = tracks.value[0].id;
    }
    if (playing.value) startPlayback();
    else draw();
}

function undo() {
    const prev = undoStack.value.pop();
    if (!prev) return;
    redoStack.value.push(cloneSnapshot());
    applySnapshot(prev);
}

function redo() {
    const next = redoStack.value.pop();
    if (!next) return;
    undoStack.value.push(cloneSnapshot());
    applySnapshot(next);
}

const bufferCache = new Map<string, AudioBuffer>();
let audioCtx: AudioContext | undefined;
let activeSources: AudioBufferSourceNode[] = [];
const trackMixNodes = new Map<string, { gain: GainNode; pan: StereoPannerNode }>();
let rafId: number | undefined;

const decodingCount = ref(0);
const pickingFile = ref(false);
const exporting = ref(false);
const playing = ref(false);
const loop = ref(false);
const metronome = ref(false);
const playheadSec = ref(0);
const markerSec = ref(0);
let playStartCtxTime = 0;
let playStartTimelineSec = 0;
let lastMetronomeBeat = -1;
let metroNodes: AudioNode[] = [];

const bpm = ref(120);
const snapToGrid = ref(true);
const gridDiv = ref(1);
const exportFormat = ref('wav');
const normalize = ref(false);
const exportDialog = ref(false);
const showFx = ref(true);

interface EditProjectSummary {
    id: string;
    name: string;
    copyAudio: boolean;
    createdAt: number;
    updatedAt: number;
    trackCount: number;
    clipCount: number;
}
const projectsList = ref<EditProjectSummary[]>([]);
const currentProjectId = ref<string | undefined>($1t.editProjectId.value);
const currentProjectName = ref('');
const currentProjectCopyAudio = ref(true);
let currentProjectCreatedAt = Date.now();
const savingProject = ref(false);
const newProjectName = ref('New Edit');
let pendingQuickTagPath: string | undefined;
let autoSaveTimer: number | undefined;
let suppressAutoSave = false;
const importWaiters = new Map<string, ((finalPath: string) => void)[]>();
const stretchCache = new Map<string, AudioBuffer>();
let reverbIr: AudioBuffer | undefined;
let fxNodes: AudioNode[] = [];

const viewStart = ref(0);
const viewEnd = ref(60);

const canvasRef = ref<HTMLCanvasElement | null>(null);
const canvasWrap = ref<HTMLDivElement | null>(null);
const hscrollTrack = ref<HTMLDivElement | null>(null);
const vscrollTrack = ref<HTMLDivElement | null>(null);
const trackScrollRef = ref<HTMLDivElement | null>(null);
const scrollY = ref(0);

const timelineTotalSec = computed(() => Math.max(60, arrangementEndSec.value * 1.15, viewEnd.value));
const hscrollThumbStyle = computed(() => {
    const total = Math.max(1, timelineTotalSec.value);
    const leftPct = Math.max(0, Math.min(100, (viewStart.value / total) * 100));
    const widthPct = Math.max(4, Math.min(100 - leftPct, ((viewEnd.value - viewStart.value) / total) * 100));
    return {
        left: `${leftPct}%`,
        width: `${widthPct}%`,
    };
});

function onHScrollMouseDown(e: MouseEvent) {
    const track = hscrollTrack.value;
    if (!track) return;
    const rect = track.getBoundingClientRect();
    const span = viewEnd.value - viewStart.value;
    const total = timelineTotalSec.value;

    const updateFromClientX = (clientX: number) => {
        const frac = Math.max(0, Math.min(1, (clientX - rect.left) / Math.max(1, rect.width)));
        const maxStart = Math.max(0, total - span);
        const nextStart = Math.max(0, Math.min(maxStart, frac * total - span / 2));
        viewStart.value = nextStart;
        viewEnd.value = nextStart + span;
        draw();
    };

    updateFromClientX(e.clientX);
    const onMove = (ev: MouseEvent) => updateFromClientX(ev.clientX);
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const totalTracksPx = computed(() => tracks.value.length * TRACK_H);
const vscrollThumbStyle = computed(() => {
    const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
    const total = Math.max(viewH, totalTracksPx.value);
    const topPct = Math.max(0, Math.min(100, (scrollY.value / total) * 100));
    const heightPct = Math.max(8, Math.min(100 - topPct, (viewH / total) * 100));
    return {
        top: `${topPct}%`,
        height: `${heightPct}%`,
    };
});

function setScrollY(next: number) {
    const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
    const maxY = Math.max(0, totalTracksPx.value - viewH);
    const clamped = Math.max(0, Math.min(maxY, next));
    scrollY.value = clamped;
    if (trackScrollRef.value && Math.abs(trackScrollRef.value.scrollTop - clamped) > 1) {
        trackScrollRef.value.scrollTop = clamped;
    }
    draw();
}

function onTrackScroll() {
    if (!trackScrollRef.value) return;
    scrollY.value = trackScrollRef.value.scrollTop;
    draw();
}

function onVScrollMouseDown(e: MouseEvent) {
    const track = vscrollTrack.value;
    if (!track) return;
    const rect = track.getBoundingClientRect();
    const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
    const total = Math.max(viewH, totalTracksPx.value);

    const updateFromClientY = (clientY: number) => {
        const frac = Math.max(0, Math.min(1, (clientY - rect.top) / Math.max(1, rect.height)));
        setScrollY(frac * total - viewH / 2);
    };

    updateFromClientY(e.clientY);
    const onMove = (ev: MouseEvent) => updateFromClientY(ev.clientY);
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const allClips = computed(() => clips.value);
const selectedClip = computed(() => clips.value.find(c => c.id === selectedClipId.value));
const emptyClipPlaceholder = ref<DawClip>({
    id: '',
    trackId: '',
    path: '',
    name: 'No clip selected',
    duration: 0,
    timelineStart: 0,
    trimStart: 0,
    trimEnd: 0,
    fadeIn: 0,
    fadeOut: 0,
    gainDb: 0,
    ...defaultClipFx(),
});
const clipModel = computed(() => selectedClip.value ?? emptyClipPlaceholder.value);

const arrangementEndSec = computed(() => {
    let maxEnd = 0;
    for (const c of clips.value) {
        const end = c.timelineStart + clipTimelineDuration(c);
        if (end > maxEnd) maxEnd = end;
    }
    return maxEnd;
});

const hasRange = computed(() => !!rangeSelection.value && (rangeSelection.value.endSec - rangeSelection.value.startSec) > 0.02);
const canCopyOrCut = computed(() => hasRange.value || !!selectedClip.value);
const canSplit = computed(() => {
    if (hasRange.value) return true;
    const c = selectedClip.value;
    if (!c) return false;
    const end = c.timelineStart + clipTimelineDuration(c);
    return markerSec.value > c.timelineStart + 0.02 && markerSec.value < end - 0.02;
});

function fmtTime(sec: number) {
    if (!Number.isFinite(sec) || sec < 0) sec = 0;
    const m = Math.floor(sec / 60);
    const s = Math.floor(sec % 60);
    const ms = Math.floor((sec % 1) * 1000);
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(ms).padStart(3, '0')}`;
}

function addTrack() {
    pushHistory();
    const idx = tracks.value.length;
    const tr: DawTrack = {
        id: uid('tr'),
        name: `Audio ${idx + 1}`,
        color: TRACK_COLORS[idx % TRACK_COLORS.length],
        muted: false,
        solo: false,
        volumeDb: 0,
        pan: 0,
    };
    tracks.value.push(tr);
    activeTrackId.value = tr.id;
    setTimeout(() => {
        const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
        const needed = tracks.value.length * TRACK_H - viewH;
        if (needed > scrollY.value) setScrollY(needed);
        else draw();
    }, 0);
}

function removeTrack(idx: number) {
    if (tracks.value.length <= 1) return;
    pushHistory();
    const removed = tracks.value.splice(idx, 1)[0];
    clips.value = clips.value.filter(c => c.trackId !== removed.id);
    if (activeTrackId.value === removed.id) {
        activeTrackId.value = tracks.value[0].id;
    }
    setScrollY(scrollY.value);
}

function pickFileForTrack(trackId: string) {
    if (pickingFile.value) return;
    pickingFile.value = true;
    pendingPickTrackId = trackId;
    activeTrackId.value = trackId;
    $1t.send('editPickFile');
}

async function decodePath(path: string): Promise<AudioBuffer> {
    const cached = bufferCache.get(path);
    if (cached) return cached;
    if (!audioCtx) audioCtx = new AudioContext();
    const res = await fetch(`${httpUrl()}/audio?path=${encodeURIComponent(path)}`);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const arr = await res.arrayBuffer();
    const buf = await audioCtx.decodeAudioData(arr);
    bufferCache.set(path, buf);
    return buf;
}

function fmtBarBeat(sec: number) {
    const b = Number(bpm.value);
    if (!Number.isFinite(b) || b <= 0 || !Number.isFinite(sec) || sec < 0) return '1.1';
    const beat = (sec * b) / 60;
    const bar = Math.floor(beat / 4) + 1;
    const beatInBar = Math.floor(beat % 4) + 1;
    return `${bar}.${beatInBar}`;
}

const CAMELOT_MAJOR = ['8B', '3B', '10B', '5B', '12B', '7B', '2B', '9B', '4B', '11B', '6B', '1B'];
const CAMELOT_MINOR = ['5A', '12A', '7A', '2A', '9A', '4A', '11A', '6A', '1A', '8A', '3A', '10A'];
const CHROMATIC_MAJOR = ['C', 'C#', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'Ab', 'A', 'Bb', 'B'];
const CHROMATIC_MINOR = ['Cm', 'C#m', 'Dm', 'Ebm', 'Em', 'Fm', 'F#m', 'Gm', 'Abm', 'Am', 'Bbm', 'Bm'];

function transposeKeyStr(camelot?: string, standard?: string, semitones = 0): string {
    if (!camelot && !standard) return '...';
    const st = ((semitones % 12) + 12) % 12;
    if (camelot) {
        const majIdx = CAMELOT_MAJOR.indexOf(camelot);
        if (majIdx !== -1) {
            const ni = (majIdx + st) % 12;
            return `${CAMELOT_MAJOR[ni]} · ${CHROMATIC_MAJOR[ni]}`;
        }
        const minIdx = CAMELOT_MINOR.indexOf(camelot);
        if (minIdx !== -1) {
            const ni = (minIdx + st) % 12;
            return `${CAMELOT_MINOR[ni]} · ${CHROMATIC_MINOR[ni]}`;
        }
    }
    return camelot || standard || '-';
}

function transposedKeyLabel(c: DawClip): string {
    return transposeKeyStr(c.origCamelot, c.origKey, c.pitchSemitones || 0);
}

function clipCurrentCamelot(c: DawClip): string {
    const base = c.origCamelot || c.origKey;
    if (!base) return '';
    return transposeCamelot(base, c.pitchSemitones || 0);
}

function selectClipCamelotKey(c: DawClip, k: string) {
    pushHistory();
    if (c.origCamelot) {
        c.pitchSemitones = semitonesBetweenCamelot(c.origCamelot, k);
    } else {
        c.origCamelot = k;
        c.pitchSemitones = 0;
    }
    draw();
    restartIfPlaying();
}

function shiftClipPitch(c: DawClip, delta: number) {
    pushHistory();
    c.pitchSemitones = Math.max(-12, Math.min(12, (c.pitchSemitones || 0) + delta));
    draw();
    restartIfPlaying();
}

function resetClipPitch(c: DawClip) {
    pushHistory();
    c.pitchSemitones = 0;
    draw();
    restartIfPlaying();
}

async function addClipFromPath(trackId: string, path: string, atSec?: number) {
    decodingCount.value += 1;
    try {
        const resolvedPath = currentProjectId.value ? await importAudioForProject(path) : path;
        const buf = await decodePath(resolvedPath);
        const detectedBpm = detectBpmFromBuffer(buf);
        if (clips.value.length === 0) {
            bpm.value = detectedBpm;
        }
        const startAt = atSec ?? (() => {
            const onTrack = clips.value.filter(c => c.trackId === trackId);
            if (onTrack.length === 0) return 0;
            return Math.max(...onTrack.map(c => c.timelineStart + clipTimelineDuration(c)));
        })();

        const clip: DawClip = {
            id: uid('clip'),
            trackId,
            path: resolvedPath,
            name: resolvedPath.split(/[\\/]/).pop() ?? 'Clip',
            duration: buf.duration,
            timelineStart: Number(startAt.toFixed(3)),
            trimStart: 0,
            trimEnd: Number(buf.duration.toFixed(3)),
            fadeIn: 0,
            fadeOut: 0,
            gainDb: 0,
            ...defaultClipFx(detectedBpm),
        };
        pushHistory();
        clips.value.push(clip);
        selectedClipId.value = clip.id;
        $1t.send('editAnalyzeKey', { path: resolvedPath, clipId: clip.id });
        if (arrangementEndSec.value > viewEnd.value) {
            zoomFit();
        } else {
            draw();
        }
    } catch (e: any) {
        $q.notify({ message: `Failed loading clip: ${e?.message || e}`, color: 'negative', position: 'top-right' });
    } finally {
        decodingCount.value = Math.max(0, decodingCount.value - 1);
    }
}

function bringClipToFront(id: string) {
    const idx = clips.value.findIndex(c => c.id === id);
    if (idx !== -1 && idx < clips.value.length - 1) {
        const [item] = clips.value.splice(idx, 1);
        clips.value.push(item);
    }
}

function clampSelectedClip() {
    const c = selectedClip.value;
    if (!c) return;
    c.timelineStart = Math.max(0, Number(c.timelineStart) || 0);
    c.trimStart = Math.max(0, Math.min(Number(c.trimStart) || 0, c.duration - 0.05));
    c.trimEnd = Math.max(c.trimStart + 0.05, Math.min(Number(c.trimEnd) || c.duration, c.duration));
    const finalLen = clipTimelineDuration(c);
    c.fadeIn = Math.max(0, Math.min(Number(c.fadeIn) || 0, finalLen));
    c.fadeOut = Math.max(0, Math.min(Number(c.fadeOut) || 0, finalLen));
}

function splitAtTimeOnTrack(trackId: string, splitSec: number) {
    const newClips: DawClip[] = [];
    for (const c of clips.value) {
        if (c.trackId !== trackId) continue;
        const ratio = clipTempoRatio(c);
        const len = clipTimelineDuration(c);
        const cEnd = c.timelineStart + len;
        if (splitSec > c.timelineStart + 0.02 && splitSec < cEnd - 0.02) {
            const offset = (splitSec - c.timelineStart) * ratio;
            const cutPoint = c.trimStart + offset;
            const right: DawClip = {
                ...c,
                id: uid('clip'),
                timelineStart: Number(splitSec.toFixed(3)),
                trimStart: Number(cutPoint.toFixed(3)),
                fadeIn: 0,
            };
            c.trimEnd = Number(cutPoint.toFixed(3));
            c.fadeOut = Math.min(c.fadeOut, clipTimelineDuration(c));
            newClips.push(right);
        }
    }
    if (newClips.length > 0) clips.value.push(...newClips);
}

function splitAtPlayheadOrSelection() {
    if (hasRange.value && rangeSelection.value) {
        pushHistory();
        splitAtTimeOnTrack(rangeSelection.value.trackId, rangeSelection.value.startSec);
        splitAtTimeOnTrack(rangeSelection.value.trackId, rangeSelection.value.endSec);
        draw();
        return;
    }
    const c = selectedClip.value;
    if (!c || !canSplit.value) return;
    pushHistory();
    splitAtTimeOnTrack(c.trackId, markerSec.value);
    draw();
}

function copySelection() {
    if (hasRange.value && rangeSelection.value) {
        const { trackId, startSec, endSec } = rangeSelection.value;
        const copied: Omit<DawClip, 'id' | 'trackId'>[] = [];
        for (const c of clips.value) {
            if (c.trackId !== trackId) continue;
            const ratio = clipTempoRatio(c);
            const cStart = c.timelineStart;
            const cEnd = c.timelineStart + clipTimelineDuration(c);
            const ovStart = Math.max(startSec, cStart);
            const ovEnd = Math.min(endSec, cEnd);
            if (ovEnd - ovStart > 0.02) {
                const trimOffset = (ovStart - cStart) * ratio;
                const srcDur = (ovEnd - ovStart) * ratio;
                const dur = ovEnd - ovStart;
                copied.push({
                    path: c.path,
                    name: c.name,
                    duration: c.duration,
                    timelineStart: Number((ovStart - startSec).toFixed(3)),
                    trimStart: Number((c.trimStart + trimOffset).toFixed(3)),
                    trimEnd: Number((c.trimStart + trimOffset + srcDur).toFixed(3)),
                    fadeIn: ovStart === cStart ? Math.min(c.fadeIn, dur) : 0,
                    fadeOut: ovEnd === cEnd ? Math.min(c.fadeOut, dur) : 0,
                    gainDb: c.gainDb,
                    normalize: c.normalize,
                    comp: c.comp,
                    hpfHz: c.hpfHz,
                    lpfHz: c.lpfHz,
                    eqLowDb: c.eqLowDb,
                    eqMidDb: c.eqMidDb,
                    eqHighDb: c.eqHighDb,
                    delayMix: c.delayMix,
                    delayMs: c.delayMs,
                    reverbMix: c.reverbMix,
                    origBpm: c.origBpm,
                    clipBpm: c.clipBpm,
                    preservePitch: c.preservePitch,
                    origCamelot: c.origCamelot,
                    origKey: c.origKey,
                    pitchSemitones: c.pitchSemitones || 0,
                });
            }
        }
        if (copied.length > 0) {
            clipboardClips.value = copied;
            $q.notify({ message: 'Selection copied', color: 'primary', textColor: 'black', position: 'top-right', timeout: 1200 });
        }
        return;
    }
    const selClips = clips.value.filter(c => selectedClipIds.value.includes(c.id));
    if (selClips.length === 0) return;
    const minStart = Math.min(...selClips.map(c => c.timelineStart));
    const trackIndices = selClips.map(c => Math.max(0, tracks.value.findIndex(t => t.id === c.trackId)));
    const minTrackIdx = Math.min(...trackIndices);
    clipboardClips.value = selClips.map(c => {
        const ti = Math.max(0, tracks.value.findIndex(t => t.id === c.trackId));
        return {
            path: c.path,
            name: c.name,
            duration: c.duration,
            timelineStart: Number((c.timelineStart - minStart).toFixed(3)),
            trimStart: c.trimStart,
            trimEnd: c.trimEnd,
            fadeIn: c.fadeIn,
            fadeOut: c.fadeOut,
            gainDb: c.gainDb,
            normalize: c.normalize,
            comp: c.comp,
            hpfHz: c.hpfHz,
            lpfHz: c.lpfHz,
            eqLowDb: c.eqLowDb,
            eqMidDb: c.eqMidDb,
            eqHighDb: c.eqHighDb,
            delayMix: c.delayMix,
            delayMs: c.delayMs,
            reverbMix: c.reverbMix,
            origBpm: c.origBpm,
            clipBpm: c.clipBpm,
            preservePitch: c.preservePitch,
            origCamelot: c.origCamelot,
            origKey: c.origKey,
            pitchSemitones: c.pitchSemitones || 0,
            trackOffset: ti - minTrackIdx,
        };
    });
    $q.notify({ message: selClips.length > 1 ? `${selClips.length} clips copied` : 'Clip copied', color: 'primary', textColor: 'black', position: 'top-right', timeout: 1200 });
}

function cutSelection() {
    copySelection();
    deleteSelectionOrClip();
}

function pasteClipboard() {
    if (clipboardClips.value.length === 0) return;
    pushHistory();
    const baseTrackIdx = Math.max(0, tracks.value.findIndex(t => t.id === activeTrackId.value));
    const pasteAt = markerSec.value;
    const newIds: string[] = [];
    for (const item of clipboardClips.value) {
        const { trackOffset, ...rest } = item;
        const targetIdx = Math.min(tracks.value.length - 1, baseTrackIdx + (trackOffset ?? 0));
        const targetTrack = tracks.value[targetIdx]?.id ?? activeTrackId.value;
        const nc: DawClip = {
            ...rest,
            id: uid('clip'),
            trackId: targetTrack,
            timelineStart: Number((pasteAt + item.timelineStart).toFixed(3)),
        };
        clips.value.push(nc);
        newIds.push(nc.id);
    }
    if (newIds.length > 0) selectedClipIds.value = newIds;
    if (arrangementEndSec.value > viewEnd.value) zoomFit();
    else draw();
}

function deleteSelectionOrClip() {
    if (hasRange.value && rangeSelection.value) {
        pushHistory();
        const { trackId, startSec, endSec } = rangeSelection.value;
        splitAtTimeOnTrack(trackId, startSec);
        splitAtTimeOnTrack(trackId, endSec);
        clips.value = clips.value.filter(c => {
            if (c.trackId !== trackId) return true;
            const cEnd = c.timelineStart + clipTimelineDuration(c);
            return cEnd <= startSec + 0.01 || c.timelineStart >= endSec - 0.01;
        });
        rangeSelection.value = undefined;
        selectedClipIds.value = [];
        draw();
        return;
    }
    if (selectedClipIds.value.length === 0) return;
    pushHistory();
    const delSet = new Set(selectedClipIds.value);
    clips.value = clips.value.filter(c => !delSet.has(c.id));
    selectedClipIds.value = [];
    draw();
}

function duplicateSelectedClip() {
    const selClips = clips.value.filter(c => selectedClipIds.value.includes(c.id));
    if (selClips.length === 0) return;
    pushHistory();
    const minStart = Math.min(...selClips.map(c => c.timelineStart));
    const maxEnd = Math.max(...selClips.map(c => c.timelineStart + clipTimelineDuration(c)));
    const span = maxEnd - minStart;
    const newIds: string[] = [];
    for (const c of selClips) {
        const dup: DawClip = {
            ...c,
            id: uid('clip'),
            timelineStart: Number((c.timelineStart + span).toFixed(3)),
        };
        clips.value.push(dup);
        newIds.push(dup.id);
    }
    selectedClipIds.value = newIds;
    if (maxEnd + span > viewEnd.value) zoomFit();
    else draw();
}

function snap(sec: number): number {
    if (!snapToGrid.value || !bpm.value || bpm.value <= 0) return sec;
    const step = (60 / bpm.value) * gridDiv.value;
    return Math.round(sec / step) * step;
}

function isTrackAudible(tr: DawTrack): boolean {
    const hasSolo = tracks.value.some(t => t.solo);
    if (hasSolo) return tr.solo && !tr.muted;
    return !tr.muted;
}

function toggleMute(tr: DawTrack) {
    tr.muted = !tr.muted;
    updateLiveTrackMix();
    draw();
}

function toggleSolo(tr: DawTrack) {
    tr.solo = !tr.solo;
    updateLiveTrackMix();
    draw();
}

function renameTrack(tr: DawTrack) {
    $q.dialog({
        title: 'Track Name',
        color: 'primary',
        prompt: { model: tr.name, type: 'text', color: 'primary' },
        cancel: { color: 'grey-4', flat: true },
    }).onOk((name: string) => {
        const clean = (name || '').trim();
        if (!clean || clean === tr.name) return;
        pushHistory();
        tr.name = clean;
        draw();
    });
}

function getTrackVerticalColor(tr: DawTrack): string {
    let first: DawClip | undefined;
    for (const c of clips.value) {
        if (c.trackId !== tr.id) continue;
        if (!first || c.timelineStart < first.timelineStart) first = c;
    }
    return first?.color || tr.color;
}

function setSelectedClipColor(color: string | undefined) {
    if (!selectedClip.value) return;
    pushHistory();
    selectedClip.value.color = color;
    draw();
}

function updateLiveTrackMix() {
    if (!audioCtx) return;
    const now = audioCtx.currentTime;
    for (const tr of tracks.value) {
        const nodes = trackMixNodes.get(tr.id);
        if (!nodes) continue;
        const g = isTrackAudible(tr) ? Math.pow(10, tr.volumeDb / 20) : 0;
        nodes.gain.gain.setValueAtTime(g, now);
        nodes.pan.pan.setValueAtTime(tr.pan, now);
    }
}

function togglePlay() {
    if (playing.value) pausePlayback();
    else startPlayback();
}

function hasClipFx(c: DawClip): boolean {
    return c.normalize || c.comp || c.hpfHz > 25 || c.lpfHz < 19500
        || Math.abs(c.eqLowDb) > 0.1 || Math.abs(c.eqMidDb) > 0.1 || Math.abs(c.eqHighDb) > 0.1
        || c.delayMix > 0.02 || c.reverbMix > 0.02;
}

type ClipFxKey = 'normalize' | 'loudnessLufs' | 'comp' | 'hpfHz' | 'lpfHz' | 'eqLowDb' | 'eqMidDb' | 'eqHighDb' | 'delayMix' | 'delayMs' | 'reverbMix';

function resetClipFxField(key: ClipFxKey, value: number) {
    if (!selectedClip.value) return;
    (clipModel.value as any)[key] = value;
    onFxUpdate(key);
}

function onFxUpdate(key: ClipFxKey) {
    const src = selectedClip.value;
    if (src && selectedClipIds.value.length > 1) {
        for (const c of clips.value) {
            if (c.id !== src.id && selectedClipIds.value.includes(c.id)) {
                (c as any)[key] = (src as any)[key];
            }
        }
        draw();
    }
    restartIfPlaying();
}

function resetSelectedClipsFx() {
    if (selectedClipIds.value.length === 0) return;
    pushHistory();
    const defaults = defaultClipFx();
    for (const c of clips.value) {
        if (selectedClipIds.value.includes(c.id)) {
            Object.assign(c, defaults);
        }
    }
    draw();
    restartIfPlaying();
}

function resetClipFx(c: DawClip) {
    pushHistory();
    Object.assign(c, defaultClipFx());
    restartIfPlaying();
}

function restartIfPlaying() {
    if (playing.value) startPlayback();
}

function getReverbIr(ctx: AudioContext): AudioBuffer {
    if (reverbIr && reverbIr.sampleRate === ctx.sampleRate) return reverbIr;
    const len = Math.floor(ctx.sampleRate * 1.4);
    const ir = ctx.createBuffer(2, len, ctx.sampleRate);
    for (let ch = 0; ch < 2; ch++) {
        const data = ir.getChannelData(ch);
        for (let i = 0; i < len; i++) {
            data[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / len, 2.6);
        }
    }
    reverbIr = ir;
    return ir;
}

function estimateNormGain(buf: AudioBuffer, trimStart: number, trimEnd: number, targetLufs = -14): number {
    const sr = buf.sampleRate;
    const i0 = Math.max(0, Math.floor(trimStart * sr));
    const i1 = Math.min(buf.length, Math.floor(trimEnd * sr));
    if (i1 <= i0) return 1;
    let sumSq = 0;
    let count = 0;
    const step = Math.max(1, Math.floor((i1 - i0) / 16000));
    const ch0 = buf.getChannelData(0);
    for (let i = i0; i < i1; i += step) {
        sumSq += ch0[i] * ch0[i];
        count++;
    }
    const rms = Math.sqrt(sumSq / Math.max(1, count));
    if (rms < 0.0005) return 1;
    const lufs = Math.max(-30, Math.min(-5, Number.isFinite(targetLufs) ? targetLufs : -14));
    const targetRms = Math.pow(10, lufs / 20);
    return Math.min(4.0, Math.max(0.25, targetRms / rms));
}

function connectClipWithFx(ctx: AudioContext, buf: AudioBuffer, c: DawClip, src: AudioNode, dest: AudioNode) {
    let tail: AudioNode = src;

    if (c.hpfHz > 25) {
        const hpf = ctx.createBiquadFilter();
        hpf.type = 'highpass';
        hpf.frequency.value = c.hpfHz;
        tail.connect(hpf);
        fxNodes.push(hpf);
        tail = hpf;
    }
    if (c.lpfHz < 19500) {
        const lpf = ctx.createBiquadFilter();
        lpf.type = 'lowpass';
        lpf.frequency.value = c.lpfHz;
        tail.connect(lpf);
        fxNodes.push(lpf);
        tail = lpf;
    }
    if (Math.abs(c.eqLowDb) > 0.1) {
        const low = ctx.createBiquadFilter();
        low.type = 'lowshelf';
        low.frequency.value = 200;
        low.gain.value = c.eqLowDb;
        tail.connect(low);
        fxNodes.push(low);
        tail = low;
    }
    if (Math.abs(c.eqMidDb) > 0.1) {
        const mid = ctx.createBiquadFilter();
        mid.type = 'peaking';
        mid.frequency.value = 1000;
        mid.Q.value = 0.9;
        mid.gain.value = c.eqMidDb;
        tail.connect(mid);
        fxNodes.push(mid);
        tail = mid;
    }
    if (Math.abs(c.eqHighDb) > 0.1) {
        const high = ctx.createBiquadFilter();
        high.type = 'highshelf';
        high.frequency.value = 3500;
        high.gain.value = c.eqHighDb;
        tail.connect(high);
        fxNodes.push(high);
        tail = high;
    }
    if (c.comp || c.normalize) {
        const comp = ctx.createDynamicsCompressor();
        comp.threshold.value = c.normalize ? -16 : -18;
        comp.ratio.value = c.normalize ? 6 : 4;
        comp.attack.value = 0.005;
        comp.release.value = 0.08;
        if (c.normalize) {
            const normGain = ctx.createGain();
            normGain.gain.value = estimateNormGain(buf, c.trimStart, c.trimEnd, c.loudnessLufs ?? -14);
            tail.connect(normGain);
            normGain.connect(comp);
            fxNodes.push(normGain);
        } else {
            tail.connect(comp);
        }
        fxNodes.push(comp);
        tail = comp;
    }
    if (c.delayMix > 0.02) {
        const dry = ctx.createGain();
        const wet = ctx.createGain();
        const delay = ctx.createDelay(1.0);
        const fb = ctx.createGain();
        const sum = ctx.createGain();
        dry.gain.value = 1 - c.delayMix * 0.4;
        wet.gain.value = c.delayMix;
        delay.delayTime.value = Math.max(0.05, Math.min(0.95, c.delayMs / 1000));
        fb.gain.value = 0.35;
        tail.connect(dry);
        dry.connect(sum);
        tail.connect(delay);
        delay.connect(fb);
        fb.connect(delay);
        delay.connect(wet);
        wet.connect(sum);
        fxNodes.push(dry, wet, delay, fb, sum);
        tail = sum;
    }
    if (c.reverbMix > 0.02) {
        const dry = ctx.createGain();
        const wet = ctx.createGain();
        const conv = ctx.createConvolver();
        const sum = ctx.createGain();
        conv.buffer = getReverbIr(ctx);
        dry.gain.value = 1 - c.reverbMix * 0.35;
        wet.gain.value = c.reverbMix;
        tail.connect(dry);
        dry.connect(sum);
        tail.connect(conv);
        conv.connect(wet);
        wet.connect(sum);
        fxNodes.push(dry, wet, conv, sum);
        tail = sum;
    }

    tail.connect(dest);
}

function onClipBpmChange() {
    draw();
    restartIfPlaying();
}

function resetClipBpm(c: DawClip) {
    pushHistory();
    c.clipBpm = c.origBpm;
    draw();
    restartIfPlaying();
}

const stretchPromises = new Map<string, Promise<AudioBuffer>>();
let playSessionSeq = 0;

async function decodeStretchedPath(path: string, ratio: number, semitones = 0): Promise<AudioBuffer> {
    const key = `${path}|${ratio.toFixed(4)}|${semitones}`;
    const cached = stretchCache.get(key);
    if (cached) return cached;
    const existing = stretchPromises.get(key);
    if (existing) return existing;

    const p = (async () => {
        if (!audioCtx) audioCtx = new AudioContext();
        decodingCount.value += 1;
        try {
            const res = await fetch(`${httpUrl()}/audio_stretch?path=${encodeURIComponent(path)}&ratio=${ratio.toFixed(5)}&semitones=${semitones}`);
            if (!res.ok) throw new Error(`HTTP ${res.status}`);
            const arr = await res.arrayBuffer();
            const buf = await audioCtx.decodeAudioData(arr);
            if (stretchCache.size > 16) {
                const firstKey = stretchCache.keys().next().value;
                if (firstKey) stretchCache.delete(firstKey);
            }
            stretchCache.set(key, buf);
            return buf;
        } finally {
            decodingCount.value = Math.max(0, decodingCount.value - 1);
            stretchPromises.delete(key);
        }
    })();
    stretchPromises.set(key, p);
    return p;
}

async function startPlayback() {
    if (clips.value.length === 0) return;
    if (!audioCtx) audioCtx = new AudioContext();
    if (audioCtx.state === 'suspended') {
        try { await audioCtx.resume(); } catch {}
    }
    if ($1t.player.value.playing) $1t.player.value.pause();

    stopSourcesOnly();
    const mySeq = ++playSessionSeq;

    const endSec = arrangementEndSec.value;
    if (loop.value && hasRange.value && rangeSelection.value) {
        const rs = rangeSelection.value;
        if (playheadSec.value < rs.startSec - 0.01 || playheadSec.value >= rs.endSec - 0.01) {
            playheadSec.value = rs.startSec;
        }
    } else if (playheadSec.value >= endSec - 0.01) {
        playheadSec.value = markerSec.value < endSec - 0.01 ? markerSec.value : 0;
    }

    // Ensure all clip buffers (and any pitch-preserved stretched buffers) are ready
    const prepTasks: Promise<any>[] = [];
    for (const c of clips.value) {
        if (!bufferCache.has(c.path)) {
            prepTasks.push(decodePath(c.path).catch(() => undefined));
        }
        const ratio = clipTempoRatio(c);
        const st = c.pitchSemitones || 0;
        if ((c.preservePitch && Math.abs(ratio - 1) > 0.002) || st !== 0) {
            const key = `${c.path}|${ratio.toFixed(4)}|${st}`;
            if (!stretchCache.has(key)) {
                prepTasks.push(decodeStretchedPath(c.path, ratio, st).catch(() => undefined));
            }
        }
    }
    if (prepTasks.length > 0) {
        await Promise.all(prepTasks);
        if (mySeq !== playSessionSeq) return;
    }

    if (audioCtx.state === 'suspended') {
        try { await audioCtx.resume(); } catch {}
    }

    const now = audioCtx.currentTime;
    playStartCtxTime = now;
    playStartTimelineSec = playheadSec.value;
    playing.value = true;

    for (const tr of tracks.value) {
        const trGain = audioCtx.createGain();
        const trPan = audioCtx.createStereoPanner();
        const volDb = Number(tr.volumeDb) || 0;
        const panVal = Math.max(-1, Math.min(1, Number(tr.pan) || 0));
        trGain.gain.setValueAtTime(isTrackAudible(tr) ? Math.pow(10, volDb / 20) : 0, now);
        trPan.pan.setValueAtTime(panVal, now);
        trGain.connect(trPan);
        trPan.connect(audioCtx.destination);
        trackMixNodes.set(tr.id, { gain: trGain, pan: trPan });

        const trClips = clips.value.filter(c => c.trackId === tr.id);
        for (const c of trClips) {
            const rawBuf = bufferCache.get(c.path);
            if (!rawBuf) continue;
            const ratio = clipTempoRatio(c);
            const clipLen = clipTimelineDuration(c);
            const clipEnd = c.timelineStart + clipLen;
            if (clipEnd <= playStartTimelineSec) continue;

            const when = now + Math.max(0, c.timelineStart - playStartTimelineSec);
            const offsetInClip = Math.max(0, playStartTimelineSec - c.timelineStart);
            const playDur = clipLen - offsetInClip;
            if (playDur <= 0.01) continue;

            const st = c.pitchSemitones || 0;
            const wantsStretch = (c.preservePitch && Math.abs(ratio - 1) > 0.002) || st !== 0;
            const stretchedKey = `${c.path}|${ratio.toFixed(4)}|${st}`;
            const stretchedBuf = wantsStretch ? stretchCache.get(stretchedKey) : undefined;
            const buf = stretchedBuf || rawBuf;
            const usingStretched = !!stretchedBuf;
            const rawOffset = usingStretched
                ? (c.trimStart / ratio) + offsetInClip
                : c.trimStart + offsetInClip * ratio;
            const bufferOffset = Math.max(0, Math.min(Math.max(0, buf.duration - 0.02), rawOffset));
            const rawPlayLen = usingStretched ? playDur : playDur * ratio;
            const playLen = Math.max(0.01, Math.min(buf.duration - bufferOffset, rawPlayLen));

            const src = audioCtx.createBufferSource();
            src.buffer = buf;
            if (!usingStretched && Math.abs(ratio - 1) > 0.002) {
                src.playbackRate.setValueAtTime(ratio, when);
            }
            const clipGain = audioCtx.createGain();
            const baseGain = Math.pow(10, Number(c.gainDb) || 0 ? (Number(c.gainDb) / 20) : 0);
            clipGain.gain.setValueAtTime(baseGain, when);

            if (c.fadeIn > 0.01 && offsetInClip < c.fadeIn) {
                const frac = offsetInClip / c.fadeIn;
                clipGain.gain.setValueAtTime(baseGain * frac, when);
                clipGain.gain.linearRampToValueAtTime(baseGain, when + (c.fadeIn - offsetInClip));
            }
            if (c.fadeOut > 0.01) {
                const fadeOutStartInClip = clipLen - c.fadeOut;
                if (offsetInClip >= fadeOutStartInClip) {
                    const frac = Math.max(0, (clipLen - offsetInClip) / c.fadeOut);
                    clipGain.gain.setValueAtTime(baseGain * frac, when);
                    clipGain.gain.linearRampToValueAtTime(0, when + playDur);
                } else {
                    const delay = fadeOutStartInClip - offsetInClip;
                    clipGain.gain.setValueAtTime(baseGain, when + delay);
                    clipGain.gain.linearRampToValueAtTime(0, when + playDur);
                }
            }

            src.connect(clipGain);
            connectClipWithFx(audioCtx, buf, c, clipGain, trGain);
            src.start(when, bufferOffset, playLen);
            activeSources.push(src);
        }
    }

    tick();
}

function pausePlayback() {
    if (!playing.value || !audioCtx) return;
    playheadSec.value = Math.min(arrangementEndSec.value, playStartTimelineSec + (audioCtx.currentTime - playStartCtxTime));
    stopSourcesOnly();
    playing.value = false;
    draw();
}

function stopPlayback() {
    stopSourcesOnly();
    playing.value = false;
    playheadSec.value = markerSec.value;
    draw();
}

function scheduleMetronome(curSec: number) {
    if (!metronome.value || !playing.value || !audioCtx) return;
    const b = Number(bpm.value);
    if (!Number.isFinite(b) || b <= 0) return;
    const beatSec = 60 / b;
    const lookaheadEnd = curSec + 0.14;
    const firstBeat = Math.max(0, Math.ceil((curSec - 0.005) / beatSec));
    const lastBeat = Math.floor(lookaheadEnd / beatSec);

    for (let idx = firstBeat; idx <= lastBeat; idx++) {
        if (idx <= lastMetronomeBeat) continue;
        lastMetronomeBeat = idx;
        const beatTime = idx * beatSec;
        const when = playStartCtxTime + (beatTime - playStartTimelineSec);
        if (when < audioCtx.currentTime - 0.01) continue;

        const isDownbeat = idx % 4 === 0;
        const osc = audioCtx.createOscillator();
        const gain = audioCtx.createGain();
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(isDownbeat ? 1250 : 880, when);
        gain.gain.setValueAtTime(0.0001, when);
        gain.gain.exponentialRampToValueAtTime(isDownbeat ? 0.28 : 0.16, when + 0.003);
        gain.gain.exponentialRampToValueAtTime(0.0001, when + 0.045);
        osc.connect(gain);
        gain.connect(audioCtx.destination);
        osc.start(when);
        osc.stop(when + 0.05);
        metroNodes.push(osc, gain);
        osc.onended = () => {
            osc.disconnect();
            gain.disconnect();
            metroNodes = metroNodes.filter(n => n !== osc && n !== gain);
        };
    }
}

function stopSourcesOnly() {
    playSessionSeq++;
    if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = undefined;
    }
    for (const s of activeSources) {
        try { s.stop(); } catch {}
        s.disconnect();
    }
    activeSources = [];
    for (const n of metroNodes) {
        try { if ('stop' in n && typeof (n as any).stop === 'function') (n as any).stop(); } catch {}
        try { n.disconnect(); } catch {}
    }
    metroNodes = [];
    for (const n of fxNodes) {
        try { n.disconnect(); } catch {}
    }
    fxNodes = [];
    lastMetronomeBeat = -1;
    for (const nodes of trackMixNodes.values()) {
        nodes.gain.disconnect();
        nodes.pan.disconnect();
    }
    trackMixNodes.clear();
}

function tick() {
    if (!playing.value || !audioCtx) return;
    const cur = playStartTimelineSec + (audioCtx.currentTime - playStartCtxTime);
    if (loop.value && hasRange.value && rangeSelection.value) {
        const rs = rangeSelection.value;
        if (cur >= rs.endSec) {
            playheadSec.value = rs.startSec;
            startPlayback();
            return;
        }
    } else {
        const end = arrangementEndSec.value;
        if (cur >= end && end > 0) {
            if (loop.value) {
                playheadSec.value = markerSec.value;
                startPlayback();
                return;
            } else {
                stopPlayback();
                return;
            }
        }
    }
    scheduleMetronome(cur);
    playheadSec.value = cur;
    draw();
    rafId = requestAnimationFrame(tick);
}

function zoomIn() {
    const span = viewEnd.value - viewStart.value;
    const center = (playheadSec.value >= viewStart.value && playheadSec.value <= viewEnd.value)
        ? playheadSec.value
        : (viewStart.value + viewEnd.value) / 2;
    const nextSpan = Math.max(0.25, span * 0.65);
    viewStart.value = Math.max(0, center - nextSpan / 2);
    viewEnd.value = viewStart.value + nextSpan;
    draw();
}

function zoomOut() {
    const span = viewEnd.value - viewStart.value;
    const maxSpan = Math.max(300, arrangementEndSec.value * 2.5);
    const nextSpan = Math.min(maxSpan, span / 0.65);
    viewStart.value = Math.max(0, viewStart.value - (nextSpan - span) / 2);
    viewEnd.value = viewStart.value + nextSpan;
    draw();
}

function zoomFit() {
    viewStart.value = 0;
    viewEnd.value = Math.max(15, arrangementEndSec.value * 1.08);
    draw();
}

function onCanvasWheel(e: WheelEvent) {
    if (!canvasRef.value) return;
    if (e.altKey) {
        setScrollY(scrollY.value + e.deltaY);
        return;
    }
    const rect = canvasRef.value.getBoundingClientRect();
    const span = viewEnd.value - viewStart.value;
    if (e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) {
        const delta = ((e.deltaX || e.deltaY) / rect.width) * span * 0.5;
        viewStart.value = Math.max(0, viewStart.value + delta);
        viewEnd.value = viewStart.value + span;
    } else {
        const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const anchor = viewStart.value + ratio * span;
        const factor = e.deltaY > 0 ? 1.2 : 0.8;
        const maxSpan = Math.max(300, arrangementEndSec.value * 2.5);
        const nextSpan = Math.max(0.25, Math.min(maxSpan, span * factor));
        viewStart.value = Math.max(0, anchor - ratio * nextSpan);
        viewEnd.value = viewStart.value + nextSpan;
    }
    draw();
}

function xFromSec(sec: number, w: number): number {
    return ((sec - viewStart.value) / Math.max(0.001, viewEnd.value - viewStart.value)) * w;
}

function secFromX(x: number, w: number): number {
    return viewStart.value + (x / Math.max(1, w)) * (viewEnd.value - viewStart.value);
}

type DragMode = 'playhead' | 'pan' | 'select' | 'rangeL' | 'rangeR' | 'marquee' | 'move' | 'trimL' | 'trimR' | 'fadeIn' | 'fadeOut' | null;
let dragMode: DragMode = null;
let dragClip: DawClip | null = null;
let dragStartSec = 0;
let dragStartX = 0;
let dragStartY = 0;
let panOrigViewStart = 0;
let panOrigViewEnd = 60;
let dragTrackId = '';
let dragOrigTrackIdx = 0;
let origTimelineStart = 0;
let origTrimStart = 0;
let origTrimEnd = 0;
let dragOrigClips: { clip: DawClip; origStart: number; origTrackIdx: number }[] = [];
let marqueeBaseIds: string[] = [];
let dragSnapshot: EditSnapshot | null = null;
let pendingClickCollapseId: string | null = null;
let dragMoved = false;
let lastDragClientX = 0;
let lastDragClientY = 0;
let autoScrollRaf: number | undefined;

function startWindowDragListeners() {
    window.addEventListener('mousemove', onCanvasMouseMove);
    window.addEventListener('mouseup', onCanvasMouseUp);
}

function stopAutoScroll() {
    if (autoScrollRaf) {
        cancelAnimationFrame(autoScrollRaf);
        autoScrollRaf = undefined;
    }
}

function autoScrollTick() {
    if (!canvasRef.value || (dragMode !== 'move' && dragMode !== 'marquee')) {
        autoScrollRaf = undefined;
        return;
    }
    const rect = canvasRef.value.getBoundingClientRect();
    const y = lastDragClientY - rect.top;
    const topZone = RULER_H + 24;
    const bottomZone = rect.height - 24;
    let deltaY = 0;
    if (y < topZone) {
        deltaY = -Math.min(18, Math.max(4, (topZone - y) * 0.25));
    } else if (y > bottomZone) {
        deltaY = Math.min(18, Math.max(4, (y - bottomZone) * 0.25));
    }
    if (deltaY !== 0) {
        const prevY = scrollY.value;
        setScrollY(prevY + deltaY);
        const applied = scrollY.value - prevY;
        if (applied !== 0) {
            if (dragMode === 'marquee') dragStartY -= applied;
            applyDragAt(lastDragClientX, lastDragClientY);
        }
    }
    autoScrollRaf = requestAnimationFrame(autoScrollTick);
}

function onCanvasMouseDown(e: MouseEvent) {
    if (!canvasRef.value) return;
    const rect = canvasRef.value.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const w = rect.width;
    lastDragClientX = e.clientX;
    lastDragClientY = e.clientY;
    startWindowDragListeners();

    if (e.button === 2) {
        e.preventDefault();
        dragMode = 'pan';
        dragStartX = x;
        panOrigViewStart = viewStart.value;
        panOrigViewEnd = viewEnd.value;
        return;
    }
    if (e.button !== 0) return;

    const multiKey = e.ctrlKey || e.metaKey;

    if (y < RULER_H) {
        dragMode = 'playhead';
        playheadSec.value = Math.max(0, secFromX(x, w));
        if (playing.value) startPlayback();
        else {
            markerSec.value = playheadSec.value;
            draw();
        }
        return;
    }

    const trackIdx = Math.floor((y - RULER_H + scrollY.value) / TRACK_H);
    const tr = tracks.value[trackIdx];
    const clickSec = secFromX(x, w);

    if (tr) {
        activeTrackId.value = tr.id;
        if (rangeSelection.value && rangeSelection.value.trackId === tr.id && rangeSelection.value.endSec > rangeSelection.value.startSec) {
            const rx0 = xFromSec(rangeSelection.value.startSec, w);
            const rx1 = xFromSec(rangeSelection.value.endSec, w);
            if (Math.abs(x - rx0) <= 8) {
                dragMode = 'rangeL';
                dragTrackId = tr.id;
                dragStartSec = rangeSelection.value.endSec;
                draw();
                return;
            }
            if (Math.abs(x - rx1) <= 8) {
                dragMode = 'rangeR';
                dragTrackId = tr.id;
                dragStartSec = rangeSelection.value.startSec;
                draw();
                return;
            }
            if (e.shiftKey) {
                const curSnapped = Math.max(0, snap(clickSec));
                const distL = Math.abs(curSnapped - rangeSelection.value.startSec);
                const distR = Math.abs(curSnapped - rangeSelection.value.endSec);
                if (distL < distR) {
                    dragMode = 'rangeL';
                    dragStartSec = rangeSelection.value.endSec;
                } else {
                    dragMode = 'rangeR';
                    dragStartSec = rangeSelection.value.startSec;
                }
                dragTrackId = tr.id;
                rangeSelection.value = {
                    trackId: tr.id,
                    startSec: Math.min(dragStartSec, curSnapped),
                    endSec: Math.max(dragStartSec, curSnapped),
                };
                markerSec.value = rangeSelection.value.startSec;
                if (!playing.value) playheadSec.value = markerSec.value;
                draw();
                return;
            }
        }
        const edgeTolSec = (7 / Math.max(1, w)) * Math.max(0.001, viewEnd.value - viewStart.value);
        const revClips = [...clips.value].reverse();
        const hit = revClips.find(c => {
            if (c.trackId !== tr.id) return false;
            const end = c.timelineStart + clipTimelineDuration(c);
            return clickSec >= c.timelineStart && clickSec <= end;
        }) ?? revClips.find(c => {
            if (c.trackId !== tr.id) return false;
            const end = c.timelineStart + clipTimelineDuration(c);
            return clickSec >= c.timelineStart - edgeTolSec && clickSec <= end + edgeTolSec;
        });

        const laneTop = RULER_H + trackIdx * TRACK_H - scrollY.value + 4;
        const headBottom = laneTop + 18;
        pendingClickCollapseId = null;
        dragMoved = false;
        dragStartX = x;
        dragStartY = y;

        if (hit) {
            const onHeader = y >= laneTop && y <= headBottom;
            if (multiKey) {
                if (selectedClipIds.value.includes(hit.id)) {
                    selectedClipIds.value = selectedClipIds.value.filter(id => id !== hit.id);
                } else {
                    selectedClipIds.value = [...selectedClipIds.value, hit.id];
                    bringClipToFront(hit.id);
                }
                rangeSelection.value = undefined;
                if (!selectedClipIds.value.includes(hit.id)) {
                    draw();
                    return;
                }
            } else if (onHeader && selectedClipIds.value.length > 1 && selectedClipIds.value.includes(hit.id)) {
                pendingClickCollapseId = hit.id;
                bringClipToFront(hit.id);
            } else {
                selectedClipIds.value = [hit.id];
                bringClipToFront(hit.id);
            }

            dragClip = hit;
            dragStartSec = clickSec;
            dragOrigTrackIdx = trackIdx;
            origTimelineStart = hit.timelineStart;
            origTrimStart = hit.trimStart;
            origTrimEnd = hit.trimEnd;

            const hitLen = clipTimelineDuration(hit);
            const sx = xFromSec(hit.timelineStart, w);
            const ex = xFromSec(hit.timelineStart + hitLen, w);
            const fix = xFromSec(hit.timelineStart + hit.fadeIn, w);
            const fox = xFromSec(hit.timelineStart + hitLen - hit.fadeOut, w);

            if (!multiKey && y >= laneTop && y <= headBottom + 8 && Math.abs(x - fix) < 8) {
                dragSnapshot = cloneSnapshot();
                dragMode = 'fadeIn';
                draw();
                return;
            }
            if (!multiKey && y >= laneTop && y <= headBottom + 8 && Math.abs(x - fox) < 8) {
                dragSnapshot = cloneSnapshot();
                dragMode = 'fadeOut';
                draw();
                return;
            }
            if (!multiKey && Math.abs(x - sx) < 7) {
                dragSnapshot = cloneSnapshot();
                dragMode = 'trimL';
                draw();
                return;
            }
            if (!multiKey && Math.abs(x - ex) < 7) {
                dragSnapshot = cloneSnapshot();
                dragMode = 'trimR';
                draw();
                return;
            }
            if (y >= laneTop && y <= headBottom) {
                dragSnapshot = cloneSnapshot();
                dragMode = 'move';
                rangeSelection.value = undefined;
                dragOrigClips = clips.value
                    .filter(c => selectedClipIds.value.includes(c.id))
                    .map(c => ({
                        clip: c,
                        origStart: c.timelineStart,
                        origTrackIdx: Math.max(0, tracks.value.findIndex(t => t.id === c.trackId)),
                    }));
                draw();
                return;
            }
            if (multiKey) {
                draw();
                return;
            }

            // Dragging on the waveform body creates a DAW range selection on this track
            dragMode = 'select';
            dragTrackId = tr.id;
            const snapped = Math.max(0, snap(clickSec));
            dragStartSec = snapped;
            rangeSelection.value = { trackId: tr.id, startSec: snapped, endSec: snapped };
            markerSec.value = snapped;
            if (!playing.value) playheadSec.value = snapped;
            draw();
            return;
        }
    }

    // Dragging from outside any clip (empty lane or below tracks) starts a multi-track marquee box
    rangeSelection.value = undefined;
    marqueeBaseIds = multiKey ? [...selectedClipIds.value] : [];
    if (!multiKey) selectedClipIds.value = [];
    dragMode = 'marquee';
    dragStartX = x;
    dragStartY = y;
    marqueeBox.value = { x0: x, y0: y, x1: x, y1: y };
    draw();
}

function updateMarqueeSelection(w: number) {
    if (!marqueeBox.value) return;
    const { x0, y0, x1, y1 } = marqueeBox.value;
    const hitIds: string[] = [];
    for (const c of clips.value) {
        const ti = tracks.value.findIndex(t => t.id === c.trackId);
        if (ti === -1) continue;
        const cy0 = RULER_H + ti * TRACK_H - scrollY.value + 4;
        const cy1 = cy0 + TRACK_H - 8;
        const cx0 = xFromSec(c.timelineStart, w);
        const cx1 = xFromSec(c.timelineStart + clipTimelineDuration(c), w);
        if (cx1 >= x0 && cx0 <= x1 && cy1 >= y0 && cy0 <= y1) {
            hitIds.push(c.id);
        }
    }
    const merged = new Set([...marqueeBaseIds, ...hitIds]);
    selectedClipIds.value = Array.from(merged);
}

function onCanvasMouseMove(e: MouseEvent) {
    if (!canvasRef.value) return;
    if (!dragMode) {
        if (rangeSelection.value && rangeSelection.value.endSec > rangeSelection.value.startSec) {
            const rect = canvasRef.value.getBoundingClientRect();
            const x = e.clientX - rect.left;
            const y = e.clientY - rect.top;
            const ti = Math.floor((y - RULER_H + scrollY.value) / TRACK_H);
            const tr = tracks.value[ti];
            if (tr && tr.id === rangeSelection.value.trackId) {
                const rx0 = xFromSec(rangeSelection.value.startSec, rect.width);
                const rx1 = xFromSec(rangeSelection.value.endSec, rect.width);
                if (Math.abs(x - rx0) <= 8 || Math.abs(x - rx1) <= 8) {
                    canvasRef.value.style.cursor = 'ew-resize';
                    return;
                }
            }
        }
        canvasRef.value.style.cursor = '';
        return;
    }
    lastDragClientX = e.clientX;
    lastDragClientY = e.clientY;
    applyDragAt(e.clientX, e.clientY);
    if ((dragMode === 'move' || dragMode === 'marquee') && !autoScrollRaf) {
        const rect = canvasRef.value.getBoundingClientRect();
        const y = e.clientY - rect.top;
        if (y < RULER_H + 24 || y > rect.height - 24) {
            autoScrollRaf = requestAnimationFrame(autoScrollTick);
        }
    }
}

function applyDragAt(clientX: number, clientY: number) {
    if (!dragMode || !canvasRef.value) return;
    const rect = canvasRef.value.getBoundingClientRect();
    const x = clientX - rect.left;
    const y = clientY - rect.top;
    if (Math.abs(x - dragStartX) > 3 || Math.abs(y - dragStartY) > 3) {
        dragMoved = true;
    }
    const curSec = secFromX(x, rect.width);

    if (dragMode === 'playhead') {
        playheadSec.value = Math.max(0, curSec);
        if (!playing.value) markerSec.value = playheadSec.value;
        draw();
        return;
    }

    if (dragMode === 'pan') {
        const span = panOrigViewEnd - panOrigViewStart;
        const dxSec = ((dragStartX - x) / Math.max(1, rect.width)) * span;
        const maxStart = Math.max(0, timelineTotalSec.value - span);
        const nextStart = Math.max(0, Math.min(maxStart, panOrigViewStart + dxSec));
        viewStart.value = nextStart;
        viewEnd.value = nextStart + span;
        draw();
        return;
    }

    if (dragMode === 'marquee') {
        marqueeBox.value = {
            x0: Math.min(dragStartX, x),
            y0: Math.min(dragStartY, y),
            x1: Math.max(dragStartX, x),
            y1: Math.max(dragStartY, y),
        };
        updateMarqueeSelection(rect.width);
        draw();
        return;
    }

    if (dragMode === 'select' || dragMode === 'rangeL' || dragMode === 'rangeR') {
        const curSnapped = Math.max(0, snap(curSec));
        rangeSelection.value = {
            trackId: dragTrackId,
            startSec: Math.min(dragStartSec, curSnapped),
            endSec: Math.max(dragStartSec, curSnapped),
        };
        if (dragMode !== 'select') {
            markerSec.value = rangeSelection.value.startSec;
            if (!playing.value) playheadSec.value = markerSec.value;
        }
        draw();
        return;
    }

    if (!dragClip) return;
    const delta = curSec - dragStartSec;

    if (dragMode === 'move') {
        const snappedAnchor = Math.max(0, snap(origTimelineStart + delta));
        let deltaSec = snappedAnchor - origTimelineStart;
        const minOrigStart = Math.min(...dragOrigClips.map(i => i.origStart));
        if (minOrigStart + deltaSec < 0) deltaSec = -minOrigStart;

        const curTrackIdx = Math.max(0, Math.min(tracks.value.length - 1, Math.floor((y - RULER_H + scrollY.value) / TRACK_H)));
        let deltaTrack = curTrackIdx - dragOrigTrackIdx;
        const minTi = Math.min(...dragOrigClips.map(i => i.origTrackIdx));
        const maxTi = Math.max(...dragOrigClips.map(i => i.origTrackIdx));
        if (minTi + deltaTrack < 0) deltaTrack = -minTi;
        if (maxTi + deltaTrack >= tracks.value.length) deltaTrack = tracks.value.length - 1 - maxTi;

        for (const item of dragOrigClips) {
            item.clip.timelineStart = Number(Math.max(0, item.origStart + deltaSec).toFixed(3));
            const targetTr = tracks.value[item.origTrackIdx + deltaTrack];
            if (targetTr) item.clip.trackId = targetTr.id;
        }
        if (tracks.value[curTrackIdx]) {
            activeTrackId.value = tracks.value[curTrackIdx].id;
        }
    } else if (dragMode === 'trimL') {
        const ratio = clipTempoRatio(dragClip);
        const maxTimelineShift = (origTrimEnd - origTrimStart - 0.05) / ratio;
        const minTimelineShift = -origTrimStart / ratio;
        const tlShift = Math.max(minTimelineShift, Math.min(maxTimelineShift, delta));
        dragClip.timelineStart = Number(Math.max(0, origTimelineStart + tlShift).toFixed(3));
        dragClip.trimStart = Number((origTrimStart + tlShift * ratio).toFixed(3));
    } else if (dragMode === 'trimR') {
        const ratio = clipTempoRatio(dragClip);
        const minEnd = origTrimStart + 0.05;
        dragClip.trimEnd = Number(Math.max(minEnd, Math.min(dragClip.duration, origTrimEnd + delta * ratio)).toFixed(3));
    } else if (dragMode === 'fadeIn') {
        const len = clipTimelineDuration(dragClip);
        dragClip.fadeIn = Number(Math.max(0, Math.min(len, curSec - dragClip.timelineStart)).toFixed(2));
    } else if (dragMode === 'fadeOut') {
        const len = clipTimelineDuration(dragClip);
        const end = dragClip.timelineStart + len;
        dragClip.fadeOut = Number(Math.max(0, Math.min(len, end - curSec)).toFixed(2));
    }
    draw();
}

function onCanvasMouseUp() {
    window.removeEventListener('mousemove', onCanvasMouseMove);
    window.removeEventListener('mouseup', onCanvasMouseUp);
    stopAutoScroll();
    if (pendingClickCollapseId && !dragMoved) {
        selectedClipIds.value = [pendingClickCollapseId];
        draw();
    }
    pendingClickCollapseId = null;
    dragMoved = false;
    if (dragSnapshot && ['move', 'trimL', 'trimR', 'fadeIn', 'fadeOut'].includes(dragMode ?? '')) {
        if (JSON.stringify(dragSnapshot.clips) !== JSON.stringify(clips.value)) {
            pushHistory(dragSnapshot);
        }
    }
    dragSnapshot = null;
    if (dragMode === 'marquee') {
        marqueeBox.value = undefined;
        marqueeBaseIds = [];
        draw();
    } else if ((dragMode === 'select' || dragMode === 'rangeL' || dragMode === 'rangeR') && rangeSelection.value) {
        if (rangeSelection.value.endSec - rangeSelection.value.startSec < 0.02) {
            rangeSelection.value = undefined;
        } else {
            markerSec.value = rangeSelection.value.startSec;
            if (!playing.value) playheadSec.value = markerSec.value;
        }
        draw();
    } else if (dragMode && playing.value) {
        startPlayback();
    }
    dragMode = null;
    dragClip = null;
    dragOrigClips = [];
}

function draw() {
    const canvas = canvasRef.value;
    const wrap = canvasWrap.value;
    if (!canvas || !wrap) return;

    const dpr = window.devicePixelRatio || 1;
    const w = wrap.clientWidth;
    const h = wrap.clientHeight;
    if (w <= 0 || h <= 0) return;
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
        canvas.width = Math.floor(w * dpr);
        canvas.height = Math.floor(h * dpr);
    }

    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Background
    ctx.fillStyle = '#121316';
    ctx.fillRect(0, 0, w, h);

    // Track lanes
    tracks.value.forEach((tr, ti) => {
        const y0 = RULER_H + ti * TRACK_H - scrollY.value;
        if (y0 + TRACK_H < RULER_H || y0 > h) return;
        const isActiveTrack = tr.id === activeTrackId.value;
        ctx.fillStyle = isActiveTrack ? '#1a1d22' : (ti % 2 === 0 ? '#141518' : '#121316');
        ctx.fillRect(0, y0, w, TRACK_H);
        if (isActiveTrack) {
            ctx.fillStyle = getTrackVerticalColor(tr);
            ctx.fillRect(0, y0, 3, TRACK_H);
        }
        ctx.strokeStyle = isActiveTrack ? 'rgba(0, 210, 191, 0.35)' : 'rgba(255, 255, 255, 0.06)';
        ctx.beginPath();
        ctx.moveTo(0, y0 + TRACK_H);
        ctx.lineTo(w, y0 + TRACK_H);
        ctx.stroke();
    });

    // Ruler (drawn over top of scrolled lanes so it stays sticky)
    ctx.fillStyle = '#141518';
    ctx.fillRect(0, 0, w, RULER_H);
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
    ctx.beginPath();
    ctx.moveTo(0, RULER_H);
    ctx.lineTo(w, RULER_H);
    ctx.stroke();

    // Adaptive Beat/Bar grid & Bar numbers + Time ruler (always visible at any zoom level)
    const span = Math.max(0.001, viewEnd.value - viewStart.value);
    const bpmVal = Number(bpm.value);
    if (Number.isFinite(bpmVal) && bpmVal > 0) {
        const beatSec = 60 / bpmVal;
        const barSec = beatSec * 4;
        let stepSec = beatSec * gridDiv.value;
        while (span / stepSec > 360) {
            stepSec *= 2;
        }
        const firstLine = Math.floor(viewStart.value / stepSec);
        const lastLine = Math.ceil(viewEnd.value / stepSec);
        for (let b = firstLine; b <= lastLine; b++) {
            const t = b * stepSec;
            if (t < 0) continue;
            const x = xFromSec(t, w);
            ctx.strokeStyle = 'rgba(255,255,255,0.06)';
            ctx.beginPath();
            ctx.moveTo(x, RULER_H);
            ctx.lineTo(x, h);
            ctx.stroke();
        }

        // Bar lines + bar numbers on top of ruler (adaptive to pixel spacing)
        let barStep = 1;
        while ((w * (barSec * barStep)) / span < 42) {
            barStep *= 2;
        }
        const showBeats = barStep === 1 && (w * beatSec) / span >= 34;
        const firstBar = Math.max(0, Math.floor(viewStart.value / barSec));
        const lastBar = Math.ceil(viewEnd.value / barSec);
        for (let b = firstBar; b <= lastBar; b++) {
            const t = b * barSec;
            const x = xFromSec(t, w);
            ctx.strokeStyle = b % barStep === 0 ? 'rgba(255,255,255,0.2)' : 'rgba(255,255,255,0.09)';
            ctx.beginPath();
            ctx.moveTo(x, b % barStep === 0 ? 0 : RULER_H);
            ctx.lineTo(x, h);
            ctx.stroke();
            if (b % barStep === 0) {
                ctx.fillStyle = '#8e8e8e';
                ctx.font = 'bold 10px monospace';
                ctx.fillText(String(b + 1), x + 3, 12);
            }
            if (showBeats) {
                ctx.fillStyle = '#8e8e8e';
                ctx.font = '10px monospace';
                for (let beat = 1; beat < 4; beat++) {
                    const bt = t + beat * beatSec;
                    if (bt < viewStart.value || bt > viewEnd.value) continue;
                    const bx = xFromSec(bt, w);
                    ctx.fillText(`${b + 1}.${beat + 1}`, bx + 2, 12);
                }
            }
        }
    }

    // Time ruler ticks & labels on bottom half of ruler
    const timeSteps = [0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300];
    const targetTickSec = span / Math.max(4, Math.floor(w / 85));
    const timeStep = timeSteps.find(s => s >= targetTickSec) ?? 300;
    const firstTick = Math.floor(viewStart.value / timeStep);
    const lastTick = Math.ceil(viewEnd.value / timeStep);
    ctx.fillStyle = '#8e8e8e';
    ctx.font = '10px monospace';
    for (let i = firstTick; i <= lastTick; i++) {
        const t = i * timeStep;
        if (t < 0) continue;
        const x = xFromSec(t, w);
        ctx.strokeStyle = '#555';
        ctx.beginPath();
        ctx.moveTo(x, RULER_H - 5);
        ctx.lineTo(x, RULER_H);
        ctx.stroke();
        const m = Math.floor(t / 60);
        const s = Math.floor(t % 60);
        ctx.fillText(`${m}:${String(s).padStart(2, '0')}`, x + 3, 27);
    }

    // Clip clips & overlays below the sticky ruler
    ctx.save();
    ctx.beginPath();
    ctx.rect(0, RULER_H, w, Math.max(0, h - RULER_H));
    ctx.clip();

    // Clips (later items in clips.value are drawn on top / in front)
    for (let ci = 0; ci < clips.value.length; ci++) {
        const c = clips.value[ci];
        const ti = tracks.value.findIndex(t => t.id === c.trackId);
        if (ti === -1) continue;
        const tr = tracks.value[ti];
        const len = clipTimelineDuration(c);
        const cx = xFromSec(c.timelineStart, w);
        const cw = xFromSec(c.timelineStart + len, w) - cx;
        if (cx + cw < 0 || cx > w) continue;

        const cy = RULER_H + ti * TRACK_H - scrollY.value + 4;
        const ch = TRACK_H - 8;
        if (cy + ch < RULER_H || cy > h) continue;
        const headH = 18;
        const waveH = ch - headH;
        const isSel = selectedClipIds.value.includes(c.id);
        const cEnd = c.timelineStart + len;
        const isInFrontOfOther = clips.value.some((other, oi) => {
            if (oi >= ci || other.trackId !== c.trackId) return false;
            const oEnd = other.timelineStart + clipTimelineDuration(other);
            return c.timelineStart < oEnd - 0.002 && cEnd > other.timelineStart + 0.002;
        });

        // Clip body (semi-transparent so grid shows through, darker & shadowed when overlapping in front)
        const audible = isTrackAudible(tr);
        ctx.save();
        if (isInFrontOfOther || isSel) {
            ctx.shadowColor = isSel ? 'rgba(0, 210, 191, 0.45)' : 'rgba(0, 0, 0, 0.75)';
            ctx.shadowBlur = isSel ? 10 : 8;
            ctx.shadowOffsetX = isInFrontOfOther ? -2 : 0;
        }
        ctx.fillStyle = isInFrontOfOther
            ? (audible ? 'rgba(28, 32, 38, 0.80)' : 'rgba(35, 35, 35, 0.65)')
            : (audible ? 'rgba(38, 42, 48, 0.52)' : 'rgba(45, 45, 45, 0.35)');
        ctx.fillRect(cx, cy, cw, ch);
        ctx.restore();

        // Clip header
        const clipColor = c.color || tr.color;
        ctx.fillStyle = clipColor;
        ctx.fillRect(cx, cy, cw, headH);
        if (isSel) {
            ctx.fillStyle = 'rgba(255, 255, 255, 0.25)';
            ctx.fillRect(cx, cy, cw, headH);
        }
        ctx.fillStyle = '#000';
        ctx.font = 'bold 11px sans-serif';
        if (cw > 24) {
            ctx.save();
            ctx.beginPath();
            ctx.rect(cx + 3, cy, cw - 6, headH);
            ctx.clip();
            ctx.fillText(c.name, cx + 4, cy + 13);
            ctx.restore();
        }

        // Waveform inside clip
        const buf = bufferCache.get(c.path);
        if (buf && cw > 2) {
            const data = buf.getChannelData(0);
            const sr = buf.sampleRate;
            const gainScale = Math.min(2.2, Math.pow(10, (c.gainDb + tr.volumeDb) / 20));
            const midY = cy + headH + waveH / 2;
            const drawStart = Math.max(0, Math.floor(cx));
            const drawEnd = Math.min(w, Math.ceil(cx + cw));
            ctx.fillStyle = tr.muted ? '#777' : clipColor;

            const srcLen = Math.max(0.05, c.trimEnd - c.trimStart);
            for (let px = drawStart; px < drawEnd; px++) {
                const frac = (px - cx) / Math.max(1, cw);
                const fileSec = c.trimStart + frac * srcLen;
                const s0 = Math.max(0, Math.floor(fileSec * sr));
                const s1 = Math.min(data.length, s0 + Math.max(1, Math.floor((srcLen / Math.max(1, cw)) * sr)));
                let min = 1;
                let max = -1;
                const step = Math.max(1, Math.floor((s1 - s0) / 10));
                for (let i = s0; i < s1; i += step) {
                    const v = data[i];
                    if (v < min) min = v;
                    if (v > max) max = v;
                }
                if (min > max) { min = 0; max = 0; }
                const yt = midY - Math.min(1, max * gainScale) * (waveH * 0.44);
                const yb = midY - Math.max(-1, min * gainScale) * (waveH * 0.44);
                ctx.fillRect(px, yt, 1, Math.max(1, yb - yt));
            }
        }

        // Fade-in & Fade-out lines
        const fix = xFromSec(c.timelineStart + c.fadeIn, w);
        const fox = xFromSec(c.timelineStart + len - c.fadeOut, w);
        ctx.strokeStyle = '#ffffff';
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.moveTo(cx, cy + ch);
        ctx.lineTo(fix, cy + headH + 2);
        ctx.lineTo(fox, cy + headH + 2);
        ctx.lineTo(cx + cw, cy + ch);
        ctx.stroke();
        ctx.fillStyle = '#ffffff';
        ctx.fillRect(fix - 3, cy + headH, 6, 6);
        ctx.fillRect(fox - 3, cy + headH, 6, 6);

        // Selection / Front-clip border
        if (isSel) {
            ctx.fillStyle = 'rgba(0, 210, 191, 0.08)';
            ctx.fillRect(cx, cy + headH, cw, waveH);
            ctx.strokeStyle = '#ffffff';
            ctx.lineWidth = 2.5;
            ctx.strokeRect(cx, cy, cw, ch);
        } else if (isInFrontOfOther) {
            ctx.strokeStyle = 'rgba(255, 255, 255, 0.55)';
            ctx.lineWidth = 1.5;
            ctx.strokeRect(cx, cy, cw, ch);
        } else {
            ctx.strokeStyle = 'rgba(255,255,255,0.22)';
            ctx.lineWidth = 1;
            ctx.strokeRect(cx, cy, cw, ch);
        }
        ctx.lineWidth = 1;
    }

    // Marquee multi-track box selection
    if (marqueeBox.value) {
        const { x0, y0, x1, y1 } = marqueeBox.value;
        ctx.fillStyle = 'rgba(0, 210, 255, 0.14)';
        ctx.fillRect(x0, y0, x1 - x0, y1 - y0);
        ctx.strokeStyle = '#00d2ff';
        ctx.lineWidth = 1;
        ctx.setLineDash([4, 3]);
        ctx.strokeRect(x0, y0, x1 - x0, y1 - y0);
        ctx.setLineDash([]);
    }

    // Time range selection overlay (DAW style)
    if (rangeSelection.value && rangeSelection.value.endSec > rangeSelection.value.startSec) {
        const ti = tracks.value.findIndex(t => t.id === rangeSelection.value!.trackId);
        if (ti !== -1) {
            const rx0 = xFromSec(rangeSelection.value.startSec, w);
            const rx1 = xFromSec(rangeSelection.value.endSec, w);
            const ry = RULER_H + ti * TRACK_H - scrollY.value;
            ctx.fillStyle = 'rgba(0, 210, 255, 0.22)';
            ctx.fillRect(rx0, ry, rx1 - rx0, TRACK_H);
            ctx.strokeStyle = '#00d2ff';
            ctx.lineWidth = 1.5;
            ctx.strokeRect(rx0, ry, rx1 - rx0, TRACK_H);
            ctx.fillStyle = '#00d2ff';
            const handleH = 18;
            const handleY = ry + (TRACK_H - handleH) / 2;
            ctx.fillRect(rx0 - 2, handleY, 4, handleH);
            ctx.fillRect(rx1 - 2, handleY, 4, handleH);
            ctx.lineWidth = 1;
        }
    }

    ctx.restore();

    // Edit / Marker cursor (Audacity-style)
    const primaryCol = $1t.settings.value.primaryColor || '#00D2BF';
    const mx = xFromSec(markerSec.value, w);
    ctx.strokeStyle = primaryCol;
    ctx.lineWidth = 1.5;
    ctx.setLineDash([4, 3]);
    ctx.beginPath();
    ctx.moveTo(mx, RULER_H);
    ctx.lineTo(mx, h);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.fillStyle = primaryCol;
    ctx.beginPath();
    ctx.moveTo(mx, RULER_H - 6);
    ctx.lineTo(mx + 5, RULER_H);
    ctx.lineTo(mx, RULER_H + 6);
    ctx.lineTo(mx - 5, RULER_H);
    ctx.closePath();
    ctx.fill();

    // Playhead
    const px = xFromSec(playheadSec.value, w);
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(px, 0);
    ctx.lineTo(px, h);
    ctx.stroke();
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.moveTo(px - 5, 0);
    ctx.lineTo(px + 5, 0);
    ctx.lineTo(px, 8);
    ctx.closePath();
    ctx.fill();
    ctx.lineWidth = 1;
}

function exportMixdown() {
    if (exporting.value) return;
    const active: any[] = [];
    for (const tr of tracks.value) {
        if (!isTrackAudible(tr)) continue;
        for (const c of clips.value.filter(cl => cl.trackId === tr.id)) {
            active.push({
                path: c.path,
                timelineStart: c.timelineStart,
                trimStart: c.trimStart,
                trimEnd: c.trimEnd,
                fadeIn: c.fadeIn,
                fadeOut: c.fadeOut,
                gainDb: c.gainDb + tr.volumeDb,
                pan: tr.pan,
                normalize: c.normalize,
                loudnessLufs: c.loudnessLufs ?? -14,
                comp: c.comp,
                hpfHz: c.hpfHz,
                lpfHz: c.lpfHz,
                eqLowDb: c.eqLowDb,
                eqMidDb: c.eqMidDb,
                eqHighDb: c.eqHighDb,
                delayMix: c.delayMix,
                delayMs: c.delayMs,
                reverbMix: c.reverbMix,
                tempoRatio: clipTempoRatio(c),
                preservePitch: c.preservePitch,
                pitchSemitones: c.pitchSemitones || 0,
            });
        }
    }
    if (active.length === 0) {
        $q.notify({ message: 'No active clips to export (check Mute/Solo)', color: 'warning', textColor: 'black', position: 'top-right' });
        return;
    }
    exporting.value = true;
    $1t.send('editMixdown', {
        clips: active,
        format: exportFormat.value,
        normalize: normalize.value,
    });
}

function selectAllClips() {
    if (clips.value.length === 0) return;
    rangeSelection.value = undefined;
    selectedClipIds.value = clips.value.map(c => c.id);
    draw();
}

function stepGrid(delta: number) {
    const idx = GRID_OPTIONS.findIndex(o => o.value === gridDiv.value);
    const next = Math.max(0, Math.min(GRID_OPTIONS.length - 1, (idx === -1 ? 2 : idx) + delta));
    gridDiv.value = GRID_OPTIONS[next].value;
    draw();
}

function onKeyDown(e: KeyboardEvent) {
    if (e.target && ['INPUT', 'TEXTAREA'].includes((e.target as HTMLElement).tagName)) return;
    const mod = e.metaKey || e.ctrlKey;
    if (e.code === 'Space') {
        e.preventDefault();
        togglePlay();
    } else if (e.key === 'Escape') {
        selectedClipIds.value = [];
        rangeSelection.value = undefined;
        draw();
    } else if ((mod && (e.key === 'l' || e.key === 'L')) || (!mod && (e.key === 'l' || e.key === 'L'))) {
        if (mod) e.preventDefault();
        loop.value = !loop.value;
        draw();
    } else if (mod && e.shiftKey && (e.key === 'r' || e.key === 'R')) {
        e.preventDefault();
        if (allClips.value.length > 0) exportDialog.value = true;
    } else if (mod && (e.key === 't' || e.key === 'T')) {
        e.preventDefault();
        addTrack();
    } else if (mod && e.key === '1') {
        e.preventDefault();
        stepGrid(1);
    } else if (mod && e.key === '2') {
        e.preventDefault();
        stepGrid(-1);
    } else if (mod && e.key === '4') {
        e.preventDefault();
        snapToGrid.value = !snapToGrid.value;
    } else if (mod && (e.key === 's' || e.key === 'S')) {
        e.preventDefault();
        saveCurrentProject();
    } else if (mod && (e.key === 'z' || e.key === 'Z')) {
        e.preventDefault();
        if (e.shiftKey) redo();
        else undo();
    } else if (mod && (e.key === 'y' || e.key === 'Y')) {
        e.preventDefault();
        redo();
    } else if (mod && (e.key === 'c' || e.key === 'C')) {
        e.preventDefault();
        copySelection();
    } else if (mod && (e.key === 'x' || e.key === 'X')) {
        e.preventDefault();
        cutSelection();
    } else if (mod && (e.key === 'v' || e.key === 'V')) {
        e.preventDefault();
        pasteClipboard();
    } else if (mod && (e.key === 'e' || e.key === 'E')) {
        e.preventDefault();
        splitAtPlayheadOrSelection();
    } else if (mod && (e.key === 'd' || e.key === 'D')) {
        e.preventDefault();
        duplicateSelectedClip();
    } else if (mod && (e.key === 'a' || e.key === 'A')) {
        e.preventDefault();
        selectAllClips();
    } else if (!mod && (e.key === '+' || e.key === '=')) {
        e.preventDefault();
        zoomIn();
    } else if (!mod && e.key === '-') {
        e.preventDefault();
        zoomOut();
    } else if (!mod && (e.key === 'w' || e.key === 'W')) {
        e.preventDefault();
        zoomFit();
    } else if (!mod && (e.key === 'k' || e.key === 'K')) {
        metronome.value = !metronome.value;
    } else if (!mod && (e.key === 'm' || e.key === 'M')) {
        const tr = tracks.value.find(t => t.id === activeTrackId.value);
        if (tr) toggleMute(tr);
    } else if (!mod && (e.key === 's' || e.key === 'S')) {
        const tr = tracks.value.find(t => t.id === activeTrackId.value);
        if (tr) toggleSolo(tr);
    } else if (!mod && (e.key === '0' || e.key === 'Home')) {
        e.preventDefault();
        stopPlayback();
    } else if ((e.key === 'Backspace' || e.key === 'Delete') && canCopyOrCut.value) {
        e.preventDefault();
        deleteSelectionOrClip();
    }
}

function fmtProjectDate(ts: number) {
    if (!ts) return '';
    try {
        return new Date(ts).toLocaleString();
    } catch {
        return '';
    }
}

const PROJECTS_FOLDERS_KEY = 'waxlab_edit_folders_v1';
const PROJECTS_VIEW_KEY = 'waxlab_edit_view_mode_v1';
interface ProjectFolder { id: string; name: string; }
const projectFolders = ref<ProjectFolder[]>([]);
const projectFolderMap = ref<Record<string, string>>({});
const selectedFolderId = ref<string>('all');
const projectsViewMode = ref<'grid' | 'list'>(localStorage.getItem(PROJECTS_VIEW_KEY) === 'list' ? 'list' : 'grid');
let pendingCreateFolderId: string | null = null;

function setProjectsViewMode(mode: 'grid' | 'list') {
    projectsViewMode.value = mode;
    try { localStorage.setItem(PROJECTS_VIEW_KEY, mode); } catch {}
}

function loadProjectFolders() {
    try {
        const raw = localStorage.getItem(PROJECTS_FOLDERS_KEY);
        if (!raw) return;
        const data = JSON.parse(raw);
        if (Array.isArray(data.folders)) projectFolders.value = data.folders;
        if (data.map && typeof data.map === 'object') projectFolderMap.value = data.map;
    } catch {}
}

function saveProjectFolders() {
    try {
        localStorage.setItem(PROJECTS_FOLDERS_KEY, JSON.stringify({
            folders: projectFolders.value,
            map: projectFolderMap.value,
        }));
    } catch {}
}

const filteredHubProjects = computed(() => {
    if (selectedFolderId.value === 'all') return projectsList.value;
    if (selectedFolderId.value === 'none') {
        return projectsList.value.filter(p => !projectFolderMap.value[p.id]);
    }
    return projectsList.value.filter(p => projectFolderMap.value[p.id] === selectedFolderId.value);
});

function getProjectFolderName(projectId: string): string {
    const fid = projectFolderMap.value[projectId];
    if (!fid) return '';
    return projectFolders.value.find(f => f.id === fid)?.name || '';
}

function createProjectFolder() {
    $q.dialog({
        title: t('edit.newFolder'),
        color: 'primary',
        prompt: { model: '', type: 'text', color: 'primary' },
        cancel: { color: 'grey-4', flat: true },
    }).onOk((name: string) => {
        const clean = (name || '').trim();
        if (!clean) return;
        const id = uid('fld');
        projectFolders.value.push({ id, name: clean });
        selectedFolderId.value = id;
        saveProjectFolders();
    });
}

function renameProjectFolder(folder: ProjectFolder) {
    $q.dialog({
        title: t('edit.renameFolder'),
        color: 'primary',
        prompt: { model: folder.name, type: 'text', color: 'primary' },
        cancel: { color: 'grey-4', flat: true },
    }).onOk((name: string) => {
        const clean = (name || '').trim();
        if (!clean) return;
        folder.name = clean;
        saveProjectFolders();
    });
}

function deleteProjectFolder(folder: ProjectFolder) {
    projectFolders.value = projectFolders.value.filter(f => f.id !== folder.id);
    for (const pid of Object.keys(projectFolderMap.value)) {
        if (projectFolderMap.value[pid] === folder.id) {
            delete projectFolderMap.value[pid];
        }
    }
    if (selectedFolderId.value === folder.id) selectedFolderId.value = 'all';
    saveProjectFolders();
}

function moveProjectToFolder(projectId: string, folderId: string) {
    if (folderId === 'none' || folderId === 'all') {
        delete projectFolderMap.value[projectId];
    } else {
        projectFolderMap.value[projectId] = folderId;
    }
    saveProjectFolders();
}

function closeProjectToHub() {
    if (currentProjectId.value) {
        saveCurrentProject();
    }
    stopPlayback();
    $1t.editProjectId.value = undefined;
    currentProjectId.value = undefined;
    currentProjectName.value = '';
    clips.value = [];
    selectedClipIds.value = [];
    rangeSelection.value = undefined;
    loadProjectFolders();
    $1t.send('editListProjects');
}

function openProjectsDialog() {
    closeProjectToHub();
}

function createProject() {
    const name = newProjectName.value.trim();
    if (!name) return;
    pendingCreateFolderId = (selectedFolderId.value !== 'all' && selectedFolderId.value !== 'none')
        ? selectedFolderId.value
        : null;
    $1t.send('editCreateProject', {
        name,
        copyAudio: true,
    });
}

function openProjectById(id: string) {
    $1t.send('editLoadProject', { id });
}

function renameProject(proj: EditProjectSummary) {
    $q.dialog({
        title: t('edit.renameProject'),
        color: 'primary',
        prompt: { model: proj.name, type: 'text', color: 'primary' },
        cancel: { color: 'grey-4', flat: true },
    }).onOk((name: string) => {
        const clean = (name || '').trim();
        if (!clean || clean === proj.name) return;
        $1t.send('editRenameProject', { id: proj.id, name: clean });
        if (currentProjectId.value === proj.id) {
            currentProjectName.value = clean;
        }
    });
}

function deleteProject(proj: EditProjectSummary) {
    $q.dialog({
        title: t('edit.deleteProject'),
        message: t('edit.deleteProjectConfirm', { name: proj.name }),
        cancel: { color: 'grey-4', flat: true },
        ok: { label: t('edit.deleteProject'), color: 'red-4', flat: true },
    }).onOk(() => {
        $1t.send('editDeleteProject', { id: proj.id });
        if (currentProjectId.value === proj.id) {
            stopPlayback();
            $1t.editProjectId.value = undefined;
            currentProjectId.value = undefined;
            currentProjectName.value = '';
            clips.value = [];
            selectedClipIds.value = [];
            rangeSelection.value = undefined;
            draw();
        }
    });
}

function saveCurrentProject() {
    if (!currentProjectId.value) return;
    savingProject.value = true;
    $1t.send('editSaveProject', {
        project: {
            id: currentProjectId.value,
            name: currentProjectName.value,
            copyAudio: currentProjectCopyAudio.value,
            createdAt: currentProjectCreatedAt,
            updatedAt: Date.now(),
            bpm: bpm.value,
            gridDiv: gridDiv.value,
            snapToGrid: snapToGrid.value,
            loopEnabled: loop.value,
            tracks: tracks.value,
            clips: clips.value,
        },
    });
}

function scheduleAutoSave() {
    if (suppressAutoSave || !currentProjectId.value) return;
    if (autoSaveTimer) window.clearTimeout(autoSaveTimer);
    autoSaveTimer = window.setTimeout(() => {
        saveCurrentProject();
    }, 900);
}

function importAudioForProject(path: string): Promise<string> {
    if (!currentProjectId.value) return Promise.resolve(path);
    return new Promise((resolve) => {
        const list = importWaiters.get(path) ?? [];
        list.push(resolve);
        importWaiters.set(path, list);
        $1t.send('editImportAudio', {
            projectId: currentProjectId.value,
            path,
            copyAudio: true,
        });
    });
}

function saveEditViewState() {
    if (!currentProjectId.value) return;
    $1t.editViewStates[currentProjectId.value] = {
        activeTrackId: activeTrackId.value,
        selectedClipIds: [...selectedClipIds.value],
        rangeSelection: rangeSelection.value ? { ...rangeSelection.value } : undefined,
        playheadSec: playheadSec.value,
        markerSec: markerSec.value,
        viewStart: viewStart.value,
        viewEnd: viewEnd.value,
        scrollY: scrollY.value,
        showFx: showFx.value,
        exportFormat: exportFormat.value,
        normalize: normalize.value,
        metronome: metronome.value,
        undoStack: undoStack.value.slice(),
        redoStack: redoStack.value.slice(),
    };
}

async function applyLoadedProject(proj: any) {
    if (currentProjectId.value && currentProjectId.value !== proj.id) {
        saveEditViewState();
    }
    stopPlayback();
    suppressAutoSave = true;
    $1t.editProjectId.value = proj.id;
    currentProjectId.value = proj.id;
    currentProjectName.value = proj.name || 'Untitled Project';
    currentProjectCopyAudio.value = proj.copyAudio ?? true;
    currentProjectCreatedAt = proj.createdAt || Date.now();
    bpm.value = Number(proj.bpm) || 120;
    gridDiv.value = Number(proj.gridDiv) || 1;
    snapToGrid.value = proj.snapToGrid ?? true;
    loop.value = proj.loopEnabled ?? false;
    tracks.value = Array.isArray(proj.tracks) && proj.tracks.length > 0
        ? proj.tracks
        : [{ id: uid('tr'), name: 'Audio 1', color: TRACK_COLORS[0], muted: false, solo: false, volumeDb: 0, pan: 0 }];
    const seenClipIds = new Set<string>();
    clips.value = Array.isArray(proj.clips)
        ? proj.clips.map((c: any) => {
            let id = String(c.id || uid('clip'));
            if (seenClipIds.has(id)) id = uid('clip');
            seenClipIds.add(id);
            return { ...defaultClipFx(), ...c, id };
        })
        : [];

    const saved = $1t.editViewStates[proj.id];
    if (saved) {
        activeTrackId.value = tracks.value.some(t => t.id === saved.activeTrackId)
            ? saved.activeTrackId
            : tracks.value[0].id;
        selectedClipIds.value = Array.isArray(saved.selectedClipIds)
            ? saved.selectedClipIds.filter((id: string) => seenClipIds.has(id))
            : [];
        rangeSelection.value = saved.rangeSelection && tracks.value.some(t => t.id === saved.rangeSelection.trackId)
            ? { ...saved.rangeSelection }
            : undefined;
        playheadSec.value = typeof saved.playheadSec === 'number' ? saved.playheadSec : 0;
        markerSec.value = typeof saved.markerSec === 'number' ? saved.markerSec : 0;
        showFx.value = typeof saved.showFx === 'boolean' ? saved.showFx : true;
        exportFormat.value = saved.exportFormat || 'wav';
        normalize.value = typeof saved.normalize === 'boolean' ? saved.normalize : false;
        metronome.value = typeof saved.metronome === 'boolean' ? saved.metronome : false;
        undoStack.value = Array.isArray(saved.undoStack) ? saved.undoStack : [];
        redoStack.value = Array.isArray(saved.redoStack) ? saved.redoStack : [];
    } else {
        activeTrackId.value = tracks.value[0].id;
        selectedClipIds.value = [];
        rangeSelection.value = undefined;
        playheadSec.value = 0;
        markerSec.value = 0;
        undoStack.value = [];
        redoStack.value = [];
    }

    const uniquePaths = Array.from(new Set(clips.value.map(c => c.path)));
    if (uniquePaths.length > 0) {
        decodingCount.value += uniquePaths.length;
        await Promise.all(uniquePaths.map(async (p) => {
            try { await decodePath(p); } catch {}
            decodingCount.value = Math.max(0, decodingCount.value - 1);
        }));
    }
    suppressAutoSave = false;
    if (saved && typeof saved.viewStart === 'number' && typeof saved.viewEnd === 'number' && saved.viewEnd > saved.viewStart) {
        viewStart.value = saved.viewStart;
        viewEnd.value = saved.viewEnd;
        setScrollY(typeof saved.scrollY === 'number' ? saved.scrollY : 0);
        draw();
    } else {
        zoomFit();
    }
    loadProjectFolders();
    $1t.send('editListProjects');

    for (const c of clips.value) {
        if (!c.origCamelot && c.path) {
            $1t.send('editAnalyzeKey', { path: c.path, clipId: c.id });
        }
    }

    if (pendingQuickTagPath) {
        const p = pendingQuickTagPath;
        pendingQuickTagPath = undefined;
        await addClipFromPath(activeTrackId.value, p, 0);
    }
}

watch([tracks, clips, bpm, gridDiv, snapToGrid, loop], () => {
    scheduleAutoSave();
}, { deep: true });

watch([bpm, gridDiv], () => {
    if (Number(bpm.value) > 0) draw();
});

watch(() => $1t.editPath.value, (p) => {
    if (p) {
        if (currentProjectId.value) {
            addClipFromPath(activeTrackId.value, p, 0);
        } else {
            pendingQuickTagPath = p;
        }
        $1t.editPath.value = undefined;
    }
});

onMounted(() => {
    $1t.onEditEvent = (json: any) => {
        if (json.action === 'editProjectsList') {
            projectsList.value = json.projects || [];
        } else if (json.action === 'editProjectLoaded' && json.project) {
            if (pendingCreateFolderId && json.project.id) {
                projectFolderMap.value[json.project.id] = pendingCreateFolderId;
                saveProjectFolders();
                pendingCreateFolderId = null;
            }
            applyLoadedProject(json.project);
        } else if (json.action === 'editProjectSaved') {
            savingProject.value = false;
        } else if (json.action === 'editAudioImported') {
            const orig = json.originalPath;
            const finalPath = json.path || orig;
            const waiters = importWaiters.get(orig);
            if (waiters && waiters.length > 0) {
                const fn = waiters.shift()!;
                if (waiters.length === 0) importWaiters.delete(orig);
                fn(finalPath);
            }
        } else if (json.action === 'editFilePicked') {
            pickingFile.value = false;
            if (json.path) {
                addClipFromPath(pendingPickTrackId, json.path);
            }
        } else if (json.action === 'editKeyAnalyzed') {
            if (json.error && !json.camelot) {
                $q.notify({ message: `Key analysis failed: ${json.error}`, color: 'warning', textColor: 'black', position: 'top-right', timeout: 3000 });
            }
            for (const c of clips.value) {
                if (c.id === json.clipId || (!c.origCamelot && clips.value.find(x => x.id === json.clipId)?.path === c.path)) {
                    c.origCamelot = json.camelot || '-';
                    c.origKey = json.standardKey || undefined;
                }
            }
        } else if (json.action === 'editMixdownDone') {
            exporting.value = false;
            if (json.status === 'ok') {
                $q.notify({
                    message: `Mixdown exported: ${json.outputPath}`,
                    color: 'positive',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 4500,
                });
                if ($1t.settings.value.path) $1t.loadQuickTag();
            } else if (json.status === 'error') {
                $q.notify({
                    message: `Export failed: ${json.error}`,
                    color: 'negative',
                    position: 'top-right',
                    timeout: 5000,
                });
            }
        }
    };

    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('resize', draw);

    loadProjectFolders();
    $1t.send('editListProjects');
    if ($1t.editPath.value) {
        pendingQuickTagPath = $1t.editPath.value;
        $1t.editPath.value = undefined;
    }
    if ($1t.editProjectId.value) {
        $1t.send('editLoadProject', { id: $1t.editProjectId.value });
    }
    draw();
});

onUnmounted(() => {
    saveEditViewState();
    window.removeEventListener('mousemove', onCanvasMouseMove);
    window.removeEventListener('mouseup', onCanvasMouseUp);
    stopAutoScroll();
    if (autoSaveTimer) {
        window.clearTimeout(autoSaveTimer);
        autoSaveTimer = undefined;
        saveCurrentProject();
    }
    stopPlayback();
    window.removeEventListener('keydown', onKeyDown, true);
    window.removeEventListener('resize', draw);
});
</script>

<style scoped>
.edit-root {
    height: calc(100vh - 60px);
    background: #121316;
    user-select: none;
}
.edit-toolbar {
    background: #141518;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-lcd {
    background: #0e0f12;
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 4px;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    min-width: 170px;
    text-align: center;
}
.edit-hscroll {
    height: 16px;
    background: #141518;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-hscroll-track {
    height: 10px;
    background: #10101044;
    border-radius: 5px;
    cursor: pointer;
}
.edit-hscroll-thumb {
    position: absolute;
    top: 1px;
    height: 8px;
    background: #363636;
    border-radius: 4px;
    transition: background 0.12s;
}
.edit-hscroll-thumb:hover {
    background: #404040;
}
.edit-vscroll {
    width: 14px;
    background: #141518;
    border-left: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-vscroll-track {
    width: 8px;
    background: #10101044;
    border-radius: 4px;
    cursor: pointer;
}
.edit-vscroll-thumb {
    position: absolute;
    left: 1px;
    width: 6px;
    background: #363636;
    border-radius: 3px;
    cursor: pointer;
}
.edit-vscroll-thumb:hover {
    background: #404040;
}
.edit-arrangement {
    min-height: 0;
}
.edit-track-headers {
    width: 240px;
    background: #141518;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-ruler-corner {
    height: 34px;
    background: #121316;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-track-header {
    height: 96px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    background: rgba(255, 255, 255, 0.02);
}
.edit-track-active {
    background: rgba(255, 255, 255, 0.06);
    box-shadow: inset 3px 0 0 var(--q-primary);
}
.edit-track-color {
    width: 4px;
    height: 16px;
    border-radius: 2px;
}
.edit-clip-color-dot {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    border: 1px solid rgba(255, 255, 255, 0.35);
}
.edit-color-swatch {
    width: 20px;
    height: 20px;
    border-radius: 4px;
}
.edit-canvas {
    width: 100%;
    height: 100%;
    display: block;
    cursor: crosshair;
}
.edit-inspector {
    background: #141518;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-hub {
    background: #121316;
    min-height: 0;
}
.edit-hub-sidebar {
    width: 240px;
    background: #141518;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-hub-folder-active {
    background: rgba(255, 255, 255, 0.08);
    color: #ffffff;
}
.edit-hub-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 12px;
}
.edit-hub-card {
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px;
    padding: 12px 14px;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease;
}
.edit-hub-card:hover {
    background: rgba(255, 255, 255, 0.07);
    border-color: rgba(255, 255, 255, 0.18);
}
.edit-hub-list-row {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 6px;
    padding: 8px 12px;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease;
}
.edit-hub-list-row:hover {
    background: rgba(255, 255, 255, 0.07);
    border-color: rgba(255, 255, 255, 0.16);
}
.dj-pill-group {
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 5px;
    padding: 1px 4px;
}
.edit-clip-row {
    background: #141518;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    padding: 6px 14px;
    gap: 8px;
    overflow-x: auto;
}
.edit-fx-rack {
    background: #121316;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
    padding: 6px 14px;
    gap: 8px;
    overflow-x: auto;
}
.edit-fx-knob {
    width: 96px;
}
.edit-fx-knob-sm {
    width: 84px;
}
.edit-panel {
    background: #1c1c1c;
    border: 1px solid #333;
    border-radius: 4px;
    padding: 4px 10px;
}
.edit-panel-label {
    font-size: 10px;
    font-weight: 700;
    color: #ff9d00;
    letter-spacing: 0.06em;
    margin-right: 4px;
}
</style>
