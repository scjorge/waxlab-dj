<!-- Pick a folder with the app's own explorer, in a dialog: the Collection's folders, the default
     folders in Settings. Opens at `initial` (when given) and emits pick with the confirmed path. -->
<template>
<WlDialog v-model='open' size='lg' :title='title' @show='picked = initial ?? ""'>
    <ToolInputExplorer v-model='picked' :folders-only='true' :label='title' />
    <template #actions>
        <q-btn flat no-caps color='wl-1' :label='t("common.cancel")' v-close-popup />
        <q-btn
            unelevated no-caps color='primary' text-color='black'
            :label='t("common.confirm")'
            :disable='!picked.trim()'
            data-test='folder-picker-confirm'
            @click='confirm'
        />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import { useI18n } from '../scripts/i18n';
import ToolInputExplorer from './ToolInputExplorer.vue';
import { WlDialog } from './ui';

defineProps<{ title: string; initial?: string }>();
const emit = defineEmits<{ (e: 'pick', path: string): void }>();
const open = defineModel<boolean>({ default: false });
const { t } = useI18n();
const picked = ref('');

function confirm() {
    const p = picked.value.trim();
    if (!p) return;
    emit('pick', p);
    open.value = false;
}
</script>
