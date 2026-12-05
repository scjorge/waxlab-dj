<template>
<!-- The bar at the bottom of a tool's Profiles tab: the profile menu and "Go to run" -->
<div class='tool-profile-footer row items-center no-wrap q-px-md'>
    <div class='col row items-center no-wrap' style='min-width: 0;'>
        <ToolProfileBar
            :model-value='modelValue'
            :profiles='profiles'
            @select='(name) => emit("select", name)'
            @save='emit("save")'
            @save-as='(name) => emit("saveAs", name)'
            @new-profile='(name) => emit("newProfile", name)'
            @remove='emit("remove")'
        />
    </div>
    <div class='col-auto row items-center justify-center q-px-md'>
        <q-btn dense unelevated color='primary' icon='mdi-play-circle-outline' class='rounded-borders q-px-md text-black text-weight-medium' @click='emit("run")'>
            {{ t('at.goToRun') }}
        </q-btn>
    </div>
    <div class='col'></div>
</div>
</template>

<script lang='ts' setup>
import ToolProfileBar from '../ToolProfileBar.vue';
import { useI18n } from '../../scripts/i18n';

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
    /** "Go to run": the tool shows its Run tab */
    (e: 'run'): void;
}>();
</script>

<style scoped>
.tool-profile-footer {
    flex-shrink: 0;
    width: 100%;
    height: 64px;
    background-color: var(--q-accent);
}
</style>
