<!-- Discovery sidebar, "seeds" mode: seeds, weights and filters (the Discover button is the
     panel's footer, in the view) -->
<template>
<div class="disc-panel">
    <WlSection :title="t('discovery.seedsTitle')">
        <!-- Seed from Playlist (Tree Picker) -->
        <div class="disc-field-box cursor-pointer" @click="playlistTreeDialog = true">
            <q-icon name="mdi-folder-music-outline" size="18px" color="primary" />
            <div class="col ellipsis" :class="seedPlaylistLabel ? 'wl-text-1' : 'wl-text-2'">
                {{ seedPlaylistLabel || t('discovery.fromPlaylist') }}
            </div>
            <q-btn
                v-if="state.seedPlaylistId"
                flat round dense size="xs" icon="mdi-close" color="wl-2"
                @click.stop="state.seedPlaylistId = null"
            />
            <q-icon v-else name="mdi-chevron-down" size="18px" color="wl-2" />
        </div>

        <DiscoveryPickButtons mode="seeds" />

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
        <div v-for="group in seedGroups" :key="group.kind" class="disc-chips">
            <q-chip
                v-for="s in group.seeds"
                :key="group.kind + '-' + s.trackId"
                dense removable text-color="white"
                :color="group.color" :icon="group.icon"
                @remove="removeSeed(s.trackId, group.kind)"
            >
                <span class="ellipsis dsp-seed">{{ s.artist ? `${s.artist} - ` : '' }}{{ s.title || s.filename }}</span>
            </q-chip>
        </div>
    </WlSection>

    <WlSection :title="t('discovery.weights')">
        <WlSegmented v-model="state.matchPreset" :options="presetOptions" @update:model-value="applyPreset" />
        <WlSlider
            v-for="w in weights"
            :key="w.key"
            v-model="state.weights[w.key]"
            stacked :markers="false" :min="0" :max="100"
            :label="w.label" :tip="w.tip" :color="w.color" :display="`${state.weights[w.key]}%`"
            @update:model-value="state.matchPreset = 'custom'"
        />
    </WlSection>

    <WlSection :title="t('discovery.filters')">
        <WlSlider
            v-model="state.minSimilarity"
            stacked :markers="false" :min="0" :max="95" :step="5" color="teal-4"
            :label="t('discovery.minSimilarity')" :tip="t('disc.tip.minSim')" :display="`${state.minSimilarity}%`"
        />
        <div class="disc-two">
            <q-input v-model.number="state.bpmMin" type="number" dense outlined dark clearable :label="t('discovery.bpmMin')" />
            <q-input v-model.number="state.bpmMax" type="number" dense outlined dark clearable :label="t('discovery.bpmMax')" />
        </div>
        <q-toggle v-model="state.allowHalfDoubleBpm" dense color="primary" :label="t('discovery.halfDoubleBpm')" />
        <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" />
    </WlSection>

    <WlSection :title="t('disc.section.more')" collapsible :open="state.allowedKeys.length > 0 || state.excludeInAnyPlaylist">
        <q-select
            v-model="state.sortBy"
            :options="[
                { label: t('discovery.sortScore'), value: 'score' },
                { label: t('discovery.sortSonic'), value: 'sonic' },
                { label: t('discovery.sortBpm'), value: 'bpm' },
            ]"
            emit-value map-options dense outlined dark
            :label="t('discovery.sortBy')"
        />
        <WlSlider
            v-model="state.seedsLimit"
            stacked :markers="false" :min="5" :max="50" :step="5"
            :label="t('discovery.resultsLimit')" :tip="t('disc.tip.limit')" :display="t('disc.top', { n: state.seedsLimit })"
        />
        <div>
            <div class="row items-center justify-between no-wrap">
                <span class="text-caption wl-text-2">{{ t('discovery.camelotFilter') }}</span>
                <q-btn v-if="state.allowedKeys.length > 0" flat dense size="xs" no-caps color="primary" :label="t('discovery.clearKeys')" @click="state.allowedKeys = []" />
            </div>
            <div class="camelot-grid q-mt-xs">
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
        </div>
        <q-toggle v-model="state.excludeInAnyPlaylist" dense color="amber-5" :label="t('discovery.forgottenGems')" />
    </WlSection>
</div>
</template>

<script lang="ts" setup>
import { WlSection, WlSegmented, WlSlider } from '../ui';
import { computed } from 'vue';
import { playlistState } from '../../scripts/playlists';
import { getPlaylistBreadcrumb } from '../../scripts/discovery';
import { CAMELOT_KEYS } from '../../logic/discoveryView';
import DiscoveryTrackSearch from './DiscoveryTrackSearch.vue';
import DiscoveryPickButtons from './DiscoveryPickButtons.vue';
import { useDiscovery } from './context';

const { state, t, addSeed, removeSeed, applyPreset, toggleCamelotKey, playlistTreeDialog } = useDiscovery();
const presetOptions = computed<{ value: 'sonic' | 'dj' | 'custom'; label: string }[]>(() => [
    { label: t('discovery.presetSonic'), value: 'sonic' },
    { label: t('discovery.presetDj'), value: 'dj' },
    { label: t('discovery.presetCustom'), value: 'custom' },
]);
/** The four match weights, each with its colour on the slider */
const weights = computed(() => [
    { key: 'sonic' as const, label: t('discovery.wSonic'), tip: t('disc.tip.wSonic'), color: 'primary' },
    { key: 'bpm' as const, label: t('discovery.wBpm'), tip: t('disc.tip.wBpm'), color: 'amber-5' },
    { key: 'key' as const, label: t('discovery.wKey'), tip: t('disc.tip.wKey'), color: 'pink-4' },
    { key: 'energy' as const, label: t('discovery.wEnergy'), tip: t('disc.tip.wEnergy'), color: 'purple-4' },
]);
/** The positive seeds, then the negative ones */
const seedGroups = computed(() => [
    { kind: 'pos' as const, seeds: state.positiveSeeds, color: 'teal-9', icon: 'mdi-plus' },
    { kind: 'neg' as const, seeds: state.negativeSeeds, color: 'red-10', icon: 'mdi-minus' },
].filter(g => g.seeds.length > 0));
const seedPlaylistLabel = computed(() => getPlaylistBreadcrumb(state.seedPlaylistId, playlistState.value.nodes));
</script>

<style scoped>
/* A seed chip's label: cut so several chips fit on a row */
.dsp-seed { max-width: 190px; }
</style>
