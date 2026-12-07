<template>
<!-- The top of a tool's Run tab: the input folder, the profile to run with and its summary
     (the default slot). The `actions` slot goes under the summary. -->
<div class='text-subtitle2 text-bold text-primary'>{{ inputTitle ?? t('at.selectInput') }}</div>
<div class='text-subtitle2 q-mb-md wl-text-2'>{{ t('tools.inputExplorerHint') }}</div>

<div class='wl-page-narrow'>
    <FolderPathField
        :model-value='path'
        :label='t("tools.inputPathOrM3u")'
        :folders-only='false'
        :disable='disable'
        @update:model-value='(v) => emit("update:path", v)'
    />
</div>

<q-separator class='q-mx-auto q-my-lg wl-line' color='dark' />

<div class='text-left wl-page-narrow'>
    <div class='text-subtitle2 text-bold text-primary text-center q-mb-xs'>{{ t('at.profiles') }}</div>
    <div class='text-subtitle2 wl-text-2 text-center q-mb-md'>{{ t('qt.atModal.profile') }}</div>

    <div class='row items-center wl-gap-sm'>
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

    <WlCard padding='sm' class='text-caption q-mt-sm'>
        <slot />
    </WlCard>

    <slot name='actions' />
</div>
</template>

<script lang='ts' setup>
import FolderPathField from '../FolderPathField.vue';
import { WlCard } from '../ui';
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
