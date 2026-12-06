<!-- Discovery results, "clusters" mode -->
<template>
<q-scroll-area class="col">
    <div v-if="state.clustersLoading" class="row flex-center q-pa-xl">
        <q-circular-progress indeterminate color="primary" size="42px" />
    </div>
    <div v-else-if="state.clusters.length === 0" class="column flex-center text-grey-6 q-pa-xl">
        <q-icon name="mdi-shape-outline" size="56px" class="q-mb-sm text-grey-7" />
        <div class="text-body1 text-center wl-empty-text">{{ t('discovery.clustersEmpty') }}</div>
    </div>
    <div v-else class="disc-results-list">
        <!-- Cluster Island Cards -->
        <div class="row wl-gap-sm q-mb-md">
            <div
                v-for="cl in state.clusters"
                :key="'cl-' + cl.clusterId"
                class="cluster-card q-pa-sm rounded-borders cursor-pointer"
                :class="{ 'cluster-card-active': state.selectedClusterId === cl.clusterId }"
                @click="state.selectedClusterId = cl.clusterId"
            >
                <div class="row items-center justify-between no-wrap q-mb-xs">
                    <span class="text-caption text-weight-bold text-primary">Cluster {{ cl.clusterId }}</span>
                    <q-badge color="dark" text-color="grey-3" class="monospace">{{ cl.trackCount }}</q-badge>
                </div>
                <div class="text-body2 text-grey-2 text-weight-medium ellipsis">{{ clusterName(cl) }}</div>
                <div class="row items-center justify-between q-mt-xs text-caption text-grey-5">
                    <span>
                        <span v-if="cl.avgEnergy != null">E{{ Math.round(cl.avgEnergy * 100) }}</span>
                        <span v-if="cl.topKeys.length"> • {{ cl.topKeys.join(', ') }}</span>
                    </span>
                    <q-btn
                        flat dense no-caps size="xs" color="primary" icon="mdi-playlist-plus"
                        @click.stop="saveClusterAsPlaylist(cl)"
                    >
                        <q-tooltip>{{ t('discovery.saveClusterPlaylist') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>
        </div>

        <!-- Selected Cluster Tracks -->
        <template v-if="selectedCluster">
            <div class="row items-center justify-between q-mb-xs">
                <div class="text-subtitle2 text-grey-2">
                    Cluster {{ selectedCluster.clusterId }}: {{ clusterName(selectedCluster) }} ({{ selectedCluster.trackCount }})
                </div>
                <q-btn
                    outline dense no-caps size="sm" color="primary" icon="mdi-playlist-plus"
                    :label="t('discovery.saveClusterPlaylist')"
                    @click="saveClusterAsPlaylist(selectedCluster)"
                />
            </div>
            <div class="wl-stack-xs">
                <div
                    v-for="(item, idx) in selectedCluster.tracks"
                    :key="'ct-' + item.trackId"
                    :data-disc-idx="idx"
                    class="disc-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                    :class="{
                        'disc-row-playing': $1t.player.value.path === item.path,
                        'disc-row-focused': focusedIndex === idx
                    }"
                    @click="focusedIndex = idx"
                >
                    <q-btn
                        flat round dense size="sm"
                        :icon="$1t.player.value.path === item.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                        :color="$1t.player.value.path === item.path ? 'primary' : 'grey-4'"
                        @click.stop="togglePlay(item.path)"
                    />
                    <span class="text-caption text-grey-6 monospace q-mx-xs" style='width: var(--space-6);'>{{ idx + 1 }}</span>
                    <div class="col q-mr-sm" style="min-width: 0;">
                        <div class="text-body2 text-grey-2 ellipsis">{{ item.title || item.filename }}</div>
                        <div class="text-caption text-grey-5 ellipsis">{{ item.artist || '—' }} <span v-if="item.genre">• {{ item.genre }}</span></div>
                    </div>
                    <div class="text-right q-mr-md monospace dcr-score">
                        <div class="text-caption text-amber-4">{{ item.bpm ? Math.round(item.bpm) : '—' }} BPM</div>
                        <div class="text-caption text-pink-4">{{ item.key || '—' }}</div>
                    </div>
                    <q-badge color="dark" text-color="primary" class="monospace q-mr-sm">{{ Math.round(item.sonicSimilarity) }}%</q-badge>
                    <q-btn flat dense round size="sm" icon="mdi-plus-circle-outline" color="positive" @click.stop="addResultAsSeed(item)">
                        <q-tooltip>{{ t('discovery.addPos') }}</q-tooltip>
                    </q-btn>
                    <q-btn flat dense round size="sm" icon="mdi-playlist-plus" color="grey-4" @click.stop>
                        <PlaylistAddMenu anchor="bottom right" self="top right" @select="(pid) => $1t.playlists.addTracks(pid, [item.path])" />
                    </q-btn>
                </div>
            </div>
        </template>
    </div>
</q-scroll-area>
</template>

<script lang="ts" setup>
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import { useDiscovery } from './context';

const { state, $1t, t, addResultAsSeed, selectedCluster, clusterName, saveClusterAsPlaylist, togglePlay, focusedIndex } = useDiscovery();
</script>

<style scoped>
/* The score column: fits "100.0%" in monospace */
.dcr-score { width: 76px; }
</style>
