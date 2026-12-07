<template>
<div class="discovery-page row no-wrap full-width" :style="{ height: discRootHeight }">
    <!-- LEFT PANEL: the mode's options, its main action pinned at the bottom -->
    <div class="discovery-sidebar column wl-bg-1 relative-position" :style="{ '--disc-sidebar-w': sidebarWidth + 'px' }">
        <div class="disc-panel-head">
            <q-icon :name="current.icon" size="18px" color="primary" />
            <span class="ellipsis">{{ current.label }}</span>
        </div>
        <q-scroll-area class="col" :content-style="FIT">
            <div class="disc-sidebar-inner">
            <DiscoverySeedsPanel v-if="state.mode === 'seeds'" />
            <DiscoveryJourneyPanel v-else-if="state.mode === 'journey'" />
            <DiscoveryGalaxyPanel v-else-if="state.mode === 'galaxy'" />
            <DiscoveryClustersPanel v-else />
            </div>
        </q-scroll-area>
        <div class="disc-panel-foot">
            <q-btn
                unelevated no-caps color="primary" text-color="black" class="full-width text-weight-bold"
                data-test="disc-run"
                :icon="current.run.icon" :label="current.run.label"
                :loading="current.run.loading()" :disable="current.run.disable()"
                @click="current.run.click"
            />
        </div>
        <div class="disc-resizer" @mousedown.prevent="startSidebarResize"></div>
    </div>

    <!-- MAIN CONTENT -->
    <div class="col column discovery-main">
        <!-- Top Action Toolbar -->
        <div class="row items-center justify-between no-wrap wl-gap-sm discovery-toolbar">
            <div class="row items-center wl-gap-sm">
                <q-icon name="mdi-compass-outline" size="22px" color="primary" />
                <div>
                    <div class="text-subtitle1 text-weight-bold wl-text-1">{{ t('discovery.title') }}</div>
                    <div class="text-caption wl-text-2">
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

            <!-- The four modes: in the toolbar, where their labels fit (the side panel was too narrow) -->
            <WlSegmented
                v-model="state.mode"
                inline
                class="disc-mode-toggle"
                data-test="disc-mode"
                :options="modes.map(m => ({ label: m.label, value: m.value, icon: m.icon }))"
                @update:model-value="onModeChange"
            />
            <div class="row items-center wl-gap-xs">
                <template v-if="state.mode === 'seeds' && state.results.length > 0">
                    <q-btn flat dense no-caps size="sm" color="wl-1" :label="t('discovery.selectTop20')" @click="selectTop20" />
                    <q-btn v-if="selectedPaths.length > 0" flat dense no-caps size="sm" color="wl-1" :label="t('discovery.clearSel')" @click="selectedPaths = []" />
                    <q-btn
                        v-if="selectedPaths.length > 0"
                        outline dense no-caps size="sm" color="primary" icon="mdi-playlist-plus"
                        :label="`${t('discovery.savePlaylist')} (${selectedPaths.length})`"
                        @click="savePathsAsPlaylist(selectedPaths)"
                    />
                    <q-btn v-if="selectedPaths.length > 0" flat dense no-caps size="sm" color="wl-1" icon="mdi-playlist-check" :label="t('discovery.addSelected')">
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
import { WlSegmented } from '../components/ui';
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { dragSidePanel } from '../scripts/dragWidth';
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
    selectTop20, savePathsAsPlaylist, runDiscoverySeeds, runJourney, loadGalaxyMap, runClusters,
} = ctx;

/** The scroll area's content is as wide as the panel, never wider (a long label would widen it) */
const FIT = { width: '100%', minWidth: '0', maxWidth: '100%' };

/** The four modes: the toolbar toggle, the panel's header and its main action */
const modes = computed(() => [
    {
        value: 'seeds', label: t('discovery.modeSeeds'), icon: 'mdi-sprout-outline',
        run: { label: t('discovery.runDiscover'), icon: 'mdi-compass-outline', loading: () => state.loading, disable: () => false, click: runDiscoverySeeds },
    },
    {
        value: 'journey', label: t('discovery.modeJourney'), icon: 'mdi-map-marker-path',
        run: { label: t('discovery.buildJourney'), icon: 'mdi-map-marker-path', loading: () => state.loading, disable: () => !state.startTrack, click: runJourney },
    },
    {
        value: 'galaxy', label: t('discovery.modeGalaxy'), icon: 'mdi-star-four-points-outline',
        run: { label: t('discovery.loadMap'), icon: 'mdi-creation', loading: () => state.mapLoading, disable: () => false, click: loadGalaxyMap },
    },
    {
        value: 'clusters', label: t('discovery.modeClusters'), icon: 'mdi-chart-bubble',
        run: { label: t('discovery.runClusters'), icon: 'mdi-shape-outline', loading: () => state.clustersLoading, disable: () => false, click: runClusters },
    },
]);
const current = computed(() => modes.value.find(m => m.value === state.mode) ?? modes.value[0]);
const onDiscoveryKeyDown = useDiscoveryKeys(ctx);

const SIDEBAR_KEY = 'waxlab_discovery_sidebar_w';
const discRootHeight = ref('calc(100vh - 210px)');
const sidebarWidth = ref<number>(loadSidebarWidth());
let layoutResizeObserver: ResizeObserver | null = null;

function loadSidebarWidth(): number {
    try {
        const v = Number(localStorage.getItem(SIDEBAR_KEY));
        if (v >= 200 && v <= 440) return v;
    } catch { /* storage unavailable */ }
    return 260;
}

function startSidebarResize(ev: MouseEvent) {
    dragSidePanel(ev, {
        min: 200, max: 440,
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
