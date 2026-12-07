<template>
<!-- One effect slider of a clip: its name, its value and the slider (double-click resets it) -->
<div :class='small ? "edit-fx-knob-sm" : "edit-fx-knob"'>
    <div class='row justify-between wl-text-2' style='font-size: var(--fs-2xs); line-height: 11px;'>
        <span>{{ label }}</span>
        <span class='monospace wl-text-1'>{{ shown }}</span>
    </div>
    <q-slider v-model='model' :min='min' :max='max' :step='step' dense color='wl-1' :disable='disable' @change='emit("change")' @dblclick.stop='emit("reset")' />
</div>
</template>

<script lang='ts' setup>
defineProps<{
    label: string;
    /** The value as shown ("-3dB", "250ms", "Off") */
    shown: string;
    min: number;
    max: number;
    step: number;
    disable?: boolean;
    small?: boolean;
}>();

const model = defineModel<number>({ required: true });

const emit = defineEmits<{
    /** The slider was let go: apply the effect */
    (e: 'change'): void;
    /** Double-click: back to the default */
    (e: 'reset'): void;
}>();
</script>

<style scoped>
.edit-fx-knob {
    width: 96px;
}
.edit-fx-knob-sm {
    width: 84px;
}
</style>
