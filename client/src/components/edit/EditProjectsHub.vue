<!-- Projects hub: folders, grid or list of projects, create (Edit screen) -->
<template>
<div class='edit-hub col row no-wrap'>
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
</template>

<script lang='ts' setup>
import { useEditor } from './context';

const {
    t, projectsList, newProjectName, fmtProjectDate, projectFolders, selectedFolderId, projectsViewMode,
    setProjectsViewMode, filteredHubProjects, getProjectFolderName, createProjectFolder,
    renameProjectFolder, deleteProjectFolder, moveProjectToFolder, createProject, openProjectById,
    renameProject, deleteProject,
} = useEditor();
</script>

<style scoped src='../../views/Edit.css'></style>
