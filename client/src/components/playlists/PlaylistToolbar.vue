<!-- Playlists: header of the selected playlist and its toolbar (filter, highlights, order, cleanup) -->
<template>
<div v-if="selectedNode" class="column q-pa-sm playlists-toolbar" style="gap: var(--space-3);">
    <div class="row items-center no-wrap" style="gap: var(--space-4); min-width: 0;">
        <q-icon
            :name="nodeIcon(selectedNode)"
            size="22px"
            :style="selectedNode.color ? { color: selectedNode.color } : {}"
            :color="selectedNode.color ? undefined : (selectedNode.kind === 'smart' ? 'amber-5' : 'primary')"
        />
        <div style="min-width: 0;">
            <div class="text-subtitle1 text-weight-bold text-grey-1 ellipsis">{{ selectedNode.name }}</div>
            <div class="text-caption text-grey-5 row items-center no-wrap" style="gap: var(--space-3);" v-if="selectedNode.kind !== 'folder'">
                <span>{{ displayedTracks.length }} {{ t('playlists.tracksCount') }} • {{ formatDuration(totalDurationSec) }}</span>
                <span v-if="bpmRange" class="text-grey-4">
                    • {{ bpmRange.min === bpmRange.max ? `${bpmRange.min}` : `${bpmRange.min}–${bpmRange.max}` }} BPM
                </span>
                <span v-if="selectedNode.kind === 'smart'" class="text-amber-5">({{ t('playlists.smartBadge') }})</span>
            </div>
        </div>
    </div>

    <div v-if="selectedNode.kind !== 'folder'" class="row items-center justify-start wrap" style="gap: var(--space-3);">
        <q-input
            :model-value="searchFilter"
            @update:model-value="(v: string | number | null) => searchFilter = v == null ? '' : String(v)"
            dense outlined clearable
            :placeholder="t('playlists.filterPlaceholder')"
            style="width: 270px;"
        >
            <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
        </q-input>

        <q-btn
            flat dense no-caps size="sm"
            :color="highlightHarmony ? 'primary' : 'grey-5'"
            icon="mdi-music-clef-treble"
            :label="t('playlists.harmony')"
            @click="toggleHighlightHarmony"
        >
            <q-tooltip>{{ t('playlists.harmonyTip') }}</q-tooltip>
        </q-btn>

        <div class="row items-center no-wrap pl-sim-group">
            <q-btn
                flat dense no-caps size="sm"
                :color="highlightSimilarity ? 'purple-4' : 'grey-5'"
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
                    <q-menu dark class="bg-dark text-grey-2 pl-sim-menu">
                        <div class="q-pa-md" style="min-width: 260px;">
                            <div class="row items-center justify-between q-mb-xs">
                                <span class="text-caption text-grey-4">{{ t('playlists.similarityMin') }}</span>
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
                            <div class="row items-center justify-between q-gutter-x-xs q-mt-xs q-mb-sm">
                                <q-btn
                                    v-for="preset in [70, 75, 80, 85, 90]"
                                    :key="preset"
                                    dense no-caps size="xs"
                                    :unelevated="similarityMinPct === preset"
                                    :flat="similarityMinPct !== preset"
                                    :color="similarityMinPct === preset ? 'purple-4' : 'grey-5'"
                                    :text-color="similarityMinPct === preset ? 'black' : undefined"
                                    class="monospace"
                                    :label="`${preset}%`"
                                    @click="setSimilarityPreset(preset)"
                                />
                            </div>
                            <q-separator color="grey-8" class="q-my-sm" />
                            <div class="row items-center justify-between q-mb-xs">
                                <span class="text-caption text-grey-4">{{ t('playlists.similarityMode') }}</span>
                                <q-btn-toggle
                                    v-model="similarityMode"
                                    dense no-caps unelevated size="xs"
                                    toggle-color="purple-4"
                                    toggle-text-color="black"
                                    color="grey-9"
                                    text-color="grey-4"
                                    :options="[
                                        { label: t('playlists.similarityModeSonic'), value: 'sonic' },
                                        { label: t('playlists.similarityModeDj'), value: 'dj' },
                                    ]"
                                    @update:model-value="saveSimilarityPrefs"
                                />
                            </div>
                            <div class="text-caption text-grey-5" style="font-size: var(--fs-xs);">
                                {{ similarityMode === 'dj' ? t('playlists.similarityModeDjHint') : t('playlists.similarityModeSonicHint') }}
                            </div>
                            <q-separator color="grey-8" class="q-my-sm" />
                            <div class="text-caption">
                                <span v-if="!$1t.player.value.path" class="text-grey-5">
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
                    :color="sortBy === 'similarity' ? 'purple-4' : 'grey-5'"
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
            :color="selectedNode.kind === 'smart' ? 'amber-5' : 'grey-4'"
            @click="$1t.playlists.duplicateAsStatic(selectedNode)"
        >
            <q-tooltip>{{ selectedNode.kind === 'smart' ? t('playlists.snapshotSmart') : t('playlists.duplicate') }}</q-tooltip>
        </q-btn>

        <q-btn
            flat round dense size="sm"
            icon="mdi-music-box-multiple-outline"
            color="grey-4"
            @click="openPlaylistInLibrary"
        >
            <q-tooltip>{{ t('playlists.openInLibrary') }}</q-tooltip>
        </q-btn>

        <q-btn
            flat round dense size="sm" icon="mdi-refresh" color="grey-4"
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
import type { PlaylistNode } from '../../scripts/playlists';
import { formatDuration } from '../../logic/playlistView';
import { usePlaylistsView } from './context';

const { $1t, t, treePanelRef, searchFilter, sortBy, sortDir, highlightHarmony, highlightSimilarity, similarityMinPct, similarityMode, simLoading, simSourceAnalyzed, toggleHighlightHarmony, saveSimilarityPrefs, setSimilarityPreset, toggleHighlightSimilarity, toggleSimilaritySort, reorderMode, selectedNode, displayedTracks, totalDurationSec, bpmRange, duplicateItemIds, missingItemIds, similarityMatchCount, confirmRemoveDuplicates, confirmRemoveMissing, applyCurrentOrder, openPlaylistInLibrary } = usePlaylistsView();

function nodeIcon(node: PlaylistNode) {
    if (node.kind === 'folder') return 'mdi-folder-open';
    if (node.kind === 'smart') return 'mdi-auto-fix';
    return 'mdi-playlist-music';
}
</script>

<style scoped src='./PlaylistToolbar.css'></style>
