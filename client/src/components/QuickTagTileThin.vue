<template>
    <div class='selected-bar-thin bg-primary' v-if='selected'></div>

    <q-card class='qt-tile-thin row no-wrap items-center' :class='{"qt-tile-thin-selected": selected, "qt-tile-thin-odd": odd}'>
        <div
            class='qt-thin-col row items-center no-wrap q-px-xs text-caption text-grey-5'
            style='width: 44px; flex-shrink: 0;'
            :class='{ "cursor-grab": canReorder }'
        >
            <q-icon v-if='canReorder' name='mdi-drag-vertical' size='13px' class='text-grey-6' />
            <span class='col text-center monospace' style='font-size: var(--fs-xs);'>{{ (orderIndex ?? rowIndex ?? 0) + 1 }}</span>
        </div>
        <div class='qt-thin-col row items-center justify-center' style='width: 28px; flex-shrink: 0;'>
            <q-icon
                :name='analyzed ? "mdi-check-circle" : "mdi-circle-outline"'
                size='15px'
                :color='analyzed ? "primary" : "grey-7"'
            >
                <q-tooltip>{{ analyzed ? "Analisada" : "Não analisada" }}</q-tooltip>
            </q-icon>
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
            <div v-else-if='colId == "title"' class='text-caption text-grey-4 text-weight-medium q-px-sm text-no-wrap ellipsis qt-thin-col qt-thin-title'>{{ track.title }}</div>
            <div v-else-if='colId == "artist"' class='text-caption title-span text-grey-6 text-weight-medium q-px-sm text-no-wrap ellipsis qt-thin-col qt-thin-artist'>{{ track.artists.join(", ") }}</div>

            <!-- Mood -->
            <div v-else-if='colId == "mood"' class='q-px-sm text-left text-weight-medium qt-thin-col qt-thin-mood'>
                <q-chip 
                    dense 
                    v-if='getMood(track.mood)' 
                    :color='getMood(track.mood)!.color'  
                    :outline='getMood(track.mood)!.outline'
                    :label='getMood(track.mood)!.mood'
                    class='text-no-wrap ellipsis'
                ></q-chip>
            </div>

            <!-- Rating -->
            <div v-else-if='colId == "energy"' class='q-px-sm qt-thin-col qt-thin-energy'>
                <q-rating 
                    size='1.2em' 
                    v-model='track.energy'
                    no-reset
                    :readonly='!selected'
                ></q-rating>
            </div>

            <!-- Genres -->
            <div v-else-if='colId == "genre"' class='text-grey-4 text-caption text-weight-bold text-no-wrap ellipsis qt-thin-col qt-thin-genre'>
                <span v-if='selected'>
                    <span 
                        v-for='(genre, i) in track.genres' 
                        :key='"gen"+i'
                        :class='{"hover-strike": selected}'
                        @click='track.toggleGenre(genre)'
                    >
                        {{genre}}<span v-if='i != track.genres.length - 1'>, </span>
                    </span>
                </span>
                <span v-if='!selected'>{{track.genres.join(', ')}}</span>
            </div>

            <!-- Year, BPM, Key -->
            <div v-else-if='colId == "year"' class='text-caption monospace text-grey-6 text-weight-medium text-no-wrap ellipsis q-pl-sm qt-thin-col qt-thin-year'>{{track.year}}</div>
            <div v-else-if='colId == "bpm"' class='text-caption monospace text-grey-4 text-weight-medium text-no-wrap ellipsis qt-thin-col qt-thin-bpm'><span v-if='track.bpm'>{{formatBpm(track.bpm)}}</span></div>
            <div v-else-if='colId == "key"' class='text-caption monospace text-weight-medium text-no-wrap ellipsis qt-thin-col qt-thin-key' :style='keyColor(track.key)'>{{track.key}}</div>

            <!-- Custom -->
            <div
                v-else-if='colId == "custom"'
                class='no-wrap text-no-wrap row q-px-sm'
                :class='$1t.settings.value.quickTag.columnWidths.custom ? "qt-thin-col" : "col qt-thin-custom"'
                :style='$1t.settings.value.quickTag.columnWidths.custom ? `width: var(${columnVar("custom")}, 120px)` : ""'
            >
                <div v-for='(tag, i) in track.getAllCustom()' :key='"qtc"+i'  @click='removeCustom(tag)'>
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
                class='text-caption text-grey-5 text-weight-medium q-px-sm text-no-wrap ellipsis qt-thin-col'
                :style='`width: var(${columnVar(colId)}, 120px)`'
            >{{ columnValue(track, colId) }}</div>
        </template>
    </q-card>
</template>

<script lang='ts' setup>
import { computed, toRef } from 'vue';
import { get1t } from '../scripts/onetagger';
import { CustomTagInfo, keyColor, PLACEHOLDER_IMG, QTTrack } from '../scripts/quicktag';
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
    analyzed: { default: false, type: Boolean }
});
const visibleColumnIds = computed(() => orderedThinColumnIds($1t.settings.value.quickTag));
const inputTrack = toRef(props, 'track');
// Is this track odd (highlight)
const odd = props.odd;

/// Get mood by name
function getMood(name?: string) {
    if (!name) return;
    let mood = $1t.settings.value.quickTag.moods.find(m => m.mood == name);
    // Inject outline if unknown mood
    if (mood) {
        mood.outline = false;
        return mood;
    }
    return { mood: name, color: 'white', outline: true };
}


/// Remove custom tag chip
function removeCustom(tag: CustomTagInfo) {
    if (!selected.value) return;

    if (tag.type === 'custom') {
        track.value.removeCustom(tag.index, tag.value);
        return;
    }    
    // Note
    let values = track.value.getNote().split(",")
                .map(n => n.trim())
                .filter(n => n && n != tag.value);
    track.value.setNote(values.join(", "));  // Note the space after comma
}


/// If selected, use selected track, else input track
const track = computed(() => {
    let track = $1t.quickTag.value.track.getTrack(inputTrack.value.path);
    if (!track) track = inputTrack.value;
    return track;
});
/// Is built-in column visible
function visible(id: string) {
    return !$1t.settings.value.quickTag.hiddenColumns.includes(id);
}

const art = computed(() => `${httpUrl()}/thumb?path=${encodeURIComponent(track.value.path)}${props.noArtCache ? "&_=" + Math.random().toString() : ""}`);

/// Is track selected
const selected = computed(() => $1t.quickTag.value.track.isSelected(track.value));

const isTrackPlaying = computed(() => $1t.player.value.playing && $1t.player.value.path === track.value.path);

function toggleTrackPlay() {
    const path = track.value.path;
    if (!selected.value || $1t.quickTag.value.track.tracks.length !== 1) {
        $1t.loadQTTrack(track.value);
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

.qt-tile-thin {
    height: 29px;
    min-width: max-content;
    margin-top: 2px;
    margin-bottom: 2px;
    margin-left: 4px;
    margin-right: 4px;
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.04);
    border-radius: var(--radius-sm);
    transition: background 0.1s ease, border-color 0.1s ease;
}

.qt-tile-thin:hover {
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(255, 255, 255, 0.12);
}

.qt-tile-thin-selected {
    background: linear-gradient(90deg, color-mix(in srgb, var(--q-primary) 22%, #141518) 0%, color-mix(in srgb, var(--q-primary) 10%, #141518) 100%) !important;
    border-color: color-mix(in srgb, var(--q-primary) 55%, transparent) !important;
}

.qt-thin-art-wrap {
    width: 23px;
    height: 23px;
    border-radius: var(--radius-sm);
    overflow: hidden;
}

.qt-thin-art-img {
    width: 23px;
    height: 23px;
    border-radius: var(--radius-sm);
    object-fit: cover;
    display: block;
}

.qt-art-play-overlay {
    position: absolute;
    inset: 0;
    background: rgba(0, 0, 0, 0.55);
    opacity: 0;
    transition: opacity 0.12s ease;
}

.qt-tile-thin:hover .qt-art-play-overlay,
.qt-art-play-overlay.qt-art-playing {
    opacity: 1;
}

.selected-bar-thin {
    position: absolute;
    width: 5px;
    height: 29px;
    border-radius: var(--radius-sm);
    left: 4px;
    z-index: 3;
}

</style>