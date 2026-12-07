<!-- Label, slider and value on one row, as the export options' 0–N settings (ADR 001).
     <WlSlider v-model='level' label='Compression' :min='0' :max='9' />
     In a narrow side panel, `stacked` puts the label and the value on a row above the slider.
     Props: v-model, label, min, max, step (default 1), markers (default true), stacked, color
     (default primary), display (the value as shown, e.g. '55%'; default the number), tip (a
     tooltip on the label). Emits change (the value once the drag ends). -->
<template>
<div class='wl-slider' :class='{ "wl-slider--stacked": stacked }'>
    <div class='wl-slider__label text-caption wl-text-2 ellipsis' :class='{ "cursor-help": tip }'>
        {{ label }}<q-tooltip v-if='tip'>{{ tip }}</q-tooltip>
    </div>
    <q-slider
        :model-value='model'
        :min='min' :max='max' :step='step'
        :markers='markers' :label='!stacked' dense :color='color'
        @update:model-value='(v: number | null) => (model = v ?? min)'
        @change='(v: number) => emit("change", v)'
    />
    <div class='wl-slider__value monospace text-caption'>{{ display ?? model }}</div>
</div>
</template>

<script lang='ts' setup>
withDefaults(defineProps<{
    label: string;
    min: number;
    max: number;
    step?: number;
    markers?: boolean;
    stacked?: boolean;
    color?: string;
    display?: string;
    tip?: string;
}>(), { step: 1, markers: true, stacked: false, color: 'primary', display: undefined, tip: undefined });

const model = defineModel<number>({ required: true });
const emit = defineEmits<{ change: [value: number] }>();
</script>

<style scoped>
/* The label column is fixed (110px) so the sliders of one form line up; the value column fits two
   digits without the slider jumping when the value changes */
.wl-slider {
    display: grid; grid-template-columns: 110px minmax(0, 1fr) minmax(22px, auto);
    align-items: center; gap: var(--space-3); min-width: 0;
}
.wl-slider__value { text-align: right; }
/* Stacked: label and value on the first row, the slider under them across the width, inset by
   half a knob so the knob at either end stays inside the column (and clear of a scrollbar) */
.wl-slider--stacked { grid-template-columns: minmax(0, 1fr) auto; grid-template-areas: 'label value' 'slider slider'; row-gap: 0; }
.wl-slider--stacked .wl-slider__label { grid-area: label; }
.wl-slider--stacked .wl-slider__value { grid-area: value; }
.wl-slider--stacked .q-slider { grid-area: slider; width: auto; margin: 0 var(--space-3); }
</style>
