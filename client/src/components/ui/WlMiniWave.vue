<!-- A track's waveform from start to end, small enough for a table row (spec mini-waveform.md).
     <WlMiniWave :peaks='peaks' :progress='0.3' />
     Props: peaks (0–255, null or empty: nothing is drawn), progress (0–1, the played part in the
     accent; omitted: none). -->
<template>
<div ref='wrap' class='wl-mini-wave' :class='{ "wl-mini-wave--empty": !peaks?.length }'>
    <canvas ref='canvas' class='wl-mini-wave__canvas' />
</div>
</template>

<script lang='ts' setup>
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { fitCanvas, token } from '../../scripts/canvas';
import { waveBars } from '../../logic/trackWaves';

const props = withDefaults(defineProps<{ peaks?: readonly number[] | null; progress?: number | null }>(), {
    peaks: null,
    progress: null,
});

/** One bar every this many CSS pixels (a 2 px bar and a 1 px gap) */
const STEP = 3;

const wrap = ref<HTMLElement | null>(null);
const canvas = ref<HTMLCanvasElement | null>(null);

function draw() {
    const fit = fitCanvas(canvas.value, wrap.value);
    if (!fit) return;
    const { ctx, w, h } = fit;
    ctx.clearRect(0, 0, w, h);
    const bars = waveBars(props.peaks ?? [], Math.floor(w / STEP));
    if (bars.length === 0) return;
    const played = props.progress === null ? -1 : props.progress * bars.length;
    const base = token('--text-3');
    const accent = token('--accent');
    bars.forEach((v, i) => {
        const bh = Math.max(1, v * h);
        ctx.fillStyle = i < played ? accent : base;
        ctx.fillRect(i * STEP, (h - bh) / 2, STEP - 1, bh);
    });
}

let observer: ResizeObserver | null = null;
onMounted(() => {
    draw();
    observer = new ResizeObserver(draw);
    if (wrap.value) observer.observe(wrap.value);
});
onBeforeUnmount(() => observer?.disconnect());
watch(() => [props.peaks, props.progress], draw);
</script>

<style scoped>
.wl-mini-wave {
    width: 100%;
    height: var(--icon-md);
}
.wl-mini-wave__canvas {
    display: block;
    width: 100%;
    height: 100%;
}
/* No waveform yet: a faint centre line keeps the column readable */
.wl-mini-wave--empty {
    background: linear-gradient(var(--line), var(--line)) center / 100% 1px no-repeat;
}
</style>
