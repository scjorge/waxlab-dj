<template>
    <div class='selected-bar-thin bg-primary' v-if='selected'></div>

    <q-card class='qt-tile-thin row no-wrap items-center' :class='{"qt-tile-thin-selected": selected, "qt-tile-thin-odd": odd}'>
        <div
            class='qt-thin-col row items-center no-wrap q-px-xs text-caption wl-text-2 qtt-col-num'
            :class='{ "cursor-grab": canReorder }'
        >
            <q-icon v-if='canReorder' name='mdi-drag-vertical' size='13px' class='wl-text-2' />
            <span class='col text-center monospace' style='font-size: var(--fs-xs);'>{{ (orderIndex ?? rowIndex ?? 0) + 1 }}</span>
        </div>
        <div class='qt-thin-col row items-center justify-center qtt-col-status'>
            <q-icon
                :name='analyzed ? "mdi-check-circle" : "mdi-circle-outline"'
                size='15px'
                :color='analyzed ? "primary" : "wl-3"'
            >
                <q-tooltip>{{ analyzed ? t('pl.analyzed') : t('pl.notAnalyzed') }}</q-tooltip>
            </q-icon>
        </div>
        <!-- A loaded playlist's row: move up / down (manual order) and remove, as on the Playlists screen -->
        <div v-if='playlistActions' class='qt-thin-col row items-center justify-center no-wrap qtt-col-pl'>
            <template v-if='canReorder'>
                <q-btn flat round dense size='xs' icon='mdi-arrow-up' color='wl-2' :disable='first' :aria-label='t("qt.pl.moveUp")' @click.stop='emit("move", -1)' />
                <q-btn flat round dense size='xs' icon='mdi-arrow-down' color='wl-2' :disable='last' :aria-label='t("qt.pl.moveDown")' @click.stop='emit("move", 1)' />
            </template>
            <q-btn v-if='canRemove' flat round dense size='xs' icon='mdi-close' color='negative' :aria-label='t("qt.pl.remove")' data-test='qt-pl-remove' @click.stop='emit("remove")'>
                <q-tooltip>{{ t('qt.pl.remove') }}</q-tooltip>
            </q-btn>
        </div>
        <template v-for='colId in visibleColumnIds' :key='colId'>
            <!-- Album art, sized to the row -->
            <div v-if='colId == "art"' class='qt-thin-col qt-thin-art row items-center justify-center'>
                <div class='qt-thin-art-wrap relative-position cursor-pointer' @mousedown.stop @click.stop='toggleTrackPlay'>
                    <img :src='art' loading='lazy' class='qt-thin-art-img' @error='(e: Event) => (e.target as HTMLImageElement).src = PLACEHOLDER_IMG'>
                    <div class='qt-art-play-overlay row items-center justify-center' :class='{ "qt-art-playing": isTrackPlaying }'>
                        <q-icon :name='isTrackPlaying ? "mdi-pause" : "mdi-play"' size='15px' color='white' />
                    </div>
                </div>
            </div>
            <!-- The title with the artist under it, as in the Collection's track table -->
            <div v-else-if='colId == "titleArtist"' class='q-px-sm qt-thin-col qt-thin-titleArtist qtt-names'>
                <span class='row items-center no-wrap qtt-names__line'>
                    <span class='qtt-names__title ellipsis' :class='{ "qtt-names__title--playing": isTrackPlaying }'>{{ shown.title }}</span>
                    <MatchMarks v-if='match' :match='match' />
                </span>
                <span class='qtt-names__artist ellipsis'>{{ shown.artists.join(", ") || "—" }}</span>
            </div>
            <div v-else-if='colId == "title"' class='text-caption wl-text-1 text-weight-medium q-px-sm text-no-wrap ellipsis qt-thin-col qt-thin-title'>{{ shown.title }}</div>
            <div v-else-if='colId == "artist"' class='text-caption title-span wl-text-2 text-weight-medium q-px-sm text-no-wrap ellipsis qt-thin-col qt-thin-artist'>{{ shown.artists.join(", ") }}</div>

            <!-- Mood -->
            <div v-else-if='colId == "mood"' class='q-px-sm text-left text-weight-medium qt-thin-col qt-thin-mood'>
                <q-chip 
                    dense 
                    v-if='getMood(shown.mood)' 
                    :color='getMood(shown.mood)!.color'  
                    :outline='getMood(shown.mood)!.outline'
                    :label='getMood(shown.mood)!.mood'
                    class='text-no-wrap ellipsis'
                ></q-chip>
            </div>

            <!-- Rating -->
            <div v-else-if='colId == "energy"' class='q-px-sm qt-thin-col qt-thin-energy'>
                <q-rating 
                    size='1.2em' 
                    v-model='shown.energy'
                    no-reset
                    :readonly='!selected'
                ></q-rating>
            </div>

            <!-- Genres -->
            <div v-else-if='colId == "genre"' class='wl-text-1 text-caption text-weight-bold text-no-wrap ellipsis qt-thin-col qt-thin-genre'>
                <span v-if='selected'>
                    <span 
                        v-for='(genre, i) in shown.genres' 
                        :key='"gen"+i'
                        :class='{"hover-strike": selected}'
                        @click='shown.toggleGenre(genre)'
                    >
                        {{genre}}<span v-if='i != shown.genres.length - 1'>, </span>
                    </span>
                </span>
                <span v-if='!selected'>{{shown.genres.join(', ')}}</span>
            </div>

            <!-- Year, BPM, Key -->
            <div v-else-if='colId == "year"' class='text-caption monospace wl-text-2 text-weight-medium text-no-wrap ellipsis q-pl-sm qt-thin-col qt-thin-year'>{{shown.year}}</div>
            <div v-else-if='colId == "bpm"' class='text-caption monospace wl-text-1 text-weight-medium text-no-wrap ellipsis qt-thin-col qt-thin-bpm'><span v-if='shown.bpm'>{{formatBpm(shown.bpm)}}</span></div>
            <div v-else-if='colId == "key"' class='text-caption monospace text-weight-medium text-no-wrap ellipsis qt-thin-col qt-thin-key' :style='keyColor(shown.key)'>{{shown.key}}</div>

            <!-- Custom -->
            <div
                v-else-if='colId == "custom"'
                class='no-wrap text-no-wrap row q-px-sm'
                :class='$1t.settings.value.quickTag.columnWidths.custom ? "qt-thin-col" : "col qt-thin-custom"'
                :style='$1t.settings.value.quickTag.columnWidths.custom ? `width: var(${columnVar("custom")}, 120px)` : ""'
            >
                <div v-for='(tag, i) in shown.getAllCustom()' :key='"qtc"+i'  @click='removeCustom(tag)'>
                    <q-chip 
                        icon='mdi-close'
                        dense 
                        square 
                        :label='tag.value' 
                        outline 
                        color='primary' 
                        class='qt-tile-chip'                    
                    ></q-chip>
                </div>
            </div>

            <!-- Extra tag / technical columns -->
            <div
                v-else
                class='text-caption wl-text-2 text-weight-medium q-px-sm text-no-wrap ellipsis qt-thin-col'
                :style='`width: var(${columnVar(colId)}, 120px)`'
            >{{ columnValue(shown, colId) }}</div>
        </template>
    </q-card>
</template>

<script lang='ts' setup>
import { computed, PropType, toRef } from 'vue';
import { useI18n } from '../scripts/i18n';
import MatchMarks, { type TrackMatch } from './playlists/MatchMarks.vue';
import { get1t } from '../scripts/onetagger';
import { keyColor, PLACEHOLDER_IMG, QTTrack } from '../scripts/quicktag';
import { useTileTrack } from './quicktag/useTileTrack';
import { columnValue, columnVar, orderedThinColumnIds } from '../scripts/qtcolumns';
import { formatBpm, httpUrl } from '../scripts/utils';

const $1t = get1t();
const props = defineProps({
    track: { required: true, type: QTTrack },
    noArtCache: { default: false, type: Boolean },
    odd: { required: false, type: Boolean, default: false },
    orderIndex: { required: false, type: Number, default: undefined },
    rowIndex: { required: false, type: Number, default: undefined },
    canReorder: { default: false, type: Boolean },
    analyzed: { default: false, type: Boolean },
    /** A loaded playlist's row: the move / remove column */
    playlistActions: { default: false, type: Boolean },
    canRemove: { default: false, type: Boolean },
    first: { default: false, type: Boolean },
    last: { default: false, type: Boolean },
    /** Harmony / similarity with the playing track (a loaded playlist) */
    match: { default: null, type: Object as PropType<TrackMatch | null> },
});
const emit = defineEmits<{ (e: 'move', delta: number): void; (e: 'remove'): void }>();
const { t } = useI18n();
const visibleColumnIds = computed(() => orderedThinColumnIds($1t.settings.value.quickTag));
const inputTrack = toRef(props, 'track');
const { shown, selected, getMood, removeCustom } = useTileTrack(inputTrack);
// Is this track odd (highlight)
const odd = props.odd;






const art = computed(() => `${httpUrl()}/thumb?path=${encodeURIComponent(shown.value.path)}${props.noArtCache ? "&_=" + Math.random().toString() : ""}`);


const isTrackPlaying = computed(() => $1t.player.value.playing && $1t.player.value.path === shown.value.path);

function toggleTrackPlay() {
    const path = shown.value.path;
    if (!selected.value || $1t.quickTag.value.track.tracks.length !== 1) {
        $1t.loadQTTrack(shown.value);
    }
    if (isTrackPlaying.value) {
        $1t.player.value.pause();
    } else {
        if ($1t.player.value.path !== path) {
            $1t.player.value.loadTrack(path);
        }
        $1t.player.value.play();
    }
}

</script>

<style lang='scss' scoped>
/* The two-line Title / Artist cell (the Collection's track table look) */
.qtt-names { display: flex; flex-direction: column; justify-content: center; line-height: 1.3; }
.qtt-names__title { font-size: var(--fs-base); font-weight: 500; color: var(--text-1); }
.qtt-names__title--playing { color: var(--accent); }
.qtt-names__artist { font-size: var(--fs-sm); color: var(--text-2); }
/* Fixed columns of the thin list: position and status (the header uses the same widths) */
.qtt-col-num { width: 44px; flex-shrink: 0; }
.qtt-col-status { width: 28px; flex-shrink: 0; }
.qtt-col-pl { width: 72px; flex-shrink: 0; }
.qtt-names__line { gap: var(--space-2); min-width: 0; }

/* A row of the track table (WlTrackTable's look): flat, a line between rows, hover and selection
   from the tokens. 32 px tall with its margins, the virtual scroll's item size; the 4 px side
   margins keep it aligned with QuickTagListHeader. */
.qt-tile-thin {
    height: calc(var(--qt-row-h, 32px) - 1px);
    min-width: max-content;
    margin: 0 4px 1px;
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--line);
    border-radius: 0;
    box-shadow: none;
    transition: background var(--t-fast) var(--ease);
}

.qt-tile-thin:hover {
    background: var(--bg-hover);
}

.qt-tile-thin-selected {
    background: var(--bg-active) !important;
}

.qt-thin-art-wrap {
    width: calc(var(--qt-art-col, 32px) - 9px);
    height: calc(var(--qt-art-col, 32px) - 9px);
    border-radius: var(--radius-sm);
    overflow: hidden;
}

.qt-thin-art-img {
    width: 100%;
    height: 100%;
    border-radius: var(--radius-sm);
    object-fit: cover;
    display: block;
}

.qt-art-play-overlay {
    position: absolute;
    inset: 0;
    background: var(--scrim);
    opacity: 0;
    transition: opacity var(--t-fast) var(--ease);
}

.qt-tile-thin:hover .qt-art-play-overlay,
.qt-art-play-overlay.qt-art-playing {
    opacity: 1;
}

.selected-bar-thin {
    position: absolute;
    width: 3px;
    height: calc(var(--qt-row-h, 32px) - 1px);
    border-radius: var(--radius-sm);
    left: 4px;
    z-index: 3;
}

</style>