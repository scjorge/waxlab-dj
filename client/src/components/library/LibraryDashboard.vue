<!-- The Collection's overview, in the look of Export & Sync: a hero card with the library's size,
     how much of it is analysed and Scan / Standardize; stat cards; the work still to do (each opens
     its tracks in Tag); formats, genres, BPM ranges and the most common keys. The numbers come from
     the backend's dashboard (logic/libraryDashboard.ts shapes them). -->
<template>
<q-scroll-area class='ldb' data-test='library-dashboard'>
    <div class='ldb__body'>
        <WlCard variant='hero' padding='lg'>
            <div class='ldb__head'>
                <div class='ldb__tile'><WlIcon name='mdi-bookshelf' size='lg' /></div>
                <div class='ldb__title'>
                    <span class='ldb__name ellipsis'>{{ t('library.dash.collection') }}</span>
                    <span class='ldb__where ellipsis'>{{ t('library.dash.folders', { n: roots }) }}</span>
                </div>
                <div class='ldb__actions'>
                    <q-btn
                        outline no-caps color='wl-2' icon='mdi-auto-fix' :label='t("std.open")'
                        :disable='roots === 0' data-test='std-open' @click='openStandardize'
                    />
                    <q-btn
                        unelevated no-caps color='primary' text-color='black' icon='mdi-sync'
                        :label='state.scanning ? t("library.scanning") : t("library.scan")'
                        :loading='state.scanning' :disable='roots === 0'
                        @click='syncLibrarySettingsAndScan(true)'
                    />
                </div>
            </div>
            <template v-if='d && d.totalTracks > 0'>
                <WlProgress
                    :value='d.analyzedCount / d.totalTracks'
                    :label='t("library.dash.analyzedOf", { n: d.analyzedCount, total: d.totalTracks })'
                    show-percent
                />
                <div v-if='d.missingCount > 0' class='ldb__warn'>
                    <WlIcon name='mdi-alert-outline' size='sm' tone='err' />
                    {{ t('library.dash.missingN', { n: d.missingCount }) }}
                    <q-tooltip>{{ t('library.dash.missingTip') }}</q-tooltip>
                </div>
            </template>
        </WlCard>

        <div v-if='state.dashboardLoading && !d' class='ldb__faint'>{{ t('library.dash.computing') }}</div>
        <WlEmptyState
            v-else-if='!d || d.totalTracks === 0'
            icon='mdi-music-off'
            :title='t("library.dash.emptyTitle")'
            :text='t("library.emptyTracks")'
        />
        <template v-else>
            <div class='ldb__stats'>
                <WlCard v-for='s in stats' :key='s.key' padding='md'>
                    <WlStat :label='t(s.label)' :value='s.value' :caption='s.caption' :tone='s.tone' size='lg' />
                </WlCard>
            </div>

            <div class='ldb__grid'>
                <WlCard :title='t("library.dash.pending")' icon='mdi-clipboard-check-outline'>
                    <div v-if='todos.length === 0' class='ldb__faint'>{{ t('library.dash.allFilled') }}</div>
                    <button
                        v-for='td in todos'
                        :key='td.filter'
                        type='button'
                        class='ldb__todo'
                        :class='toneClass(td.tone)'
                        :data-test='`library-todo-${td.filter}`'
                        @click='openInTag(td.filter)'
                    >
                        <span class='ldb__todo-tile'><WlIcon :name='td.icon' size='sm' /></span>
                        <span class='ldb__todo-label ellipsis'>{{ t(td.label) }}</span>
                        <span class='ldb__todo-count wl-num'>{{ td.count }}</span>
                        <WlIcon name='mdi-chevron-right' size='sm' tone='faint' />
                        <q-tooltip>{{ t('library.dash.openFiltered') }}</q-tooltip>
                    </button>
                </WlCard>

                <WlCard v-for='c in charts' :key='c.key' :title='t(c.title)' :icon='c.icon'>
                    <template v-if='c.key === "formats"' #extra>
                        <span class='ldb__extra'>{{ losslessText }}</span>
                    </template>
                    <div v-if='c.bars.length === 0' class='ldb__faint'>{{ t(c.empty) }}</div>
                    <div v-for='b in c.bars' :key='b.label' class='ldb__bar' :class='toneClass(c.tone)'>
                        <span class='ldb__bar-label ellipsis'>{{ b.translate ? t(b.label) : b.label }}</span>
                        <span class='ldb__bar-track'><span class='ldb__bar-fill' :style='{ width: `${b.percent}%` }' /></span>
                        <span class='ldb__bar-val wl-num'>{{ formatPercent(b.percent) }} · {{ b.count }}</span>
                    </div>
                </WlCard>

                <WlCard :title='t("library.dash.keys")' icon='mdi-music-clef-treble'>
                    <div v-if='d.topKeys.length === 0' class='ldb__faint'>{{ t('library.dash.noKeys') }}</div>
                    <div class='ldb__keys'>
                        <span v-for='k in d.topKeys' :key='k.label' class='ldb__key'>
                            <WlKeyBadge :value='k.label' size='sm' />
                            <span class='wl-num'>{{ k.count }}</span>
                        </span>
                    </div>
                </WlCard>
            </div>
        </template>
    </div>
</q-scroll-area>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { libraryState as state, syncLibrarySettingsAndScan, type LibraryQuickFilter } from '../../scripts/library';
import { openStandardize } from '../../stores/standardize';
import { dashboardCharts, dashboardStats, dashboardTodos, formatPercent, percentOf } from '../../logic/libraryDashboard';
import { WlCard, WlEmptyState, WlIcon, WlKeyBadge, WlProgress, WlStat } from '../ui';
import { toneClass } from '../ui/tone';

const props = defineProps<{ roots: number }>();
const $1t = get1t();
const router = useRouter();
const { t } = useI18n();

const d = computed(() => state.dashboard);
const stats = computed(() => (d.value ? dashboardStats(d.value) : []));
const todos = computed(() => (d.value ? dashboardTodos(d.value) : []));
const charts = computed(() => (d.value ? dashboardCharts(d.value) : []));
const losslessText = computed(() => (d.value ? `${formatPercent(percentOf(d.value.losslessCount, d.value.totalTracks))} lossless` : ''));
const roots = computed(() => props.roots);

function openInTag(filter: LibraryQuickFilter) {
    $1t.loadLibraryTracksInQuickTag(filter);
    router.push('/tag');
}
</script>

<style scoped>
.ldb { height: 100%; }
.ldb__body { display: flex; flex-direction: column; gap: var(--space-5); padding: var(--space-6); min-width: 0; }
.ldb__head { display: flex; align-items: center; gap: var(--space-5); min-width: 0; flex-wrap: wrap; }
/* The library's tile: twice a control's height, like Export & Sync's destination tile */
.ldb__tile {
    display: grid; place-items: center; flex-shrink: 0;
    width: calc(2 * var(--control-h)); height: calc(2 * var(--control-h)); border-radius: var(--radius-lg);
    background: linear-gradient(135deg, var(--accent), var(--wave-low)); color: var(--on-accent);
    box-shadow: 0 8px 24px var(--accent-soft);
}
.ldb__title { display: flex; flex-direction: column; gap: var(--space-1); flex: 1 1 auto; min-width: 0; }
.ldb__name { font-size: var(--fs-2xl); font-weight: 600; letter-spacing: -0.02em; }
.ldb__where { font-size: var(--fs-base); color: var(--text-2); }
.ldb__actions { display: flex; align-items: center; gap: var(--space-3); flex-shrink: 0; }
.ldb__warn { display: flex; align-items: center; gap: var(--space-2); font-size: var(--fs-sm); color: var(--err); }
.ldb__faint { font-size: var(--fs-sm); color: var(--text-3); }
.ldb__extra { font-size: var(--fs-sm); color: var(--info); }
.ldb__stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(var(--menu-sm), 1fr)); gap: var(--space-5); }
.ldb__grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(var(--dialog-sm), 100%), 1fr)); gap: var(--space-5); align-items: start; }
/* A piece of work still to do: a tile in its tone, the label, how many tracks, and a chevron */
.ldb__todo {
    display: flex; align-items: center; gap: var(--space-4); width: 100%; min-width: 0;
    min-height: var(--control-h); padding: var(--space-2) var(--space-2); border: 0; border-bottom: 1px solid var(--line);
    border-radius: var(--radius-sm); background: transparent; color: var(--text-1); text-align: left; cursor: pointer;
    transition: background var(--t-fast) var(--ease);
}
.ldb__todo:last-of-type { border-bottom: 0; }
.ldb__todo:hover { background: var(--bg-hover); }
.ldb__todo:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
.ldb__todo-tile {
    display: grid; place-items: center; flex-shrink: 0; width: var(--control-h-sm); height: var(--control-h-sm);
    border-radius: var(--radius-sm); background: color-mix(in srgb, var(--tone) 16%, transparent); color: var(--tone);
}
.ldb__todo-label { flex: 1 1 auto; min-width: 0; font-size: var(--fs-base); }
.ldb__todo-count { font-weight: 600; color: var(--tone); }
/* A bar of a chart: the label, the share as a bar in the chart's tone, the share and the count */
.ldb__bar { display: grid; grid-template-columns: minmax(0, 9fr) minmax(0, 16fr) auto; align-items: center; gap: var(--space-4); padding: var(--space-2) 0; }
.ldb__bar-label { font-size: var(--fs-sm); color: var(--text-1); }
.ldb__bar-track { height: var(--space-2); border-radius: var(--radius-pill); background: var(--bg-3); overflow: hidden; }
.ldb__bar-fill { display: block; height: 100%; border-radius: var(--radius-pill); background: var(--tone); }
.ldb__bar-val { font-size: var(--fs-sm); color: var(--text-2); white-space: nowrap; }
.ldb__keys { display: flex; flex-wrap: wrap; gap: var(--space-3); }
.ldb__key {
    display: inline-flex; align-items: center; gap: var(--space-2); padding: var(--space-1) var(--space-3) var(--space-1) var(--space-1);
    border: 1px solid var(--line); border-radius: var(--radius-pill); font-size: var(--fs-sm); color: var(--text-2);
}
</style>
