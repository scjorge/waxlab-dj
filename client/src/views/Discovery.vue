<template>
<div class="discovery-page row no-wrap full-width" :style="{ height: discRootHeight }">
    <!-- LEFT PANEL: Controls & Seeds -->
    <div class="discovery-sidebar column bg-darker relative-position" :style="{ width: sidebarWidth + 'px' }">
        <!-- Mode Switcher -->
        <div class="q-pa-sm sidebar-header">
            <q-btn-toggle
                v-model="state.mode"
                spread
                no-caps
                dense
                unelevated
                toggle-color="primary"
                toggle-text-color="black"
                color="dark"
                text-color="grey-4"
                class="disc-mode-toggle full-width"
                :options="[
                    { label: t('discovery.modeSeeds'), value: 'seeds' },
                    { label: t('discovery.modeJourney'), value: 'journey' },
                    { label: t('discovery.modeGalaxy'), value: 'galaxy' },
                    { label: t('discovery.modeClusters'), value: 'clusters' },
                ]"
                @update:model-value="onModeChange"
            />
        </div>

        <q-scroll-area class="col" style="width: 100%;" :content-style="{ width: '100%', maxWidth: '100%' }">
            <div class="disc-sidebar-inner">
            <DiscoverySeedsPanel v-if="state.mode === 'seeds'" />
            <DiscoveryJourneyPanel v-else-if="state.mode === 'journey'" />
            <DiscoveryGalaxyPanel v-else-if="state.mode === 'galaxy'" />
            <DiscoveryClustersPanel v-else />
            </div>
        </q-scroll-area>
        <div class="disc-resizer" @mousedown.prevent="startSidebarResize"></div>
    </div>

    <!-- MAIN CONTENT -->
    <div class="col column discovery-main">
        <!-- Top Action Toolbar -->
        <div class="row items-center justify-between q-pa-sm discovery-toolbar">
            <div class="row items-center q-gutter-sm">
                <q-icon name="mdi-compass-outline" size="22px" color="primary" />
                <div>
                    <div class="text-subtitle1 text-weight-bold text-grey-1">{{ t('discovery.title') }}</div>
                    <div class="text-caption text-grey-5">
                        <span v-if="state.modelName" class="text-primary q-mr-sm">{{ state.modelName }}</span>
                        <span v-if="state.totalIndexed">{{ t('disc.indexed', { n: state.totalIndexed }) }}</span>
                        <span v-if="state.mode === 'seeds' && state.avgBpm" class="q-ml-sm text-amber-4">• ~{{ Math.round(state.avgBpm) }} BPM</span>
                        <span v-if="state.mode === 'seeds' && state.topKeys.length" class="q-ml-sm text-cyan-4">• {{ state.topKeys.join(', ') }}</span>
                        <span v-if="state.mode === 'seeds' && state.seedsWithoutSound" class="q-ml-sm text-amber-4">• {{ t('disc.seedsWithoutSound', { n: state.seedsWithoutSound }) }}</span>
                        <span v-if="state.needsReanalysis" class="q-ml-sm text-amber-4">
                            • {{ t('disc.needsReanalysis', { n: state.needsReanalysis }) }}
                            <q-tooltip>{{ t('disc.needsReanalysisTip') }}</q-tooltip>
                        </span>
                    </div>
                </div>
            </div>

            <div class="row items-center q-gutter-xs">
                <template v-if="state.mode === 'seeds' && state.results.length > 0">
                    <q-btn flat dense no-caps size="sm" color="grey-4" :label="t('discovery.selectTop20')" @click="selectTop20" />
                    <q-btn v-if="selectedPaths.length > 0" flat dense no-caps size="sm" color="grey-4" :label="t('discovery.clearSel')" @click="selectedPaths = []" />
                    <q-btn
                        v-if="selectedPaths.length > 0"
                        outline dense no-caps size="sm" color="primary" icon="mdi-playlist-plus"
                        :label="`${t('discovery.savePlaylist')} (${selectedPaths.length})`"
                        @click="savePathsAsPlaylist(selectedPaths)"
                    />
                    <q-btn v-if="selectedPaths.length > 0" flat dense no-caps size="sm" color="grey-3" icon="mdi-playlist-check" :label="t('discovery.addSelected')">
                        <PlaylistAddMenu anchor="bottom right" self="top right" @select="(pid) => $1t.playlists.addTracks(pid, selectedPaths)" />
                    </q-btn>
                </template>

                <template v-if="state.mode === 'journey' && state.journeySteps.length > 0">
                    <q-btn
                        outline dense no-caps size="sm" color="primary" icon="mdi-playlist-plus"
                        :label="t('discovery.savePlaylist')"
                        @click="savePathsAsPlaylist(state.journeySteps.map(s => s.track.path))"
                    />
                </template>

            </div>
        </div>

        <!-- Error Banner -->
        <q-banner v-if="state.error" dense class="bg-red-10 text-white q-px-md q-py-xs">
            {{ state.error }}
        </q-banner>

        <DiscoverySeedsResults v-if="state.mode === 'seeds'" />
        <DiscoveryJourneyResults v-else-if="state.mode === 'journey'" />
        <DiscoveryGalaxyMap v-else-if="state.mode === 'galaxy'" />
        <DiscoveryClustersResults v-else />
    </div>

    <!-- Playlist Tree Picker Dialog -->
    <DiscoveryPlaylistTreeDialog
        v-model="playlistTreeDialog"
        :selected-id="state.seedPlaylistId"
        @select="(id) => state.seedPlaylistId = id"
    />

    <!-- Wide Track Picker Dialog -->
    <DiscoveryTrackPickerDialog
        v-model="trackPickerDialog"
        :mode="trackPickerMode"
        @pick-seed="addSeed"
        @pick-seeds-batch="(list) => addTracksToDiscoverySeeds(list, 'pos')"
        @pick-journey="setJourneyEndpoint"
        @pick-galaxy="setGalaxyRefTrack"
        @use-player="useCurrentPlayerTrack(trackPickerMode)"
    />
</div>
</template>
<script lang="ts" setup>
import { onMounted, onUnmounted, ref } from 'vue';
import { dragWidth } from '../scripts/dragWidth';
import { addTracksToDiscoverySeeds, registerDiscoveryEvents } from '../scripts/discovery';
import PlaylistAddMenu from '../components/PlaylistAddMenu.vue';
import DiscoveryPlaylistTreeDialog from '../components/DiscoveryPlaylistTreeDialog.vue';
import DiscoveryTrackPickerDialog from '../components/DiscoveryTrackPickerDialog.vue';
import DiscoverySeedsPanel from '../components/discovery/DiscoverySeedsPanel.vue';
import DiscoveryJourneyPanel from '../components/discovery/DiscoveryJourneyPanel.vue';
import DiscoveryGalaxyPanel from '../components/discovery/DiscoveryGalaxyPanel.vue';
import DiscoveryClustersPanel from '../components/discovery/DiscoveryClustersPanel.vue';
import DiscoverySeedsResults from '../components/discovery/DiscoverySeedsResults.vue';
import DiscoveryJourneyResults from '../components/discovery/DiscoveryJourneyResults.vue';
import DiscoveryGalaxyMap from '../components/discovery/DiscoveryGalaxyMap.vue';
import DiscoveryClustersResults from '../components/discovery/DiscoveryClustersResults.vue';
import { provideDiscovery } from '../components/discovery/context';
import { useDiscoveryKeys } from '../components/discovery/useDiscoveryKeys';

const ctx = provideDiscovery();
const {
    state, $1t, t, selectedPaths, playlistTreeDialog, trackPickerDialog, trackPickerMode,
    addSeed, setJourneyEndpoint, setGalaxyRefTrack, useCurrentPlayerTrack, onModeChange,
    selectTop20, savePathsAsPlaylist,
} = ctx;
const onDiscoveryKeyDown = useDiscoveryKeys(ctx);

const SIDEBAR_KEY = 'waxlab_discovery_sidebar_w';
const discRootHeight = ref('calc(100vh - 210px)');
const sidebarWidth = ref<number>(loadSidebarWidth());
let layoutResizeObserver: ResizeObserver | null = null;

function loadSidebarWidth(): number {
    try {
        const v = Number(localStorage.getItem(SIDEBAR_KEY));
        if (v >= 230 && v <= 440) return v;
    } catch { /* storage unavailable */ }
    return 280;
}

function startSidebarResize(ev: MouseEvent) {
    dragWidth(ev, {
        start: sidebarWidth.value,
        min: 230,
        max: 440,
        grow: 1,
        set: (w) => { sidebarWidth.value = w; },
        done: () => { try { localStorage.setItem(SIDEBAR_KEY, String(sidebarWidth.value)); } catch { /* storage unavailable */ } },
    });
}

/** The page fills the window between the header and the player footer. */
function updateDiscRootHeight() {
    const headerH = document.querySelector('.q-header')?.getBoundingClientRect().height ?? 66;
    const footerH = document.querySelector('.q-footer')?.getBoundingClientRect().height ?? 0;
    discRootHeight.value = `${Math.max(320, Math.floor(window.innerHeight - headerH - footerH))}px`;
}

onMounted(() => {
    updateDiscRootHeight();
    layoutResizeObserver = new ResizeObserver(updateDiscRootHeight);
    const header = document.querySelector('.q-header');
    const footer = document.querySelector('.q-footer');
    if (header) layoutResizeObserver.observe(header);
    if (footer) layoutResizeObserver.observe(footer);
    window.addEventListener('resize', updateDiscRootHeight);
    window.addEventListener('keydown', onDiscoveryKeyDown, true);

    $1t.playlists.loadTree();
    registerDiscoveryEvents(ctx.receiveSuggestions);
    $1t.onPlayerTrackEnded = ctx.playNextInList;
});

onUnmounted(() => {
    $1t.onPlayerTrackEnded = null;
    ctx.dispose();
    layoutResizeObserver?.disconnect();
    layoutResizeObserver = null;
    window.removeEventListener('resize', updateDiscRootHeight);
    window.removeEventListener('keydown', onDiscoveryKeyDown, true);
});
</script>

<style src='./Discovery.css'></style>
