<!-- Playlists: the track table, in Tag's layout (the shared WlTrackTable, virtualized, rows wider
     than the panel scroll sideways with the header). The columns are the user's
     (usePlaylistColumns: order, shown, widths; PlaylistTableHeader manages them); play, position,
     status and the row buttons stay fixed. -->
<template>
<div v-if="selectedNode" class="col column no-wrap ptt" :style="widthVars">
    <div v-if="state.loadingTracks" class="row flex-center q-pa-xl">
        <q-circular-progress indeterminate color="primary" size="36px" />
    </div>
    <div v-else-if="displayedTracks.length === 0" class="column flex-center wl-text-2 q-pa-xl">
        <div class="text-body1">{{ t('playlists.noTracks') }}</div>
        <div class="text-caption q-mt-xs" v-if="selectedNode.kind === 'playlist'">
            {{ t('playlists.addHint') }}
        </div>
    </div>
    <WlTrackTable
        v-else
        ref="virtualScrollRef"
        class="col playlists-table"
        :rows="displayedTracks"
        :item-size="rowHeight"
        scroll-x
        data-test="pl-track-table"
    >
        <template #head><PlaylistTableHeader /></template>
        <template #row="{ row: track, index: idx }">
            <div
                :key="track.itemId"
                :data-pl-track-idx="idx"
                class="plt-row track-row"
                :class="{
                    'track-missing': !track.available,
                    'track-selected': selectedSet.has(track.itemId),
                    'track-reordering': reorderMode.active && reorderMode.itemId === track.itemId,
                    'track-playing': isPlaying(track),
                    'track-match-perfect': harmonicMatchFor(track) === 'perfect',
                    'track-match-key': harmonicMatchFor(track) === 'key',
                    'track-match-sim': Boolean(similarityMatchFor(track)),
                    'track-match-both': Boolean(harmonicMatchFor(track) && similarityMatchFor(track)),
                    'track-dragging': trackDrag.active && trackDrag.draggedIds.includes(track.itemId),
                    'drop-before': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'before',
                    'drop-after': trackDrag.active && trackDrag.overIdx === idx && trackDrag.position === 'after',
                }"
                data-test="pl-row"
                @mousedown.left="onTrackMouseDown(idx, track, $event)"
                @click="onRowClick(idx, track, $event)"
                @contextmenu="onRowContextMenu(idx, track)"
                @dblclick="playTrack(track)"
            >
                <div class="plt-col-play">
                    <q-btn
                        flat round dense size="xs"
                        :icon="isPlaying(track) && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                        :color="isPlaying(track) ? 'primary' : 'wl-1'"
                        :disable="!track.available"
                        @click.stop="playTrack(track)"
                    />
                </div>
                <div class="plt-col-pos wl-text-2 text-caption">
                    <q-icon
                        :name="reorderMode.active && reorderMode.itemId === track.itemId ? 'mdi-swap-vertical' : 'mdi-drag-vertical'"
                        size="14px"
                        :class="reorderMode.active && reorderMode.itemId === track.itemId ? 'text-amber-5' : 'wl-text-2 cursor-grab'"
                    />
                    <span class="wl-num">{{ idx + 1 }}</span>
                </div>
                <div class="plt-col-status">
                    <q-icon
                        :name="isTrackAnalyzed(track) ? 'mdi-check-circle' : 'mdi-circle-outline'"
                        size="15px"
                        :color="isTrackAnalyzed(track) ? 'primary' : 'wl-3'"
                    >
                        <q-tooltip>{{ isTrackAnalyzed(track) ? t('pl.analyzed') : t('pl.notAnalyzed') }}</q-tooltip>
                    </q-icon>
                </div>

                <div
                    v-for="id in visible"
                    :key="id"
                    class="plt-cell"
                    :class="`plt-cell--${plColumn(id).align}`"
                    :style="{ width: `var(--plw-${id})` }"
                >
                    <img v-if="id === 'art'" class="plt-art" loading="lazy" draggable="false" :src="artUrl(track.path)" @error="onArtError" />
                    <template v-else-if="id === 'titleArtist' || id === 'title'">
                        <span v-if="id === 'titleArtist'" class="plt-names">
                            <span class="plt-names__title ellipsis">{{ track.title || track.filename }}</span>
                            <span class="plt-names__artist ellipsis">{{ track.available ? (track.artist || '—') : t('playlists.missingFile') }}</span>
                        </span>
                        <span v-else class="plt-names__title ellipsis">{{ track.title || track.filename }}</span>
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
                    </template>
                    <span v-else-if="id === 'bpm'" class="wl-text-1 wl-num">{{ track.bpm ? Math.round(track.bpm) : '—' }}</span>
                    <span v-else-if="id === 'key'" class="monospace text-weight-bold" :style="track.key ? keyColor(track.key) : {}">{{ track.key || '—' }}</span>
                    <template v-else-if="id === 'energy'">
                        <q-rating v-if="track.rating && track.rating > 0" :model-value="track.rating" size="13px" color="amber-5" readonly />
                        <span v-else class="wl-text-2">—</span>
                    </template>
                    <template v-else-if="id === 'mood'">
                        <q-chip
                            v-if="track.mood"
                            dense size="sm" class="q-ma-none"
                            :color="moodStyle(track.mood).color"
                            :outline="moodStyle(track.mood).outline"
                            :label="moodStyle(track.mood).mood"
                        />
                        <span v-else class="wl-text-2">—</span>
                    </template>
                    <span v-else class="ellipsis" :class="id === 'artist' ? 'wl-text-1' : 'wl-text-2'">
                        {{ textOf(track, id) || '—' }}
                        <q-tooltip v-if="id === 'comments' && track.comments">{{ track.comments }}</q-tooltip>
                    </span>
                </div>

                <div class="plt-col-actions">
                    <template v-if="canManualReorder">
                        <q-btn flat round dense size="xs" icon="mdi-arrow-up" color="wl-2" :disable="idx === 0" @click.stop="moveItem(idx, -1)" />
                        <q-btn flat round dense size="xs" icon="mdi-arrow-down" color="wl-2" :disable="idx === displayedTracks.length - 1" @click.stop="moveItem(idx, 1)" />
                    </template>
                    <q-btn flat round dense size="xs" icon="mdi-radar" color="wl-1" :disable="!track.available" @click.stop="openSimilar(track.path)">
                        <q-tooltip>{{ t('similarity.findSimilar') }}</q-tooltip>
                    </q-btn>
                    <q-btn
                        v-if="selectedNode.kind === 'playlist'"
                        flat round dense size="xs" icon="mdi-close" color="negative"
                        @click.stop="$1t.playlists.removeItems(selectedNode.nodeId, [track.itemId])"
                    />
                </div>

                <PlaylistTrackMenu :track="track" />
            </div>
        </template>
    </WlTrackTable>
</div>
</template>

<script lang="ts" setup>
import { keyColor, PLACEHOLDER_IMG } from '../../scripts/quicktag';
import type { PlaylistTrackItem } from '../../scripts/playlists';
import { httpUrl } from '../../scripts/utils';
import { formatDuration } from '../../logic/playlistView';
import { fileFormat, formatAddedAt, plColumn, type PlColumnId } from '../../logic/plColumns';
import { WlTrackTable } from '../ui';
import PlaylistTableHeader from './PlaylistTableHeader.vue';
import PlaylistTrackMenu from './PlaylistTrackMenu.vue';
import { usePlaylistColumns } from './usePlaylistColumns';
import { usePlaylistsView } from './context';

const { $1t, t, state, virtualScrollRef, harmonicMatchFor, similarityMatchFor, isTrackAnalyzed, reorderMode, selectedNode, displayedTracks, canManualReorder, selectedSet, onRowClick, onRowContextMenu, openSimilar, moveItem, trackDrag, onTrackMouseDown, playTrack } = usePlaylistsView();
const { visible, rowHeight, widthVars } = usePlaylistColumns();

const isPlaying = (track: PlaylistTrackItem) => $1t.player.value.path === track.path;

/** The text of a plain column */
function textOf(track: PlaylistTrackItem, id: PlColumnId): string {
    switch (id) {
        case 'artist': return track.artist;
        case 'album': return track.album;
        case 'genre': return track.genre;
        case 'comments': return track.comments ?? '';
        case 'duration': return formatDuration(track.durationSec);
        case 'filename': return track.filename;
        case 'format': return fileFormat(track.filename);
        case 'added': return formatAddedAt(track.addedAt);
        default: return '';
    }
}

function artUrl(path: string) {
    return `${httpUrl()}/thumb?path=${encodeURIComponent(path)}`;
}
function onArtError(e: Event) {
    const el = e.target as HTMLImageElement;
    if (el.src !== PLACEHOLDER_IMG) el.src = PLACEHOLDER_IMG;
}
function moodStyle(name: string) {
    const found = $1t.settings.value.quickTag.moods.find(m => m.mood.toLowerCase() === name.toLowerCase());
    if (found) return { mood: found.mood, color: found.color, outline: false };
    return { mood: name, color: 'white', outline: true };
}
</script>

<style src='./PlaylistTrackTable.css'></style>
