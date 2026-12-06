<!-- Playlists: the track table (virtualized), with sortable, resizable columns -->
<template>
<div v-if="selectedNode" class="col column no-wrap" style="min-height: 0; max-width: 100%;">
    <div v-if="state.loadingTracks" class="row flex-center q-pa-xl">
        <q-circular-progress indeterminate color="primary" size="36px" />
    </div>
    <div v-else-if="displayedTracks.length === 0" class="column flex-center text-grey-6 q-pa-xl">
        <div class="text-body1">{{ t('playlists.noTracks') }}</div>
        <div class="text-caption q-mt-xs" v-if="selectedNode.kind === 'playlist'">
            {{ t('playlists.addHint') }}
        </div>
    </div>
    <q-virtual-scroll
        v-else
        ref="virtualScrollRef"
        type="table"
        dense
        flat
        dark
        class="col bg-transparent playlists-table"
        :items="displayedTracks"
        :virtual-scroll-item-size="36"
        :virtual-scroll-sticky-size-start="32"
    >
        <template v-slot:before>
            <thead class="text-left">
                <tr class="text-grey-5">
                    <th class="text-left ptt-col-drag"></th>
                    <th class="text-left pl-th-sortable ptt-col-pos" @click="sortBy = 'manual'">
                        <span>#</span>
                    </th>
                    <th class="text-center pl-th-sortable ptt-col-status" @click="toggleSort('status')">
                        <q-icon name="mdi-check-circle-outline" size="14px" :color="sortBy === 'status' ? 'primary' : 'grey-5'" />
                        <q-tooltip>{{ fieldLabel('status') }}</q-tooltip>
                    </th>
                    <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.title + 'px' }" @click="toggleSort('title')">
                        <span class="ellipsis">{{ t('playlists.colTitle') }}</span>
                        <q-icon v-if="sortBy === 'title'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('title', $event)"></div>
                    </th>
                    <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.artist + 'px' }" @click="toggleSort('artist')">
                        <span class="ellipsis">{{ t('playlists.colArtist') }}</span>
                        <q-icon v-if="sortBy === 'artist'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('artist', $event)"></div>
                    </th>
                    <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.genre + 'px' }" @click="toggleSort('genre')">
                        <span class="ellipsis">{{ t('playlists.colGenre') }}</span>
                        <q-icon v-if="sortBy === 'genre'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('genre', $event)"></div>
                    </th>
                    <th class="text-right pl-th-resizable pl-th-sortable" :style="{ width: colWidths.bpm + 'px' }" @click="toggleSort('bpm')">
                        <q-icon v-if="sortBy === 'bpm'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-mr-xs" />
                        <span>BPM</span>
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('bpm', $event)"></div>
                    </th>
                    <th class="text-center pl-th-resizable pl-th-sortable" :style="{ width: colWidths.key + 'px' }" @click="toggleSort('key')">
                        <span>{{ fieldLabel('key') }}</span>
                        <q-icon v-if="sortBy === 'key'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('key', $event)"></div>
                    </th>
                    <th class="text-center pl-th-resizable pl-th-sortable" :style="{ width: colWidths.energy + 'px' }" @click="toggleSort('energy')">
                        <span class="ellipsis">{{ t('playlists.colEnergy') }}</span>
                        <q-icon v-if="sortBy === 'energy'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('energy', $event)"></div>
                    </th>
                    <th class="text-center pl-th-resizable pl-th-sortable" :style="{ width: colWidths.mood + 'px' }" @click="toggleSort('mood')">
                        <span class="ellipsis">{{ t('playlists.colMood') }}</span>
                        <q-icon v-if="sortBy === 'mood'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('mood', $event)"></div>
                    </th>
                    <th class="text-left pl-th-resizable pl-th-sortable" :style="{ width: colWidths.comments + 'px' }" @click="toggleSort('comments')">
                        <span class="ellipsis">{{ t('playlists.colComments') }}</span>
                        <q-icon v-if="sortBy === 'comments'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('comments', $event)"></div>
                    </th>
                    <th class="text-right pl-th-resizable pl-th-sortable" :style="{ width: colWidths.duration + 'px' }" @click="toggleSort('duration')">
                        <q-icon v-if="sortBy === 'duration'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-mr-xs" />
                        <span>{{ t('playlists.colDuration') }}</span>
                        <div class="pl-col-resizer" @click.stop @mousedown.stop.prevent="startColResize('duration', $event)"></div>
                    </th>
                    <th class="text-right wl-field-xs"></th>
                </tr>
            </thead>
        </template>
        <template v-slot="{ item: track, index: idx }">
            <tr
                :key="track.itemId"
                :data-pl-track-idx="idx"
                class="track-row"
                :class="{
                    'track-missing': !track.available,
                    'track-selected': selectedSet.has(track.itemId),
                    'track-reordering': reorderMode.active && reorderMode.itemId === track.itemId,
                    'track-playing': $1t.player.value.path === track.path,
                    'track-match-perfect': harmonicMatchFor(track) === 'perfect',
                    'track-match-key': harmonicMatchFor(track) === 'key',
                    'track-match-sim': Boolean(similarityMatchFor(track)),
                    'track-match-both': Boolean(harmonicMatchFor(track) && similarityMatchFor(track)),
                    'track-dragging': trackDrag.active && trackDrag.draggedIds.includes(track.itemId),
                    'drop-before': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'before',
                    'drop-after': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'after',
                }"
                @mousedown.left="onTrackMouseDown(idx, track, $event)"
                @click="onRowClick(idx, track, $event)"
                @contextmenu="onRowContextMenu(idx, track)"
                @dblclick="playTrack(track)"
            >
                <td>
                    <q-btn
                        flat round dense size="xs"
                        :icon="$1t.player.value.path === track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                        :color="$1t.player.value.path === track.path ? 'primary' : 'grey-4'"
                        :disable="!track.available"
                        @click.stop="playTrack(track)"
                    />
                </td>
                <td class="text-grey-5 text-caption">
                    <div class="row items-center no-wrap">
                        <q-icon
                            v-if="reorderMode.active && reorderMode.itemId === track.itemId"
                            name="mdi-swap-vertical"
                            size="15px"
                            class="text-amber-5 q-mr-xs"
                        />
                        <q-icon
                            v-else
                            name="mdi-drag-vertical"
                            size="14px"
                            class="text-grey-6 q-mr-xs cursor-grab"
                        />
                        <span>{{ idx + 1 }}</span>
                    </div>
                </td>
                <td class="text-center">
                    <q-icon
                        :name="isTrackAnalyzed(track) ? 'mdi-check-circle' : 'mdi-circle-outline'"
                        size="15px"
                        :color="isTrackAnalyzed(track) ? 'primary' : 'grey-7'"
                    >
                        <q-tooltip>{{ isTrackAnalyzed(track) ? t('pl.analyzed') : t('pl.notAnalyzed') }}</q-tooltip>
                    </q-icon>
                </td>
                <td>
                    <div class="row items-center no-wrap" style="gap: var(--space-3); min-width: 0;">
                        <img
                            class="pl-art"
                            loading="lazy"
                            draggable="false"
                            :src="artUrl(track.path)"
                            @error="onArtError"
                        />
                        <div class="ellipsis" :class="$1t.player.value.path === track.path ? 'text-primary text-weight-medium' : 'text-grey-2'">
                            {{ track.title || track.filename }}
                        </div>
                        <span
                            v-if="harmonicMatchFor(track)"
                            class="pl-harmony-dot"
                            :class="harmonicMatchFor(track) === 'perfect' ? 'bg-positive' : 'bg-primary'"
                        >
                            <q-tooltip>{{ harmonicMatchFor(track) === 'perfect' ? t('playlists.matchPerfect') : t('playlists.matchKey') }}</q-tooltip>
                        </span>
                        <span
                            v-if="similarityMatchFor(track)"
                            class="pl-sim-badge monospace"
                            :class="similarityMatchFor(track)!.tier === 'high' ? 'pl-sim-badge-high' : 'pl-sim-badge-mid'"
                        >
                            {{ Math.round(similarityMatchFor(track)!.score) }}%
                            <q-tooltip>{{ t('playlists.similarityBadgeTip', { sonic: Math.round(similarityMatchFor(track)!.sonic), dj: Math.round(similarityMatchFor(track)!.dj) }) }}</q-tooltip>
                        </span>
                    </div>
                    <div v-if="!track.available" class="text-caption text-negative">
                        {{ t('playlists.missingFile') }}
                    </div>
                </td>
                <td class="text-grey-4 ellipsis">{{ track.artist || '—' }}</td>
                <td class="text-grey-5 ellipsis">{{ track.genre || '—' }}</td>
                <td class="text-right text-grey-3 monospace">{{ track.bpm ? Math.round(track.bpm) : '—' }}</td>
                <td class="text-center monospace text-weight-bold" :style="track.key ? keyColor(track.key) : {}">{{ track.key || '—' }}</td>
                <td class="text-center">
                    <q-rating
                        v-if="track.rating && track.rating > 0"
                        :model-value="track.rating"
                        size="13px"
                        color="amber-5"
                        readonly
                    />
                    <span v-else class="text-grey-6">—</span>
                </td>
                <td class="text-center">
                    <q-chip
                        v-if="track.mood && getMoodStyle(track.mood)"
                        dense
                        size="sm"
                        class="q-ma-none"
                        :color="getMoodStyle(track.mood).color"
                        :outline="getMoodStyle(track.mood).outline"
                        :label="getMoodStyle(track.mood).mood"
                    />
                    <span v-else class="text-grey-6">—</span>
                </td>
                <td>
                    <div class="ellipsis text-grey-4 text-caption">
                        {{ track.comments || '—' }}
                        <q-tooltip v-if="track.comments">{{ track.comments }}</q-tooltip>
                    </div>
                </td>
                <td class="text-right text-grey-5 monospace">{{ formatDuration(track.durationSec) }}</td>
                <td class="text-right">
                    <div class="row no-wrap justify-end wl-gap-xs">
                        <template v-if="canManualReorder">
                            <q-btn flat round dense size="xs" icon="mdi-arrow-up" color="grey-5" :disable="idx === 0" @click.stop="moveItem(idx, -1)" />
                            <q-btn flat round dense size="xs" icon="mdi-arrow-down" color="grey-5" :disable="idx === displayedTracks.length - 1" @click.stop="moveItem(idx, 1)" />
                        </template>
                        <q-btn flat round dense size="xs" icon="mdi-radar" color="grey-4" :disable="!track.available" @click.stop="openSimilar(track.path)">
                            <q-tooltip>{{ t('similarity.findSimilar') }}</q-tooltip>
                        </q-btn>
                        <q-btn
                            v-if="selectedNode.kind === 'playlist'"
                            flat round dense size="xs" icon="mdi-close" color="negative"
                            @click.stop="$1t.playlists.removeItems(selectedNode.nodeId, [track.itemId])"
                        />
                    </div>
                </td>

                <PlaylistTrackMenu :track="track" />
            </tr>
        </template>
    </q-virtual-scroll>
</div>
</template>

<script lang="ts" setup>
import { fieldLabel } from '../../scripts/i18n';
import { keyColor, PLACEHOLDER_IMG } from '../../scripts/quicktag';
import { httpUrl } from '../../scripts/utils';
import { formatDuration } from '../../logic/playlistView';
import PlaylistTrackMenu from './PlaylistTrackMenu.vue';
import { usePlaylistColumns } from './usePlaylistColumns';
import { usePlaylistsView } from './context';

const { $1t, t, state, virtualScrollRef, sortBy, sortDir, toggleSort, harmonicMatchFor, similarityMatchFor, isTrackAnalyzed, reorderMode, selectedNode, displayedTracks, canManualReorder, selectedSet, onRowClick, onRowContextMenu, openSimilar, moveItem, trackDrag, onTrackMouseDown, playTrack } = usePlaylistsView();
const { colWidths, startColResize } = usePlaylistColumns();

function artUrl(path: string) {
    return `${httpUrl()}/thumb?path=${encodeURIComponent(path)}`;
}
function onArtError(e: Event) {
    const el = e.target as HTMLImageElement;
    if (el.src !== PLACEHOLDER_IMG) el.src = PLACEHOLDER_IMG;
}
function getMoodStyle(name: string) {
    const found = $1t.settings.value.quickTag.moods.find(m => m.mood.toLowerCase() === name.toLowerCase());
    if (found) return { mood: found.mood, color: found.color, outline: false };
    return { mood: name, color: 'white', outline: true };
}
</script>

<style scoped src='./PlaylistTrackTable.css'></style>
<style scoped>
/* Fixed columns of the track table: drag handle, position, status */
.ptt-col-drag { width: 36px; }
.ptt-col-pos { width: 48px; }
.ptt-col-status { width: 30px; }
</style>
