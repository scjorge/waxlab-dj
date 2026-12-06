<!-- A path or other long unbreakable text on one line: monospace, ellipsis, the full value in a
     tooltip, and `min-width: 0` so it never widens its container. 01-target.md §2.
     <WlPathText :value='destination' />
     Props: value, keep ('end' keeps the file name visible: `…/edits/song.wav`, the default;
     'start' cuts the end), segments (parts kept with keep='end', default 3). -->
<template>
<span class='wl-path-text monospace' :title='value'>{{ shown }}</span>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { tailPath } from '../../logic/pathText';

const props = withDefaults(defineProps<{
    value: string;
    keep?: 'end' | 'start';
    segments?: number;
}>(), { keep: 'end', segments: 3 });

const shown = computed(() => (props.keep === 'end' ? tailPath(props.value, props.segments) : props.value));
</script>

<style scoped>
.wl-path-text {
    display: block; min-width: 0; max-width: 100%;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
</style>
