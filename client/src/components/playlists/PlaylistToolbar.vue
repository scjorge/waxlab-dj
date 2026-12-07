<!-- Playlists: header of the selected playlist and its toolbar (filter, highlights, order, cleanup) -->
<template>
<div v-if="selectedNode" class="column q-pa-sm playlists-toolbar" style="gap: var(--space-3);">
    <div class="row items-center no-wrap" style="gap: var(--space-4); min-width: 0;">
        <!-- The cover: a mosaic of the first four tracks' art colours, the playlist's icon on top -->
        <!-- A click opens the rename / move dialog, as the tree's pencil does -->
        <button type="button" class="pt-cover" data-test="playlist-cover" :aria-label="t('playlists.renameMove')" @click="treePanelRef?.openEditNodeDialog(selectedNode)">
            <span v-for="(hue, i) in coverHues" :key="i" class="pt-cover__tile" :style="{ '--art-hue': hue }" />
            <q-icon
                :name="nodeIcon(selectedNode)"
                size="sm"
                class="pt-cover__icon"
                :style="selectedNode.color ? { color: selectedNode.color } : {}"
                :color="selectedNode.color ? undefined : (selectedNode.kind === 'smart' ? 'amber-5' : 'wl-1')"
            />
            <q-icon name="mdi-pencil-outline" size="sm" class="pt-cover__edit" />
            <q-tooltip>{{ t('playlists.renameMove') }}</q-tooltip>
        </button>
        <div style="min-width: 0;">
            <div class="pt-title text-weight-bold wl-text-1 ellipsis">{{ selectedNode.name }}</div>
            <div class="text-caption wl-text-2 row items-center no-wrap" style="gap: var(--space-3);" v-if="selectedNode.kind !== 'folder'">
                <span>{{ displayedTracks.length }} {{ t('playlists.tracksCount') }} • {{ formatDuration(totalDurationSec) }}</span>
                <span v-if="bpmRange" class="wl-text-1">
                    • {{ bpmRange.min === bpmRange.max ? `${bpmRange.min}` : `${bpmRange.min}–${bpmRange.max}` }} BPM
                </span>
                <span v-if="selectedNode.kind === 'smart'" class="text-amber-5">({{ t('playlists.smartBadge') }})</span>
            </div>
        </div>
    </div>

    <div v-if="selectedNode.kind !== 'folder'" class="row items-center justify-start wrap" style="gap: var(--space-3);">
        <q-input class='pt-search'
            :model-value="searchFilter"
            @update:model-value="(v: string | number | null) => searchFilter = v == null ? '' : String(v)"
            dense outlined clearable
            :placeholder="t('playlists.filterPlaceholder')"
        >
            <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
        </q-input>

        <MatchHighlightControls
            :hl="hl"
            :match-count="similarityMatchCount"
            sortable
            :sort-active="sortBy === 'similarity'"
            :sort-dir="sortDir"
            @sort="toggleSimilaritySort"
        />

        <q-btn
            v-if="selectedNode.kind === 'smart'"
            flat dense no-caps size="sm" icon="mdi-tune" color="amber-5"
            :label="t('playlists.editRules')"
            @click="treePanelRef?.openSmartEditor(selectedNode)"
        />

        <q-btn
            flat round dense size="sm"
            :icon="selectedNode.kind === 'smart' ? 'mdi-playlist-check' : 'mdi-content-copy'"
            :color="selectedNode.kind === 'smart' ? 'amber-5' : 'wl-1'"
            @click="$1t.playlists.duplicateAsStatic(selectedNode)"
        >
            <q-tooltip>{{ selectedNode.kind === 'smart' ? t('playlists.snapshotSmart') : t('playlists.duplicate') }}</q-tooltip>
        </q-btn>

        <q-btn
            flat round dense size="sm"
            icon="mdi-music-box-multiple-outline"
            color="wl-1"
            @click="openPlaylistInLibrary"
        >
            <q-tooltip>{{ t('playlists.openInLibrary') }}</q-tooltip>
        </q-btn>

        <q-btn
            flat round dense size="sm" icon="mdi-refresh" color="wl-1"
            @click="$1t.playlists.selectNode(selectedNode.nodeId)"
        />

        <q-btn
            v-if="sortBy !== 'manual' && !searchFilter.trim() && !reorderMode.active"
            dense unelevated no-caps size="sm"
            color="primary"
            text-color="black"
            icon="mdi-content-save-outline"
            :label="t('playlists.applyOrder')"
            @click="applyCurrentOrder"
        >
            <q-tooltip>{{ t('playlists.applyOrderTip') }}</q-tooltip>
        </q-btn>

        <template v-if="selectedNode.kind === 'playlist'">
            <q-btn
                v-if="duplicateItemIds.length > 0"
                dense outline no-caps size="sm"
                color="amber-5"
                icon="mdi-content-duplicate"
                :label="t('playlists.duplicatesBadge', { count: duplicateItemIds.length })"
                @click="confirmRemoveDuplicates"
            />
            <q-btn
                v-if="missingItemIds.length > 0"
                dense outline no-caps size="sm"
                color="negative"
                icon="mdi-alert-circle-outline"
                :label="t('playlists.missingBadge', { count: missingItemIds.length })"
                @click="confirmRemoveMissing"
            />
        </template>
    </div>
</div>
</template>

<script lang="ts" setup>
import { computed } from 'vue';
import MatchHighlightControls from './MatchHighlightControls.vue';
import type { PlaylistNode } from '../../scripts/playlists';
import { formatDuration } from '../../logic/playlistView';
import { artHue } from '../../logic/trackTable';
import { usePlaylistsView } from './context';

const { $1t, t, treePanelRef, searchFilter, sortBy, sortDir, hl, toggleSimilaritySort, reorderMode, selectedNode, displayedTracks, totalDurationSec, bpmRange, duplicateItemIds, missingItemIds, similarityMatchCount, confirmRemoveDuplicates, confirmRemoveMissing, applyCurrentOrder, openPlaylistInLibrary } = usePlaylistsView();

function nodeIcon(node: PlaylistNode) {
    if (node.kind === 'folder') return 'mdi-folder-open';
    if (node.kind === 'smart') return 'mdi-auto-fix';
    return 'mdi-playlist-music';
}

/** Four tiles: the first tracks' hues, repeated when there are fewer; neutral for an empty list */
const coverHues = computed(() => {
    const ids = displayedTracks.value.slice(0, 4).map(tr => tr.trackId || tr.path);
    return [0, 1, 2, 3].map(i => (ids.length ? artHue(ids[i % ids.length]) : 210));
});
</script>

<style scoped src='./PlaylistToolbar.css'></style>
<style scoped>
/* The search field of the toolbar */
.pt-search { width: 270px; }
.pt-title { font-size: var(--fs-2xl); line-height: 1.2; }
.pt-cover {
    position: relative;
    padding: 0;
    border: none;
    cursor: pointer;
    flex: 0 0 auto;
    display: grid;
    grid-template-columns: 1fr 1fr;
    width: calc(2 * var(--space-7));
    height: calc(2 * var(--space-7));
    border-radius: var(--radius-md);
    overflow: hidden;
    box-shadow: var(--shadow-1);
}
.pt-cover__tile { background: linear-gradient(135deg, hsl(var(--art-hue) 55% 38%), hsl(calc(var(--art-hue) + 40) 60% 22%)); }
/* On hover a pencil takes the icon's place: the cover edits the playlist */
.pt-cover__edit {
    position: absolute;
    inset: 0;
    margin: auto;
    opacity: 0;
    color: var(--text-1);
    transition: opacity var(--t-fast) var(--ease);
}
.pt-cover::after {
    content: '';
    position: absolute;
    inset: 0;
    background: var(--scrim);
    opacity: 0;
    transition: opacity var(--t-fast) var(--ease);
}
.pt-cover:hover::after, .pt-cover:focus-visible::after { opacity: 1; }
.pt-cover:hover .pt-cover__edit, .pt-cover:focus-visible .pt-cover__edit { opacity: 1; z-index: 1; }
.pt-cover:hover .pt-cover__icon { opacity: 0; }
.pt-cover:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.pt-cover__icon {
    position: absolute;
    inset: 0;
    margin: auto;
    filter: drop-shadow(0 1px 2px var(--black));
}
</style>
