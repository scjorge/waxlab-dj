<!-- Energy as a row of small bars, lit from low (calm) to high (peak).
     <WlEnergyMeter :value='7' />  ·  <WlEnergyMeter :value='stars' :max='5' />
     Props: value (null: unknown, all bars off), max (the scale of value, default 10), bars
     (how many, default 10), label (for screen readers). -->
<template>
<span
    class='wl-energy'
    role='meter'
    aria-valuemin='0'
    :aria-valuemax='max'
    :aria-valuenow='value ?? undefined'
    :aria-label='label'
>
    <span
        v-for='i in bars'
        :key='i'
        class='wl-energy__bar'
        :class='i <= lit ? `wl-energy__bar--${barLevel(i - 1, bars)}` : null'
    />
</span>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { barLevel, litBars } from '../../logic/uiDisplay';

const props = withDefaults(defineProps<{
    value: number | null;
    max?: number;
    bars?: number;
    label?: string;
}>(), { max: 10, bars: 10, label: undefined });

const lit = computed(() => litBars(props.value, props.max, props.bars));
</script>

<style scoped>
.wl-energy { display: inline-flex; align-items: flex-end; gap: var(--space-1); height: var(--icon-sm); flex-shrink: 0; }
.wl-energy__bar { width: 3px; height: 100%; border-radius: var(--space-1); background: var(--line-strong); }
.wl-energy__bar--low { background: var(--accent); }
.wl-energy__bar--mid { background: var(--warn); }
.wl-energy__bar--high { background: var(--err); }
</style>
