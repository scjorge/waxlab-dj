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
                    <q-item-section avatar style='min-width: 26px; padding-right: var(--space-3);'>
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
                    <q-item-section avatar style='min-width: 26px; padding-right: var(--space-3);'>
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
                    <q-item-section avatar style='min-width: 26px; padding-right: var(--space-3);'>
                        <q-icon name='mdi-folder' size='18px' color='primary' />
                    </q-item-section>
                    <q-item-section class='text-caption text-white ellipsis'>{{ folder.name }}</q-item-section>
                    <q-item-section side>
                        <div class='row items-center no-wrap' style='gap: var(--space-1);'>
                            <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='grey-6' @click.stop='renameProjectFolder(folder)' />
                            <q-btn dense flat round size='xs' icon='mdi-close' color='grey-6' @click.stop='deleteProjectFolder(folder)' />
                        </div>
                    </q-item-section>
                </q-item>
            </q-list>
        </div>

        <!-- Main Projects Area -->
        <div class='col column no-wrap q-pa-md' style='min-width: 0;'>
            <div class='row items-center justify-between q-mb-md' style='gap: var(--space-4);'>
                <div class='row items-center' style='gap: var(--space-3);'>
                    <q-icon name='mdi-folder-music-outline' color='primary' size='24px' />
                    <span class='text-h6 text-white text-weight-bold'>{{ t('edit.projectsTitle') }}</span>
                </div>
                <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-3); padding: var(--space-2) var(--space-3);'>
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
                            <div class='row items-center no-wrap ellipsis' style='gap: var(--space-3); min-width: 0;'>
                                <q-icon name='mdi-waveform' color='primary' size='22px' />
                                <div class='column no-wrap ellipsis' style='min-width: 0;'>
                                    <span class='text-subtitle2 text-white text-weight-bold ellipsis'>{{ proj.name }}</span>
                                    <span class='text-caption text-grey-5'>
                                        {{ proj.trackCount }} {{ t('edit.tracksLabel').toLowerCase() }} · {{ proj.clipCount }} {{ t('edit.clipsLabel').toLowerCase() }}
                                    </span>
                                </div>
                            </div>
                        </div>
                        <div class='row items-center justify-between q-mt-sm'>
                            <div class='column no-wrap ellipsis' style='min-width: 0;'>
                                <span class='text-caption text-grey-5 ellipsis' style='font-size: var(--fs-xs);'>
                                    {{ getProjectFolderName(proj.id) || t('edit.noFolder') }}
                                </span>
                                <span class='text-caption text-grey-6 monospace' style='font-size: var(--fs-2xs);'>
                                    {{ fmtProjectDate(proj.updatedAt) }}
                                </span>
                            </div>
                            <div class='row items-center no-wrap' style='gap: var(--space-1);' @click.stop>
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
                <div v-else class='column no-wrap' style='gap: var(--space-2);'>
                    <div
                        v-for='proj in filteredHubProjects'
                        :key='proj.id'
                        class='edit-hub-list-row row items-center justify-between no-wrap'
                        @click='openProjectById(proj.id)'
                    >
                        <div class='row items-center no-wrap ellipsis' style='gap: var(--space-4); min-width: 0; flex: 1;'>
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
                        <div class='row items-center no-wrap' style='gap: var(--space-2);' @click.stop>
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
        <!-- Project & Tracks Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
            <q-btn
                dense
                flat
                no-caps
                size='sm'
                color='grey-3'
                icon='mdi-folder-music-outline'
                :label='t("edit.projects")'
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
            <div class='edit-lcd monospace q-px-sm q-py-xs' :class='{ "edit-lcd-hours": showHours }'>
                <span ref='lcdTimeEl' class='edit-lcd-time text-white'></span>
                <span class='edit-lcd-sep text-grey-6'>/</span>
                <span class='edit-lcd-time edit-lcd-total text-grey-5'>{{ fmtTime(arrangementEndSec, showHours) }}</span>
                <span ref='lcdBarEl' class='edit-lcd-bar text-grey-3'></span>
            </div>
        </div>

        <!-- History & Clip Edit Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-undo' :disable='undoStack.length === 0' @click='undo'>
                <q-tooltip>{{ t('edit.undo') }}</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-redo' :disable='redoStack.length === 0' @click='redo'>
                <q-tooltip>{{ t('edit.redo') }}</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-select-all' :disable='allClips.length === 0' @click='selectAllClips'>
                <q-tooltip>{{ t('edit.selectAll') }} (Cmd/Ctrl+A)</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-content-copy' :disable='!canCopyOrCut' @click='copySelection'>
                <q-tooltip>{{ t('edit.copy') }} (Cmd/Ctrl+C)</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-content-cut' :disable='!canCopyOrCut' @click='cutSelection'>
                <q-tooltip>{{ t('edit.cut') }} (Cmd/Ctrl+X)</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-content-paste' :disable='clipboardClips.length === 0' @click='pasteClipboard'>
                <q-tooltip>{{ t('edit.paste') }} (Cmd/Ctrl+V)</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-content-duplicate' :disable='!selectedClip' @click='duplicateSelectedClip'>
                <q-tooltip>{{ t('edit.dup') }} (Cmd/Ctrl+D)</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' color='grey-3' icon='mdi-arrow-split-vertical' :disable='!canSplit' @click='splitAtPlayheadOrSelection'>
                <q-tooltip>{{ t('edit.split') }} (Cmd/Ctrl+E)</q-tooltip>
            </q-btn>
            <q-btn
                dense
                flat
                round
                size='xs'
                :color='editStemsJob?.running ? "primary" : "grey-3"'
                :icon='editStemsJob?.running ? undefined : "mdi-layers-triple"'
                :disable='!canRunEditStems'
            >
                <q-spinner v-if='editStemsJob?.running' size='14px' color='primary' />
                <q-tooltip>{{ t('stems.title') }} · {{ selectedClipIds.length === 1 && selectedClip ? t('stems.separate') : t('stems.editSelectClip') }}</q-tooltip>
                <q-menu dark style='background: #181a1f; border: 1px solid rgba(255,255,255,0.12); min-width: 280px;'>
                    <q-list dense>
                        <q-item
                            v-for='m in stemsState.models'
                            :key='m.id'
                            clickable
                            v-close-popup
                            @click='startEditStems(m.id)'
                        >
                            <q-item-section avatar style='min-width: 24px; padding-right: var(--space-3);'>
                                <q-icon :name='m.downloaded ? "mdi-check-circle-outline" : "mdi-download-outline"' size='xs' :color='m.downloaded ? "positive" : "amber-5"' />
                            </q-item-section>
                            <q-item-section>
                                <q-item-label class='text-caption text-white'>{{ m.name }}</q-item-label>
                                <q-item-label caption class='text-grey-5'>{{ m.description }} · {{ formatModelSize(m.bytes) }}</q-item-label>
                            </q-item-section>
                        </q-item>
                    </q-list>
                </q-menu>
            </q-btn>
            <q-btn dense flat round size='xs' color='red-4' icon='mdi-delete-outline' :disable='!canCopyOrCut' @click='deleteSelectionOrClip'>
                <q-tooltip>{{ t('common.delete') }} (Del)</q-tooltip>
            </q-btn>
        </div>

        <q-space />

        <!-- Tempo / Grid Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
            <q-input
                v-model.number='bpm'
                type='number'
                :min='20'
                :max='300'
                dense
                filled
                suffix='BPM'
                style='width: 118px;'
                @update:model-value='draw'
                @change='draw'
            />
            <q-btn
                dense
                flat
                no-caps
                size='sm'
                :color='tapPulse ? "primary" : "grey-3"'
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
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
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
                @click='openExportDialog'
            />
        </div>
    </div>

    <!-- Stem separation progress bar -->
    <div v-if='editStemsJob?.running' class='row items-center no-wrap q-px-md q-py-xs bg-darker' style='gap: var(--space-4); border-bottom: 1px solid rgba(255,255,255,0.08);'>
        <q-spinner size='14px' color='primary' />
        <span class='text-caption text-grey-3 text-no-wrap'>{{ editStemsProgressLabel }}</span>
        <q-linear-progress
            :value='editStemsJob.progress'
            :indeterminate='editStemsJob.stage === "starting" || editStemsJob.stage === "decoding" || editStemsJob.stage === "saving"'
            color='primary'
            track-color='grey-9'
            rounded
            size='6px'
            class='col'
        />
        <q-btn dense flat no-caps size='xs' color='grey-4' icon='mdi-close' :label='t("stems.cancel")' @click='cancelEditStems' />
    </div>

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
            <div v-if='leftPanelMode === "tracks"' class='col edit-tracks-scroll' ref='trackScrollRef' @scroll='onTrackScroll'>
                <div
                    v-for='(tr, ti) in tracks'
                    :key='tr.id'
                    class='edit-track-header column justify-between q-pa-xs'
                    :class='{ "edit-track-active": tr.id === activeTrackId }'
                    @click='activeTrackId = tr.id'
                >
                    <div class='row items-center justify-between no-wrap' style='width: 100%; max-width: 100%; min-width: 0; overflow: hidden; gap: var(--space-2);'>
                        <div class='col row items-center no-wrap' style='min-width: 0; overflow: hidden;'>
                            <div class='edit-track-color' :style='{ background: getTrackVerticalColor(tr) }'></div>
                            <span
                                class='edit-track-name text-caption text-bold text-white q-ml-xs cursor-pointer'
                                @dblclick.stop='renameTrack(tr)'
                            >
                                {{ tr.name }}
                                <q-tooltip>{{ t('edit.renameTip', { name: tr.name }) }}</q-tooltip>
                            </span>
                            <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='grey-6' style='flex-shrink: 0;' @click.stop='renameTrack(tr)' />
                        </div>
                        <div class='row items-center no-wrap' style='flex-shrink: 0;'>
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
                        <span class='text-caption text-grey-5' style='font-size: var(--fs-2xs);'>Vol</span>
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
                        <span class='monospace text-grey-4' style='font-size: var(--fs-2xs); width: 38px; text-align: right;'>
                            {{ tr.volumeDb >= 0 ? '+' : '' }}{{ tr.volumeDb.toFixed(0) }}dB
                        </span>
                    </div>

                    <div class='row items-center q-gutter-xs q-px-xs'>
                        <span class='text-caption text-grey-5' style='font-size: var(--fs-2xs);'>Pan</span>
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
                        <span class='monospace text-grey-4' style='font-size: var(--fs-2xs); width: 38px; text-align: right;'>
                            {{ Math.abs(tr.pan) < 0.05 ? 'C' : (tr.pan < 0 ? `${Math.round(-tr.pan * 100)}L` : `${Math.round(tr.pan * 100)}R`) }}
                        </span>
                    </div>
                </div>
            </div>

            <!-- Mode 2: Embedded Explorer -->
            <div v-else-if='leftPanelMode === "explorer"' class='col column no-wrap edit-side-browser' style='min-height: 0; overflow: hidden;'>
                <!-- Nav bar -->
                <div class='edit-side-nav row items-center no-wrap q-px-xs q-py-xs' style='gap: var(--space-1); flex-shrink: 0;'>
                    <q-btn flat dense round size='xs' icon='mdi-arrow-left' color='grey-4' :disable='editExpSpecialView === "none" && editExpTab.historyIndex <= 0' @click='editExpGoBack'>
                        <q-tooltip>{{ t('exp.back') }}</q-tooltip>
                    </q-btn>
                    <q-btn flat dense round size='xs' icon='mdi-arrow-up' color='grey-4' :disable='editExpSpecialView !== "none" || !editExpTab.path || editExpTab.path === "/"' @click='$1t.explorer.goUp("left")'>
                        <q-tooltip>{{ t('exp.up') }}</q-tooltip>
                    </q-btn>
                    <q-btn flat dense round size='xs' icon='mdi-home-outline' :color='!editExpTab.path && editExpSpecialView === "none" ? "primary" : "grey-4"' @click='editExpGoHome'>
                        <q-tooltip>{{ t('exp.homePlaces') }}</q-tooltip>
                    </q-btn>
                    <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-4' :loading='editExpTab.loading || (editExpSpecialView === "library" && libraryState.loading)' @click='editExpRefresh'>
                        <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
                    </q-btn>
                    <span class='col text-caption text-grey-3 ellipsis q-px-xs' style='min-width: 0; font-size: var(--fs-xs);'>
                        {{ editExpHeaderLabel }}
                        <q-tooltip v-if='editExpTab.path || editExpSpecialView !== "none"'>{{ editExpSpecialView !== "none" ? editExpHeaderLabel : editExpTab.path }}</q-tooltip>
                    </span>
                    <q-btn
                        flat
                        dense
                        round
                        size='xs'
                        :icon='editExpAudioOnly ? "mdi-music-note" : "mdi-music-note-off"'
                        :color='editExpAudioOnly ? "primary" : "grey-5"'
                        @click='editExpAudioOnly = !editExpAudioOnly'
                    >
                        <q-tooltip>{{ t('exp.toggleAudioOnly') }}</q-tooltip>
                    </q-btn>
                </div>

                <!-- Filter input -->
                <div v-if='editExpTab.path || editExpSpecialView !== "none"' class='q-px-xs q-pb-xs' style='flex-shrink: 0;'>
                    <q-input
                        v-model='editExpFilter'
                        dense
                        filled
                        clearable
                        :placeholder='t("exp.filterPlaceholder")'
                        class='edit-side-filter'
                    >
                        <template #prepend><q-icon name='mdi-magnify' size='14px' color='grey-5' /></template>
                    </q-input>
                </div>

                <!-- Home / Places -->
                <div v-if='!editExpTab.path && editExpSpecialView === "none"' class='col edit-tracks-scroll q-pa-xs'>
                    <div class='column no-wrap' style='gap: var(--space-4);'>
                        <div>
                            <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.oneTagger') }}</div>
                            <div class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenLibrary'>
                                <q-icon name='mdi-bookshelf' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('nav.library') }}</span>
                            </div>
                            <div class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpSpecialView = "saved"; editExpFilter = ""'>
                                <q-icon name='mdi-bookmark-music' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</span>
                            </div>
                            <div v-if='editStreamDownloadDir' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editStreamDownloadDir)'>
                                <q-icon name='mdi-folder-download' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloadStream') }}</span>
                            </div>
                            <div v-if='editEditsExportDir' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editEditsExportDir)'>
                                <q-icon name='mdi-content-cut' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.edits') }}</span>
                            </div>
                        </div>

                        <div>
                            <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.quickAccess') }}</div>
                            <div v-if='editSystemDirs.music' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.music)'>
                                <q-icon name='mdi-folder-music' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.music') }}</span>
                            </div>
                            <div v-if='editSystemDirs.downloads' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.downloads)'>
                                <q-icon name='mdi-download' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloads') }}</span>
                            </div>
                            <div v-if='editSystemDirs.documents' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.documents)'>
                                <q-icon name='mdi-file-document-outline' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.documents') }}</span>
                            </div>
                            <div v-if='editSystemDirs.desktop' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.desktop)'>
                                <q-icon name='mdi-monitor' size='15px' color='primary' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.desktop') }}</span>
                            </div>
                        </div>

                        <div v-if='explorerState.externalStorages.length > 0'>
                            <div class='row items-center justify-between q-px-xs q-mb-xs'>
                                <span class='text-caption text-grey-6 text-uppercase' style='font-size: var(--fs-2xs);'>{{ t('explorer.externalStorage') }}</span>
                                <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-6' @click='$1t.send("externalStorages")' />
                            </div>
                            <div v-for='drv in explorerState.externalStorages' :key='drv.path' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(drv.path)'>
                                <q-icon name='mdi-harddisk' size='15px' :color='drv.readOnly ? "amber-5" : "primary"' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ drv.name }}</span>
                            </div>
                        </div>

                        <div v-if='editExpFavorites.length > 0'>
                            <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.favorites') }}</div>
                            <div v-for='fav in editExpFavorites' :key='fav' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(fav)'>
                                <q-icon name='mdi-star' size='15px' color='amber' class='q-mr-xs' />
                                <span class='col text-caption text-grey-3 ellipsis'>{{ filenameOf(fav) }}</span>
                                <q-tooltip>{{ fav }}</q-tooltip>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Library / Saved Tracks listing -->
                <div v-else-if='editExpSpecialView !== "none"' class='col relative-position overflow-hidden'>
                    <div v-if='editExpSpecialView === "library" && libraryState.loading && editExpFilteredSpecialTracks.length === 0' class='row flex-center q-pa-lg'>
                        <q-spinner color='primary' size='24px' />
                    </div>
                    <div v-else-if='editExpFilteredSpecialTracks.length === 0' class='q-pa-md text-center text-caption text-grey-6'>
                        {{ t('exp.empty') }}
                    </div>
                    <q-virtual-scroll
                        v-else
                        class='full-height edit-tracks-scroll'
                        :items='editExpFilteredSpecialTracks'
                        :virtual-scroll-item-size='32'
                        v-slot='{ item }'
                    >
                        <div
                            :key='item.path'
                            class='edit-side-item edit-side-draggable row items-center no-wrap q-px-xs'
                            @mousedown.left='startExternalTrackDrag(item.path, item.label, $event)'
                            @dblclick='addClipFromPath(activeTrackId, item.path)'
                        >
                            <q-btn
                                flat
                                dense
                                round
                                size='xs'
                                :icon='$1t.player.value.path === item.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                                :color='$1t.player.value.path === item.path ? "primary" : "grey-5"'
                                style='flex-shrink: 0;'
                                @click.stop='togglePreviewTrack(item.path)'
                            />
                            <span class='col text-caption text-grey-3 ellipsis q-ml-xs' style='min-width: 0;'>
                                {{ item.label }}
                                <q-tooltip>{{ item.path }} · {{ t('edit.dragToTimeline') }}</q-tooltip>
                            </span>
                            <q-btn
                                flat
                                dense
                                round
                                size='xs'
                                icon='mdi-plus'
                                color='primary'
                                class='edit-side-add-btn'
                                @click.stop='addClipFromPath(activeTrackId, item.path)'
                            >
                                <q-tooltip>{{ t('edit.addToTrack') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </q-virtual-scroll>
                </div>

                <!-- Directory listing -->
                <div v-else class='col relative-position overflow-hidden'>
                    <div v-if='editExpTab.loading && editExpEntries.length === 0' class='row flex-center q-pa-lg'>
                        <q-spinner color='primary' size='24px' />
                    </div>
                    <div v-else-if='editExpEntries.length === 0' class='q-pa-md text-center text-caption text-grey-6'>
                        {{ t('exp.empty') }}
                    </div>
                    <q-virtual-scroll
                        v-else
                        class='full-height edit-tracks-scroll'
                        :items='editExpEntries'
                        :virtual-scroll-item-size='30'
                        v-slot='{ item }'
                    >
                        <div
                            :key='item.path'
                            class='edit-side-item row items-center no-wrap q-px-xs clickable'
                            :class='{ "edit-side-draggable": item.isAudio }'
                            @mousedown.left='item.isAudio && startExternalTrackDrag(item.path, item.filename, $event)'
                            @click='item.dir && editExpOpenDir(item.path)'
                            @dblclick='item.isAudio && addClipFromPath(activeTrackId, item.path)'
                        >
                            <q-icon
                                v-if='item.dir'
                                name='mdi-folder'
                                color='primary'
                                size='15px'
                                class='q-mx-xs'
                                style='flex-shrink: 0;'
                            />
                            <q-btn
                                v-else-if='item.isAudio'
                                flat
                                dense
                                round
                                size='xs'
                                :icon='$1t.player.value.path === item.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                                :color='$1t.player.value.path === item.path ? "primary" : "grey-5"'
                                style='flex-shrink: 0;'
                                @click.stop='togglePreviewTrack(item.path)'
                            />
                            <q-icon
                                v-else
                                name='mdi-file-outline'
                                color='grey-6'
                                size='14px'
                                class='q-mx-xs'
                                style='flex-shrink: 0;'
                            />
                            <span
                                class='col text-caption ellipsis q-ml-xs'
                                :class='item.dir ? "text-grey-2 text-weight-medium" : (item.isAudio ? "text-grey-3" : "text-grey-6")'
                                style='min-width: 0;'
                            >
                                {{ item.filename }}
                                <q-tooltip>{{ item.filename }}{{ item.isAudio ? ` · ${t('edit.dragToTimeline')}` : '' }}</q-tooltip>
                            </span>
                            <q-btn
                                v-if='item.isAudio'
                                flat
                                dense
                                round
                                size='xs'
                                icon='mdi-plus'
                                color='primary'
                                class='edit-side-add-btn'
                                @click.stop='addClipFromPath(activeTrackId, item.path)'
                            >
                                <q-tooltip>{{ t('edit.addToTrack') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </q-virtual-scroll>
                </div>
            </div>

            <!-- Mode 3: Embedded Playlists -->
            <div v-else class='col column no-wrap edit-side-browser' style='min-height: 0; overflow: hidden;'>
                <!-- Collapsible Playlist Tree Header -->
                <div
                    class='edit-side-nav row items-center justify-between no-wrap q-px-xs q-py-xs clickable'
                    style='flex-shrink: 0;'
                    @click='editPlTreeCollapsed = !editPlTreeCollapsed'
                >
                    <div class='row items-center no-wrap col' style='min-width: 0;'>
                        <q-icon :name='editPlTreeCollapsed ? "mdi-chevron-right" : "mdi-chevron-down"' size='15px' color='grey-5' class='q-mr-xs' />
                        <span class='text-caption text-grey-3 text-weight-medium ellipsis'>
                            {{ editPlSelectedNode && editPlSelectedNode.kind !== 'folder' ? editPlSelectedNode.name : t('playlists.title') }}
                        </span>
                    </div>
                    <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-5' @click.stop='$1t.playlists.loadTree()'>
                        <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
                    </q-btn>
                </div>

                <!-- Playlist Tree -->
                <div v-if='!editPlTreeCollapsed' class='edit-side-pl-tree edit-tracks-scroll q-px-xs q-py-xs'>
                    <div v-if='playlistState.loadingTree && editPlFlatTree.length === 0' class='row flex-center q-pa-sm'>
                        <q-spinner color='primary' size='18px' />
                    </div>
                    <div v-else-if='editPlFlatTree.length === 0' class='text-caption text-grey-6 q-pa-sm text-center'>
                        {{ t('playlists.emptyTree') }}
                    </div>
                    <div
                        v-for='item in editPlFlatTree'
                        :key='item.node.nodeId'
                        class='edit-side-item row items-center no-wrap clickable rounded-borders q-pr-xs'
                        :class='{ "edit-side-item-active": playlistState.selectedNodeId === item.node.nodeId }'
                        :style='{ paddingLeft: `${4 + item.depth * 12}px` }'
                        @click='onSelectEditPlaylistNode(item.node)'
                    >
                        <q-icon
                            v-if='item.node.kind === "folder"'
                            :name='editPlExpandedFolders[item.node.nodeId] !== false ? "mdi-chevron-down" : "mdi-chevron-right"'
                            size='14px'
                            color='grey-5'
                            class='q-mr-xs'
                        />
                        <q-icon
                            :name='item.node.kind === "folder" ? "mdi-folder-open" : (item.node.kind === "smart" ? "mdi-auto-fix" : "mdi-playlist-music")'
                            size='14px'
                            :style='item.node.color ? { color: item.node.color } : {}'
                            :color='item.node.color ? undefined : (item.node.kind === "smart" ? "amber-5" : item.node.kind === "folder" ? "grey-4" : "primary")'
                            class='q-mr-xs'
                            style='flex-shrink: 0;'
                        />
                        <span class='col text-caption text-grey-3 ellipsis' style='min-width: 0;'>{{ item.node.name }}</span>
                        <span v-if='item.node.kind === "playlist" && item.node.itemCount != null' class='text-caption text-grey-6 monospace q-ml-xs' style='font-size: var(--fs-2xs);'>
                            {{ item.node.itemCount }}
                        </span>
                    </div>
                </div>

                <!-- Selected Playlist Tracks -->
                <div class='col column no-wrap' style='min-height: 0; border-top: 1px solid rgba(255,255,255,0.08);'>
                    <template v-if='!editPlSelectedNode || editPlSelectedNode.kind === "folder"'>
                        <div class='col column flex-center q-pa-md text-center text-caption text-grey-6'>
                            <q-icon name='mdi-playlist-music-outline' size='28px' color='grey-7' class='q-mb-xs' />
                            <span>{{ t('edit.selectPlaylistHint') }}</span>
                        </div>
                    </template>
                    <template v-else>
                        <div class='q-pa-xs' style='flex-shrink: 0;'>
                            <q-input
                                v-model='editPlFilter'
                                dense
                                filled
                                clearable
                                :placeholder='t("playlists.filterPlaceholder")'
                                class='edit-side-filter'
                            >
                                <template #prepend><q-icon name='mdi-magnify' size='14px' color='grey-5' /></template>
                            </q-input>
                        </div>
                        <div class='col relative-position overflow-hidden'>
                            <div v-if='playlistState.loadingTracks' class='row flex-center q-pa-lg'>
                                <q-spinner color='primary' size='24px' />
                            </div>
                            <div v-else-if='editPlFilteredTracks.length === 0' class='q-pa-md text-center text-caption text-grey-6'>
                                {{ t('playlists.noTracks') }}
                            </div>
                            <q-virtual-scroll
                                v-else
                                class='full-height edit-tracks-scroll'
                                :items='editPlFilteredTracks'
                                :virtual-scroll-item-size='38'
                                v-slot='{ item: track }'
                            >
                                <div
                                    :key='track.itemId'
                                    class='edit-side-pl-track row items-center no-wrap q-px-xs'
                                    :class='{ "edit-side-draggable": track.available, "edit-side-track-missing": !track.available }'
                                    @mousedown.left='track.available && startExternalTrackDrag(track.path, track.title || track.filename, $event)'
                                    @dblclick='track.available && addClipFromPath(activeTrackId, track.path)'
                                >
                                    <q-btn
                                        flat
                                        dense
                                        round
                                        size='xs'
                                        :icon='$1t.player.value.path === track.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                                        :color='$1t.player.value.path === track.path ? "primary" : "grey-5"'
                                        :disable='!track.available'
                                        style='flex-shrink: 0;'
                                        @click.stop='track.available && togglePreviewTrack(track.path)'
                                    />
                                    <div class='col column no-wrap q-ml-xs' style='min-width: 0;'>
                                        <span class='text-caption text-grey-2 ellipsis' style='line-height: 15px;'>
                                            {{ track.title || track.filename }}
                                        </span>
                                        <span class='text-caption text-grey-5 ellipsis' style='font-size: var(--fs-2xs); line-height: 13px;'>
                                            {{ [track.artist, track.bpm ? `${Math.round(track.bpm)} BPM` : '', track.key || ''].filter(Boolean).join(' · ') || track.filename }}
                                        </span>
                                        <q-tooltip>
                                            {{ track.title || track.filename }}{{ track.artist ? ` — ${track.artist}` : '' }}
                                            · {{ track.available ? t('edit.dragToTimeline') : t('playlists.missingFile') }}
                                        </q-tooltip>
                                    </div>
                                    <q-btn
                                        flat
                                        dense
                                        round
                                        size='xs'
                                        icon='mdi-plus'
                                        color='primary'
                                        :disable='!track.available'
                                        class='edit-side-add-btn'
                                        @click.stop='track.available && addClipFromPath(activeTrackId, track.path)'
                                    >
                                        <q-tooltip>{{ t('edit.addToTrack') }}</q-tooltip>
                                    </q-btn>
                                </div>
                            </q-virtual-scroll>
                        </div>
                    </template>
                </div>
            </div>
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

    <!-- Bottom Pro-DJ Style Clip Inspector & Clip FX Rack (Fixed Height) -->
    <div class='edit-inspector column no-wrap'>
        <div class='edit-clip-row row items-center no-wrap' :style='{ visibility: selectedClip && selectedClipIds.length <= 1 ? "visible" : "hidden" }'>
            <!-- Identity Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-3); padding: var(--space-2) var(--space-3);'>
                <div class='edit-panel-label text-grey-4' style='margin-right: var(--space-1);'>CLIP</div>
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
                                <q-tooltip>{{ t('edit.trackColor') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </q-menu>
                </q-btn>
                <span
                    class='text-caption text-weight-medium text-white ellipsis cursor-pointer'
                    style='width: 120px;'
                    @dblclick.stop='selectedClip && renameClip(selectedClip)'
                >
                    {{ clipModel.name }}
                    <q-tooltip v-if='selectedClip'>{{ clipModel.name }} — {{ t('edit.renameClip') }}</q-tooltip>
                </span>
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    icon='mdi-pencil-outline'
                    color='grey-5'
                    :disable='!selectedClip'
                    @click.stop='selectedClip && renameClip(selectedClip)'
                >
                    <q-tooltip>{{ t('edit.renameClip') }}</q-tooltip>
                </q-btn>
            </div>

            <!-- Timing & Trim Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
                <q-input v-model.number='clipModel.timelineStart' type='number' step='0.1' min='0' dense filled :label='t("edit.pos")' :disable='!selectedClip' style='width: 78px;' @update:model-value='draw' />
                <q-input v-model.number='clipModel.trimStart' type='number' step='0.05' min='0' dense filled :label='t("edit.in")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
                <q-input v-model.number='clipModel.trimEnd' type='number' step='0.05' min='0.05' dense filled :label='t("edit.out")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
                <q-input v-model.number='clipModel.fadeIn' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeIn")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
                <q-input v-model.number='clipModel.fadeOut' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeOut")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
            </div>

            <!-- Gain Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='padding: var(--space-1) var(--space-3);'>
                <div class='column no-wrap' style='width: 96px;'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>{{ t('edit.gain') }}</span>
                        <span class='monospace text-grey-2'>{{ clipModel.gainDb >= 0 ? '+' : '' }}{{ clipModel.gainDb.toFixed(1) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.gainDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @update:model-value='draw' @dblclick.stop='if (selectedClip) { clipModel.gainDb = 0; draw(); }' />
                </div>
            </div>

            <!-- Tempo / BPM & Keep Pitch Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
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
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
                <div class='column items-center cursor-pointer' style='width: 72px;' :title='t("edit.clickToChangeKey")'>
                    <div class='text-grey-6 text-uppercase' style='font-size: var(--fs-2xs); line-height: 10px;'>{{ fieldLabel('key') }}</div>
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
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-3); padding: var(--space-2) var(--space-3);'>
                <div class='edit-panel-label text-grey-4' style='margin-right: 0;'>FX</div>
                <div class='row items-center no-wrap cursor-pointer' style='gap: var(--space-2);' @click='if (selectedClip) { clipModel.normalize = !clipModel.normalize; onFxUpdate("normalize"); }'>
                    <q-icon :name='clipModel.normalize ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"' size='16px' :color='clipModel.normalize ? "primary" : "grey-5"' />
                    <span class='text-caption text-grey-3' style='font-size: var(--fs-xs);'>Loudness</span>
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
                <div class='row items-center no-wrap cursor-pointer' style='gap: var(--space-2);' @click='if (selectedClip) { clipModel.comp = !clipModel.comp; onFxUpdate("comp"); }'>
                    <q-icon :name='clipModel.comp ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"' size='16px' :color='clipModel.comp ? "primary" : "grey-5"' />
                    <span class='text-caption text-grey-3' style='font-size: var(--fs-xs);'>Comp</span>
                </div>
            </div>

            <!-- Filter Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
                <div class='edit-fx-knob'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>HPF</span>
                        <span class='monospace text-grey-2'>{{ clipModel.hpfHz <= 25 ? t('common.off') : `${Math.round(clipModel.hpfHz)}Hz` }}</span>
                    </div>
                    <q-slider v-model='clipModel.hpfHz' :min='20' :max='1500' :step='10' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("hpfHz")' @dblclick.stop='resetClipFxField("hpfHz", 20)' />
                </div>

                <div class='edit-fx-knob'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>LPF</span>
                        <span class='monospace text-grey-2'>{{ clipModel.lpfHz >= 19500 ? t('common.off') : `${(clipModel.lpfHz / 1000).toFixed(1)}k` }}</span>
                    </div>
                    <q-slider v-model='clipModel.lpfHz' :min='400' :max='20000' :step='100' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("lpfHz")' @dblclick.stop='resetClipFxField("lpfHz", 20000)' />
                </div>
            </div>

            <!-- 3-Band EQ Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>Low</span>
                        <span class='monospace text-grey-2'>{{ clipModel.eqLowDb >= 0 ? '+' : '' }}{{ clipModel.eqLowDb.toFixed(0) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.eqLowDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqLowDb")' @dblclick.stop='resetClipFxField("eqLowDb", 0)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>Mid</span>
                        <span class='monospace text-grey-2'>{{ clipModel.eqMidDb >= 0 ? '+' : '' }}{{ clipModel.eqMidDb.toFixed(0) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.eqMidDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqMidDb")' @dblclick.stop='resetClipFxField("eqMidDb", 0)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>High</span>
                        <span class='monospace text-grey-2'>{{ clipModel.eqHighDb >= 0 ? '+' : '' }}{{ clipModel.eqHighDb.toFixed(0) }}dB</span>
                    </div>
                    <q-slider v-model='clipModel.eqHighDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqHighDb")' @dblclick.stop='resetClipFxField("eqHighDb", 0)' />
                </div>
            </div>

            <!-- Delay & Reverb Pill -->
            <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>Delay</span>
                        <span class='monospace text-grey-2'>{{ Math.round(clipModel.delayMix * 100) }}%</span>
                    </div>
                    <q-slider v-model='clipModel.delayMix' :min='0' :max='0.8' :step='0.05' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("delayMix")' @dblclick.stop='resetClipFxField("delayMix", 0)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                        <span>{{ t('edit.fxTime') }}</span>
                        <span class='monospace text-grey-2'>{{ Math.round(clipModel.delayMs) }}ms</span>
                    </div>
                    <q-slider v-model='clipModel.delayMs' :min='80' :max='750' :step='10' dense color='grey-4' :disable='!selectedClip || clipModel.delayMix <= 0.02' @change='onFxUpdate("delayMs")' @dblclick.stop='resetClipFxField("delayMs", 250)' />
                </div>

                <div class='edit-fx-knob-sm'>
                    <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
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

    <!-- Floating Drag Ghost from Explorer / Playlists -->
    <div
        v-if='externalDrag?.active'
        class='edit-ext-drag-ghost row items-center no-wrap q-px-sm q-py-xs rounded-borders text-caption text-white'
        :style='{ left: `${externalDrag.clientX + 12}px`, top: `${externalDrag.clientY + 12}px` }'
    >
        <q-icon name='mdi-music-note' size='14px' color='primary' class='q-mr-xs' />
        <span class='ellipsis' style='max-width: 220px;'>{{ externalDrag.name }}</span>
        <span v-if='externalDrag.overCanvas' class='q-ml-xs text-primary monospace' style='font-size: var(--fs-xs);'>
            → {{ tracks[externalDrag.targetTrackIdx]?.name || t('edit.newTrackDrop') }} · {{ fmtTime(externalDrag.targetSec) }}
        </span>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed, nextTick, onMounted, onUnmounted, ref, watch, watchEffect } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useServerEvent, useServerEvents } from '../scripts/events';
import type { EventOf, EventsWithPrefix } from '../scripts/protocol';
import { httpUrl } from '../scripts/utils';
import { ensureHealthyAudioContext, watchAudioClock, markAudioStart, markAudioStop, registerAudioResetHandler, decodeAudioDataSafe } from '../scripts/audioRecovery';
import { translateError, backendError, useI18n, fieldLabel } from '../scripts/i18n';
import { keyColor } from '../scripts/quicktag';
import { semitonesBetweenCamelot, transposeCamelot } from '../scripts/camelot';
import { detectBpmFromBuffer } from '../scripts/bpm';
import CamelotWheelMenu from '../components/CamelotWheelMenu.vue';
import { explorerState, getActiveTab, type ExplorerEntry } from '../scripts/explorer';
import { libraryState, loadLibraryTracks, registerLibraryEvents } from '../scripts/library';
import { playlistState, type PlaylistNode, type PlaylistTrackItem } from '../scripts/playlists';
import {
    stemsState, stemMeta, fetchStemModels, startStemsSeparation, cancelStemsJob,
    onStemsDone, onStemsError, stageLabelKey, formatModelSize, type StemFile
} from '../scripts/stems';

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
let audioCtxEpoch = 0;
let cancelClockWatch: (() => void) | null = null;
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
let playFromPlayheadOnce = false;
let playStartCtxTime = 0;
let playStartTimelineSec = 0;
let lastMetronomeBeat = -1;
let metroNodes: AudioNode[] = [];

const bpm = ref(120);
const tapPulse = ref(false);
let tapTimes: number[] = [];
let tapPulseTimer: number | undefined;

function tapBpm(e: PointerEvent) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    tapPulse.value = true;
    if (tapPulseTimer) window.clearTimeout(tapPulseTimer);
    tapPulseTimer = window.setTimeout(() => {
        tapPulse.value = false;
    }, 140);

    const now = performance.now();
    if (tapTimes.length > 0 && now - tapTimes[tapTimes.length - 1] > 2000) {
        tapTimes = [];
    }
    tapTimes.push(now);
    if (tapTimes.length > 8) tapTimes.shift();

    if (tapTimes.length >= 2) {
        const avgMs = (tapTimes[tapTimes.length - 1] - tapTimes[0]) / (tapTimes.length - 1);
        const nextBpm = Math.max(20, Math.min(300, Math.round(60000 / avgMs)));
        bpm.value = nextBpm;
    }
}
const snapToGrid = ref(true);
const gridDiv = ref(1);
const exportFormat = ref('wav');
const exportFileName = ref('');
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
const editStemsJobId = ref<string | null>(null);
const editStemsJob = computed(() => editStemsJobId.value ? stemsState.value.jobs[editStemsJobId.value] : undefined);
const editStemsProgressLabel = computed(() => {
    const job = editStemsJob.value;
    if (!job) return '';
    let label = t(stageLabelKey(job.stage));
    if (job.stage === 'downloading' && job.totalBytes > 0) {
        label += ` ${Math.round(job.progress * 100)}% (${formatModelSize(job.downloadedBytes)} / ${formatModelSize(job.totalBytes)})`;
    } else if (job.stage === 'separating') {
        label += ` ${Math.round(job.progress * 100)}%`;
    }
    return label;
});
let offEditStemsListeners: Array<() => void> = [];

const canRunEditStems = computed(() => selectedClipIds.value.length === 1 && !!selectedClip.value && !editStemsJob.value?.running);

function startEditStems(modelId: string) {
    if (!canRunEditStems.value || !selectedClip.value) return;
    editStemsJobId.value = startStemsSeparation({
        path: selectedClip.value.path,
        modelId,
        context: 'edit',
        clipId: selectedClip.value.id,
    });
}

function cancelEditStems() {
    if (editStemsJobId.value) cancelStemsJob(editStemsJobId.value);
}

async function applyEditStems(clipId: string | undefined, stems: StemFile[]) {
    const src = clips.value.find(c => c.id === clipId);
    if (!src || stems.length === 0) return;
    const srcTrackIdx = tracks.value.findIndex(tr => tr.id === src.trackId);

    decodingCount.value += 1;
    try {
        const prepared: Array<{ stem: StemFile; resolvedPath: string; buf: AudioBuffer }> = [];
        for (const stem of stems) {
            const resolvedPath = currentProjectId.value && currentProjectCopyAudio.value
                ? await importAudioForProject(stem.path)
                : stem.path;
            const buf = await decodePath(resolvedPath);
            prepared.push({ stem, resolvedPath, buf });
        }

        pushHistory();
        if (srcTrackIdx >= 0) {
            tracks.value[srcTrackIdx].muted = true;
        }
        const baseName = src.name.replace(/\.[^/.]+$/, '');
        let insertAt = srcTrackIdx >= 0 ? srcTrackIdx + 1 : tracks.value.length;

        for (const item of prepared) {
            const meta = stemMeta(item.stem.name);
            const tr: DawTrack = {
                id: uid('tr'),
                name: `${baseName} · ${meta.label}`,
                color: meta.color,
                muted: false,
                solo: false,
                volumeDb: 0,
                pan: 0,
            };
            tracks.value.splice(insertAt, 0, tr);
            insertAt += 1;

            const dur = item.buf.duration;
            const trimStart = Math.min(src.trimStart, Math.max(0, dur - 0.05));
            const trimEnd = Math.max(trimStart + 0.05, Math.min(src.trimEnd, dur));
            const stemClip: DawClip = {
                ...src,
                id: uid('clip'),
                trackId: tr.id,
                path: item.resolvedPath,
                name: `${baseName} [${meta.label}]`,
                duration: dur,
                trimStart,
                trimEnd,
                color: meta.color,
            };
            clips.value.push(stemClip);
        }

        draw();
        restartIfPlaying();
        scheduleAutoSave();
        $q.notify({ message: t('stems.editDone'), color: 'positive', textColor: 'black', position: 'top-right', timeout: 2500 });
    } catch (e: any) {
        $q.notify({ message: t('stems.loadFailed', { error: translateError(e?.message || e) }), color: 'negative', position: 'top-right' });
    } finally {
        decodingCount.value = Math.max(0, decodingCount.value - 1);
    }
}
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

// Resizable Left Sidebar & Track / Explorer / Playlists Switcher
const MIN_LEFT_PANEL_W = 200;
const MAX_LEFT_PANEL_W = 560;
const DEFAULT_LEFT_PANEL_W = 240;
const LEFT_PANEL_WIDTH_KEY = 'waxlab_edit_left_panel_width';

function loadLeftPanelWidth(): number {
    try {
        const raw = localStorage.getItem(LEFT_PANEL_WIDTH_KEY);
        if (raw) {
            const val = Number(raw);
            if (Number.isFinite(val)) {
                return Math.max(MIN_LEFT_PANEL_W, Math.min(MAX_LEFT_PANEL_W, Math.round(val)));
            }
        }
    } catch (_) {}
    return DEFAULT_LEFT_PANEL_W;
}

const leftPanelWidth = ref<number>(loadLeftPanelWidth());
const resizingLeftPanel = ref(false);
const leftPanelMode = ref<'tracks' | 'explorer' | 'playlists'>('tracks');

function formatTrackDisplayName(name: string): string {
    const maxChars = Math.max(8, Math.floor((leftPanelWidth.value - 126) / 7.5));
    if (name.length <= maxChars) return name;
    return `${name.slice(0, Math.max(1, maxChars - 1)).trimEnd()}…`;
}

let leftResizeCleanup: (() => void) | null = null;
function startLeftPanelResize(e: MouseEvent) {
    if (e.button !== 0) return;
    leftResizeCleanup?.();
    const startX = e.clientX;
    const startW = leftPanelWidth.value;
    resizingLeftPanel.value = true;
    document.body.style.cursor = 'col-resize';

    const onMove = (ev: MouseEvent) => {
        const nextW = Math.max(MIN_LEFT_PANEL_W, Math.min(MAX_LEFT_PANEL_W, Math.round(startW + (ev.clientX - startX))));
        if (nextW !== leftPanelWidth.value) {
            leftPanelWidth.value = nextW;
            requestAnimationFrame(() => draw());
        }
    };
    const cleanup = () => {
        window.removeEventListener('mousemove', onMove, true);
        window.removeEventListener('mouseup', onUp, true);
        window.removeEventListener('blur', onUp);
        resizingLeftPanel.value = false;
        document.body.style.cursor = '';
        leftResizeCleanup = null;
    };
    const onUp = () => {
        cleanup();
        try {
            localStorage.setItem(LEFT_PANEL_WIDTH_KEY, String(leftPanelWidth.value));
        } catch (_) {}
        draw();
    };
    leftResizeCleanup = cleanup;
    window.addEventListener('mousemove', onMove, true);
    window.addEventListener('mouseup', onUp, true);
    window.addEventListener('blur', onUp);
}

function resetLeftPanelWidth() {
    leftPanelWidth.value = DEFAULT_LEFT_PANEL_W;
    try {
        localStorage.setItem(LEFT_PANEL_WIDTH_KEY, String(DEFAULT_LEFT_PANEL_W));
    } catch (_) {}
    nextTick(() => draw());
}

function setLeftPanelMode(mode: 'tracks' | 'explorer' | 'playlists') {
    leftPanelMode.value = mode;
    if (mode === 'tracks') {
        nextTick(() => {
            if (trackScrollRef.value) {
                trackScrollRef.value.scrollTop = scrollY.value;
            }
            draw();
        });
        return;
    }
    if (mode === 'explorer') {
        if (explorerState.value.externalStorages.length === 0) {
            $1t.send('externalStorages');
        }
        draw();
        return;
    }
    if (playlistState.value.nodes.length === 0) {
        $1t.playlists.loadTree();
    }
    draw();
}

function filenameOf(p: string): string {
    return p.split(/[/\\]/).filter(Boolean).pop() || p;
}

function togglePreviewTrack(path: string) {
    if ($1t.player.value.path === path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
        return;
    }
    $1t.player.value.loadTrack(path);
    $1t.player.value.play();
}

// Embedded Explorer state
const editExpTab = computed(() => getActiveTab('left'));
const editSystemDirs = computed(() => $1t.info.value.systemDirs || {});
const editStreamDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || editSystemDirs.value.defaultStreamDir || editSystemDirs.value.downloads || '');
const editEditsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || editSystemDirs.value.defaultEditsDir || '');
const resolvedEditsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || editSystemDirs.value.defaultEditsDir || '~/Music/waxlab/edits');
const exportExt = computed(() => {
    const f = exportFormat.value;
    if (f.startsWith('mp3')) return 'mp3';
    if (f.startsWith('m4a')) return 'm4a';
    return f || 'wav';
});
const exportDestinationPreview = computed(() => {
    const base = resolvedEditsExportDir.value.replace(/[/\\]+$/, '');
    const name = (exportFileName.value || 'mixdown').trim() || 'mixdown';
    return `${base}/${name}.${exportExt.value}`;
});

function openExportDialog() {
    if (!exportFileName.value.trim()) {
        const firstClip = allClips.value[0];
        const clipStem = firstClip?.name
            ? firstClip.name.replace(/\.[^.]+$/, '')
            : '';
        exportFileName.value = currentProjectName.value.trim() || clipStem || 'mixdown';
    }
    exportDialog.value = true;
}
const editExpFavorites = computed<string[]>(() =>
    Array.isArray($1t.settings.value.quickTag.favoriteFolders) ? $1t.settings.value.quickTag.favoriteFolders : []
);
const editExpAudioOnly = ref(true);
const editExpFilter = ref('');
const editExpSpecialView = ref<'none' | 'saved' | 'library'>('none');

const editExpHeaderLabel = computed(() => {
    if (editExpSpecialView.value === 'library') return t('nav.library');
    if (editExpSpecialView.value === 'saved') return t('explorer.savedTracks');
    if (!editExpTab.value.path) return t('exp.homePlaces');
    return editExpTab.value.title || filenameOf(editExpTab.value.path);
});

const editExpFilteredSpecialTracks = computed<{ path: string; label: string }[]>(() => {
    const q = editExpFilter.value.trim().toLowerCase();
    if (editExpSpecialView.value === 'library') {
        return libraryState.tracks
            .filter(item => {
                if (!item.available) return false;
                if (!q) return true;
                return (
                    item.title.toLowerCase().includes(q) ||
                    item.artist.toLowerCase().includes(q) ||
                    item.filename.toLowerCase().includes(q) ||
                    item.path.toLowerCase().includes(q)
                );
            })
            .map(item => ({
                path: item.path,
                label: item.artist && item.title ? `${item.artist} - ${item.title}` : filenameOf(item.path),
            }));
    }
    const list: string[] = Array.isArray($1t.settings.value.savedTracks) ? $1t.settings.value.savedTracks : [];
    const filtered = q ? list.filter(p => filenameOf(p).toLowerCase().includes(q) || p.toLowerCase().includes(q)) : list;
    return filtered.map(p => ({ path: p, label: filenameOf(p) }));
});

const editExpEntries = computed<ExplorerEntry[]>(() => {
    const q = editExpFilter.value.trim().toLowerCase();
    const list = editExpTab.value.entries.filter(entry => {
        if (!entry.dir && editExpAudioOnly.value && !entry.isAudio) return false;
        if (q && !entry.filename.toLowerCase().includes(q)) return false;
        return true;
    });
    return [...list].sort((a, b) => {
        if (a.dir !== b.dir) return a.dir ? -1 : 1;
        return a.filename.localeCompare(b.filename, undefined, { sensitivity: 'base' });
    });
});

function editExpOpenLibrary() {
    editExpSpecialView.value = 'library';
    editExpFilter.value = '';
    if (libraryState.tracks.length === 0 && !libraryState.loading) {
        registerLibraryEvents();
        loadLibraryTracks();
    }
}

function editExpOpenDir(path?: string) {
    if (!path) return;
    editExpSpecialView.value = 'none';
    editExpFilter.value = '';
    $1t.explorer.openInActiveTab('left', path);
}

function editExpGoBack() {
    if (editExpSpecialView.value !== 'none') {
        editExpSpecialView.value = 'none';
        editExpFilter.value = '';
        return;
    }
    $1t.explorer.goBack('left');
}

function editExpGoHome() {
    editExpSpecialView.value = 'none';
    editExpFilter.value = '';
    editExpTab.value.path = '';
    editExpTab.value.title = 'Explorer';
    editExpTab.value.entries = [];
    editExpTab.value.selected = [];
}

function editExpRefresh() {
    if (editExpSpecialView.value === 'library') {
        registerLibraryEvents();
        loadLibraryTracks();
        return;
    }
    if (editExpSpecialView.value === 'saved') return;
    $1t.explorer.refreshTab('left');
}

// Embedded Playlists state
const editPlTreeCollapsed = ref(false);
const editPlExpandedFolders = ref<Record<string, boolean>>({});
const editPlFilter = ref('');

const editPlFlatTree = computed(() => {
    const byParent = new Map<string, PlaylistNode[]>();
    for (const node of playlistState.value.nodes) {
        const key = node.parentId || '';
        if (!byParent.has(key)) byParent.set(key, []);
        byParent.get(key)!.push(node);
    }
    for (const arr of byParent.values()) {
        arr.sort((a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name));
    }
    const result: Array<{ node: PlaylistNode; depth: number }> = [];
    const visit = (parentId: string, depth: number) => {
        const children = byParent.get(parentId) || [];
        for (const node of children) {
            result.push({ node, depth });
            if (node.kind === 'folder' && editPlExpandedFolders.value[node.nodeId] !== false) {
                visit(node.nodeId, depth + 1);
            }
        }
    };
    visit('', 0);
    return result;
});

const editPlSelectedNode = computed<PlaylistNode | null>(() => {
    if (!playlistState.value.selectedNodeId) return null;
    return playlistState.value.nodes.find(n => n.nodeId === playlistState.value.selectedNodeId) || null;
});

const editPlFilteredTracks = computed<PlaylistTrackItem[]>(() => {
    const q = editPlFilter.value.trim().toLowerCase();
    const list = playlistState.value.tracks;
    if (!q) return list;
    return list.filter(tr =>
        (tr.title && tr.title.toLowerCase().includes(q)) ||
        (tr.artist && tr.artist.toLowerCase().includes(q)) ||
        (tr.genre && tr.genre.toLowerCase().includes(q)) ||
        (tr.key && tr.key.toLowerCase().includes(q)) ||
        tr.filename.toLowerCase().includes(q)
    );
});

function onSelectEditPlaylistNode(node: PlaylistNode) {
    if (node.kind === 'folder') {
        const cur = editPlExpandedFolders.value[node.nodeId] !== false;
        editPlExpandedFolders.value[node.nodeId] = !cur;
        return;
    }
    $1t.playlists.selectNode(node.nodeId);
}

// External Track Drag-and-Drop onto Edit Timeline
const externalDrag = ref<{
    active: boolean;
    path: string;
    name: string;
    clientX: number;
    clientY: number;
    overCanvas: boolean;
    targetTrackIdx: number;
    targetSec: number;
} | null>(null);

let externalDragCleanup: (() => void) | null = null;

function startExternalTrackDrag(path: string, name: string, e: MouseEvent) {
    if (e.button !== 0) return;
    const targetEl = e.target as HTMLElement | null;
    if (targetEl?.closest('button, .q-btn, input')) return;

    externalDragCleanup?.();
    const startX = e.clientX;
    const startY = e.clientY;
    let dragging = false;
    let finished = false;

    const cleanup = () => {
        window.removeEventListener('mousemove', onMove, true);
        window.removeEventListener('mouseup', onUp, true);
        window.removeEventListener('pointerup', onUp, true);
        window.removeEventListener('keydown', onEsc, true);
        window.removeEventListener('blur', onCancel);
        externalDragCleanup = null;
    };

    const onCancel = () => {
        if (finished) return;
        finished = true;
        cleanup();
        if (externalDrag.value) {
            externalDrag.value = null;
            draw();
        }
    };

    const onEsc = (ev: KeyboardEvent) => {
        if (ev.key === 'Escape') {
            ev.preventDefault();
            ev.stopPropagation();
            onCancel();
        }
    };

    const onMove = (ev: MouseEvent) => {
        if (finished) return;
        if ((ev.buttons & 1) === 0) {
            onUp();
            return;
        }
        if (!dragging && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) {
            return;
        }
        dragging = true;

        let overCanvas = false;
        let targetTrackIdx = Math.max(0, tracks.value.findIndex(tr => tr.id === activeTrackId.value));
        let targetSec = 0;

        const rect = canvasRef.value?.getBoundingClientRect();
        if (
            rect &&
            ev.clientX >= rect.left &&
            ev.clientX <= rect.right &&
            ev.clientY >= rect.top &&
            ev.clientY <= rect.bottom
        ) {
            overCanvas = true;
            const x = ev.clientX - rect.left;
            const y = ev.clientY - rect.top;
            const w = Math.max(1, rect.width);
            targetSec = Math.max(0, snap(secFromX(x, w)));
            const rawIdx = Math.floor((Math.max(RULER_H, y) - RULER_H + scrollY.value) / TRACK_H);
            targetTrackIdx = Math.max(0, Math.min(tracks.value.length, rawIdx));
        }

        externalDrag.value = {
            active: true,
            path,
            name,
            clientX: ev.clientX,
            clientY: ev.clientY,
            overCanvas,
            targetTrackIdx,
            targetSec,
        };
        if (overCanvas) draw();
    };

    const onUp = () => {
        if (finished) return;
        finished = true;
        cleanup();

        const state = externalDrag.value;
        externalDrag.value = null;
        if (dragging && state?.overCanvas) {
            if (state.targetTrackIdx >= tracks.value.length) {
                addTrack();
                addClipFromPath(activeTrackId.value, state.path, state.targetSec);
            } else {
                const tr = tracks.value[state.targetTrackIdx];
                if (tr) {
                    activeTrackId.value = tr.id;
                    addClipFromPath(tr.id, state.path, state.targetSec);
                }
            }
        }
        draw();
    };

    externalDragCleanup = cleanup;
    window.addEventListener('mousemove', onMove, true);
    window.addEventListener('mouseup', onUp, true);
    window.addEventListener('pointerup', onUp, true);
    window.addEventListener('keydown', onEsc, true);
    window.addEventListener('blur', onCancel);
}

let canvasResizeObserver: ResizeObserver | null = null;
watch(canvasWrap, (wrap) => {
    canvasResizeObserver?.disconnect();
    canvasResizeObserver = null;
    if (wrap) {
        canvasResizeObserver = new ResizeObserver(() => {
            draw();
        });
        canvasResizeObserver.observe(wrap);
        nextTick(() => draw());
    }
});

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

let ignoreNextTrackScroll = false;
let altKeyDown = false;
let metaKeyDown = false;

// Alt + scroll (or Cmd + scroll, since PC-layout keyboards on macOS send the
// "Alt" key as Meta) scrolls the tracks vertically. The keydown-tracked flags
// cover webviews that drop modifiers from (smoothed) wheel events.
function isAltScroll(e: WheelEvent): boolean {
    return e.altKey || e.metaKey || altKeyDown || metaKeyDown
        || (typeof e.getModifierState === 'function' && (e.getModifierState('Alt') || e.getModifierState('Meta')));
}

function wheelDeltaPx(e: WheelEvent): number {
    const scale = e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? 400 : 1;
    const dy = e.deltaY * scale;
    const dx = e.deltaX * scale;
    return dy !== 0 ? dy : dx;
}

function onArrangementWheel(e: WheelEvent) {
    if (!isAltScroll(e)) return;
    e.preventDefault();
    e.stopPropagation();
    setScrollY(scrollY.value + wheelDeltaPx(e));
}

function setScrollY(next: number) {
    const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
    const panelMaxY = trackScrollRef.value
        ? Math.max(0, trackScrollRef.value.scrollHeight - trackScrollRef.value.clientHeight)
        : 0;
    const maxY = Math.max(0, totalTracksPx.value - viewH, panelMaxY);
    const clamped = Math.max(0, Math.min(maxY, next));
    scrollY.value = clamped;
    if (trackScrollRef.value) {
        const targetTop = Math.round(clamped);
        if (trackScrollRef.value.scrollTop !== targetTop) {
            ignoreNextTrackScroll = true;
            trackScrollRef.value.scrollTop = targetTop;
            requestAnimationFrame(() => { ignoreNextTrackScroll = false; });
        }
    }
    draw();
}

function onTrackScroll() {
    if (!trackScrollRef.value || ignoreNextTrackScroll) return;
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
    if (selectedClipIds.value.length > 1) return false;
    if (hasRange.value) return true;
    const c = selectedClip.value;
    if (!c) return false;
    const end = c.timelineStart + clipTimelineDuration(c);
    return markerSec.value > c.timelineStart + 0.02 && markerSec.value < end - 0.02;
});

const showHours = computed(() => arrangementEndSec.value >= 3600 || playheadSec.value >= 3600);

// The playhead changes every frame while playing. Writing the LCD text directly keeps
// that from re-rendering the whole (very large) Edit template 60x per second.
const lcdTimeEl = ref<HTMLSpanElement | null>(null);
const lcdBarEl = ref<HTMLSpanElement | null>(null);
watchEffect(() => {
    const timeText = fmtTime(playheadSec.value, showHours.value);
    const barText = fmtBarBeat(playheadSec.value);
    if (lcdTimeEl.value && lcdTimeEl.value.textContent !== timeText) lcdTimeEl.value.textContent = timeText;
    if (lcdBarEl.value && lcdBarEl.value.textContent !== barText) lcdBarEl.value.textContent = barText;
}, { flush: 'post' });

function fmtTime(sec: number, forceHours = false) {
    if (!Number.isFinite(sec) || sec < 0) sec = 0;
    const totalSec = Math.floor(sec);
    const h = Math.floor(totalSec / 3600);
    const m = Math.floor((totalSec % 3600) / 60);
    const s = totalSec % 60;
    const ms = Math.floor((sec % 1) * 1000);
    if (forceHours || h > 0) {
        return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(ms).padStart(3, '0')}`;
    }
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

async function ensureEditCtx(forceRecreate = false): Promise<AudioContext> {
    const res = await ensureHealthyAudioContext({
        ctx: audioCtx,
        lastEpoch: audioCtxEpoch,
        isPlaying: playing.value,
        forceRecreate,
    });
    audioCtx = res.ctx;
    audioCtxEpoch = res.epoch;
    if (res.recreated) {
        reverbIr = undefined;
    }
    return audioCtx;
}

const unregisterEditAudioReset = registerAudioResetHandler(() => {
    if (playing.value) return;
    if (audioCtx) {
        const old = audioCtx;
        audioCtx = undefined;
        trackMixNodes.clear();
        reverbIr = undefined;
        if (old.state !== 'closed') {
            try { old.close().catch(() => {}); } catch {}
        }
    }
});

const PEAK_BINS = 4096;
const shadeCache = new Map<string, string>();
/** Opaque mix of a #rgb/#rrggbb color toward the clip body tone (t = 0 keeps the color). */
function shadeColor(color: string, t: number): string {
    const key = `${color}|${t}`;
    const hit = shadeCache.get(key);
    if (hit) return hit;
    let out = color;
    const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(color.trim());
    if (m) {
        const h = m[1].length === 3 ? m[1].split('').map(ch => ch + ch).join('') : m[1];
        const bg = [30, 34, 40];
        const rgb = [0, 2, 4].map((i, j) => Math.round(parseInt(h.slice(i, i + 2), 16) * (1 - t) + bg[j] * t));
        out = `rgb(${rgb[0]}, ${rgb[1]}, ${rgb[2]})`;
    }
    shadeCache.set(key, out);
    return out;
}

/** peaks: interleaved min/max per bin; rms: per-bin RMS (backend peaks only). */
const peaksCache = new Map<string, { peaks: Float32Array; bins: number; duration: number; rms?: Float32Array }>();

function buildPeaks(buf: AudioBuffer): { peaks: Float32Array; bins: number; duration: number } {
    const data = buf.getChannelData(0);
    const len = data.length;
    const bins = Math.min(PEAK_BINS, Math.max(1, len));
    const peaks = new Float32Array(bins * 2);
    const samplesPerBin = len / bins;
    for (let b = 0; b < bins; b++) {
        const s0 = Math.floor(b * samplesPerBin);
        const s1 = Math.min(len, Math.max(s0 + 1, Math.floor((b + 1) * samplesPerBin)));
        let min = 1;
        let max = -1;
        const step = Math.max(1, Math.floor((s1 - s0) / 16));
        for (let i = s0; i < s1; i += step) {
            const v = data[i];
            if (v < min) min = v;
            if (v > max) max = v;
        }
        if (min > max) { min = 0; max = 0; }
        peaks[b * 2] = min;
        peaks[b * 2 + 1] = max;
    }
    return { peaks, bins, duration: buf.duration };
}

// Decoded PCM (~21 MB per stereo minute) is the Edit view's real memory cost. Waveforms are
// drawn from backend peaks, and PCM is decoded on demand (clips around the playhead) and kept
// in an LRU within this budget. Buffers of sounding sources are never evicted.
const EDIT_AUDIO_BUDGET_BYTES = 300 * 1024 * 1024;
/** Clips audible within this window must be decoded before playback starts. */
const PLAY_PREP_AHEAD_SEC = 10;
/** Clips starting within this window get scheduled on the audio clock. */
const PLAY_SCHEDULE_AHEAD_SEC = 6;
/** Clips starting within this window are decoded in the background while playing. */
const PLAY_DECODE_AHEAD_SEC = 45;
const PEAK_CONCURRENCY = 3;

let bufferUseStamp = 0;
const bufferLastUse = new WeakMap<AudioBuffer, number>();
function markBufferUsed(b: AudioBuffer) {
    bufferLastUse.set(b, ++bufferUseStamp);
}
function bufferBytes(b: AudioBuffer) {
    return b.length * b.numberOfChannels * 4;
}

/** Over budget, evict least recently used audio, except what is sounding or needed around the
 *  playhead (so the budget may be exceeded when that window alone needs more). */
function enforceEditAudioBudget() {
    const pinned = new Set<AudioBuffer>();
    for (const s of activeSources) if (s.buffer) pinned.add(s.buffer);
    const neededKeys = new Set<string>();
    const ph = playheadSec.value;
    for (const c of clips.value) {
        if (!clipOverlaps(c, ph - 1, ph + PLAY_DECODE_AHEAD_SEC)) continue;
        neededKeys.add(c.path);
        const key = stretchKeyFor(c);
        if (key) neededKeys.add(key);
    }
    const entries: Array<{ map: Map<string, AudioBuffer>; key: string; buf: AudioBuffer }> = [];
    let total = 0;
    for (const map of [bufferCache, stretchCache]) {
        for (const [key, buf] of map) {
            total += bufferBytes(buf);
            if (!pinned.has(buf) && !neededKeys.has(key)) entries.push({ map, key, buf });
        }
    }
    if (total <= EDIT_AUDIO_BUDGET_BYTES) return;
    entries.sort((a, b) => (bufferLastUse.get(a.buf) || 0) - (bufferLastUse.get(b.buf) || 0));
    let evicted = 0;
    for (const e of entries) {
        if (total <= EDIT_AUDIO_BUDGET_BYTES) break;
        e.map.delete(e.key);
        total -= bufferBytes(e.buf);
        evicted++;
    }
    if (evicted > 0) requestWebviewGc();
}

let gcTimers: number[] = [];
/** JSC frees dropped AudioBuffers only on a full collection, which an idle page may not run
 *  for minutes; the desktop shell can trigger one (no-op in a plain browser). A second pass
 *  catches buffers that stopped source nodes still held during the first one. */
function requestWebviewGc(delayMs = 1500) {
    for (const t of gcTimers) window.clearTimeout(t);
    const send = () => {
        try { (window as any).ipc?.postMessage('gc'); } catch {}
    };
    gcTimers = [window.setTimeout(send, delayMs), window.setTimeout(send, delayMs + 4000)];
}

const peakPromises = new Map<string, Promise<void>>();
const peakFailures = new Set<string>();
/** Waveform peaks computed by the backend, so drawing never needs decoded PCM. */
function loadPeaks(path: string): Promise<void> {
    if (peaksCache.has(path) || peakFailures.has(path)) return Promise.resolve();
    const pending = peakPromises.get(path);
    if (pending) return pending;
    const epoch = audioCacheEpoch;
    const p = (async () => {
        try {
            const res = await fetch(`${httpUrl()}/peaks?path=${encodeURIComponent(path)}`);
            if (!res.ok) throw new Error(`HTTP ${res.status}`);
            const arr = await res.arrayBuffer();
            const dv = new DataView(arr);
            const duration = dv.getFloat32(0, true);
            const bins = dv.getUint32(4, true);
            if (bins === 0 || arr.byteLength < 12 + bins * 3) throw new Error('bad peaks');
            const raw = new Int8Array(arr, 12, bins * 3);
            const rawU = new Uint8Array(arr, 12, bins * 3);
            const peaks = new Float32Array(bins * 2);
            const rms = new Float32Array(bins);
            for (let b = 0; b < bins; b++) {
                peaks[b * 2] = raw[b * 3] / 127;
                peaks[b * 2 + 1] = raw[b * 3 + 1] / 127;
                rms[b] = rawU[b * 3 + 2] / 255;
            }
            if (epoch === audioCacheEpoch) peaksCache.set(path, { peaks, bins, duration, rms });
        } catch {
            // Backend could not decode it: the browser decoder builds the peaks instead
            try {
                await decodePath(path);
            } catch {
                if (epoch === audioCacheEpoch) peakFailures.add(path);
            }
        } finally {
            peakPromises.delete(path);
        }
    })();
    peakPromises.set(path, p);
    return p;
}

function stretchKeyFor(c: DawClip): string | undefined {
    const ratio = clipTempoRatio(c);
    const st = c.pitchSemitones || 0;
    if ((c.preservePitch && Math.abs(ratio - 1) > 0.002) || st !== 0) {
        return `${c.path}|${ratio.toFixed(4)}|${st}`;
    }
    return undefined;
}

// Drop audio no current clip references (deleted clips, old tempo/pitch variants); what is
// still referenced is bounded by enforceEditAudioBudget. Peaks are tiny and kept for drawing.
function pruneEditAudioCaches() {
    const usedPaths = new Set<string>();
    const usedStretch = new Set<string>();
    for (const c of clips.value) {
        usedPaths.add(c.path);
        const key = stretchKeyFor(c);
        if (key) usedStretch.add(key);
    }
    for (const key of Array.from(bufferCache.keys())) {
        if (!usedPaths.has(key)) bufferCache.delete(key);
    }
    // Peaks are a few KB each: also keep them for clips that undo/redo can bring back
    const peakPaths = new Set(usedPaths);
    for (const snap of [...undoStack.value, ...redoStack.value]) {
        for (const c of snap.clips || []) peakPaths.add(c.path);
    }
    for (const key of Array.from(peaksCache.keys())) {
        if (!peakPaths.has(key)) peaksCache.delete(key);
    }
    for (const key of Array.from(stretchCache.keys())) {
        if (!usedStretch.has(key)) stretchCache.delete(key);
    }
}

let pruneTimer: number | undefined;
function schedulePruneEditAudioCaches() {
    if (pruneTimer) window.clearTimeout(pruneTimer);
    pruneTimer = window.setTimeout(() => {
        pruneTimer = undefined;
        pruneEditAudioCaches();
    }, 1500);
}

// Bumped when the editor releases its audio; decodes started before that must not refill caches.
let audioCacheEpoch = 0;

const decodePromises = new Map<string, Promise<AudioBuffer>>();

function decodePath(path: string): Promise<AudioBuffer> {
    const cached = bufferCache.get(path);
    if (cached) {
        markBufferUsed(cached);
        if (!peaksCache.has(path)) {
            peaksCache.set(path, buildPeaks(cached));
        }
        return Promise.resolve(cached);
    }
    const pending = decodePromises.get(path);
    if (pending) return pending;
    const epoch = audioCacheEpoch;
    let p: Promise<AudioBuffer> | undefined = undefined;
    p = (async () => {
        try {
            const res = await fetch(`${httpUrl()}/audio?path=${encodeURIComponent(path)}`);
            if (!res.ok) throw new Error(`HTTP ${res.status}`);
            const arr = await res.arrayBuffer();
            const buf = await decodeAudioDataSafe(arr, () => ensureEditCtx());
            if (epoch !== audioCacheEpoch) return buf;
            if (!peaksCache.has(path)) {
                peaksCache.set(path, buildPeaks(buf));
            }
            bufferCache.set(path, buf);
            markBufferUsed(buf);
            enforceEditAudioBudget();
            return buf;
        } finally {
            if (decodePromises.get(path) === p) decodePromises.delete(path);
        }
    })();
    decodePromises.set(path, p);
    return p;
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
        const startAt = atSec ?? Math.max(0, markerSec.value);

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
        $q.notify({ message: t('edit.loadClipFailed', { error: translateError(e?.message || e) }), color: 'negative', position: 'top-right' });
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
            $q.notify({ message: t('edit.selectionCopied'), color: 'primary', textColor: 'black', position: 'top-right', timeout: 1200 });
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
    $q.notify({ message: selClips.length > 1 ? t('edit.clipsCopied', { count: selClips.length }) : t('edit.clipCopied'), color: 'primary', textColor: 'black', position: 'top-right', timeout: 1200 });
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
    restartIfPlaying();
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
        title: t('edit.trackNameTitle'),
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

function renameClip(c: DawClip) {
    $q.dialog({
        title: t('edit.renameClip'),
        color: 'primary',
        prompt: { model: c.name, type: 'text', color: 'primary' },
        cancel: { color: 'grey-4', flat: true },
    }).onOk((name: string) => {
        const clean = (name || '').trim();
        if (!clean || clean === c.name) return;
        pushHistory();
        c.name = clean;
        draw();
        scheduleAutoSave();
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
    if (playing.value) {
        pausePlayback();
    } else {
        if (!playFromPlayheadOnce) {
            playheadSec.value = markerSec.value;
        }
        playFromPlayheadOnce = false;
        startPlayback();
    }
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
    if (cached) {
        markBufferUsed(cached);
        return cached;
    }
    const existing = stretchPromises.get(key);
    if (existing) return existing;

    const epoch = audioCacheEpoch;
    const p = (async () => {
        const ctx = await ensureEditCtx();
        decodingCount.value += 1;
        try {
            const res = await fetch(`${httpUrl()}/audio_stretch?path=${encodeURIComponent(path)}&ratio=${ratio.toFixed(5)}&semitones=${semitones}`);
            if (!res.ok) throw new Error(`HTTP ${res.status}`);
            const arr = await res.arrayBuffer();
            const buf = await ctx.decodeAudioData(arr);
            if (epoch === audioCacheEpoch) {
                stretchCache.set(key, buf);
                markBufferUsed(buf);
                enforceEditAudioBudget();
            }
            return buf;
        } finally {
            decodingCount.value = Math.max(0, decodingCount.value - 1);
            stretchPromises.delete(key);
        }
    })();
    stretchPromises.set(key, p);
    return p;
}

function clipOverlaps(c: DawClip, t0: number, t1: number) {
    const start = c.timelineStart;
    return start + clipTimelineDuration(c) > t0 && start < t1;
}

/** Decode what a clip plays: its time-stretched copy when it needs one (raw only as fallback). */
function ensureClipAudio(c: DawClip): Promise<unknown> {
    const key = stretchKeyFor(c);
    if (key) {
        if (stretchCache.has(key)) return Promise.resolve();
        return decodeStretchedPath(c.path, clipTempoRatio(c), c.pitchSemitones || 0)
            .catch(() => decodePath(c.path))
            .catch(() => undefined);
    }
    if (bufferCache.has(c.path)) return Promise.resolve();
    return decodePath(c.path).catch(() => undefined);
}

const scheduledClipIds = new Set<string>();
const requestedClipIds = new Set<string>();
let lastScheduleCheck = 0;

/** Schedule clips starting soon (decoding further ones ahead); `fromTl` is the earliest
 *  timeline point a late clip may still start from. */
function scheduleUpcomingClips(ctx: AudioContext, curTl: number, fromTl: number) {
    for (const c of clips.value) {
        if (scheduledClipIds.has(c.id)) continue;
        const start = c.timelineStart;
        if (start + clipTimelineDuration(c) <= curTl) continue;
        if (start > curTl + PLAY_SCHEDULE_AHEAD_SEC) {
            if (start <= curTl + PLAY_DECODE_AHEAD_SEC && !requestedClipIds.has(c.id)) {
                requestedClipIds.add(c.id);
                ensureClipAudio(c);
            }
            continue;
        }
        if (scheduleClip(ctx, c, fromTl)) {
            scheduledClipIds.add(c.id);
        } else if (!requestedClipIds.has(c.id)) {
            requestedClipIds.add(c.id);
            ensureClipAudio(c);
        }
    }
}

/** WebKit keeps stopped source nodes reachable until their AudioContext closes; dropping the
 *  node's buffer lets an evicted AudioBuffer actually be freed. */
function releaseSourceBuffer(s: AudioBufferSourceNode) {
    try { s.buffer = null; } catch {}
}

/** Returns false when the clip's audio is not decoded yet. */
function scheduleClip(ctx: AudioContext, c: DawClip, fromTl: number): boolean {
    const mix = trackMixNodes.get(c.trackId);
    if (!mix) return true;
    const ratio = clipTempoRatio(c);
    const key = stretchKeyFor(c);
    const stretchedBuf = key ? stretchCache.get(key) : undefined;
    const buf = stretchedBuf || bufferCache.get(c.path);
    if (!buf) return false;
    markBufferUsed(buf);
    const usingStretched = !!stretchedBuf;

    const clipLen = clipTimelineDuration(c);
    const startTl = Math.max(c.timelineStart, fromTl);
    if (c.timelineStart + clipLen <= startTl) return true;
    const when = Math.max(ctx.currentTime, playStartCtxTime + (startTl - playStartTimelineSec));
    const offsetInClip = Math.max(0, startTl - c.timelineStart);
    const playDur = clipLen - offsetInClip;
    if (playDur <= 0.01) return true;

    const rawOffset = usingStretched
        ? (c.trimStart / ratio) + offsetInClip
        : c.trimStart + offsetInClip * ratio;
    const bufferOffset = Math.max(0, Math.min(Math.max(0, buf.duration - 0.02), rawOffset));
    const rawPlayLen = usingStretched ? playDur : playDur * ratio;
    const playLen = Math.max(0.01, Math.min(buf.duration - bufferOffset, rawPlayLen));

    const src = ctx.createBufferSource();
    src.buffer = buf;
    if (!usingStretched && Math.abs(ratio - 1) > 0.002) {
        src.playbackRate.setValueAtTime(ratio, when);
    }
    const clipGain = ctx.createGain();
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
    connectClipWithFx(ctx, buf, c, clipGain, mix.gain);
    // Finished sources stop pinning their buffer, so the budget can evict it
    src.onended = () => {
        const i = activeSources.indexOf(src);
        if (i >= 0) activeSources.splice(i, 1);
        releaseSourceBuffer(src);
    };
    src.start(when, bufferOffset, playLen);
    activeSources.push(src);
    return true;
}

async function startPlayback(forceRecreate = false, stallRetries = 2) {
    if (clips.value.length === 0) return;
    await ensureEditCtx(forceRecreate);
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
        playheadSec.value = 0;
    }

    // Only clips audible in the first seconds must be decoded before starting; the rest is
    // decoded and scheduled while playing, so memory stays within the budget.
    const startTl = playheadSec.value;
    const prepTasks = clips.value
        .filter(c => clipOverlaps(c, startTl, startTl + PLAY_PREP_AHEAD_SEC))
        .map(c => ensureClipAudio(c));
    if (prepTasks.length > 0) {
        decodingCount.value += 1;
        try {
            await Promise.all(prepTasks);
        } finally {
            decodingCount.value = Math.max(0, decodingCount.value - 1);
        }
        if (mySeq !== playSessionSeq) return;
    }

    const ctx = await ensureEditCtx();
    if (mySeq !== playSessionSeq) return;

    const now = ctx.currentTime;
    playStartCtxTime = now;
    playStartTimelineSec = startTl;
    playing.value = true;
    scheduledClipIds.clear();
    requestedClipIds.clear();
    lastScheduleCheck = now;

    for (const tr of tracks.value) {
        const trGain = ctx.createGain();
        const trPan = ctx.createStereoPanner();
        const volDb = Number(tr.volumeDb) || 0;
        const panVal = Math.max(-1, Math.min(1, Number(tr.pan) || 0));
        trGain.gain.setValueAtTime(isTrackAudible(tr) ? Math.pow(10, volDb / 20) : 0, now);
        trPan.pan.setValueAtTime(panVal, now);
        trGain.connect(trPan);
        trPan.connect(ctx.destination);
        trackMixNodes.set(tr.id, { gain: trGain, pan: trPan });
    }
    scheduleUpcomingClips(ctx, startTl, startTl);

    markAudioStart();
    tick();

    if (stallRetries > 0) {
        cancelClockWatch = watchAudioClock(
            ctx,
            () => mySeq === playSessionSeq && playing.value,
            () => {
                startPlayback(true, stallRetries - 1);
            },
        );
    }
}

function pausePlayback() {
    if (!playing.value || !audioCtx) return;
    playheadSec.value = Math.min(arrangementEndSec.value, playStartTimelineSec + (audioCtx.currentTime - playStartCtxTime));
    stopSourcesOnly();
    playing.value = false;
    playFromPlayheadOnce = false;
    draw();
}

function stopPlayback() {
    stopSourcesOnly();
    playing.value = false;
    playFromPlayheadOnce = true;
    playheadSec.value = 0;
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
    markAudioStop();
    playSessionSeq++;
    cancelClockWatch?.();
    cancelClockWatch = null;
    if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = undefined;
    }
    for (const s of activeSources) {
        try { s.stop(); } catch {}
        s.disconnect();
        releaseSourceBuffer(s);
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
    if (staticLayer) {
        staticLayer.width = 0;
        staticLayer.height = 0;
        staticLayer = null;
    }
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
                playheadSec.value = 0;
                startPlayback();
                return;
            } else {
                stopPlayback();
                return;
            }
        }
    }
    if (audioCtx.currentTime - lastScheduleCheck >= 0.25) {
        lastScheduleCheck = audioCtx.currentTime;
        scheduleUpcomingClips(audioCtx, cur, cur + 0.12);
    }
    scheduleMetronome(cur);
    playheadSec.value = cur;
    renderPlaybackFrame();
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
    if (isAltScroll(e)) {
        setScrollY(scrollY.value + wheelDeltaPx(e));
        return;
    }
    const scale = e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? 400 : 1;
    const dx = e.deltaX * scale;
    const dy = e.deltaY * scale;
    const rect = canvasRef.value.getBoundingClientRect();
    const span = viewEnd.value - viewStart.value;
    if (e.shiftKey || Math.abs(dx) > Math.abs(dy)) {
        const delta = ((dx || dy) / rect.width) * span * 0.5;
        viewStart.value = Math.max(0, viewStart.value + delta);
        viewEnd.value = viewStart.value + span;
    } else {
        const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const anchor = viewStart.value + ratio * span;
        const factor = dy > 0 ? 1.2 : 0.8;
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

type DragMode = 'playhead' | 'marker' | 'pan' | 'select' | 'rangeL' | 'rangeR' | 'marquee' | 'move' | 'trimL' | 'trimR' | 'fadeIn' | 'fadeOut' | null;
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
        if (playing.value) {
            playFromPlayheadOnce = false;
            startPlayback();
        } else {
            playFromPlayheadOnce = true;
            draw();
        }
        return;
    }

    const mx = xFromSec(markerSec.value, w);
    if (!multiKey && y >= RULER_H && y <= RULER_H + 10 && Math.abs(x - mx) <= 8) {
        dragMode = 'marker';
        markerSec.value = Math.max(0, snap(secFromX(x, w)));
        playFromPlayheadOnce = false;
        draw();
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
                playFromPlayheadOnce = false;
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
            playFromPlayheadOnce = false;
            draw();
            return;
        }
    }

    // Dragging from outside any clip (empty lane or below tracks) grabs the marker or starts a multi-track marquee box
    if (!multiKey && Math.abs(x - mx) <= 6) {
        dragMode = 'marker';
        markerSec.value = Math.max(0, snap(secFromX(x, w)));
        playFromPlayheadOnce = false;
        draw();
        return;
    }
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
        const rect = canvasRef.value.getBoundingClientRect();
        const x = e.clientX - rect.left;
        const y = e.clientY - rect.top;
        const mx = xFromSec(markerSec.value, rect.width);
        if (y >= RULER_H && y <= RULER_H + 10 && Math.abs(x - mx) <= 8) {
            canvasRef.value.style.cursor = 'ew-resize';
            return;
        }
        if (rangeSelection.value && rangeSelection.value.endSec > rangeSelection.value.startSec) {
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
        draw();
        return;
    }

    if (dragMode === 'marker') {
        markerSec.value = Math.max(0, snap(curSec));
        playFromPlayheadOnce = false;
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
            playFromPlayheadOnce = false;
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
    const wasMoved = dragMoved;
    pendingClickCollapseId = null;
    dragMoved = false;
    if (dragSnapshot && ['move', 'trimL', 'trimR', 'fadeIn', 'fadeOut'].includes(dragMode ?? '')) {
        if (JSON.stringify(dragSnapshot.clips) !== JSON.stringify(clips.value)) {
            pushHistory(dragSnapshot);
        }
    }
    dragSnapshot = null;
    if (dragMode === 'marquee') {
        if (!wasMoved && canvasRef.value) {
            markerSec.value = Math.max(0, snap(secFromX(dragStartX, canvasRef.value.getBoundingClientRect().width)));
            playFromPlayheadOnce = false;
        }
        marqueeBox.value = undefined;
        marqueeBaseIds = [];
        draw();
    } else if ((dragMode === 'select' || dragMode === 'rangeL' || dragMode === 'rangeR') && rangeSelection.value) {
        if (rangeSelection.value.endSec - rangeSelection.value.startSec < 0.02) {
            rangeSelection.value = undefined;
        } else {
            markerSec.value = rangeSelection.value.startSec;
            playFromPlayheadOnce = false;
        }
        draw();
    } else if (dragMode && dragMode !== 'marker' && dragMode !== 'pan' && playing.value) {
        startPlayback();
    }
    dragMode = null;
    dragClip = null;
    dragOrigClips = [];
}

// draw() is called from many handlers (often several times per input event), so it only
// schedules one render per animation frame. During playback, tick() reuses a cached copy
// of everything except the playhead instead of repainting all lanes and waveforms.
let drawRaf: number | undefined;
let staticDirty = true;
let staticLayer: HTMLCanvasElement | null = null;
let playFrameCount = 0;
const PLAY_FULL_REDRAW_EVERY = 15;

function draw() {
    staticDirty = true;
    if (drawRaf !== undefined) return;
    drawRaf = requestAnimationFrame(() => {
        drawRaf = undefined;
        renderCanvas();
    });
}

function cancelScheduledDraw() {
    if (drawRaf !== undefined) {
        cancelAnimationFrame(drawRaf);
        drawRaf = undefined;
    }
}

/// Render for one playback frame: full repaint only when something else changed
function renderPlaybackFrame() {
    const canvas = canvasRef.value;
    const wrap = canvasWrap.value;
    playFrameCount++;
    if (!canvas || !wrap || staticDirty || !staticLayer
        || staticLayer.width !== canvas.width || staticLayer.height !== canvas.height
        || playFrameCount % PLAY_FULL_REDRAW_EVERY === 0) {
        cancelScheduledDraw();
        renderCanvas();
        return;
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const dpr = window.devicePixelRatio || 1;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.drawImage(staticLayer, 0, 0);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    drawPlayhead(ctx, canvas.width / dpr, canvas.height / dpr);
}

function drawPlayhead(ctx: CanvasRenderingContext2D, w: number, h: number) {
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

function renderCanvas() {
    staticDirty = false;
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
    const timeSteps = [0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600];
    const targetTickSec = span / Math.max(4, Math.floor(w / 85));
    const timeStep = timeSteps.find(s => s >= targetTickSec) ?? 3600;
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
        const totalSec = Math.floor(t);
        const h = Math.floor(totalSec / 3600);
        const m = Math.floor((totalSec % 3600) / 60);
        const s = totalSec % 60;
        const label = h > 0
            ? `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
            : `${m}:${String(s).padStart(2, '0')}`;
        ctx.fillText(label, x + 3, 27);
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

        // Waveform inside clip (uses lightweight peaksCache so graphics never disappear on AudioBuffer eviction)
        const pk = peaksCache.get(c.path);
        const buf = pk ? undefined : bufferCache.get(c.path);
        if (!pk && !buf && !peakPromises.has(c.path) && !peakFailures.has(c.path)) {
            loadPeaks(c.path).then(() => draw());
        }
        if ((pk || buf) && cw > 2) {
            const gainScale = Math.min(2.2, Math.pow(10, (c.gainDb + tr.volumeDb) / 20));
            const midY = cy + headH + waveH / 2;
            const drawStart = Math.max(0, Math.floor(cx));
            const drawEnd = Math.min(w, Math.ceil(cx + cw));
            ctx.fillStyle = tr.muted ? '#777' : clipColor;
            const srcLen = Math.max(0.05, c.trimEnd - c.trimStart);

            if (pk && pk.duration > 0) {
                const { peaks, bins, duration, rms } = pk;
                const amp = waveH * 0.44;
                // One column per device pixel: sharp on Retina instead of 2px-wide steps
                const dpr = Math.max(1, Math.min(3, Math.round(window.devicePixelRatio || 1)));
                const colW = 1 / dpr;
                const n = Math.max(0, Math.ceil((drawEnd - drawStart) * dpr));
                const mins = new Float32Array(n);
                const maxs = new Float32Array(n);
                const rmss = rms ? new Float32Array(n) : undefined;
                const cwSafe = Math.max(1, cw);
                for (let k = 0; k < n; k++) {
                    const x0 = drawStart + k * colW;
                    const bf0 = ((c.trimStart + ((x0 - cx) / cwSafe) * srcLen) / duration) * bins;
                    const bf1 = ((c.trimStart + ((x0 + colW - cx) / cwSafe) * srcLen) / duration) * bins;
                    let min: number;
                    let max: number;
                    let r = 0;
                    if (bf1 - bf0 < 1) {
                        // Zoomed in past the peak resolution: interpolate instead of drawing steps
                        const pos = Math.max(0, Math.min(bins - 1, (bf0 + bf1) / 2 - 0.5));
                        const i0 = Math.floor(pos);
                        const i1 = Math.min(bins - 1, i0 + 1);
                        const f = pos - i0;
                        min = peaks[i0 * 2] + (peaks[i1 * 2] - peaks[i0 * 2]) * f;
                        max = peaks[i0 * 2 + 1] + (peaks[i1 * 2 + 1] - peaks[i0 * 2 + 1]) * f;
                        if (rms) r = rms[i0] + (rms[i1] - rms[i0]) * f;
                    } else {
                        const b0 = Math.max(0, Math.min(bins - 1, Math.floor(bf0)));
                        const b1 = Math.max(b0 + 1, Math.min(bins, Math.ceil(bf1)));
                        min = 1;
                        max = -1;
                        let sq = 0;
                        for (let b = b0; b < b1; b++) {
                            const lo = peaks[b * 2];
                            const hi = peaks[b * 2 + 1];
                            if (lo < min) min = lo;
                            if (hi > max) max = hi;
                            if (rms) sq += rms[b] * rms[b];
                        }
                        if (min > max) { min = 0; max = 0; }
                        if (rms) r = Math.sqrt(sq / (b1 - b0));
                    }
                    mins[k] = min;
                    maxs[k] = max;
                    if (rmss) rmss[k] = r;
                }
                // Peaks as a darker opaque envelope (the grid must not show through the
                // waveform), RMS in the full clip color as the body, like a DAW waveform
                const baseColor = tr.muted ? '#777777' : clipColor;
                ctx.fillStyle = rmss ? shadeColor(baseColor, 0.45) : baseColor;
                for (let k = 0; k < n; k++) {
                    const yt = midY - Math.min(1, maxs[k] * gainScale) * amp;
                    const yb = midY - Math.max(-1, mins[k] * gainScale) * amp;
                    ctx.fillRect(drawStart + k * colW, yt, colW, Math.max(colW, yb - yt));
                }
                if (rmss) {
                    ctx.fillStyle = baseColor;
                    for (let k = 0; k < n; k++) {
                        const h = Math.min(1, rmss[k] * gainScale * 1.15) * amp;
                        if (h < 0.25) continue;
                        ctx.fillRect(drawStart + k * colW, midY - h, colW, h * 2);
                    }
                }
            } else if (buf) {
                const data = buf.getChannelData(0);
                const sr = buf.sampleRate;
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

    // Track lane name pills on bottom edge of timeline when Explorer / Playlists is active in left sidebar
    if (leftPanelMode.value !== 'tracks') {
        tracks.value.forEach((tr, ti) => {
            const y0 = RULER_H + ti * TRACK_H - scrollY.value;
            if (y0 + TRACK_H < RULER_H || y0 > h) return;
            const label = formatTrackDisplayName(tr.name);
            ctx.font = 'bold 11px sans-serif';
            const tw = Math.min(180, Math.ceil(ctx.measureText(label).width));
            const pillW = tw + 18;
            const pillH = 18;
            const pillY = y0 + TRACK_H - pillH - 4;
            ctx.fillStyle = 'rgba(18, 19, 22, 0.82)';
            ctx.fillRect(6, pillY, pillW, pillH);
            ctx.fillStyle = getTrackVerticalColor(tr);
            ctx.fillRect(6, pillY, 3, pillH);
            ctx.fillStyle = '#e5e7eb';
            ctx.fillText(label, 14, pillY + 13, tw);
        });
    }

    // External track drag-and-drop insertion overlay
    if (externalDrag.value?.active && externalDrag.value.overCanvas) {
        const ti = externalDrag.value.targetTrackIdx;
        const y0 = RULER_H + ti * TRACK_H - scrollY.value;
        const dx = Math.max(0, Math.min(w, xFromSec(externalDrag.value.targetSec, w)));
        const dropCol = $1t.settings.value.primaryColor || '#00D2BF';
        ctx.fillStyle = 'rgba(0, 210, 191, 0.14)';
        ctx.fillRect(0, y0 + 1, w, TRACK_H - 2);
        ctx.strokeStyle = dropCol;
        ctx.lineWidth = 1.5;
        ctx.setLineDash([5, 4]);
        ctx.strokeRect(1, y0 + 1, w - 2, TRACK_H - 2);
        ctx.setLineDash([]);

        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.moveTo(dx, y0);
        ctx.lineTo(dx, y0 + TRACK_H);
        ctx.stroke();

        const targetLabel = `${tracks.value[ti]?.name || t('edit.newTrackDrop')} · ${fmtTime(externalDrag.value.targetSec)}`;
        ctx.font = 'bold 11px monospace';
        const pillW = Math.min(240, ctx.measureText(targetLabel).width + 14);
        const pillX = dx + 8 + pillW > w ? Math.max(4, dx - pillW - 8) : dx + 8;
        const pillY = Math.max(RULER_H + 4, y0 + 8);
        ctx.fillStyle = 'rgba(15, 17, 21, 0.92)';
        ctx.fillRect(pillX, pillY, pillW, 20);
        ctx.strokeStyle = dropCol;
        ctx.lineWidth = 1;
        ctx.strokeRect(pillX, pillY, pillW, 20);
        ctx.fillStyle = '#ffffff';
        ctx.fillText(targetLabel, pillX + 7, pillY + 14, pillW - 14);
        ctx.lineWidth = 1;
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

    // Keep a copy of everything but the playhead for cheap playback frames
    if (playing.value) {
        if (!staticLayer) staticLayer = document.createElement('canvas');
        if (staticLayer.width !== canvas.width || staticLayer.height !== canvas.height) {
            staticLayer.width = canvas.width;
            staticLayer.height = canvas.height;
        }
        const sctx = staticLayer.getContext('2d');
        if (sctx) {
            sctx.setTransform(1, 0, 0, 1, 0, 0);
            sctx.clearRect(0, 0, staticLayer.width, staticLayer.height);
            sctx.drawImage(canvas, 0, 0);
        }
    }

    drawPlayhead(ctx, w, h);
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
        $q.notify({ message: t('edit.noActiveClipsExport'), color: 'warning', textColor: 'black', position: 'top-right' });
        return;
    }
    exporting.value = true;
    $1t.send('editMixdown', {
        clips: active,
        format: exportFormat.value,
        normalize: normalize.value,
        outputDir: resolvedEditsExportDir.value,
        outputName: exportFileName.value.trim() || 'mixdown',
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

function onEditKeyUp(e: KeyboardEvent) {
    altKeyDown = e.altKey && e.key !== 'Alt';
    metaKeyDown = e.metaKey && e.key !== 'Meta';
}

function onEditWindowBlur() {
    altKeyDown = false;
    metaKeyDown = false;
}

function onKeyDown(e: KeyboardEvent) {
    altKeyDown = e.altKey || e.key === 'Alt';
    metaKeyDown = e.metaKey || e.key === 'Meta';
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
        if (allClips.value.length > 0) openExportDialog();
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

function clearEditAudioCaches() {
    audioCacheEpoch += 1;
    bufferCache.clear();
    stretchCache.clear();
    stretchPromises.clear();
    decodePromises.clear();
    peakPromises.clear();
    peakFailures.clear();
    peaksCache.clear();
}

/** Free everything a loaded project holds (decoded audio, stretch copies, peaks, history,
 *  audio graph and context) so going back to the project list returns the memory. */
function releaseEditorResources() {
    stopPlayback();
    clearEditAudioCaches();
    requestWebviewGc(500);
    if (pruneTimer) {
        window.clearTimeout(pruneTimer);
        pruneTimer = undefined;
    }
    undoStack.value = [];
    redoStack.value = [];
    reverbIr = undefined;
    trackMixNodes.clear();
    if (audioCtx) {
        const old = audioCtx;
        audioCtx = undefined;
        old.close().catch(() => {});
    }
}

function closeProjectToHub() {
    if (currentProjectId.value) {
        saveCurrentProject();
    }
    releaseEditorResources();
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
    const projectId = currentProjectId.value;
    if (!projectId) return Promise.resolve(path);
    return new Promise((resolve) => {
        const list = importWaiters.get(path) ?? [];
        list.push(resolve);
        importWaiters.set(path, list);
        $1t.send('editImportAudio', {
            projectId,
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
    const switchingProject = !!currentProjectId.value && currentProjectId.value !== proj.id;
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

    if (switchingProject) {
        clearEditAudioCaches();
    }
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
    playFromPlayheadOnce = false;

    const uniquePaths = Array.from(new Set(clips.value.map(c => c.path)));
    if (uniquePaths.length > 0) {
        // Only waveform peaks are loaded up front; PCM is decoded on demand (see
        // enforceEditAudioBudget), starting with what plays right at the playhead.
        decodingCount.value += uniquePaths.length;
        const queue = uniquePaths.slice();
        const openedId = proj.id;
        const worker = async () => {
            while (queue.length > 0) {
                const p = queue.shift()!;
                try {
                    if (currentProjectId.value === openedId) await loadPeaks(p);
                } catch {}
                decodingCount.value = Math.max(0, decodingCount.value - 1);
            }
        };
        await Promise.all(Array.from({ length: Math.min(PEAK_CONCURRENCY, queue.length) }, worker));
        if (currentProjectId.value === openedId) {
            const ph = playheadSec.value;
            for (const c of clips.value) {
                if (clipOverlaps(c, ph, ph + PLAY_PREP_AHEAD_SEC)) ensureClipAudio(c);
            }
        }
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
        await addClipFromPath(activeTrackId.value, p, markerSec.value);
    }
}

watch([tracks, clips, bpm, gridDiv, snapToGrid, loop], () => {
    scheduleAutoSave();
}, { deep: true });

watch(() => clips.value.map(c => stretchKeyFor(c) ?? c.path).join('\n'), () => {
    schedulePruneEditAudioCaches();
});

watch([bpm, gridDiv], () => {
    if (Number(bpm.value) > 0) draw();
});

watch(() => $1t.editPath.value, (p) => {
    if (p) {
        if (currentProjectId.value) {
            addClipFromPath(activeTrackId.value, p, markerSec.value);
        } else {
            pendingQuickTagPath = p;
        }
        $1t.editPath.value = undefined;
    }
});

onMounted(() => {
    const onEditEvent = (json: EventsWithPrefix<'edit'>) => {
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
                $q.notify({ message: t('edit.keyAnalysisFailed', { error: translateError(json.error) }), color: 'warning', textColor: 'black', position: 'top-right', timeout: 3000 });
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
                    message: t('edit.mixdownExported', { path: json.outputPath }),
                    color: 'positive',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 4500,
                });
                if ($1t.settings.value.path) $1t.loadQuickTag();
            } else if (json.status === 'error') {
                $q.notify({
                    message: t('edit.exportFailed', { error: backendError(json) }),
                    color: 'negative',
                    position: 'top-right',
                    timeout: 5000,
                });
            }
        }
    };
    useServerEvents('edit', onEditEvent);

    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('keyup', onEditKeyUp, true);
    window.addEventListener('blur', onEditWindowBlur);
    window.addEventListener('resize', draw);

    loadProjectFolders();
    fetchStemModels();
    offEditStemsListeners = [
        onStemsDone((job, stems) => {
            if (job.context !== 'edit') return;
            if (job.jobId === editStemsJobId.value) editStemsJobId.value = null;
            applyEditStems(job.clipId, stems);
        }),
        onStemsError((job, error, cancelled) => {
            if (!job || job.context !== 'edit') return;
            if (job.jobId === editStemsJobId.value) editStemsJobId.value = null;
            $q.notify(cancelled
                ? { message: t('stems.cancelled'), color: 'grey-8', position: 'top-right' }
                : { message: t('stems.error', { error }), color: 'negative', position: 'top-right' });
        }),
    ];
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
    unregisterEditAudioReset();
    // The global socket handler would otherwise keep this whole component scope alive
    cancelScheduledDraw();
    if (pruneTimer) {
        window.clearTimeout(pruneTimer);
        pruneTimer = undefined;
    }
    if (tapPulseTimer) {
        window.clearTimeout(tapPulseTimer);
        tapPulseTimer = undefined;
    }
    cancelClockWatch?.();
    cancelClockWatch = null;
    offEditStemsListeners.forEach(off => off());
    offEditStemsListeners = [];
    leftResizeCleanup?.();
    externalDragCleanup?.();
    canvasResizeObserver?.disconnect();
    canvasResizeObserver = null;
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
    clearEditAudioCaches();
    reverbIr = undefined;
    if (audioCtx) {
        audioCtx.close().catch(() => {});
        audioCtx = undefined;
    }
    window.removeEventListener('keydown', onKeyDown, true);
    window.removeEventListener('keyup', onEditKeyUp, true);
    window.removeEventListener('blur', onEditWindowBlur);
    window.removeEventListener('resize', draw);
});
</script>

<style scoped>
.edit-root {
    height: calc(100vh - 60px);
    background: #121316;
    user-select: none;
}
.edit-project-title {
    min-height: 32px;
    flex-shrink: 0;
    background: #141518;
    font-size: var(--fs-lg);
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}
.edit-toolbar {
    background: #141518;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-lcd {
    background: #0e0f12;
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-sm);
    font-size: var(--fs-sm);
    font-variant-numeric: tabular-nums;
    width: 228px;
    min-width: 228px;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    white-space: nowrap;
}
.edit-lcd.edit-lcd-hours {
    width: 288px;
    min-width: 288px;
}
.edit-lcd-time {
    display: inline-block;
    width: 9ch;
    text-align: left;
    flex-shrink: 0;
}
.edit-lcd.edit-lcd-hours .edit-lcd-time {
    width: 12ch;
}
.edit-lcd-total {
    text-align: left;
}
.edit-lcd-sep {
    display: inline-block;
    padding: 0 3px;
    flex-shrink: 0;
}
.edit-lcd-bar {
    display: inline-block;
    width: 5.5ch;
    margin-left: 8px;
    text-align: left;
    flex-shrink: 0;
}
.edit-lcd.edit-lcd-hours .edit-lcd-bar {
    width: 6.5ch;
}
.edit-hscroll {
    height: 16px;
    background: #141518;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-hscroll-track {
    height: 10px;
    background: #10101044;
    border-radius: var(--radius-sm);
    cursor: pointer;
}
.edit-hscroll-thumb {
    position: absolute;
    top: 1px;
    height: 8px;
    background: #363636;
    border-radius: var(--radius-sm);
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
    border-radius: var(--radius-sm);
    cursor: pointer;
}
.edit-vscroll-thumb {
    position: absolute;
    left: 1px;
    width: 6px;
    background: #363636;
    border-radius: var(--radius-sm);
    cursor: pointer;
}
.edit-vscroll-thumb:hover {
    background: #404040;
}
.edit-arrangement {
    min-height: 0;
    min-width: 0;
    overflow: hidden;
}
.edit-track-headers {
    flex-shrink: 0;
    overflow: hidden;
    box-sizing: border-box;
    background: #141518;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
}
.edit-tracks-scroll {
    overflow-y: auto;
    overflow-x: hidden;
    min-height: 0;
    width: 100%;
}
.edit-ruler-corner {
    height: 34px;
    background: #121316;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    overflow: hidden;
    flex-shrink: 0;
}
.edit-mode-strip {
    height: 24px;
}
.edit-mode-btn {
    height: 22px;
    padding: 0 5px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: #8f95a3;
    font-size: var(--fs-xs);
    font-weight: 600;
    cursor: pointer;
    min-width: 0;
    transition: background 0.12s ease, color 0.12s ease, border-color 0.12s ease;
}
.edit-mode-btn:hover {
    color: #e5e7eb;
    background: rgba(255, 255, 255, 0.06);
}
.edit-mode-btn-active {
    color: var(--q-primary);
    background: rgba(0, 210, 191, 0.12);
    border-color: rgba(0, 210, 191, 0.35);
}
.edit-panel-resizer {
    width: 5px;
    flex-shrink: 0;
    cursor: col-resize;
    background: transparent;
    border-right: 1px solid rgba(255, 255, 255, 0.05);
    transition: background 0.12s ease;
}
.edit-panel-resizer:hover,
.edit-panel-resizer-active {
    background: rgba(0, 210, 191, 0.38);
}
.edit-track-header {
    height: 96px;
    width: 100%;
    max-width: 100%;
    box-sizing: border-box;
    overflow: hidden;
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
    border-radius: var(--radius-sm);
    flex-shrink: 0;
}
.edit-track-name {
    display: block;
    flex: 0 1 auto;
    min-width: 0;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}
.edit-side-browser {
    background: #141518;
}
.edit-side-nav {
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    background: #121316;
}
.edit-side-filter :deep(.q-field__control) {
    min-height: 28px;
    height: 28px;
    font-size: var(--fs-sm);
}
.edit-side-pl-tree {
    max-height: 38%;
    flex-shrink: 0;
}
.edit-side-item {
    height: 30px;
    border-radius: var(--radius-sm);
    overflow: hidden;
}
.edit-side-item:hover {
    background: rgba(255, 255, 255, 0.06);
}
.edit-side-item-active {
    background: rgba(0, 210, 191, 0.14);
    color: #ffffff;
}
.edit-side-pl-track {
    height: 38px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.04);
    overflow: hidden;
}
.edit-side-pl-track:hover {
    background: rgba(255, 255, 255, 0.06);
}
.edit-side-draggable {
    cursor: grab;
}
.edit-side-draggable:active {
    cursor: grabbing;
}
.edit-side-track-missing {
    opacity: 0.45;
}
.edit-side-add-btn {
    opacity: 0.55;
    flex-shrink: 0;
}
.edit-side-item:hover .edit-side-add-btn,
.edit-side-pl-track:hover .edit-side-add-btn {
    opacity: 1;
}
.edit-ext-drag-ghost {
    position: fixed;
    z-index: 9999;
    pointer-events: none;
    background: rgba(20, 22, 28, 0.94);
    border: 1px solid rgba(0, 210, 191, 0.55);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.5);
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
    border-radius: var(--radius-sm);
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
    gap: var(--space-4);
}
.edit-hub-card {
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-md);
    padding: var(--space-4) var(--space-5);
    min-width: 0;
    overflow: hidden;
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
    border-radius: var(--radius-md);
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
    border-radius: var(--radius-sm);
    padding: 1px 4px;
}
.edit-clip-row {
    background: #141518;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    padding: 6px 14px;
    gap: var(--space-3);
    overflow-x: auto;
}
.edit-fx-rack {
    background: #121316;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
    padding: 6px 14px;
    gap: var(--space-3);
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
    border-radius: var(--radius-sm);
    padding: 4px 10px;
}
.edit-panel-label {
    font-size: var(--fs-2xs);
    font-weight: 700;
    color: #ff9d00;
    letter-spacing: 0.06em;
    margin-right: 4px;
}
</style>
