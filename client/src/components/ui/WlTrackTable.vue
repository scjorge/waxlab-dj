<!-- The track table (redesign phase 5): virtualized, its columns as data (logic/trackTable.ts), art
     and title/artist on two lines, the mini waveform, BPM, key, energy, genre and time.
     <WlTrackTable :rows='tracks' v-model:sort='sort' :selected-id='id' :playing-id='path'
                   @select='onSelect' @play='onPlay' />
     Props: rows (TrackRow), columns (keys; default all), sort ({by, dir}, v-model; the parent
     sorts the rows), selectedId (trackId), playingPath (the player's path), playing (it is
     playing, not paused), itemSize (a fixed row height instead of the density's), scrollX (rows
     wider than the table scroll sideways, the header with them).
     Slots: head (replaces the header), row ({row, index}: replaces the default row, for lists
     with their own columns such as Tag's). Emits select (row, index), play (row), scroll (the
     body's scroll event). Exposes scrollTo(index, align) and scrollEl(). -->
<template>
<div ref='root' class='wl-track-table' :class='{ "wl-track-table--scroll-x": scrollX }' :style='{ "--tt-grid": grid, "--tt-row-h": `${rowHeight}px` }' role='grid' :aria-rowcount='rows.length'>
    <template v-if='!scrollX'><slot name='head'><div class='wl-track-table__head' role='row'>
        <span />
        <span
            v-for='col in cols'
            :key='col.key'
            class='wl-track-table__th'
            :class='[`wl-track-table--${col.align}`, { "wl-track-table__th--sortable": col.sort, "wl-track-table__th--active": col.sort && sort?.by === col.sort }]'
            role='columnheader'
            :aria-sort='col.sort && sort?.by === col.sort ? (sort.dir === "asc" ? "ascending" : "descending") : undefined'
            :data-test='`tt-head-${col.key}`'
            @click='col.sort && toggleSort(col.sort)'
        >
            <span class='ellipsis'>{{ t(col.label) }}</span>
            <WlIcon v-if='col.sort && sort?.by === col.sort' :name='sort.dir === "asc" ? "mdi-arrow-up" : "mdi-arrow-down"' size='sm' tone='accent' />
        </span>
    </div></slot></template>
    <q-virtual-scroll
        ref='scroller'
        class='wl-track-table__body'
        :items='rows'
        :virtual-scroll-item-size='rowHeight'
        :virtual-scroll-slice-size='30'
        @virtual-scroll='onScroll'
        @scroll='(e: Event) => emit("scroll", e)'
    >
        <template v-if='scrollX && $slots.head' #before>
            <div class='wl-track-table__sticky-head'><slot name='head' /></div>
        </template>
        <template v-slot='{ item: row, index }'>
            <slot v-if='$slots.row' name='row' :row='(row as R)' :index='(index as number)' />
            <div
                v-else
                :key='row.trackId || row.path'
                class='wl-track-table__row'
                :class='{
                    "wl-track-table__row--selected": row.trackId === selectedId,
                    "wl-track-table__row--playing": row.path === playingPath,
                    "wl-track-table__row--missing": row.available === false,
                }'
                role='row'
                :aria-selected='row.trackId === selectedId'
                data-test='tt-row'
                @click='emit("select", row, index)'
                @dblclick='emit("play", row)'
            >
                <q-btn
                    flat round dense size='sm'
                    :icon='row.path === playingPath && playing ? "mdi-pause" : "mdi-play"'
                    :color='row.path === playingPath ? "primary" : "wl-2"'
                    :disable='row.available === false'
                    class='wl-track-table__play'
                    @click.stop='emit("play", row)'
                />
                <template v-for='col in cols' :key='col.key'>
                    <span v-if='col.key === "title"' class='wl-track-table__title-cell' role='gridcell'>
                        <span class='wl-track-table__art' :style='{ "--art-hue": artHue(row.trackId || row.path) }'>
                            <WlIcon name='mdi-music-note' size='sm' />
                        </span>
                        <span class='wl-track-table__names'>
                            <span class='wl-track-table__title ellipsis'>{{ row.title || row.filename || row.path }}</span>
                            <span class='wl-track-table__artist ellipsis'>{{ row.artist || '—' }}</span>
                        </span>
                    </span>
                    <span v-else-if='col.key === "wave"' role='gridcell'>
                        <WlMiniWave :peaks='trackWaves.get(row.trackId) ?? null' />
                    </span>
                    <span v-else-if='col.key === "bpm"' class='wl-track-table--right wl-num' role='gridcell'>
                        {{ row.bpm ? Math.round(row.bpm) : '—' }}
                    </span>
                    <span v-else-if='col.key === "key"' class='wl-track-table--center' role='gridcell'>
                        <WlKeyBadge :value='row.key ?? ""' size='sm' />
                    </span>
                    <span v-else-if='col.key === "energy"' role='gridcell'>
                        <WlEnergyMeter :value='row.energy === null ? null : row.energy * 10' :label='t("tracks.colEnergy")' />
                    </span>
                    <span v-else-if='col.key === "genre"' class='wl-track-table__muted ellipsis' role='gridcell'>{{ row.genre || '—' }}</span>
                    <span v-else class='wl-track-table--right wl-track-table__muted wl-num' role='gridcell'>{{ formatDuration(row.durationSec) }}</span>
                </template>
            </div>
        </template>
    </q-virtual-scroll>
</div>
</template>

<script lang='ts' setup generic='R extends { path: string }'>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import type { QVirtualScroll } from 'quasar';
import { useI18n } from '../../scripts/i18n';
import { settings } from '../../stores/settings';
import { formatDuration } from '../../logic/playlistView';
import { artHue, DEFAULT_TRACK_COLUMNS, fitColumns, gridColumns, TRACK_COLUMNS, visibleIds, type TrackColumnKey, type TrackRow } from '../../logic/trackTable';
import { requestTrackWaves, trackWaves } from '../../stores/trackWaves';
import WlEnergyMeter from './WlEnergyMeter.vue';
import WlIcon from './WlIcon.vue';
import WlKeyBadge from './WlKeyBadge.vue';
import WlMiniWave from './WlMiniWave.vue';

export interface TrackSort { by: string; dir: 'asc' | 'desc' }

const props = withDefaults(defineProps<{
    /** TrackRow for the default row; any row with a path when the row slot draws it */
    rows: readonly R[];
    columns?: readonly TrackColumnKey[];
    sort?: TrackSort | null;
    selectedId?: string | null;
    playingPath?: string | null;
    playing?: boolean;
    itemSize?: number | null;
    scrollX?: boolean;
}>(), { columns: () => DEFAULT_TRACK_COLUMNS, sort: null, selectedId: null, playingPath: null, playing: false, itemSize: null, scrollX: false });
const emit = defineEmits<{ select: [TrackRow, number]; play: [TrackRow]; 'update:sort': [TrackSort]; scroll: [Event] }>();
defineSlots<{ head?: () => unknown; row?: (p: { row: R; index: number }) => unknown }>();
const { t } = useI18n();

/** The row height in CSS pixels, for the virtual scroll: two lines of text, 44 comfortable or 36
 *  compact (the density setting; --tt-row-h in the styles) */
const rowHeight = computed(() => props.itemSize ?? (settings.value.density === 'compact' ? 36 : 44));
const root = ref<HTMLElement | null>(null);
const width = ref(0);
/** The columns that fit the table's width: the least useful go first when it narrows */
const shown = computed(() => fitColumns(props.columns, width.value));
const cols = computed(() => shown.value.map(k => TRACK_COLUMNS[k]));
const grid = computed(() => gridColumns(shown.value));
const scroller = ref<QVirtualScroll | null>(null);
let observer: ResizeObserver | null = null;
onMounted(() => {
    observer = new ResizeObserver(([entry]) => { width.value = entry.contentRect.width; });
    if (root.value) observer.observe(root.value);
});
onBeforeUnmount(() => observer?.disconnect());

function toggleSort(by: string) {
    const dir = props.sort?.by === by && props.sort.dir === 'asc' ? 'desc' : 'asc';
    emit('update:sort', { by, dir });
}

function onScroll(e: { from: number; to: number }) {
    if (shown.value.includes('wave')) requestTrackWaves(visibleIds(props.rows as unknown as readonly TrackRow[], e.from, e.to));
}

type Align = 'start' | 'center' | 'end' | 'start-force' | 'center-force' | 'end-force';
defineExpose({
    scrollTo: (index: number, align: Align = 'center-force') => scroller.value?.scrollTo(index, align),
    /** The element that scrolls (both ways with scrollX) */
    scrollEl: () => (scroller.value?.$el as HTMLElement | undefined),
});
</script>

<style scoped>
.wl-track-table {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
}
.wl-track-table__head,
.wl-track-table__row {
    display: grid;
    grid-template-columns: var(--tt-grid);
    align-items: center;
    column-gap: var(--space-4);
    padding: 0 var(--space-4);
}
.wl-track-table__head {
    height: var(--control-h);
    border-bottom: 1px solid var(--line);
    color: var(--text-3);
    font-size: var(--fs-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
}
.wl-track-table__th {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
}
.wl-track-table__th--sortable { cursor: pointer; }
.wl-track-table__th--sortable:hover,
.wl-track-table__th--active { color: var(--text-1); }
.wl-track-table__body {
    flex: 1 1 auto;
    min-height: 0;
}
/* Rows wider than the table: the body scrolls both ways and the header sticks to its top */
.wl-track-table--scroll-x .wl-track-table__body { overflow: auto; }
.wl-track-table__sticky-head {
    position: sticky;
    top: 0;
    z-index: 2;
    background: var(--bg-0);
    min-width: max-content;
}
/* The row height is the virtual scroll's rowHeight (--tt-row-h) */
.wl-track-table__row {
    height: var(--tt-row-h);
    border-bottom: 1px solid var(--line);
    font-size: var(--fs-base);
    color: var(--text-1);
    cursor: default;
    transition: background var(--t-fast) var(--ease);
}
.wl-track-table__row:hover { background: var(--bg-hover); }
.wl-track-table__row--selected { background: var(--bg-active); }
.wl-track-table__row--playing .wl-track-table__title { color: var(--accent); }
.wl-track-table__row--missing { opacity: 0.45; }
.wl-track-table--left { justify-content: flex-start; text-align: left; }
.wl-track-table--center { justify-content: center; text-align: center; }
.wl-track-table--right { justify-content: flex-end; text-align: right; }
.wl-track-table__muted { color: var(--text-2); }
.wl-track-table__title-cell {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
}
/* Placeholder art: a gradient of the track's own hue, the same on every visit */
.wl-track-table__art {
    flex: 0 0 auto;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--control-h);
    height: var(--control-h);
    border-radius: var(--radius-sm);
    color: var(--text-1);
    background: linear-gradient(135deg, hsl(var(--art-hue) 55% 38%), hsl(calc(var(--art-hue) + 40) 60% 22%));
}
.wl-track-table__names {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
}
.wl-track-table__title { font-weight: 500; }
.wl-track-table__artist {
    font-size: var(--fs-sm);
    color: var(--text-2);
}
</style>
