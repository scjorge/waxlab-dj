<!-- Discovery results, "seeds" mode -->
<template>
<q-scroll-area class="col">
    <div v-if="state.loading" class="row flex-center q-pa-xl">
        <q-circular-progress indeterminate color="primary" size="42px" />
    </div>
    <div v-else-if="state.results.length === 0" class="column flex-center text-grey-6 q-pa-xl">
        <q-icon name="mdi-compass-rose" size="56px" class="q-mb-sm text-grey-7" />
        <div class="text-body1 text-center wl-empty-text">{{ t('discovery.noResults') }}</div>
    </div>
    <div v-else class="disc-results-list wl-stack-xs">
        <div
            v-for="(item, idx) in state.results"
            :key="item.trackId"
            :data-disc-idx="idx"
            class="disc-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
            :class="{
                'disc-row-playing': $1t.player.value.path === item.path,
                'disc-row-focused': focusedIndex === idx,
                'disc-row-missing': !item.available
            }"
            @click="focusedIndex = idx"
        >
            <q-checkbox v-model="selectedPaths" :val="item.path" dense dark color="primary" class="q-mr-xs" />
            <q-btn
                flat round dense size="sm"
                :icon="$1t.player.value.path === item.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                :color="$1t.player.value.path === item.path ? 'primary' : 'grey-4'"
                :disable="!item.available"
                @click="togglePlay(item.path)"
            />
            <span class="text-caption text-grey-6 monospace q-mx-xs" style='width: var(--space-6);'>{{ idx + 1 }}</span>

            <div class="col q-mr-sm" style="min-width: 0;">
                <div class="row items-center no-wrap">
                    <span class="text-body2 text-grey-2 ellipsis">{{ item.title || item.filename }}</span>
                    <q-badge v-if="item.inPlaylistsCount === 0" color="teal-9" text-color="teal-2" class="q-ml-xs" :label="t('disc.new')">
                        <q-tooltip>{{ t('disc.tip.new') }}</q-tooltip>
                    </q-badge>
                </div>
                <div class="text-caption text-grey-5 ellipsis">
                    {{ item.artist || '—' }} <span v-if="item.genre">• {{ item.genre }}</span>
                    <span v-if="item.detectedStyles && item.detectedStyles.length" class="text-cyan-4 q-ml-xs">
                        • {{ item.detectedStyles.slice(0, 2).join(', ') }}
                        <q-tooltip>{{ t('disc.tip.styles') }}</q-tooltip>
                    </span>
                </div>
            </div>

            <!-- BPM, Key & Energy -->
            <div class="text-right q-mr-md monospace dsr-score">
                <div class="text-caption text-amber-4">
                    {{ item.bpm ? Math.round(item.bpm) : '—' }} BPM
                    <q-tooltip>{{ t('disc.tip.bpm') }}</q-tooltip>
                </div>
                <div class="row items-center justify-end wl-gap-x-xs text-caption">
                    <span class="text-pink-4">
                        {{ item.key || '—' }}
                        <q-tooltip>{{ t('disc.tip.key') }}</q-tooltip>
                    </span>
                    <span v-if="item.energy != null" class="text-purple-4">
                        • E{{ Math.round(item.energy * 100) }}
                        <q-tooltip>{{ t('disc.tip.energyVal', { v: Math.round(item.energy * 100) }) }}</q-tooltip>
                    </span>
                </div>
            </div>

            <!-- Match Breakdown -->
            <div v-if="state.lastSeedCount > 0" class="breakdown-box q-mr-md">
                <div class="row items-center justify-between text-caption">
                    <span class="text-grey-5">{{ t('disc.match') }}</span>
                    <span class="text-primary text-weight-bold monospace">{{ Math.round(item.score) }}%</span>
                    <q-tooltip>{{ t('disc.tip.score') }}</q-tooltip>
                </div>
                <div class="row wl-gap-x-xs q-mt-xs">
                    <div class="mini-bar-wrap">
                        <div class="mini-bar bg-primary" :style="{ width: item.sonicSimilarity + '%' }"></div>
                        <q-tooltip>{{ t('disc.tip.sonicVal', { v: Math.round(item.sonicSimilarity) }) }}</q-tooltip>
                    </div>
                    <div class="mini-bar-wrap">
                        <div class="mini-bar bg-amber-5" :style="{ width: item.bpmScore + '%' }"></div>
                        <q-tooltip>{{ t('disc.tip.bpmVal', { v: Math.round(item.bpmScore) }) }}</q-tooltip>
                    </div>
                    <div class="mini-bar-wrap">
                        <div class="mini-bar bg-pink-4" :style="{ width: item.keyScore + '%' }"></div>
                        <q-tooltip>{{ t('disc.tip.keyVal', { v: Math.round(item.keyScore) }) }}</q-tooltip>
                    </div>
                    <div class="mini-bar-wrap">
                        <div class="mini-bar bg-purple-4" :style="{ width: item.energyScore + '%' }"></div>
                        <q-tooltip>{{ t('disc.tip.energyScoreVal', { v: Math.round(item.energyScore) }) }}</q-tooltip>
                    </div>
                </div>
            </div>
            <div v-else class="breakdown-box q-mr-md text-right text-caption text-grey-6">
                {{ t('disc.criteria') }}
                <q-tooltip>{{ t('disc.tip.filtersOnly') }}</q-tooltip>
            </div>

            <!-- Actions -->
            <div class="row no-wrap items-center wl-gap-xs" @click.stop>
                <q-btn
                    v-if="state.positiveSeeds.length > 0 && item.available"
                    flat dense round size="sm" icon="mdi-swap-horizontal" color="amber-4"
                    @click="testMix(state.positiveSeeds[0].path, item.path)"
                >
                    <q-tooltip>{{ t('discovery.testMix') }}</q-tooltip>
                </q-btn>
                <q-btn flat dense round size="sm" icon="mdi-plus-circle-outline" color="positive" @click="refineResultSeed(item, 'pos')">
                    <q-tooltip>{{ t('discovery.moreLikeThis') }}</q-tooltip>
                </q-btn>
                <q-btn flat dense round size="sm" icon="mdi-minus-circle-outline" color="negative" @click="refineResultSeed(item, 'neg')">
                    <q-tooltip>{{ t('discovery.lessLikeThis') }}</q-tooltip>
                </q-btn>
                <q-btn flat dense round size="sm" icon="mdi-playlist-plus" color="grey-4">
                    <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                    <PlaylistAddMenu anchor="bottom right" self="top right" @select="(pid) => $1t.playlists.addTracks(pid, [item.path])" />
                </q-btn>
            </div>
        </div>
    </div>
</q-scroll-area>
</template>

<script lang="ts" setup>
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import { useDiscovery } from './context';

const { state, $1t, t, refineResultSeed, togglePlay, testMix, focusedIndex, selectedPaths } = useDiscovery();
</script>

<style scoped>
/* The score column: fits "100.0%" in monospace */
.dsr-score { width: 76px; }
</style>
