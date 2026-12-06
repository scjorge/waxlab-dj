<!-- Label, slider and value on one row, as the export options' 0–N settings. 01-target.md §2.
     <WlSlider v-model='level' label='Compression' :min='0' :max='9' />
     Props: v-model, label, min, max, step (default 1), markers (default true). -->
<template>
<div class='wl-slider'>
    <div class='wl-slider__label text-caption text-grey-5 ellipsis'>{{ label }}</div>
    <q-slider
        :model-value='model'
        :min='min' :max='max' :step='step'
        :markers='markers' label dense color='primary'
        @update:model-value='(v: number | null) => (model = v ?? min)'
    />
    <div class='wl-slider__value monospace text-caption'>{{ model }}</div>
</div>
</template>

<script lang='ts' setup>
withDefaults(defineProps<{
    label: string;
    min: number;
    max: number;
    step?: number;
    markers?: boolean;
}>(), { step: 1, markers: true });

const model = defineModel<number>({ required: true });
</script>

<style scoped>
/* The label column is fixed (110px) so the sliders of one form line up; the value column fits two
   digits without the slider jumping when the value changes */
.wl-slider {
    display: grid; grid-template-columns: 110px minmax(0, 1fr) minmax(22px, auto);
    align-items: center; gap: var(--space-3); min-width: 0;
}
.wl-slider__value { text-align: right; }
</style>
