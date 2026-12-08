<!-- The options of a Backup destination in the editor (spec docs/specs/backups.md): the reference
     folder, the copy folders, how files are compared, the checksum and what happens to files the
     reference no longer has. Choosing "delete permanently" asks first. -->
<template>
<WlSection :title='t("backup.title")' data-test='backup-options'>
    <FolderPathField v-model='model.reference' :label='t("backup.reference")' />
    <div class='text-caption wl-text-2'>{{ t('backup.referenceHint') }}</div>

    <div class='text-caption wl-text-2'>{{ t('backup.copies') }}</div>
    <div v-for='(_, i) in model.copies' :key='i' class='row no-wrap items-center wl-gap-sm' data-test='backup-copy'>
        <FolderPathField v-model='model.copies[i]' class='col' :label='t("backup.copy", { n: i + 1 })' />
        <q-btn flat round dense icon='mdi-close' color='wl-2' :disable='model.copies.length === 1' @click='model.copies.splice(i, 1)'>
            <q-tooltip>{{ t('backup.removeCopy') }}</q-tooltip>
        </q-btn>
    </div>
    <div>
        <q-btn flat dense no-caps size='sm' color='primary' icon='mdi-plus' :label='t("backup.addCopy")' data-test='backup-add-copy' @click='model.copies.push("")' />
    </div>

    <WlFormGrid :cols='2'>
        <div class='wl-stack-xs'>
            <div class='text-caption wl-text-2'>{{ t('backup.compare') }}</div>
            <WlSegmented v-model='model.compare' :options='compareOptions' data-test='backup-compare' />
        </div>
        <div class='wl-stack-xs'>
            <div class='text-caption wl-text-2'>{{ t('backup.removed') }}</div>
            <WlSegmented
                :model-value='model.permanent' :options='removedOptions' :toggle-color='model.permanent ? "negative" : "primary"'
                data-test='backup-removed' @update:model-value='choosePermanent'
            />
        </div>
    </WlFormGrid>
    <q-toggle v-model='model.verify' dense :label='t("backup.verify")' data-test='backup-verify' />
    <div class='text-caption wl-text-2'>{{ t(model.permanent ? 'backup.permanentHint' : 'backup.trashHint') }}</div>
    <div class='text-caption wl-text-2'>{{ t('backup.guards') }}</div>

    <WlDialog v-model='askPermanent' size='sm' :title='t("backup.permanentTitle")'>
        <div class='text-body2'>{{ t('backup.permanentConfirm') }}</div>
        <template #actions>
            <q-btn flat no-caps color='wl-1' :label='t("common.cancel")' v-close-popup />
            <q-btn unelevated no-caps color='negative' :label='t("backup.permanentYes")' data-test='backup-permanent-yes' @click='confirmPermanent' />
        </template>
    </WlDialog>
</WlSection>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import type { BackupCompare, BackupOptions } from '../../generated/protocol';
import { useI18n } from '../../scripts/i18n';
import FolderPathField from '../FolderPathField.vue';
import { WlDialog, WlFormGrid, WlSection, WlSegmented } from '../ui';

const model = defineModel<BackupOptions>({ required: true });
const { t } = useI18n();
const askPermanent = ref(false);

const compareOptions = computed(() => (['sizeDate', 'content'] as BackupCompare[])
    .map(value => ({ value, label: t(`backup.compare_${value}`) })));
const removedOptions = computed(() => [
    { value: false, label: t('backup.removed_trash') },
    { value: true, label: t('backup.removed_permanent') },
]);

/** Deleting for good is asked first; going back to the trash is not */
function choosePermanent(permanent: boolean) {
    if (permanent && !model.value.permanent) askPermanent.value = true;
    else model.value.permanent = permanent;
}

function confirmPermanent() {
    model.value.permanent = true;
    askPermanent.value = false;
}
</script>
