<!-- Pick a folder to add to the library, or to exclude from it, with the app's own explorer -->
<template>
<WlDialog v-model='open' size='lg' :title='title' @show='picked = ""'>
    <ToolInputExplorer v-model='picked' :folders-only='true' :label='title' />
    <template #actions>
        <q-btn flat no-caps color='grey-4' :label='t("common.cancel")' v-close-popup />
        <q-btn
            unelevated no-caps color='primary' text-color='black'
            :label='t("common.confirm")'
            :disable='!picked.trim()'
            @click='confirm'
        />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { useI18n } from '../../scripts/i18n';
import ToolInputExplorer from '../ToolInputExplorer.vue';
import { WlDialog } from '../ui';

const props = defineProps<{ mode: 'root' | 'exclude' }>();
const emit = defineEmits<{ (e: 'pick', path: string): void }>();
const open = defineModel<boolean>({ default: false });
const { t } = useI18n();
const picked = ref('');

const title = computed(() => (props.mode === 'root' ? t('library.addFolder') : t('library.addExcluded')));

function confirm() {
    const p = picked.value.trim();
    if (!p) return;
    emit('pick', p);
    open.value = false;
}
</script>
