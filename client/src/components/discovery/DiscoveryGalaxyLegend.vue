<template>
<div class="galaxy-legend q-pa-sm rounded-borders">
    <div class="text-caption text-weight-bold text-grey-3 q-mb-xs">{{ title }}</div>

    <template v-if="legend.kind === 'gradient'">
        <div class="galaxy-legend-bar" :style="{ background: `linear-gradient(to right, ${legend.stops.join(', ')})` }"></div>
        <div class="row justify-between text-grey-5 galaxy-legend-small monospace">
            <span>{{ legend.from }}</span><span>{{ legend.to }}</span>
        </div>
    </template>

    <!-- One grid for the two key rows and the numbers: the label column takes its text's width
         and the 12 columns stay inside the box (they overflowed it as flex rows) -->
    <div v-else-if="legend.kind === 'keys'" class="galaxy-legend-keygrid">
        <template v-for="row in KEY_ROWS" :key="row.letter">
            <span class="galaxy-legend-small text-grey-5 ellipsis">{{ t(row.label) }}</span>
            <span v-for="k in legend.items" :key="row.letter + k.num" class="galaxy-legend-key" :style="{ background: row.letter === 'B' ? k.major : k.minor }"></span>
        </template>
        <span></span>
        <span v-for="k in legend.items" :key="'n' + k.num" class="galaxy-legend-small text-grey-5 text-center">{{ k.num }}</span>
    </div>

    <template v-else>
        <div v-for="g in legend.items" :key="g.label" class="row no-wrap items-center galaxy-legend-small">
            <span class="galaxy-legend-dot" :style="{ background: g.color }"></span>
            <span class="ellipsis text-grey-3 q-ml-xs">{{ g.label }}</span>
            <span class="text-grey-6 q-ml-sm monospace">{{ g.count }}</span>
        </div>
        <div v-if="legend.others > 0" class="galaxy-legend-small text-grey-5">
            {{ t('discovery.legendOthers') }} <span class="monospace">{{ legend.others }}</span>
        </div>
    </template>

    <div v-if="legend.noValue > 0" class="row no-wrap items-center galaxy-legend-small q-mt-xs">
        <span class="galaxy-legend-dot" :style="{ background: NO_VALUE_COLOR }"></span>
        <span class="text-grey-5 q-ml-xs">{{ t(noValueLabel) }}</span>
        <span class="text-grey-6 q-ml-sm monospace">{{ legend.noValue }}</span>
    </div>
</div>
</template>

<script lang="ts" setup>
// Legend of the Discovery galaxy map: what the point colors mean for the chosen coloring, and how
// many points have no value for it (drawn grey)
import { computed } from 'vue';
import { NO_VALUE_COLOR, type MapLegend } from '../../logic/discoveryView';
import { useI18n } from '../../scripts/i18n';

const props = defineProps<{ legend: MapLegend; title: string; noReference: boolean }>();
const { t } = useI18n();

const KEY_ROWS = [
    { letter: 'B', label: 'discovery.legendMajor' },
    { letter: 'A', label: 'discovery.legendMinor' },
] as const;

const noValueLabel = computed(() => (props.noReference ? 'discovery.legendNoRef' : 'discovery.legendNoValue'));
</script>

<style scoped>
.galaxy-legend {
    position: absolute;
    left: 10px;
    bottom: 10px;
    z-index: 10;
    pointer-events: none;
    max-width: 240px;
    background: rgba(18, 21, 27, 0.86);
    border: 1px solid rgba(255, 255, 255, 0.08);
}
.galaxy-legend-small {
    font-size: var(--fs-2xs);
    line-height: 16px;
}
.galaxy-legend-bar {
    width: 180px;
    height: 8px;
    border-radius: var(--radius-sm);
}
.galaxy-legend-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
}
/* 12 Camelot columns of 12px after a label column: 2px gaps keep them under the 240px box */
.galaxy-legend-keygrid {
    display: grid;
    grid-template-columns: minmax(0, auto) repeat(12, 12px);
    gap: 2px;
    align-items: center;
}
.galaxy-legend-key {
    height: 10px;
    border-radius: 2px;
}
</style>
