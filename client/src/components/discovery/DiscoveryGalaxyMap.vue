<!-- Discovery 2D galaxy map: canvas with zoom, pan, lasso and hover -->
<template>
<div class="col relative-position galaxy-wrap">
    <canvas
        ref="galaxyCanvas"
        class="full-width full-height galaxy-canvas"
        @mousedown="onGalaxyMouseDown"
        @mousemove="onGalaxyMouseMove"
        @mouseup="onGalaxyMouseUp"
        @contextmenu.prevent="onGalaxyRightClick"
        @wheel.prevent="onGalaxyWheel"
    ></canvas>
    <DiscoveryGalaxyLegend v-if="state.mapPoints.length > 0" :legend="legend" :title="legendTitle" :no-reference="state.mapColorBy === 'similarity' && effectiveMapSeeds.length === 0" />
    <div v-if="hoverPoint" class="galaxy-tooltip q-pa-xs rounded-borders" :style="{ left: hoverScreen.x + 14 + 'px', top: hoverScreen.y + 14 + 'px' }">
        <div class="text-caption text-weight-bold wl-text-1">{{ hoverPoint.title || '—' }}</div>
        <div class="text-caption wl-text-1">{{ hoverPoint.artist || '—' }}</div>
        <div class="text-caption text-primary monospace">
            {{ hoverPoint.bpm ? Math.round(hoverPoint.bpm) + ' BPM' : '' }} {{ hoverPoint.key || '' }} {{ hoverPoint.genre ? '• ' + hoverPoint.genre : '' }}
            <span v-if="hoverPoint.similarity != null" class="text-amber-4 q-ml-xs">• {{ t('disc.simPct', { v: Math.round(hoverPoint.similarity) }) }}</span>
        </div>
    </div>
</div></template>

<script lang="ts" setup>
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import type { GalaxyPoint } from '../../scripts/discovery';
import { galaxyPointSummary, mapLegend, pointColor, pointInPoly } from '../../logic/discoveryView';
import { useDiscovery } from './context';
import DiscoveryGalaxyLegend from './DiscoveryGalaxyLegend.vue';
import { token } from '../../scripts/canvas';

const { state, t, effectiveMapSeeds, playTrackNow, setGalaxyRefTrack } = useDiscovery();

const legend = computed(() => mapLegend(state.mapPoints, state.mapColorBy));
const LEGEND_TITLES = { genre: 'discovery.colorGenre', bpm: 'discovery.colorBpm', key: 'discovery.colorKey', similarity: 'discovery.presetSonic' } as const;
const legendTitle = computed(() => t(LEGEND_TITLES[state.mapColorBy]));

const galaxyCanvas = ref<HTMLCanvasElement | null>(null);
const hoverPoint = ref<GalaxyPoint | null>(null);
const hoverScreen = ref({ x: 0, y: 0 });
let mapZoom = 1;
const mapPan = { x: 0, y: 0 };
let lassoPoly: { x: number; y: number }[] = [];
let draggingMode: 'none' | 'lasso' | 'pan' = 'none';
let lastPanMouse = { x: 0, y: 0 };

function toScreen(pt: GalaxyPoint, w: number, h: number) {
    const pad = 28;
    const scale = (Math.min(w, h) / 2 - pad) * mapZoom;
    return { sx: w / 2 + mapPan.x + pt.x * scale, sy: h / 2 + mapPan.y - pt.y * scale };
}

function drawPoints(ctx: CanvasRenderingContext2D, w: number, h: number) {
    const selectedSet = new Set(state.lassoPaths);
    const resultSet = new Set(state.results.map(r => r.path));
    const seedSet = new Set(effectiveMapSeeds.value);
    for (const pt of state.mapPoints) {
        const { sx, sy } = toScreen(pt, w, h);
        if (sx < -10 || sx > w + 10 || sy < -10 || sy > h + 10) continue;
        const isSel = selectedSet.has(pt.path);
        const isSeed = seedSet.has(pt.path);
        const isRes = resultSet.has(pt.path);
        ctx.beginPath();
        ctx.arc(sx, sy, isSeed ? 6 : isSel ? 5 : isRes ? 4.2 : 3.2, 0, Math.PI * 2);
        ctx.fillStyle = isSeed ? token('--accent') : isSel ? token('--text-1') : pointColor(pt, state.mapColorBy);
        ctx.globalAlpha = isSel || isSeed || isRes ? 1 : 0.80;
        ctx.fill();
        const stroke = isSeed ? [token('--text-1'), 2] : isSel ? [token('--accent'), 1.5] : isRes ? [token('--warn'), 1.3] : null;
        if (stroke) {
            ctx.strokeStyle = stroke[0] as string;
            ctx.lineWidth = stroke[1] as number;
            ctx.stroke();
        }
    }
    ctx.globalAlpha = 1;
}

function drawLasso(ctx: CanvasRenderingContext2D) {
    if (lassoPoly.length <= 1) return;
    ctx.beginPath();
    ctx.moveTo(lassoPoly[0].x, lassoPoly[0].y);
    for (let i = 1; i < lassoPoly.length; i++) ctx.lineTo(lassoPoly[i].x, lassoPoly[i].y);
    ctx.closePath();
    ctx.fillStyle = 'rgba(0, 210, 191, 0.14)';
    ctx.fill();
    ctx.strokeStyle = token('--accent');
    ctx.lineWidth = 1.5;
    ctx.stroke();
}

function drawGalaxy() {
    const canvas = galaxyCanvas.value;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    canvas.width = rect.width;
    canvas.height = rect.height;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.fillStyle = token('--bg-1');
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    drawPoints(ctx, canvas.width, canvas.height);
    drawLasso(ctx);
}

function canvasPos(ev: MouseEvent) {
    const rect = galaxyCanvas.value!.getBoundingClientRect();
    return { x: ev.clientX - rect.left, y: ev.clientY - rect.top };
}

function onGalaxyMouseDown(ev: MouseEvent) {
    if (!galaxyCanvas.value) return;
    if (ev.altKey || ev.button === 1 || ev.button === 2) {
        draggingMode = 'pan';
        lastPanMouse = { x: ev.clientX, y: ev.clientY };
    } else {
        draggingMode = 'lasso';
        lassoPoly = [canvasPos(ev)];
    }
}

function onGalaxyMouseMove(ev: MouseEvent) {
    const canvas = galaxyCanvas.value;
    if (!canvas) return;
    const { x, y } = canvasPos(ev);
    if (draggingMode === 'pan') {
        mapPan.x += ev.clientX - lastPanMouse.x;
        mapPan.y += ev.clientY - lastPanMouse.y;
        lastPanMouse = { x: ev.clientX, y: ev.clientY };
        drawGalaxy();
        return;
    }
    if (draggingMode === 'lasso') {
        lassoPoly.push({ x, y });
        drawGalaxy();
        return;
    }
    // Hover hit test: the closest point within 10 px
    let best: GalaxyPoint | null = null;
    let bestD = 100;
    for (const pt of state.mapPoints) {
        const { sx, sy } = toScreen(pt, canvas.width, canvas.height);
        const d = (sx - x) ** 2 + (sy - y) ** 2;
        if (d < bestD) {
            bestD = d;
            best = pt;
        }
    }
    hoverPoint.value = best;
    hoverScreen.value = { x, y };
}

function onGalaxyMouseUp() {
    const canvas = galaxyCanvas.value;
    if (draggingMode === 'lasso' && canvas && lassoPoly.length > 4) {
        state.lassoPaths = state.mapPoints
            .filter(pt => {
                const { sx, sy } = toScreen(pt, canvas.width, canvas.height);
                return pointInPoly(sx, sy, lassoPoly);
            })
            .map(pt => pt.path);
    } else if (draggingMode === 'lasso' && hoverPoint.value) {
        playTrackNow(hoverPoint.value.path);
    }
    draggingMode = 'none';
    lassoPoly = [];
    drawGalaxy();
}

function onGalaxyRightClick() {
    if (hoverPoint.value) setGalaxyRefTrack(galaxyPointSummary(hoverPoint.value));
}

function onGalaxyWheel(ev: WheelEvent) {
    mapZoom = Math.max(0.5, Math.min(8, mapZoom * (ev.deltaY < 0 ? 1.12 : 0.89)));
    drawGalaxy();
}

watch(() => [state.mapPoints, state.mapColorBy, state.lassoPaths], () => nextTick(drawGalaxy));

let resizeObserver: ResizeObserver | null = null;
onMounted(() => {
    nextTick(drawGalaxy);
    resizeObserver = new ResizeObserver(() => drawGalaxy());
    if (galaxyCanvas.value) resizeObserver.observe(galaxyCanvas.value);
});
onUnmounted(() => {
    resizeObserver?.disconnect();
    resizeObserver = null;
});
</script>
