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

        <q-btn
            flat dense no-caps size="sm"
            :color="highlightHarmony ? 'primary' : 'wl-2'"
            icon="mdi-music-clef-treble"
            :label="t('playlists.harmony')"
            @click="toggleHighlightHarmony"
        >
            <q-tooltip>{{ t('playlists.harmonyTip') }}</q-tooltip>
        </q-btn>

        <div class="row items-center no-wrap pl-sim-group">
            <q-btn
                flat dense no-caps size="sm"
                :color="highlightSimilarity ? 'purple-4' : 'wl-2'"
                icon="mdi-waveform"
                :label="t('playlists.similarity')"
                @click="toggleHighlightSimilarity"
            >
                <q-tooltip>{{ t('playlists.similarityTip') }}</q-tooltip>
            </q-btn>

            <template v-if="highlightSimilarity">
                <q-btn
                    outline dense no-caps size="sm"
                    color="purple-3"
                    class="pl-sim-pct-btn monospace"
                >
                    <span class="row items-center no-wrap" style="gap: var(--space-2);">
                        <span>≥ {{ similarityMinPct }}%</span>
                        <q-spinner-dots v-if="simLoading" size="12px" color="purple-3" />
                        <q-icon
                            v-else-if="$1t.player.value.path && simSourceAnalyzed === false"
                            name="mdi-alert-circle-outline"
                            size="13px"
                            color="amber-5"
                        />
                    </span>
                    <q-tooltip v-if="$1t.player.value.path && simSourceAnalyzed === false">
                        {{ t('playlists.similarityNotAnalyzed') }}
                    </q-tooltip>
                    <q-menu dark class="bg-dark wl-text-1 pl-sim-menu">
                        <div class="q-pa-md wl-menu-lg">
                            <div class="row items-center justify-between q-mb-xs">
                                <span class="text-caption wl-text-1">{{ t('playlists.similarityMin') }}</span>
                                <span class="text-subtitle2 text-bold text-purple-3 monospace">{{ similarityMinPct }}%</span>
                            </div>
                            <q-slider
                                v-model="similarityMinPct"
                                :min="50"
                                :max="98"
                                :step="1"
                                color="purple-4"
                                @update:model-value="saveSimilarityPrefs"
                            />
                            <div class="row items-center justify-between wl-gap-x-xs q-mt-xs q-mb-sm">
                                <q-btn
                                    v-for="preset in [70, 75, 80, 85, 90]"
                                    :key="preset"
                                    dense no-caps size="xs"
                                    :unelevated="similarityMinPct === preset"
                                    :flat="similarityMinPct !== preset"
                                    :color="similarityMinPct === preset ? 'purple-4' : 'wl-2'"
                                    :text-color="similarityMinPct === preset ? 'black' : undefined"
                                    class="monospace"
                                    :label="`${preset}%`"
                                    @click="setSimilarityPreset(preset)"
                                />
                            </div>
                            <q-separator color="raised" class="q-my-sm" />
                            <div class="row items-center justify-between q-mb-xs">
                                <span class="text-caption wl-text-1">{{ t('playlists.similarityMode') }}</span>
                                <WlSegmented
                                    inline dense
                                    v-model="similarityMode"
                                    toggle-color="purple-4"
                                    :options="[
                                        { label: t('playlists.similarityModeSonic'), value: 'sonic' },
                                        { label: t('playlists.similarityModeDj'), value: 'dj' },
                                    ]"
                                    @update:model-value="saveSimilarityPrefs"
                                />
                            </div>
                            <div class="text-caption wl-text-2" style="font-size: var(--fs-xs);">
                                {{ similarityMode === 'dj' ? t('playlists.similarityModeDjHint') : t('playlists.similarityModeSonicHint') }}
                            </div>
                            <q-separator color="raised" class="q-my-sm" />
                            <div class="text-caption">
                                <span v-if="!$1t.player.value.path" class="wl-text-2">
                                    {{ t('playlists.similarityNoTrack') }}
                                </span>
                                <span v-else-if="simSourceAnalyzed === false" class="text-amber-5">
                                    {{ t('playlists.similarityNotAnalyzed') }}
                                </span>
                                <span v-else class="text-purple-3">
                                    {{ t('playlists.similarityMatches', { count: similarityMatchCount }) }}
                                </span>
                            </div>
                        </div>
                    </q-menu>
                </q-btn>

                <q-btn
                    flat round dense size="sm"
                    :icon="sortBy === 'similarity' && sortDir === 'asc' ? 'mdi-sort-ascending' : 'mdi-sort-descending'"
                    :color="sortBy === 'similarity' ? 'purple-4' : 'wl-2'"
                    @click="toggleSimilaritySort"
                >
                    <q-tooltip>{{ t('playlists.similaritySortTip') }}</q-tooltip>
                </q-btn>
            </template>
        </div>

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
import { WlSegmented } from '../ui';
import type { PlaylistNode } from '../../scripts/playlists';
import { formatDuration } from '../../logic/playlistView';
import { artHue } from '../../logic/trackTable';
import { usePlaylistsView } from './context';

const { $1t, t, treePanelRef, searchFilter, sortBy, sortDir, highlightHarmony, highlightSimilarity, similarityMinPct, similarityMode, simLoading, simSourceAnalyzed, toggleHighlightHarmony, saveSimilarityPrefs, setSimilarityPreset, toggleHighlightSimilarity, toggleSimilaritySort, reorderMode, selectedNode, displayedTracks, totalDurationSec, bpmRange, duplicateItemIds, missingItemIds, similarityMatchCount, confirmRemoveDuplicates, confirmRemoveMissing, applyCurrentOrder, openPlaylistInLibrary } = usePlaylistsView();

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
