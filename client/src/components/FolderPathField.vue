<!-- A folder setting: the path on one line (ellipsized, the full path in the tooltip); a click opens
     the explorer in a dialog to change it (FolderPickerDialog). v-model is the path. -->
<template>
<button type='button' class='fpf' :aria-label='label' data-test='folder-path-field' @click='open = true'>
    <q-icon name='mdi-folder' size='18px' :color='modelValue ? "primary" : "wl-2"' />
    <span class='fpf__text'>
        <span class='fpf__label'>{{ label }}</span>
        <WlPathText v-if='modelValue' :value='modelValue' :segments='4' class='fpf__path' />
        <span v-else class='fpf__path wl-text-3'>{{ t('tools.selectFolder') }}</span>
    </span>
    <q-icon name='mdi-pencil-outline' size='16px' color='wl-2' />
    <q-tooltip v-if='modelValue'>{{ modelValue }}</q-tooltip>
</button>
<FolderPickerDialog v-model='open' :title='label' :initial='modelValue' @pick='(p) => emit("update:modelValue", p)' />
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import { useI18n } from '../scripts/i18n';
import FolderPickerDialog from './FolderPickerDialog.vue';
import { WlPathText } from './ui';

defineProps<{ modelValue?: string; label: string }>();
const emit = defineEmits<{ (e: 'update:modelValue', value: string): void }>();
const { t } = useI18n();
const open = ref(false);
</script>

<style scoped>
/* A field's look (the filled inputs'), the whole of it clickable */
.fpf {
    display: flex; align-items: center; gap: var(--space-4); width: 100%; min-width: 0;
    padding: var(--space-3) var(--space-4); border: 1px solid var(--line); border-radius: var(--radius-md);
    background: var(--bg-2); color: var(--text-1); font: inherit; text-align: left; cursor: pointer;
    transition: border-color var(--t-fast) var(--ease), background var(--t-fast) var(--ease);
}
.fpf:hover, .fpf:focus-visible { border-color: var(--accent); background: var(--bg-hover); outline: none; }
.fpf__text { display: flex; flex-direction: column; flex: 1 1 auto; min-width: 0; gap: var(--space-1); }
.fpf__label { font-size: var(--fs-xs); color: var(--text-2); }
.fpf__path { font-size: var(--fs-sm); }
</style>
