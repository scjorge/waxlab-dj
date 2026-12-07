<!-- A small label, a big number and a caption: a count or a reading at a glance.
     <WlStat label='Tracks' :value='12450' caption='+32 this week' tone='accent' />
     Props: label, value (numbers get the locale's separators), caption, tone (the value's colour,
     default text), size (md / lg). -->
<template>
<div class='wl-stat' :class='[`wl-stat--${size}`, toneClass(tone)]'>
    <div class='wl-stat__label ellipsis'>{{ label }}</div>
    <div class='wl-stat__value wl-num ellipsis'>{{ shown }}</div>
    <div v-if='caption' class='wl-stat__caption ellipsis'>{{ caption }}</div>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useI18n } from '../../scripts/i18n';
import { statValue } from '../../logic/uiDisplay';
import { toneClass, type Tone } from './tone';

const props = withDefaults(defineProps<{
    label: string;
    value: number | string;
    caption?: string;
    tone?: Tone;
    size?: 'md' | 'lg';
}>(), { caption: undefined, tone: 'default', size: 'md' });

const { locale } = useI18n();
const shown = computed(() => statValue(props.value, locale.value));
</script>

<style scoped>
.wl-stat { display: flex; flex-direction: column; gap: var(--space-1); min-width: 0; }
.wl-stat__label {
    font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase;
    color: var(--text-3);
}
.wl-stat__value { font-size: var(--fs-xl); font-weight: 600; letter-spacing: -0.02em; color: var(--tone); }
.wl-stat--lg .wl-stat__value { font-size: var(--fs-2xl); }
.wl-stat__caption { font-size: var(--fs-sm); color: var(--text-2); }
</style>
