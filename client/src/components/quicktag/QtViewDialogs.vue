<!-- The Tag screen's own dialogs: unsaved changes, the note of the track, files that failed -->
<template>
<!-- Save dialog -->
<WlDialog v-model='saveDialog' size='sm' :title='t("qt.unsaved.title")' :closable='false' :separator='false'>
    <div class='text-grey-3'>{{ t('qt.unsaved.msg') }}</div>
    <template #actions>
        <q-btn color='red' flat text @click='saveDialogCallback(false)'>{{ t('qt.unsaved.discard') }}</q-btn>
        <q-btn color='primary' flat text @click='saveDialogCallback(true)' ref='saveButton'>{{ t('common.save') }}</q-btn>
    </template>
</WlDialog>

<!-- Note tag dialog -->
<WlDialog v-model='noteDialog' size='sm' :title='t("qt.note.title")' :closable='false' :separator='false' @show='onNoteDialogShow'>
    <q-input
        v-if='$1t.quickTag.value.track'
        filled
        dense
        :label="t('qt.note.label')"
        :model-value='$1t.quickTag.value.track.getNote()'
        @update:model-value='(d: any) => $1t.quickTag.value.track!.setNote(d)'
        @keyup.enter="noteDialog = false"
        ref='noteDialogInput'
    ></q-input>
</WlDialog>

<!-- Failed files dialog -->
<WlDialog v-model='failedDialog' size='lg' :closable='false'>
    <template #title>
        <div class='text-subtitle2 text-bold text-red'>{{ t('qt.failed.title') }}</div>
    </template>
    <div v-for='failed in $1t.quickTag.value.failed' :key='failed.path'>
        <div class='text-subtitle3 text-grey-4 monospace qt-failed-path'>{{failed.path}}</div>
        <div class='text-body2 text-red'>{{failed.error}}</div>
    </div>
    <template #actions>
        <q-btn flat color='primary' @click='failedDialog = false'>{{ t('common.close') }}</q-btn>
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { WlDialog } from '../ui';
import { useQuickTagView } from './context';

const {
    $1t, t, saveDialog, saveDialogCallback, saveButton, noteDialog, onNoteDialogShow, noteDialogInput, failedDialog,
} = useQuickTagView();
</script>

<style scoped>
/* The whole path of a failed file, wrapped anywhere: it is what the user needs to find it */
.qt-failed-path { word-break: break-all; }
</style>
