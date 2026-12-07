<!-- Discovery results, "journey" mode: BPM/energy curve and the steps -->
<template>
<q-scroll-area class="col">
    <div v-if="state.loading" class="row flex-center q-pa-xl">
        <q-circular-progress indeterminate color="primary" size="42px" />
    </div>
    <div v-else-if="state.journeySteps.length === 0" class="column flex-center wl-text-2 q-pa-xl">
        <q-icon name="mdi-map-marker-path" size="56px" class="q-mb-sm wl-text-3" />
        <div class="text-body1 text-center">{{ t('discovery.startTrack') }}</div>
    </div>
    <div v-else class="disc-results-list">
        <!-- Locked slots that were ignored, steps below the minimum similarity -->
        <q-banner v-if="state.journeyWarnings.length" dense rounded class="wl-bg-1 text-amber-4 q-mb-sm text-caption">
            <template #avatar><q-icon name="mdi-alert-outline" color="amber-4" /></template>
            <div v-for="w in state.journeyWarnings" :key="w.index + w.path">
                {{ t('disc.lockWarn.' + w.reason, { n: w.index + 1, file: w.path.split(/[\\/]/).pop() ?? '' }) }}
            </div>
        </q-banner>
        <!-- Tracks without energy: the energy arc cannot steer by them until they are analyzed again -->
        <q-banner v-if="state.journeyTracksWithoutEnergy > 0" dense rounded class="wl-bg-1 text-amber-4 q-mb-sm text-caption">
            <template #avatar><q-icon name="mdi-lightning-bolt-outline" color="amber-4" /></template>
            {{ t('disc.noEnergy', { n: state.journeyTracksWithoutEnergy }) }}
        </q-banner>
        <!-- Energy & BPM Curve SVG -->
        <div class="journey-chart q-pa-sm q-mb-sm rounded-borders wl-bg-1">
            <div class="row items-center justify-between q-mb-xs">
                <span class="text-caption text-weight-bold wl-text-1">{{ t('discovery.curveTitle') }}</span>
                <div class="row items-center wl-gap-sm text-caption">
                    <span class="text-amber-4">● BPM ({{ journeyBpmRange }})</span>
                    <span class="text-primary">● {{ t('disc.energy') }}</span>
                </div>
            </div>
            <svg viewBox="0 0 600 84" class="full-width djr-chart">
                <polyline
                    fill="none"
                    class="djr-line-energy"
                    stroke-width="2"
                    stroke-dasharray="4 3"
                    :points="journeyEnergySvgPoints"
                />
                <polyline
                    fill="none"
                    class="djr-line-bpm"
                    stroke-width="2.5"
                    :points="journeySvgPoints"
                />
                <circle
                    v-for="(pt, pi) in journeyChartDots"
                    :key="'dot-' + pi"
                    :cx="pt.x"
                    :cy="pt.bpmY"
                    r="3.2"
                    class="djr-dot-bpm"
                >
                    <title>#{{ pi + 1 }} {{ pt.label }}</title>
                </circle>
            </svg>
        </div>

        <div class="wl-stack-xs">
            <template v-for="(step, idx) in state.journeySteps" :key="step.track.trackId + '-' + idx">
                <!-- Transition Pair Badge (A -> B) -->
                <div v-if="idx > 0" class="row items-center justify-center q-py-xs">
                    <div class="transition-connector row items-center wl-gap-xs q-px-sm py-0 rounded-borders monospace text-caption">
                        <q-icon name="mdi-arrow-down" size="13px" color="wl-2" />
                        <span v-if="step.bpmDelta !== null" class="text-amber-4">
                            {{ step.bpmDelta >= 0 ? '+' : '' }}{{ Number(step.bpmDelta.toFixed(1)) }} BPM
                        </span>
                        <span class="wl-text-2">•</span>
                        <span class="text-pink-4">{{ step.keyRelation }}</span>
                        <span class="wl-text-2">•</span>
                        <span class="text-cyan-4">{{ t('disc.soundPct', { v: Math.round(step.track.sonicSimilarity) }) }}</span>
                        <span class="wl-text-2">•</span>
                        <span :class="step.transitionScore >= 75 ? 'text-positive' : step.transitionScore >= 55 ? 'text-amber-4' : 'text-negative'">
                            {{ Math.round(step.transitionScore) }}%
                        </span>
                    </div>
                </div>

                <div
                    :data-disc-idx="idx"
                    class="disc-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                    :class="{
                        'disc-row-playing': $1t.player.value.path === step.track.path,
                        'disc-row-focused': focusedIndex === idx,
                        'disc-row-locked': !!state.journeyLocked[idx]
                    }"
                    @click="focusedIndex = idx"
                >
                    <q-badge color="primary" text-color="black" class="q-mr-sm text-weight-bold">{{ step.stepIndex }}</q-badge>
                    <q-btn
                        flat round dense size="sm"
                        :icon="$1t.player.value.path === step.track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                        :color="$1t.player.value.path === step.track.path ? 'primary' : 'wl-1'"
                        @click.stop="togglePlay(step.track.path)"
                    />
                    <div class="col q-mx-sm" style="min-width: 0;">
                        <div class="text-body2 wl-text-1 ellipsis">{{ step.track.title || step.track.filename }}</div>
                        <div class="text-caption wl-text-2 ellipsis">
                            {{ step.track.artist || '—' }}
                            <span v-if="step.track.energy != null" class="text-purple-4 q-ml-xs">• E{{ Math.round(step.track.energy * 100) }}</span>
                        </div>
                    </div>

                    <div class="text-right q-mr-sm monospace">
                        <span class="text-caption text-amber-4">{{ step.track.bpm ? Math.round(step.track.bpm) : '—' }} BPM</span>
                    </div>

                    <q-chip dense color="dark" text-color="pink-4" class="q-mr-sm monospace">
                        {{ step.track.key || '—' }}
                    </q-chip>

                    <!-- Lock & Alternatives & Test Mix -->
                    <div class="row no-wrap items-center wl-gap-xs" @click.stop>
                        <q-btn
                            v-if="idx > 0 && !(state.endTrack && idx === state.journeySteps.length - 1)"
                            flat dense round size="sm"
                            :icon="state.journeyLocked[idx] ? 'mdi-lock' : 'mdi-lock-open-outline'"
                            :color="state.journeyLocked[idx] ? 'amber-4' : 'wl-2'"
                            @click="toggleJourneyLock(idx, step.track.path)"
                        >
                            <q-tooltip>{{ state.journeyLocked[idx] ? t('discovery.unlockTrack') : t('discovery.lockTrack') }}</q-tooltip>
                        </q-btn>
                        <q-btn
                            v-if="idx > 0 && !(state.endTrack && idx === state.journeySteps.length - 1)"
                            flat dense round size="sm"
                            icon="mdi-swap-vertical"
                            :color="state.journeyAlternativesSlot === idx ? 'primary' : 'wl-1'"
                            @click="openJourneyAlternatives(idx)"
                        >
                            <q-tooltip>{{ t('discovery.alternatives') }}</q-tooltip>
                        </q-btn>
                        <q-btn
                            v-if="idx > 0"
                            flat dense round size="sm" icon="mdi-swap-horizontal" color="amber-4"
                            @click="testMix(state.journeySteps[idx - 1].track.path, step.track.path)"
                        >
                            <q-tooltip>{{ t('discovery.testMix') }}</q-tooltip>
                        </q-btn>
                    </div>
                </div>

                <!-- Inline Alternatives Drawer for Slot -->
                <div v-if="state.journeyAlternativesSlot === idx" class="alt-drawer q-pa-sm q-ml-lg rounded-borders">
                    <div class="row items-center justify-between q-mb-xs">
                        <span class="text-caption text-weight-bold text-primary">{{ t('discovery.alternativesFor') }}{{ idx + 1 }}</span>
                        <q-btn flat round dense size="xs" icon="mdi-close" color="wl-2" @click="state.journeyAlternativesSlot = null" />
                    </div>
                    <div v-if="state.journeyAlternativesLoading" class="row flex-center q-pa-sm">
                        <q-circular-progress indeterminate color="primary" size="22px" />
                    </div>
                    <div v-else-if="state.journeyAlternatives.length === 0" class="text-caption wl-text-2">
                        {{ t('discovery.noAlternatives') }}
                    </div>
                    <div v-else class="wl-stack-xs">
                        <div
                            v-for="alt in state.journeyAlternatives"
                            :key="'alt-' + alt.track.trackId"
                            class="alt-row row items-center no-wrap q-px-xs q-py-xs rounded-borders cursor-pointer"
                            @click="applyJourneyAlternative(idx, alt)"
                        >
                            <q-btn
                                flat round dense size="xs"
                                :icon="$1t.player.value.path === alt.track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                                color="wl-1"
                                @click.stop="playTrackNow(alt.track.path)"
                            />
                            <div class="col q-mx-xs" style="min-width: 0;">
                                <div class="text-caption wl-text-1 ellipsis">{{ alt.track.title || alt.track.filename }}</div>
                                <div class="text-caption wl-text-2 ellipsis">{{ alt.track.artist || '—' }}</div>
                            </div>
                            <div class="text-caption monospace text-amber-4 q-mr-sm">
                                {{ alt.track.bpm ? Math.round(alt.track.bpm) : '—' }} BPM
                            </div>
                            <div class="text-caption monospace text-pink-4 q-mr-sm">{{ alt.track.key || '—' }}</div>
                            <q-badge color="dark" text-color="primary" class="monospace q-mr-xs">{{ Math.round(alt.track.score) }}%</q-badge>
                        </div>
                    </div>
                </div>
            </template>
        </div>
    </div>
</q-scroll-area>
</template>

<script lang="ts" setup>
import { computed } from 'vue';
import { bpmRange, energyPolyline, journeyChart } from '../../logic/discoveryView';
import { useDiscovery } from './context';

const { state, $1t, t, toggleJourneyLock, openJourneyAlternatives, applyJourneyAlternative, togglePlay, playTrackNow, testMix, focusedIndex } = useDiscovery();
const journeyChartDots = computed(() => journeyChart(state.journeySteps));
const journeySvgPoints = computed(() => journeyChartDots.value.map(d => `${d.x},${d.bpmY}`).join(' '));
const journeyEnergySvgPoints = computed(() => energyPolyline(journeyChartDots.value));
const journeyBpmRange = computed(() => bpmRange(state.journeySteps));
</script>

<style scoped>
.djr-line-energy { stroke: var(--accent); }
.djr-line-bpm { stroke: var(--warn); }
.djr-dot-bpm { fill: var(--warn); }

/* The energy curve: the height of its viewBox */
.djr-chart { height: 84px; }
</style>
