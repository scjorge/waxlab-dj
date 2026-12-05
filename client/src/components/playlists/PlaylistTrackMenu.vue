<!-- Playlists: right-click menu of a track row -->
<template>
<q-menu context-menu>
    <q-list v-if="selectedNode" dense style="min-width: 220px;">
        <!-- 1. Play -->
        <q-item v-if="selectedItemIds.length <= 1" clickable v-close-popup :disable="!track.available" @click="playTrack(track)">
            <q-item-section avatar style="min-width: 28px;"><q-icon :name="$1t.player.value.path === track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'" size="xs" /></q-item-section>
            <q-item-section>{{ $1t.player.value.path === track.path && $1t.player.value.playing ? t('player.pause') : t('player.play') }}</q-item-section>
        </q-item>

        <!-- 2. Ferramentas -->
        <q-item clickable :disable="!track.available">
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-layers-triple-outline" size="xs" /></q-item-section>
            <q-item-section>{{ t('qt.batchActions') }}</q-item-section>
            <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
            <q-menu anchor="top end" self="top start">
                <q-list dense style="min-width: 170px;">
                    <q-item clickable v-close-popup="2" @click="runToolFromPlaylist('manual-tag', track)">
                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-tag-multiple" size="xs" /></q-item-section>
                        <q-item-section>Auto Tag</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup="2" @click="runToolFromPlaylist('auto-rename', track)">
                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-file-edit-outline" size="xs" /></q-item-section>
                        <q-item-section>Auto Rename</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup="2" @click="runToolFromPlaylist('loudness', track)">
                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-volume-high" size="xs" /></q-item-section>
                        <q-item-section>Loudness</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup="2" @click="runToolFromPlaylist('convert', track)">
                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-swap-horizontal" size="xs" /></q-item-section>
                        <q-item-section>{{ t('nav.converter') }}</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup="2" @click="runToolFromPlaylist('analyzer', track)">
                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-sine-wave" size="xs" /></q-item-section>
                        <q-item-section>{{ t('nav.analyzer') }}</q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup="2" @click="runToolFromPlaylist('repair', track)">
                        <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-auto-fix" size="xs" /></q-item-section>
                        <q-item-section>{{ t('nav.repair') }}</q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
        </q-item>

        <!-- 3. Ver espectrograma -->
        <q-item
            v-if="selectedItemIds.length <= 1"
            clickable v-close-popup
            :disable="!track.available"
            @click="openSpectrogram(track.path)"
        >
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-waveform" size="xs" /></q-item-section>
            <q-item-section>{{ t('qt.ctx.spectrogram') }}</q-item-section>
        </q-item>

        <!-- 4. Abrir no Edit -->
        <q-item
            v-if="selectedItemIds.length <= 1"
            clickable v-close-popup
            :disable="!track.available || !$1t.editProjectId.value"
            @click="sendToEdit(track)"
        >
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-content-cut" size="xs" /></q-item-section>
            <q-item-section>{{ t('qt.ctx.openEdit') }}</q-item-section>
            <q-tooltip v-if="!$1t.editProjectId.value">{{ t('playlists.openEditProjectFirst') }}</q-tooltip>
        </q-item>

        <q-separator />

        <!-- 5. Adicionar à playlist -->
        <q-item clickable>
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-playlist-plus" size="xs" color="primary" /></q-item-section>
            <q-item-section>{{ t('playlists.addToPlaylist') }}</q-item-section>
            <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
            <PlaylistAddMenu @select="(pid) => addSelectedToPlaylist(pid)" />
        </q-item>

        <!-- 6. Mover para playlist -->
        <q-item v-if="selectedNode.kind === 'playlist'" clickable>
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-playlist-edit" size="xs" /></q-item-section>
            <q-item-section>{{ t('playlists.moveToPlaylist') }}</q-item-section>
            <q-item-section side><q-icon name="mdi-chevron-right" size="xs" /></q-item-section>
            <PlaylistAddMenu @select="(pid) => moveSelectedToPlaylist(pid)" />
        </q-item>

        <!-- 7. Duplicar na playlist -->
        <q-item v-if="selectedNode.kind === 'playlist'" clickable v-close-popup @click="duplicateSelectedItems">
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-content-duplicate" size="xs" /></q-item-section>
            <q-item-section>{{ t('playlists.duplicateTrack') }} (D)</q-item-section>
        </q-item>

        <q-separator />

        <!-- 8. Mostrar similares -->
        <q-item
            v-if="selectedItemIds.length <= 1"
            clickable v-close-popup
            :disable="!track.available"
            @click="openSimilar(track.path)"
        >
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-creation" color="primary" size="xs" /></q-item-section>
            <q-item-section>{{ t('similarity.findSimilar') }}</q-item-section>
        </q-item>

        <!-- 9. Enviar para Discovery -->
        <q-item
            clickable v-close-popup
            :disable="!track.available"
            @click="sendPlaylistTracksToDiscovery(track)"
        >
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-compass-outline" color="primary" size="xs" /></q-item-section>
            <q-item-section>{{ t('discovery.sendToDiscovery') }}<span v-if="selectedItemIds.length > 1"> ({{ selectedItemIds.length }})</span></q-item-section>
        </q-item>

        <!-- 10. Jornada A -->
        <q-item
            v-if="selectedItemIds.length <= 1"
            clickable v-close-popup
            :disable="!track.available"
            @click="sendPlaylistTrackToJourney(track, 'start')"
        >
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-map-marker-path" color="teal-3" size="xs" /></q-item-section>
            <q-item-section>{{ t('discovery.sendJourneyStart') }}</q-item-section>
        </q-item>

        <!-- 11. Jornada B -->
        <q-item
            v-if="selectedItemIds.length <= 1"
            clickable v-close-popup
            :disable="!track.available"
            @click="sendPlaylistTrackToJourney(track, 'end')"
        >
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-flag-checkered" color="amber-5" size="xs" /></q-item-section>
            <q-item-section>{{ t('discovery.sendJourneyEnd') }}</q-item-section>
        </q-item>

        <q-separator />

        <!-- 12. Abrir local do arquivo -->
        <q-item
            v-if="selectedItemIds.length <= 1"
            clickable v-close-popup
            :disable="!track.available"
            @click="revealTrackInExplorer(track)"
        >
            <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-folder-open-outline" size="xs" /></q-item-section>
            <q-item-section>{{ t('qt.ctx.reveal') }}</q-item-section>
        </q-item>

        <!-- 13. Remover da playlist -->
        <template v-if="selectedNode.kind === 'playlist'">
            <q-separator />
            <q-item clickable v-close-popup class="text-negative" @click="removeSelectedItems">
                <q-item-section avatar style="min-width: 28px;"><q-icon name="mdi-delete-outline" size="xs" color="negative" /></q-item-section>
                <q-item-section>{{ t('playlists.removeSelected') }}<span v-if="selectedItemIds.length > 1"> ({{ selectedItemIds.length }})</span></q-item-section>
            </q-item>
        </template>
    </q-list>
</q-menu>
</template>

<script lang="ts" setup>
import type { PlaylistTrackItem } from '../../scripts/playlists';
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import { usePlaylistsView } from './context';

defineProps<{ track: PlaylistTrackItem }>();
const { $1t, t, selectedNode, selectedItemIds, addSelectedToPlaylist, moveSelectedToPlaylist, removeSelectedItems, duplicateSelectedItems, sendToEdit, revealTrackInExplorer, openSpectrogram, openSimilar, runToolFromPlaylist, sendPlaylistTracksToDiscovery, sendPlaylistTrackToJourney, playTrack } = usePlaylistsView();
</script>
