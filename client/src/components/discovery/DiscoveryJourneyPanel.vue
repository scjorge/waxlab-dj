<!-- Discovery sidebar, "journey" mode: endpoints A/B and journey options (the Build Journey
     button is the panel's footer, in the view) -->
<template>
<div class="disc-panel">
    <WlSection :title="t('disc.section.endpoints')">
        <DiscoveryPickButtons mode="journey" />
        <DiscoveryTrackSearch mode="journey" :placeholder="t('discovery.searchTrack')" @pick="(tr) => setJourneyEndpoint(tr, state.startTrack ? 'end' : 'start')">
            <template #actions="{ track: tr }">
                <div class="row no-wrap wl-gap-sm q-ml-xs q-pl-sm">
                    <q-btn flat dense size="xs" color="primary" label="A" class="q-px-xs" @mousedown.prevent.stop="setJourneyEndpoint(tr, 'start')" />
                    <q-btn flat dense size="xs" color="amber-5" label="B" class="q-px-xs" @mousedown.prevent.stop="setJourneyEndpoint(tr, 'end')" />
                </div>
            </template>
        </DiscoveryTrackSearch>
        <DiscoveryPickedTrack v-if="state.startTrack" :track="state.startTrack" badge="A" tone="primary" @clear="state.startTrack = null" />
        <DiscoveryPickedTrack v-if="state.endTrack" :track="state.endTrack" badge="B" tone="amber-5" @clear="state.endTrack = null" />
    </WlSection>

    <WlSection :title="t('disc.section.journey')">
        <WlSlider
            v-model="state.journeyStepsCount"
            stacked :markers="false" :min="4" :max="50"
            :label="t('discovery.stepsCount')" :tip="t('disc.tip.steps')"
        />
        <WlSlider
            v-model="state.maxBpmStep"
            stacked :markers="false" :min="2" :max="16" color="amber-5"
            :label="t('discovery.maxBpmStep')" :tip="t('disc.tip.maxBpm')" :display="`±${state.maxBpmStep} BPM`"
        />
        <q-select
            v-model="state.energyArc"
            :options="[
                { label: t('discovery.arcBuild'), value: 'build' },
                { label: t('discovery.arcSteady'), value: 'steady' },
                { label: t('discovery.arcCooldown'), value: 'cooldown' },
                { label: t('discovery.arcWave'), value: 'wave' },
            ]"
            emit-value map-options dense outlined dark
            :label="t('discovery.energyArc')"
        />
    </WlSection>

    <WlSection :title="t('disc.section.matching')">
        <WlSegmented
            v-model="state.journeyMatchMode"
            :options="[
                { label: t('discovery.presetSonic'), value: 'sonic' },
                { label: t('discovery.presetDj'), value: 'balanced' },
            ]"
        />
        <WlSlider
            v-model="state.journeyMinSimilarity"
            stacked :markers="false" :min="0" :max="95" :step="5" color="teal-4"
            :label="t('discovery.minSimilarity')" :tip="t('disc.tip.minSimJourney')" :display="`${state.journeyMinSimilarity}%`"
        />
        <q-toggle v-model="state.preferCompatibleKey" dense color="primary" :label="t('discovery.wKey')" />
    </WlSection>
</div>
</template>

<script lang="ts" setup>
import { WlSection, WlSegmented, WlSlider } from '../ui';
import DiscoveryTrackSearch from './DiscoveryTrackSearch.vue';
import DiscoveryPickButtons from './DiscoveryPickButtons.vue';
import DiscoveryPickedTrack from './DiscoveryPickedTrack.vue';
import { useDiscovery } from './context';

const { state, t, setJourneyEndpoint } = useDiscovery();
</script>
