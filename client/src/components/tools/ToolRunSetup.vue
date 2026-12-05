<template>
<!-- The top of a tool's Run tab: the input folder, the profile to run with and its summary
     (the default slot). The `actions` slot goes under the summary. -->
<div class='text-subtitle2 text-bold text-primary'>{{ inputTitle ?? t('at.selectInput') }}</div>
<div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('tools.inputExplorerHint') }}</div>

<div style='max-width: 760px; margin: auto;'>
    <ToolInputExplorer :model-value='path' :disable='disable' @update:model-value='(v) => emit("update:path", v)' />
</div>

<q-separator class='q-mx-auto q-my-lg' style='max-width: 513px;' color='dark' />

<div style='max-width: 526px; margin: 0 auto;' class='text-left'>
    <div class='text-subtitle2 text-bold text-primary text-center q-mb-xs'>{{ t('at.profiles') }}</div>
    <div class='text-subtitle2 text-grey-6 text-center q-mb-md'>{{ t('qt.atModal.profile') }}</div>

    <div class='row items-center q-gutter-sm'>
        <q-select
            filled
            dense
            class='col'
            :model-value='profile'
            :options='profiles'
            :label='t("qt.atModal.profile")'
            :disable='disable'
            popup-content-class='no-shadow'
            @update:model-value='(v: string) => emit("update:profile", v)'
        />
        <q-btn
            outline
            dense
            no-caps
            color='primary'
            icon='mdi-tune-variant'
            class='q-px-sm'
            :disable='disable'
            :label='t("at.editProfiles")'
            @click='emit("editProfiles")'
        />
    </div>

    <div class='q-pa-sm bg-darker rounded-borders text-caption q-mt-sm' style='border: 1px solid rgba(255,255,255,0.08);'>
        <slot />
    </div>

    <slot name='actions' />
</div>
</template>

<script lang='ts' setup>
import ToolInputExplorer from '../ToolInputExplorer.vue';
import { useI18n } from '../../scripts/i18n';

const { t } = useI18n();

defineProps<{
    path?: string;
    profile?: string;
    profiles: string[];
    disable?: boolean;
    /** The title over the input folder; "Select input" when not given */
    inputTitle?: string;
}>();

const emit = defineEmits<{
    (e: 'update:path', value: string): void;
    (e: 'update:profile', value: string): void;
    /** "Edit profiles": the tool shows its Profiles tab */
    (e: 'editProfiles'): void;
}>();
</script>
