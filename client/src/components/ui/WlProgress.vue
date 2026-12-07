<!-- Progress as a thin bar or a ring. Without a value it is indeterminate.
     <WlProgress :value='0.42' label='Copying 42 of 100' show-percent />
     Props: value (0..1, or null for indeterminate), variant (bar / ring), tone (default accent),
     label (above the bar; for screen readers on the ring), showPercent. -->
<template>
<div
    class='wl-progress'
    :class='[`wl-progress--${variant}`, toneClass(tone), { "wl-progress--indeterminate": indeterminate }]'
    role='progressbar'
    aria-valuemin='0'
    aria-valuemax='100'
    :aria-valuenow='indeterminate ? undefined : Math.floor(ratio * 100)'
    :aria-label='label'
>
    <template v-if='variant === "bar"'>
        <div v-if='label || showPercent' class='wl-progress__head'>
            <span v-if='label' class='wl-progress__label ellipsis'>{{ label }}</span>
            <span v-if='showPercent && !indeterminate' class='wl-progress__percent wl-num'>{{ percent }}</span>
        </div>
        <div class='wl-progress__track'>
            <div class='wl-progress__fill' :style='{ width: indeterminate ? undefined : percentWidth }' />
        </div>
    </template>
    <q-circular-progress
        v-else
        :value='indeterminate ? undefined : ratio * 100'
        :indeterminate='indeterminate'
        size='var(--icon-md)'
        :thickness='0.22'
        class='wl-progress__ring'
        track-color='raised'
    />
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { clampRatio, percentLabel } from '../../logic/uiDisplay';
import { toneClass, type Tone } from './tone';

const props = withDefaults(defineProps<{
    value: number | null;
    variant?: 'bar' | 'ring';
    tone?: Tone;
    label?: string;
    showPercent?: boolean;
}>(), { variant: 'bar', tone: 'accent', label: undefined, showPercent: false });

const indeterminate = computed(() => props.value === null);
const ratio = computed(() => clampRatio(props.value ?? 0));
const percent = computed(() => percentLabel(ratio.value));
const percentWidth = computed(() => `${ratio.value * 100}%`);
</script>

<style scoped>
.wl-progress { display: flex; flex-direction: column; gap: var(--space-2); min-width: 0; }
.wl-progress--ring { display: inline-flex; color: var(--tone); }
.wl-progress__head { display: flex; align-items: baseline; gap: var(--space-3); font-size: var(--fs-sm); min-width: 0; }
.wl-progress__label { flex: 1 1 auto; min-width: 0; color: var(--text-2); }
.wl-progress__percent { color: var(--text-1); font-weight: 600; }
.wl-progress__track { height: 4px; border-radius: var(--radius-pill); background: var(--line-strong); overflow: hidden; }
.wl-progress__fill {
    height: 100%; border-radius: inherit; background: var(--tone);
    box-shadow: 0 0 8px color-mix(in srgb, var(--tone) 60%, transparent);
    transition: width var(--t-med) var(--ease);
}
.wl-progress--indeterminate .wl-progress__fill { width: 30%; animation: wl-progress-slide 1.2s var(--ease) infinite; }
@keyframes wl-progress-slide {
    from { transform: translateX(-100%); }
    to { transform: translateX(340%); }
}
@media (prefers-reduced-motion: reduce) {
    .wl-progress--indeterminate .wl-progress__fill { animation: none; width: 100%; opacity: 0.5; }
}
</style>
