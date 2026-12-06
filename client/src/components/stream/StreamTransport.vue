<template>
<div class='q-px-sm q-pb-xs'>
    <div class='row items-center no-wrap'>
        <span class='text-caption monospace text-grey-6'>{{formatDuration(position) || '0:00'}}</span>
        <q-slider
            :model-value='position' :min='0' :max='Math.max(duration, 1)' dense class='q-mx-sm col'
            :disable='sliderDisabled' @update:model-value='(v) => emit("drag", v ?? 0)' @change='(v) => emit("seek", v)' color='primary'
        ></q-slider>
        <span class='text-caption monospace text-grey-6'>{{formatDuration(duration)}}</span>
    </div>
    <div class='row items-center no-wrap'>
        <slot name='left'></slot>
        <q-btn flat round dense :icon='skipTracks ? "mdi-skip-previous" : "mdi-rewind-10"' color='grey-4' :disable='backDisabled' @click='emit("back")'></q-btn>
        <q-btn round dense unelevated :loading='busy' :icon='playing ? "mdi-pause" : "mdi-play"' color='primary' text-color='black' class='q-mx-xs' @click='emit("toggle")'></q-btn>
        <q-btn flat round dense :icon='skipTracks ? "mdi-skip-next" : "mdi-fast-forward-10"' color='grey-4' :disable='backDisabled' @click='emit("forward")'></q-btn>
        <div class='col row justify-end items-center no-wrap'>
            <q-icon name='mdi-volume-medium' color='grey-6' size='xs'></q-icon>
            <q-slider
                v-if='volume != null' :model-value='volume' :min='0' :max='100' dense class='q-ml-xs st-volume' color='grey-5'
                @update:model-value='(v) => !volumeOnRelease && emit("volume", v ?? 0)' @change='(v) => volumeOnRelease && emit("volume", v)'
            ></q-slider>
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
// Time bar, back / play / forward and volume of the stream dock, one per source (6.3, from
// StreamPlayerDock). Back/forward are ±10 s, or previous/next track with `skipTracks`.
import { formatDuration } from '../../scripts/stream';

defineProps<{
    position: number;
    duration: number;
    playing: boolean;
    volume?: number | null;
    busy?: boolean;
    sliderDisabled?: boolean;
    backDisabled?: boolean;
    skipTracks?: boolean;
    /** Send the volume when the slider is released, not while dragging */
    volumeOnRelease?: boolean;
}>();
const emit = defineEmits<{
    (e: 'drag', v: number): void;
    (e: 'seek', v: number): void;
    (e: 'toggle'): void;
    (e: 'back'): void;
    (e: 'forward'): void;
    (e: 'volume', v: number): void;
}>();
</script>

<style scoped>
/* The volume slider of the transport: small, next to its icon */
.st-volume { width: 56px; }
</style>
