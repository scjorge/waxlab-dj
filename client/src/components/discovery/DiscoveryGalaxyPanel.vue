<!-- Discovery sidebar, "galaxy" mode: map coloring, reference track and lasso -->
<template>
<div>
    <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.modeGalaxy') }}</div>
    <div class="text-caption wl-text-2 q-mb-sm">{{ t('discovery.lassoHint') }}</div>

    <q-select
        v-model="state.mapColorBy"
        :options="[
            { label: t('discovery.colorGenre'), value: 'genre' },
            { label: t('discovery.colorBpm'), value: 'bpm' },
            { label: t('discovery.colorKey'), value: 'key' },
            { label: t('discovery.presetSonic'), value: 'similarity' },
        ]"
        emit-value
        map-options
        dense
        outlined
        dark
        :label="t('discovery.colorBy')"
        class="q-mb-sm"
        @update:model-value="onMapColorChange"
    />

    <div class="disc-actions q-mb-xs">
        <q-btn
            outline dense no-caps size="sm" color="primary" icon="mdi-music-box-multiple-outline"
            :label="t('discovery.selectTracksBtn')"
            @click="openTrackPicker('galaxy')"
        />
        <q-btn
            v-if="$1t.player.value.path"
            outline dense no-caps size="sm" color="teal-3" icon="mdi-play-box-outline"
            :label="t('discovery.useCurrentPlayer')"
            @click="useCurrentPlayerTrack('galaxy')"
        />
    </div>
    <DiscoveryTrackSearch mode="galaxy" :placeholder="t('discovery.mapRefPlaceholder')" @pick="setGalaxyRefTrack" />
    <div v-if="state.mapRefTrack" class="q-pa-xs q-mb-xs rounded-borders bg-dark text-caption row items-center justify-between">
        <span class="ellipsis text-primary">{{ t('disc.ref', { name: (state.mapRefTrack.artist ? `${state.mapRefTrack.artist} - ` : '') + (state.mapRefTrack.title || state.mapRefTrack.filename) }) }}</span>
        <q-btn flat round dense size="xs" icon="mdi-close" @click="clearGalaxyRefTrack" />
    </div>

    <div class="q-px-xs">
        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.minSimilarity') }}<q-tooltip>{{ t('disc.tip.minSimMap') }}</q-tooltip></span>
            <span class="monospace">{{ state.mapMinSimilarity }}%</span>
        </div>
        <q-slider v-model="state.mapMinSimilarity" :min="0" :max="95" :step="5" dense color="teal-4" class="q-mb-xs" @change="loadGalaxyMap" />
    </div>
    <div class="text-caption wl-text-2 q-mb-xs">{{ t('discovery.mapRightClickHint') }}</div>

    <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" class="q-mb-sm" />

    <div class="disc-actions">
        <q-btn
            color="primary"
            text-color="black"
            icon="mdi-creation"
            :label="t('discovery.loadMap')"
            class="text-weight-bold q-mb-sm"
            no-caps
            :loading="state.mapLoading"
            @click="loadGalaxyMap"
        />
    </div>

    <template v-if="state.lassoPaths.length > 0">
        <q-separator dark class="q-my-sm" />
        <div class="text-caption text-primary text-weight-bold q-mb-xs">
            {{ state.lassoPaths.length }} {{ t('discovery.lassoSelected') }}
        </div>
        <div class="disc-actions">
            <q-btn
                outline
                color="primary"
                icon="mdi-playlist-plus"
                :label="t('discovery.createFromLasso')"
                no-caps
                @click="savePathsAsPlaylist(state.lassoPaths)"
            />
            <q-btn
                flat
                color="wl-1"
                :label="t('discovery.clearSel')"
                no-caps
                @click="clearLasso"
            />
        </div>
    </template>
</div>
</template>

<script lang="ts" setup>
import DiscoveryTrackSearch from './DiscoveryTrackSearch.vue';
import { useDiscovery } from './context';

const { state, $1t, t, openTrackPicker, useCurrentPlayerTrack, loadGalaxyMap, setGalaxyRefTrack, clearGalaxyRefTrack, onMapColorChange, clearLasso, savePathsAsPlaylist } = useDiscovery();
</script>
