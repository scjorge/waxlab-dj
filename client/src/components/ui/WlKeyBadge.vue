<!-- A musical key as a badge in its Camelot wheel colour, the same everywhere in the app.
     <WlKeyBadge value='8A' />
     Props: value (Camelot, OpenKey or standard notation; shown as given), size (sm / md).
     A value that is not a key gets a neutral badge; an empty one shows a dash. -->
<template>
<span
    class='wl-key-badge wl-num'
    :class='[`wl-key-badge--${size}`, { "wl-key-badge--unknown": !color }]'
    :style='color ? { "--key-color": color } : undefined'
>{{ value || '—' }}</span>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { keyHex } from '../../scripts/quicktag';

const props = withDefaults(defineProps<{
    value?: string | null;
    size?: 'sm' | 'md';
}>(), { value: null, size: 'md' });

const color = computed(() => keyHex(props.value));
</script>

<style scoped>
.wl-key-badge {
    display: inline-grid; place-items: center; flex-shrink: 0;
    min-width: calc(var(--control-h) + var(--space-1)); height: var(--icon-md); padding: 0 var(--space-2);
    border-radius: var(--radius-sm); background: var(--key-color); color: var(--bg-0);
    font-size: var(--fs-xs); font-weight: 700; white-space: nowrap;
}
.wl-key-badge--sm { min-width: var(--control-h-sm); height: var(--icon-sm); font-size: var(--fs-2xs); }
.wl-key-badge--unknown { background: var(--bg-3); color: var(--text-2); }
</style>
