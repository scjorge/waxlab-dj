<template>
    <div class='row items-center no-wrap'>
        <ToolProfileButtons
            :can-remove='profiles.length > 1'
            @save='emit("save")'
            @save-as='saveAs'
            @new-profile='newProfile'
            @remove='emit("remove")'
        />

        <q-select
            :options='profiles'
            dense
            outlined
            :model-value='modelValue'
            :label='t("qt.atModal.profile")'
            class='col-auto q-ml-sm tpb-select'
            @update:model-value='(v: string) => emit("select", v)'
            popup-content-class='no-shadow'
        />
    </div>
</template>

<script lang='ts' setup>
import { Dialog } from 'quasar';
import ToolProfileButtons from './tools/ToolProfileButtons.vue';
import { useI18n } from '../scripts/i18n';

const { t } = useI18n();

defineProps<{
    modelValue: string;
    profiles: string[];
}>();

const emit = defineEmits<{
    (e: 'select', name: string): void;
    (e: 'save'): void;
    (e: 'saveAs', name: string): void;
    (e: 'newProfile', name: string): void;
    (e: 'remove'): void;
}>();

function saveAs() {
    Dialog.create({
        title: t('at.profile.saveAs'),
        message: t('at.profile.namePrompt'),
        prompt: { model: '', type: 'text' },
        cancel: true,
    }).onOk((name: string) => {
        if (name && name.trim()) emit('saveAs', name.trim());
    });
}

function newProfile() {
    Dialog.create({
        title: t('at.profile.create'),
        message: t('at.profile.namePrompt'),
        prompt: { model: '', type: 'text' },
        cancel: true,
    }).onOk((name: string) => {
        if (name && name.trim()) emit('newProfile', name.trim());
    });
}
</script>

<style scoped>
/* The profile select between its buttons: wide enough for a name, never past the row */
.tpb-select { min-width: 150px; max-width: var(--field-lg); }
</style>
