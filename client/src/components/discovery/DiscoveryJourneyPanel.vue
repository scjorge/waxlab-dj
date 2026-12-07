<!-- Discovery sidebar, "journey" mode: endpoints A/B and journey options -->
<template>
<div>
    <div class="disc-actions q-mb-xs">
        <q-btn
            outline dense no-caps size="sm" color="primary" icon="mdi-music-box-multiple-outline"
            :label="t('discovery.selectTracksBtn')"
            @click="openTrackPicker('journey')"
        />
        <q-btn
            v-if="$1t.player.value.path"
            outline dense no-caps size="sm" color="teal-3" icon="mdi-play-box-outline"
            :label="t('discovery.useCurrentPlayer')"
            @click="useCurrentPlayerTrack('journey')"
        />
    </div>
    <DiscoveryTrackSearch mode="journey" :placeholder="t('discovery.searchTrack')" @pick="(tr) => setJourneyEndpoint(tr, state.startTrack ? 'end' : 'start')">
        <template #actions="{ track: tr }">
            <div class="row no-wrap wl-gap-sm q-ml-xs q-pl-sm">
                <q-btn flat dense size="xs" color="primary" label="A" class="q-px-xs" @mousedown.prevent.stop="setJourneyEndpoint(tr, 'start')" />
                <q-btn flat dense size="xs" color="amber-5" label="B" class="q-px-xs" @mousedown.prevent.stop="setJourneyEndpoint(tr, 'end')" />
            </div>
        </template>
    </DiscoveryTrackSearch>

    <div v-if="state.startTrack" class="q-pa-xs q-mt-xs rounded-borders bg-dark text-caption row items-center justify-between">
        <span class="ellipsis text-primary">A: {{ state.startTrack.artist ? `${state.startTrack.artist} - ` : '' }}{{ state.startTrack.title || state.startTrack.filename }}</span>
        <q-btn flat round dense size="xs" icon="mdi-close" @click="state.startTrack = null" />
    </div>
    <div v-if="state.endTrack" class="q-pa-xs q-mt-xs rounded-borders bg-dark text-caption row items-center justify-between">
        <span class="ellipsis text-amber-5">B: {{ state.endTrack.artist ? `${state.endTrack.artist} - ` : '' }}{{ state.endTrack.title || state.endTrack.filename }}</span>
        <q-btn flat round dense size="xs" icon="mdi-close" @click="state.endTrack = null" />
    </div>

    <q-separator dark class="q-my-sm" />

    <div class="q-px-xs">
        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.stepsCount') }}<q-tooltip>{{ t('disc.tip.steps') }}</q-tooltip></span>
            <span class="monospace">{{ state.journeyStepsCount }}</span>
        </div>
        <q-slider v-model="state.journeyStepsCount" :min="4" :max="50" dense color="primary" class="q-mb-xs" />

        <div class="row justify-between text-caption wl-text-1 cursor-help">
            <span>{{ t('discovery.maxBpmStep') }}<q-tooltip>{{ t('disc.tip.maxBpm') }}</q-tooltip></span>
            <span class="monospace">±{{ state.maxBpmStep }} BPM</span>
        </div>
        <q-slider v-model="state.maxBpmStep" :min="2" :max="16" dense color="amber-5" class="q-mb-xs" />
    </div>

    <q-select
        v-model="state.energyArc"
        :options="[
            { label: t('discovery.arcBuild'), value: 'build' },
            { label: t('discovery.arcSteady'), value: 'steady' },
            { label: t('discovery.arcCooldown'), value: 'cooldown' },
            { label: t('discovery.arcWave'), value: 'wave' },
        ]"
        emit-value
        map-options
        dense
        outlined
        dark
        :label="t('discovery.energyArc')"
        class="q-mb-sm"
    />

    <WlSegmented
        v-model="state.journeyMatchMode"
        class="q-mb-xs"
        :options="[
            { label: t('discovery.presetSonic'), value: 'sonic' },
            { label: t('discovery.presetDj'), value: 'balanced' },
        ]"
    />

    <div class="q-px-xs">
        <div class="row justify-between text-caption wl-text-1 q-mt-xs cursor-help">
            <span>{{ t('discovery.minSimilarity') }}<q-tooltip>{{ t('disc.tip.minSimJourney') }}</q-tooltip></span>
            <span class="monospace">{{ state.journeyMinSimilarity }}%</span>
        </div>
        <q-slider v-model="state.journeyMinSimilarity" :min="0" :max="95" :step="5" dense color="teal-4" class="q-mb-xs" />
    </div>

    <q-toggle v-model="state.preferCompatibleKey" dense color="primary" :label="t('discovery.wKey')" class="text-caption q-mb-md" />

    <div class="disc-actions">
        <q-btn
            color="primary"
            text-color="black"
            icon="mdi-map-marker-path"
            :label="t('discovery.buildJourney')"
            class="text-weight-bold"
            no-caps
            :disable="!state.startTrack"
            :loading="state.loading"
            @click="runJourney"
        />
    </div>
</div>
</template>

<script lang="ts" setup>
import { WlSegmented } from '../ui';
import DiscoveryTrackSearch from './DiscoveryTrackSearch.vue';
import { useDiscovery } from './context';

const { state, $1t, t, openTrackPicker, useCurrentPlayerTrack, setJourneyEndpoint, runJourney } = useDiscovery();
</script>
