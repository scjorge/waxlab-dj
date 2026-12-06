<!-- The frame of the Tag screen's tool dialogs (Auto Tag, Rename, Loudness, Converter, Analyzer,
     Repair): a WlDialog of size md with the tools' header, a small primary title and a caption
     (the file, or how many tracks), no close button (the footer has Close / Stop).
     <QtToolDialog v-model='open' :persistent='running' title='LOUDNESS' :subtitle='…'>
         …body…
         <template #actions>…</template>
     </QtToolDialog>
     `mono` shows the caption in monospace, broken anywhere (a path). -->
<template>
<WlDialog v-model='open' size='md' :persistent='persistent' :closable='false' :separator='false'>
    <template #title>
        <div class='text-subtitle2 text-bold text-primary'>{{ title }}</div>
        <div class='text-caption text-grey-5' :class='{ "monospace qt-tool-path": mono }'>{{ subtitle }}</div>
    </template>
    <slot />
    <template #actions>
        <slot name='actions' />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { WlDialog } from '../../ui';

withDefaults(defineProps<{
    title: string;
    subtitle?: string;
    persistent?: boolean;
    mono?: boolean;
}>(), { subtitle: '', persistent: false, mono: false });

const open = defineModel<boolean>({ required: true });
</script>

<style scoped>
.qt-tool-path { word-break: break-all; }
</style>
