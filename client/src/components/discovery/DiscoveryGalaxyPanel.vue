<!-- Discovery sidebar, "galaxy" mode: map coloring, reference track and lasso (the Refresh
     Galaxy button is the panel's footer, in the view) -->
<template>
<div class="disc-panel">
    <WlSection :title="t('disc.section.map')">
        <div class="disc-hint">{{ t('discovery.lassoHint') }}</div>
        <q-select
            v-model="state.mapColorBy"
            :options="[
                { label: t('discovery.colorGenre'), value: 'genre' },
                { label: t('discovery.colorBpm'), value: 'bpm' },
                { label: t('discovery.colorKey'), value: 'key' },
                { label: t('discovery.presetSonic'), value: 'similarity' },
            ]"
            emit-value map-options dense outlined dark
            :label="t('discovery.colorBy')"
            @update:model-value="onMapColorChange"
        />
        <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" />
    </WlSection>

    <WlSection :title="t('disc.section.reference')">
        <DiscoveryPickButtons mode="galaxy" />
        <DiscoveryTrackSearch mode="galaxy" :placeholder="t('discovery.mapRefPlaceholder')" @pick="setGalaxyRefTrack" />
        <DiscoveryPickedTrack v-if="state.mapRefTrack" :track="state.mapRefTrack" :badge="t('disc.refBadge')" tone="primary" @clear="clearGalaxyRefTrack" />
        <WlSlider
            v-model="state.mapMinSimilarity"
            stacked :markers="false" :min="0" :max="95" :step="5" color="teal-4"
            :label="t('discovery.minSimilarity')" :tip="t('disc.tip.minSimMap')" :display="`${state.mapMinSimilarity}%`"
            @change="loadGalaxyMap"
        />
        <div class="disc-hint">{{ t('discovery.mapRightClickHint') }}</div>
    </WlSection>

    <WlSection v-if="state.lassoPaths.length > 0" :title="`${state.lassoPaths.length} ${t('discovery.lassoSelected')}`">
        <div class="disc-two">
            <q-btn outline no-caps color="primary" icon="mdi-playlist-plus" :label="t('discovery.createFromLasso')" @click="savePathsAsPlaylist(state.lassoPaths)" />
            <q-btn flat no-caps color="wl-1" :label="t('discovery.clearSel')" @click="clearLasso" />
        </div>
    </WlSection>
</div>
</template>

<script lang="ts" setup>
import { WlSection, WlSlider } from '../ui';
import DiscoveryTrackSearch from './DiscoveryTrackSearch.vue';
import DiscoveryPickButtons from './DiscoveryPickButtons.vue';
import DiscoveryPickedTrack from './DiscoveryPickedTrack.vue';
import { useDiscovery } from './context';

const { state, t, loadGalaxyMap, setGalaxyRefTrack, clearGalaxyRefTrack, onMapColorChange, clearLasso, savePathsAsPlaylist } = useDiscovery();
</script>
