<template>
<!-- The buttons of a project in the Edit hub: move to a folder, rename, delete -->
<div class='row items-center no-wrap' :style='`gap: var(${gap});`' @click.stop>
    <q-btn dense flat round size='xs' icon='mdi-folder-move-outline' color='wl-1'>
        <q-tooltip>{{ t('edit.moveToFolder') }}</q-tooltip>
        <q-menu dark>
            <q-list class='epa-menu' dense>
                <q-item clickable v-close-popup @click='moveProjectToFolder(proj.id, "none")'>
                    <q-item-section class='text-caption'>{{ t('edit.noFolder') }}</q-item-section>
                </q-item>
                <q-item v-for='f in projectFolders' :key='f.id' clickable v-close-popup @click='moveProjectToFolder(proj.id, f.id)'>
                    <q-item-section class='text-caption'>{{ f.name }}</q-item-section>
                </q-item>
            </q-list>
        </q-menu>
    </q-btn>
    <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='wl-1' @click='renameProject(proj)' />
    <q-btn dense flat round size='xs' icon='mdi-delete-outline' color='red-4' @click='deleteProject(proj)' />
</div>
</template>

<script lang='ts' setup>
import type { EditProjectSummary } from '../../logic/editModel';
import { useEditor } from './context';

defineProps<{
    proj: EditProjectSummary;
    /** The spacing token between the buttons */
    gap: '--space-1' | '--space-2';
}>();

const { t, projectFolders, moveProjectToFolder, renameProject, deleteProject } = useEditor();
</script>

<style scoped>
/* The project actions menu: the dark of the Edit screen */
.epa-menu { min-width: 150px; background: var(--bg-2); }
</style>
