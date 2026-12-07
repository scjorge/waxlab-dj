<template>
<q-menu dark anchor='bottom left' self='top left'>
    <div class='q-pa-sm column items-center dj-camelot-menu'>
        <div class='row items-center justify-between full-width q-pb-xs'>
            <span class='text-caption wl-text-1 text-weight-bold'>{{ t('camelot.title') }}</span>
            <q-btn v-if='canReset' dense flat no-caps size='xs' color='wl-1' :label='t("camelot.original")' v-close-popup @click='$emit("reset")' />
        </div>
        <svg width='236' height='236' viewBox='0 0 236 236' class='dj-camelot-svg'>
            <g v-for='item in CAMELOT_WHEEL_DATA' :key='item.num'>
                <!-- Outer Ring: Major (B) -->
                <path
                    :d='camelotWedgePath(118, 118, 76, 112, item.num)'
                    :fill='item.colorB'
                    :fill-opacity='normalized === item.major ? 0.95 : 0.42'
                    :class='{ "dj-wheel-wedge--on": normalized === item.major }'
                    :stroke-width='normalized === item.major ? 2.2 : 1.5'
                    class='dj-wheel-wedge'
                    v-close-popup
                    @click='$emit("select", item.major)'
                >
                    <title>{{ item.major }} · {{ item.majorNote }}</title>
                </path>
                <text
                    :x='camelotLabelPos(118, 118, 94, item.num).x'
                    :y='camelotLabelPos(118, 118, 94, item.num).y - 3'
                    class='dj-wheel-text'
                >{{ item.major }}</text>
                <text
                    :x='camelotLabelPos(118, 118, 94, item.num).x'
                    :y='camelotLabelPos(118, 118, 94, item.num).y + 7'
                    class='dj-wheel-sub'
                >{{ item.majorNote }}</text>

                <!-- Inner Ring: Minor (A) -->
                <path
                    :d='camelotWedgePath(118, 118, 40, 75, item.num)'
                    :fill='item.colorA'
                    :fill-opacity='normalized === item.minor ? 0.95 : 0.42'
                    :class='{ "dj-wheel-wedge--on": normalized === item.minor }'
                    :stroke-width='normalized === item.minor ? 2.2 : 1.5'
                    class='dj-wheel-wedge'
                    v-close-popup
                    @click='$emit("select", item.minor)'
                >
                    <title>{{ item.minor }} · {{ item.minorNote }}</title>
                </path>
                <text
                    :x='camelotLabelPos(118, 118, 57.5, item.num).x'
                    :y='camelotLabelPos(118, 118, 57.5, item.num).y - 3'
                    class='dj-wheel-text'
                >{{ item.minor }}</text>
                <text
                    :x='camelotLabelPos(118, 118, 57.5, item.num).x'
                    :y='camelotLabelPos(118, 118, 57.5, item.num).y + 7'
                    class='dj-wheel-sub'
                >{{ item.minorNote }}</text>
            </g>
            <!-- Center Hub -->
            <circle cx='118' cy='118' r='36' stroke-width='1' class='dj-wheel-hub' />
            <text x='118' y='114' text-anchor='middle' class='dj-wheel-hub-key' font-size='12' font-weight='700' font-family='monospace'>
                {{ formatted.camelot || '--' }}
            </text>
            <text x='118' y='128' text-anchor='middle' class='dj-wheel-hub-note' font-size='10' font-family='monospace'>
                {{ formatted.note || 'KEY' }}
            </text>
        </svg>
    </div>
</q-menu>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useI18n } from '../scripts/i18n';
const { t } = useI18n();
import {
    CAMELOT_WHEEL_DATA,
    camelotLabelPos,
    camelotWedgePath,
    formatCamelotWithNote,
    parseCamelot,
} from '../scripts/camelot';

const props = defineProps<{
    currentKey?: string;
    canReset?: boolean;
}>();

defineEmits<{
    (e: 'select', key: string): void;
    (e: 'reset'): void;
}>();

const normalized = computed(() => {
    const p = parseCamelot(props.currentKey);
    return p ? `${p.num}${p.letter}` : '';
});

const formatted = computed(() => formatCamelotWithNote(props.currentKey));
</script>

<style scoped>
.dj-camelot-svg {
    display: block;
    user-select: none;
}
.dj-camelot-menu {
    background: var(--bg-1);
    border: 1px solid var(--line-strong);
}
.dj-wheel-wedge {
    stroke: var(--bg-1);
    cursor: pointer;
    transition: fill-opacity 0.12s ease;
}
.dj-wheel-wedge--on {
    stroke: var(--text-1);
}
.dj-wheel-hub {
    fill: var(--bg-2);
    stroke: var(--line-strong);
}
.dj-wheel-hub-key {
    fill: var(--text-1);
}
.dj-wheel-hub-note {
    fill: var(--text-2);
}
.dj-wheel-wedge:hover {
    fill-opacity: 0.88;
}
.dj-wheel-text {
    fill: var(--text-1);
    font-size: var(--fs-2xs);
    font-weight: 700;
    font-family: var(--font-mono);
    text-anchor: middle;
    pointer-events: none;
}
.dj-wheel-sub {
    fill: rgba(255, 255, 255, 0.82);
    font-size: 7.5px;
    font-family: var(--font-mono);
    text-anchor: middle;
    pointer-events: none;
}
</style>
