<!-- Playlists: right-click menu of a track row -->
<template>
<q-menu context-menu>
    <q-list v-if="selectedNode" dense style="min-width: 220px;">
        <!-- 1. Play -->
        <PlaylistMenuItem
            v-if="selectedItemIds.length <= 1"
            :disable="!track.available"
            :icon="isPlaying ? 'mdi-pause' : 'mdi-play'"
            :label="isPlaying ? t('player.pause') : t('player.play')"
            @click="playTrack(track)"
        />

        <!-- 2. Ferramentas -->
        <PlaylistMenuItem :close="0" :disable="!track.available" icon="mdi-layers-triple-outline" :label="t('qt.batchActions')">
            <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
            <q-menu anchor="top end" self="top start">
                <q-list dense style="min-width: 170px;">
                    <PlaylistMenuItem v-for="tool in TOOLS" :key="tool.tool" :close="2" :icon="tool.icon" :label="tool.label()" @click="runToolFromPlaylist(tool.tool, track)" />
                </q-list>
            </q-menu>
        </PlaylistMenuItem>

        <!-- 3. Ver espectrograma -->
        <PlaylistMenuItem v-if="selectedItemIds.length <= 1" :disable="!track.available" icon="mdi-waveform" :label="t('qt.ctx.spectrogram')" @click="openSpectrogram(track.path)" />

        <!-- 4. Abrir no Edit -->
        <PlaylistMenuItem
            v-if="selectedItemIds.length <= 1"
            :disable="!track.available || !$1t.editProjectId.value"
            icon="mdi-content-cut"
            :label="t('qt.ctx.openEdit')"
            @click="sendToEdit(track)"
        >
            <q-tooltip v-if="!$1t.editProjectId.value">{{ t('playlists.openEditProjectFirst') }}</q-tooltip>
        </PlaylistMenuItem>

        <q-separator />

        <!-- 5. Adicionar à playlist -->
        <PlaylistMenuItem :close="0" icon="mdi-playlist-plus" icon-color="primary" :label="t('playlists.addToPlaylist')">
            <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
            <PlaylistAddMenu @select="(pid) => addSelectedToPlaylist(pid)" />
        </PlaylistMenuItem>

        <!-- 6. Mover para playlist -->
        <PlaylistMenuItem v-if="selectedNode.kind === 'playlist'" :close="0" icon="mdi-playlist-edit" :label="t('playlists.moveToPlaylist')">
            <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
            <PlaylistAddMenu @select="(pid) => moveSelectedToPlaylist(pid)" />
        </PlaylistMenuItem>

        <!-- 7. Duplicar na playlist -->
        <PlaylistMenuItem v-if="selectedNode.kind === 'playlist'" icon="mdi-content-duplicate" :label="`${t('playlists.duplicateTrack')} (D)`" @click="duplicateSelectedItems" />

        <q-separator />

        <!-- 8. Mostrar similares -->
        <PlaylistMenuItem v-if="selectedItemIds.length <= 1" :disable="!track.available" icon="mdi-creation" icon-color="primary" :label="t('similarity.findSimilar')" @click="openSimilar(track.path)" />

        <!-- 9. Enviar para Discovery -->
        <PlaylistMenuItem :disable="!track.available" icon="mdi-compass-outline" icon-color="primary" @click="sendPlaylistTracksToDiscovery(track)">
            <template #label>{{ t('discovery.sendToDiscovery') }}<span v-if="selectedItemIds.length > 1"> ({{ selectedItemIds.length }})</span></template>
        </PlaylistMenuItem>

        <!-- 10. Jornada A -->
        <PlaylistMenuItem v-if="selectedItemIds.length <= 1" :disable="!track.available" icon="mdi-map-marker-path" icon-color="teal-3" :label="t('discovery.sendJourneyStart')" @click="sendPlaylistTrackToJourney(track, 'start')" />

        <!-- 11. Jornada B -->
        <PlaylistMenuItem v-if="selectedItemIds.length <= 1" :disable="!track.available" icon="mdi-flag-checkered" icon-color="amber-5" :label="t('discovery.sendJourneyEnd')" @click="sendPlaylistTrackToJourney(track, 'end')" />

        <q-separator />

        <!-- 12. Abrir local do arquivo -->
        <PlaylistMenuItem v-if="selectedItemIds.length <= 1" :disable="!track.available" icon="mdi-folder-open-outline" :label="t('qt.ctx.reveal')" @click="revealTrackInExplorer(track)" />

        <!-- 13. Remover da playlist -->
        <template v-if="selectedNode.kind === 'playlist'">
            <q-separator />
            <PlaylistMenuItem class="text-negative" icon="mdi-delete-outline" icon-color="negative" @click="removeSelectedItems">
                <template #label>{{ t('playlists.removeSelected') }}<span v-if="selectedItemIds.length > 1"> ({{ selectedItemIds.length }})</span></template>
            </PlaylistMenuItem>
        </template>
    </q-list>
</q-menu>
</template>

<script lang="ts" setup>
import type { PlaylistTrackItem } from '../../scripts/playlists';
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import PlaylistMenuItem from './PlaylistMenuItem.vue';
import { computed } from 'vue';
import { usePlaylistsView, type PlaylistTool } from './context';

const props = defineProps<{ track: PlaylistTrackItem }>();
const { $1t, t, selectedNode, selectedItemIds, addSelectedToPlaylist, moveSelectedToPlaylist, removeSelectedItems, duplicateSelectedItems, sendToEdit, revealTrackInExplorer, openSpectrogram, openSimilar, runToolFromPlaylist, sendPlaylistTracksToDiscovery, sendPlaylistTrackToJourney, playTrack } = usePlaylistsView();

const isPlaying = computed(() => $1t.player.value.path === props.track.path && $1t.player.value.playing);

/** The Tools submenu, in order */
const TOOLS: { tool: PlaylistTool, icon: string, label: () => string }[] = [
    { tool: 'manual-tag', icon: 'mdi-tag-multiple', label: () => 'Auto Tag' },
    { tool: 'auto-rename', icon: 'mdi-file-edit-outline', label: () => 'Auto Rename' },
    { tool: 'loudness', icon: 'mdi-volume-high', label: () => 'Loudness' },
    { tool: 'convert', icon: 'mdi-swap-horizontal', label: () => t('nav.converter') },
    { tool: 'analyzer', icon: 'mdi-sine-wave', label: () => t('nav.analyzer') },
    { tool: 'repair', icon: 'mdi-auto-fix', label: () => t('nav.repair') },
];
</script>
