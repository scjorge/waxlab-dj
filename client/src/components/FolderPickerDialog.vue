<!-- Pick a folder with the app's own explorer, in a dialog: the Collection's folders, the default
     folders in Settings, a tool's input. Opens at `initial` (when given) and emits pick with the
     confirmed path. `foldersOnly` false also lists M3U/M3U8 playlists (a tool's input). -->
<template>
<WlDialog v-model='open' size='lg' :title='title'>
    <ToolInputExplorer v-model='picked' :folders-only='foldersOnly' :label='title' @confirm='(p) => { picked = p; confirm(); }' />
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
import { ref, watch } from 'vue';
import { useI18n } from '../scripts/i18n';
import ToolInputExplorer from './ToolInputExplorer.vue';
import { WlDialog } from './ui';

const props = withDefaults(defineProps<{ title: string; initial?: string; foldersOnly?: boolean }>(), { initial: undefined, foldersOnly: true });
const emit = defineEmits<{ (e: 'pick', path: string): void }>();
const open = defineModel<boolean>({ default: false });
const { t } = useI18n();
const picked = ref('');
// Start from `initial` as the dialog opens, not once its animation ends (@show): what was typed
// meanwhile would be wiped
watch(open, (v) => { if (v) picked.value = props.initial ?? ''; }, { immediate: true });

function confirm() {
    const p = picked.value.trim();
    if (!p) return;
    emit('pick', p);
    open.value = false;
}
</script>
