<!-- Discovery sidebar, "seeds" mode: seeds, weights and filters -->
<template>
<div>
    <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.seedsTitle') }}</div>

    <!-- Seed from Playlist (Tree Picker) -->
    <div
        class="row items-center no-wrap justify-between q-px-sm q-py-xs q-mb-sm rounded-borders cursor-pointer playlist-pick-box"
        @click="playlistTreeDialog = true"
    >
        <div class="row items-center no-wrap col" style="min-width: 0;">
            <q-icon name="mdi-folder-music-outline" size="16px" color="primary" class="q-mr-xs" />
            <div class="col ellipsis text-caption" :class="seedPlaylistLabel ? 'wl-text-1' : 'wl-text-2'">
                {{ seedPlaylistLabel || t('discovery.fromPlaylist') }}
            </div>
        </div>
        <q-btn
            v-if="state.seedPlaylistId"
            flat round dense size="xs" icon="mdi-close" color="wl-2"
            @click.stop="state.seedPlaylistId = null"
        />
        <q-icon v-else name="mdi-chevron-down" size="16px" color="wl-2" />
    </div>

    <!-- Quick Track Picker & Use Playing Track -->
    <div class="disc-actions q-mb-xs">
        <q-btn
            outline dense no-caps size="sm" color="primary" icon="mdi-music-box-multiple-outline"
            :label="t('discovery.selectTracksBtn')"
            @click="openTrackPicker('seeds')"
        />
        <q-btn
            v-if="$1t.player.value.path"
            outline dense no-caps size="sm" color="teal-3" icon="mdi-play-box-outline"
            :label="t('discovery.useCurrentPlayer')"
            @click="useCurrentPlayerTrack('seeds')"
        />
    </div>

    <DiscoveryTrackSearch mode="seeds" :placeholder="t('discovery.searchTrack')" @pick="(tr) => addSeed(tr, 'pos')">
        <template #meta="{ track: tr }">
            <span v-if="tr.bpm" class="text-amber-4 q-ml-xs">{{ Math.round(tr.bpm) }}</span>
            <span v-if="tr.key" class="text-primary q-ml-xs">{{ tr.key }}</span>
        </template>
        <template #actions="{ track: tr }">
            <div class="row no-wrap wl-gap-xs q-ml-xs q-pl-xs">
                <q-btn flat dense size="xs" color="positive" icon="mdi-plus-circle-outline" @mousedown.prevent.stop="addSeed(tr, 'pos')">
                    <q-tooltip>{{ t('discovery.addPos') }}</q-tooltip>
                </q-btn>
                <q-btn flat dense size="xs" color="negative" icon="mdi-minus-circle-outline" @mousedown.prevent.stop="addSeed(tr, 'neg')">
                    <q-tooltip>{{ t('discovery.addNeg') }}</q-tooltip>
                </q-btn>
            </div>
        </template>
    </DiscoveryTrackSearch>

    <!-- Active Positive & Negative Seeds -->
    <div v-if="state.positiveSeeds.length > 0" class="q-mt-xs q-mb-xs">
        <q-chip
            v-for="s in state.positiveSeeds"
            :key="'p-' + s.trackId"
            dense
            removable
            color="teal-9"
            text-color="white"
            icon="mdi-plus"
            class="q-ma-xs"
            @remove="removeSeed(s.trackId, 'pos')"
        >
            <span class="ellipsis dsp-seed">{{ s.artist ? `${s.artist} - ` : '' }}{{ s.title || s.filename }}</span>
        </q-chip>
    </div>
    <div v-if="state.negativeSeeds.length > 0" class="q-mb-sm">
        <q-chip
            v-for="s in state.negativeSeeds"
            :key="'n-' + s.trackId"
            dense
            removable
            color="red-10"
            text-color="white"
            icon="mdi-minus"
            class="q-ma-xs"
            @remove="removeSeed(s.trackId, 'neg')"
        >
            <span class="ellipsis dsp-seed">{{ s.artist ? `${s.artist} - ` : '' }}{{ s.title || s.filename }}</span>
        </q-chip>
    </div>

    <q-separator dark class="q-my-sm" />

    <!-- Weights -->
    <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.weights') }}</div>
    <WlSegmented
        v-model="state.matchPreset"
        class="q-mb-xs"
        :options="presetOptions"
        @update:model-value="applyPreset"
    />
    <div class="q-px-xs">
        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.wSonic') }}<q-tooltip>{{ t('disc.tip.wSonic') }}</q-tooltip></span>
            <span class="monospace">{{ state.weights.sonic }}%</span>
        </div>
        <q-slider v-model="state.weights.sonic" :min="0" :max="100" dense color="primary" @update:model-value="state.matchPreset = 'custom'" />

        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.wBpm') }}<q-tooltip>{{ t('disc.tip.wBpm') }}</q-tooltip></span>
            <span class="monospace">{{ state.weights.bpm }}%</span>
        </div>
        <q-slider v-model="state.weights.bpm" :min="0" :max="100" dense color="amber-5" @update:model-value="state.matchPreset = 'custom'" />

        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.wKey') }}<q-tooltip>{{ t('disc.tip.wKey') }}</q-tooltip></span>
            <span class="monospace">{{ state.weights.key }}%</span>
        </div>
        <q-slider v-model="state.weights.key" :min="0" :max="100" dense color="pink-4" @update:model-value="state.matchPreset = 'custom'" />

        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.wEnergy') }}<q-tooltip>{{ t('disc.tip.wEnergy') }}</q-tooltip></span>
            <span class="monospace">{{ state.weights.energy }}%</span>
        </div>
        <q-slider v-model="state.weights.energy" :min="0" :max="100" dense color="purple-4" @update:model-value="state.matchPreset = 'custom'" />
    </div>

    <q-separator dark class="q-my-sm" />

    <!-- Filters -->
    <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.filters') }}</div>
    <div class="q-px-xs q-mb-xs">
        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.minSimilarity') }}<q-tooltip>{{ t('disc.tip.minSim') }}</q-tooltip></span>
            <span class="monospace">{{ state.minSimilarity }}%</span>
        </div>
        <q-slider v-model="state.minSimilarity" :min="0" :max="95" :step="5" dense color="teal-4" />
    </div>
    <div class="row wl-gap-xs q-mb-xs">
        <q-input v-model.number="state.bpmMin" type="number" dense outlined dark clearable :label="t('discovery.bpmMin')" class="col" />
        <q-input v-model.number="state.bpmMax" type="number" dense outlined dark clearable :label="t('discovery.bpmMax')" class="col" />
    </div>
    <q-toggle v-model="state.allowHalfDoubleBpm" dense color="primary" :label="t('discovery.halfDoubleBpm')" class="text-caption q-mb-xs" />

    <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" class="q-mb-xs" />

    <q-select
        v-model="state.sortBy"
        :options="[
            { label: t('discovery.sortScore'), value: 'score' },
            { label: t('discovery.sortSonic'), value: 'sonic' },
            { label: t('discovery.sortBpm'), value: 'bpm' },
        ]"
        emit-value
        map-options
        dense
        outlined
        dark
        :label="t('discovery.sortBy')"
        class="q-mb-xs"
    />

    <div class="q-px-xs q-mb-xs">
        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.resultsLimit') }}<q-tooltip>{{ t('disc.tip.limit') }}</q-tooltip></span>
            <span class="monospace">{{ t('disc.top', { n: state.seedsLimit }) }}</span>
        </div>
        <q-slider v-model="state.seedsLimit" :min="5" :max="50" :step="5" dense color="primary" />
    </div>

    <div class="row items-center justify-between q-mt-xs">
        <span class="text-caption wl-text-1">{{ t('discovery.camelotFilter') }}</span>
        <q-btn v-if="state.allowedKeys.length > 0" flat dense size="xs" no-caps color="primary" :label="t('discovery.clearKeys')" @click="state.allowedKeys = []" />
    </div>
    <div class="camelot-grid q-mt-xs q-mb-sm">
        <button
            v-for="k in CAMELOT_KEYS"
            :key="k"
            type="button"
            class="camelot-pill"
            :class="{ 'camelot-pill-active': state.allowedKeys.includes(k) }"
            @click="toggleCamelotKey(k)"
        >
            {{ k }}
        </button>
    </div>

    <q-toggle v-model="state.excludeInAnyPlaylist" dense color="amber-5" :label="t('discovery.forgottenGems')" class="text-caption q-mb-md" />

    <div class="disc-actions">
        <q-btn
            color="primary"
            text-color="black"
            icon="mdi-compass-outline"
            :label="t('discovery.runDiscover')"
            class="text-weight-bold"
            no-caps
            :loading="state.loading"
            @click="runDiscoverySeeds"
        />
    </div>
</div>
</template>

<script lang="ts" setup>
import { WlSegmented } from '../ui';
import { computed } from 'vue';
import { playlistState } from '../../scripts/playlists';
import { getPlaylistBreadcrumb } from '../../scripts/discovery';
import { CAMELOT_KEYS } from '../../logic/discoveryView';
import DiscoveryTrackSearch from './DiscoveryTrackSearch.vue';
import { useDiscovery } from './context';

const { state, $1t, t, openTrackPicker, useCurrentPlayerTrack, addSeed, removeSeed, applyPreset, toggleCamelotKey, runDiscoverySeeds, playlistTreeDialog } = useDiscovery();
const presetOptions = computed<{ value: 'sonic' | 'dj' | 'custom'; label: string }[]>(() => [
    { label: t('discovery.presetSonic'), value: 'sonic' },
    { label: t('discovery.presetDj'), value: 'dj' },
    { label: t('discovery.presetCustom'), value: 'custom' },
]);
const seedPlaylistLabel = computed(() => getPlaylistBreadcrumb(state.seedPlaylistId, playlistState.value.nodes));
</script>

<style scoped>
/* A seed chip's label: cut so several chips fit on a row */
.dsp-seed { max-width: 190px; }
</style>
