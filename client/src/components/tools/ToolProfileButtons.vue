<!-- The profile buttons of a tool's footer (Auto Tag and the tools): save, save as, new and
     delete, each with its tooltip. The parent asks for names and does the work. -->
<template>
<div class='row items-center no-wrap'>
    <q-btn
        v-for='b in buttons'
        :key='b.event'
        round flat
        :icon='b.icon'
        :color='b.color'
        :disable='b.disable'
        :aria-label='b.tip'
        :data-test='`profile-${b.event}`'
        @click='emit(b.event)'
    >
        <q-tooltip>{{ b.tip }}</q-tooltip>
    </q-btn>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useI18n } from '../../scripts/i18n';

const props = withDefaults(defineProps<{ canRemove?: boolean }>(), { canRemove: true });
const emit = defineEmits<{ (e: 'save' | 'saveAs' | 'newProfile' | 'remove'): void }>();
const { t } = useI18n();

const buttons = computed(() => [
    { event: 'save' as const, icon: 'mdi-content-save', tip: t('at.profile.save'), color: undefined, disable: false },
    { event: 'saveAs' as const, icon: 'mdi-content-save-edit', tip: t('at.profile.saveAs'), color: undefined, disable: false },
    { event: 'newProfile' as const, icon: 'mdi-plus', tip: t('at.profile.create'), color: undefined, disable: false },
    { event: 'remove' as const, icon: 'mdi-delete', tip: t('at.profile.delete'), color: 'red', disable: !props.canRemove },
]);
</script>
