<!-- Selected-track actions, the batch tools menu and, for a loaded playlist, harmony and
     similarity (Tag screen) -->
<template>
<div class='row items-center justify-start wrap q-mx-md q-mb-xs qt-fixed-section' style='gap: var(--space-3);'>
    <!-- Selected track actions (left, icon-only with tooltips) -->
    <div class='qt-batch-bar row items-center no-wrap q-px-xs q-py-xs' style='gap: var(--space-1);'>
        <q-btn dense flat round size='sm' color='wl-1' icon='mdi-pencil' :disable='!selectedTrackPath' @click='selectedTrackPath && onEditTags(selectedTrackPath)'>
            <q-tooltip>{{ t('qt.ctx.editTags') }}</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='sm' color='wl-1' icon='mdi-content-cut' :disable='!selectedTrackPath || !$1t.editProjectId.value' @click='selectedTrackPath && openInEdit(selectedTrackPath)'>
            <q-tooltip>{{ !$1t.editProjectId.value ? t('qt.openEditFirst') : t('qt.ctx.openEdit') }}</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='sm' color='wl-1' icon='mdi-waveform' :disable='!selectedTrackPath' @click='selectedTrackPath && onSpectrogram(selectedTrackPath)'>
            <q-tooltip>{{ t('qt.ctx.spectrogram') }}</q-tooltip>
        </q-btn>
        <q-btn dense flat round size='sm' color='primary' icon='mdi-creation' :disable='!selectedTrackPath' @click='selectedTrackPath && openSimilarDialog(selectedTrackPath)'>
            <q-tooltip>{{ t('qt.ctx.showSimilar') }}</q-tooltip>
        </q-btn>
    </div>

    <!-- Batch Tools (right) -->
    <div class='qt-batch-bar row items-center wrap q-px-sm q-py-xs' style='gap: var(--space-2);'>
        <div class='row items-center no-wrap text-caption wl-text-1 text-weight-bold' style='font-size: var(--fs-xs);'>
            <q-icon name='mdi-layers-triple-outline' size='14px' class='q-mr-xs' />
            <span>({{ toolsTargetPaths.length }})</span>
        </div>
        <q-checkbox dense size='xs' v-model='toolsBatch' :label='t("qt.batch")' color='primary' class='text-caption wl-text-1' style='font-size: var(--fs-xs);' />
        <q-separator vertical dark class='q-mx-xs' />
        <q-btn
            dense
            outline
            no-caps
            size='sm'
            color='wl-1'
            icon='mdi-toolbox-outline'
            icon-right='mdi-menu-down'
            class='q-px-xs'
            :disable='toolsTargetPaths.length === 0 || $1t.lock.value.locked'
        >
            <q-tooltip>{{ t('qt.batchActions') }} ({{ toolsTargetPaths.length }})</q-tooltip>
            <q-menu anchor='bottom left' self='top left' class='wl-bg-1'>
                <q-list class='wl-menu-md' dense>
                    <q-item v-for='tool in batchTools' :key='tool.label' clickable v-close-popup @click='tool.run'>
                        <q-item-section class='wl-icon-slot' avatar>
                            <q-icon :name='tool.icon' size='xs' />
                        </q-item-section>
                        <q-item-section>
                            <q-item-label>{{ tool.label }}</q-item-label>
                            <q-item-label caption class='wl-text-2'>{{ tool.desc }}</q-item-label>
                        </q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
        </q-btn>
        <q-btn
            dense
            outline
            no-caps
            size='sm'
            color='primary'
            icon='mdi-playlist-plus'
            class='q-px-xs text-weight-bold'
            style='font-size: var(--fs-xs);'
            :label='t("playlists.addToPlaylist")'
            :disable='toolsTargetPaths.length === 0 || $1t.lock.value.locked'
        >
            <q-tooltip>{{ t('playlists.addToPlaylist') }} ({{ toolsTargetPaths.length }})</q-tooltip>
            <PlaylistAddMenu anchor="bottom left" self="top left" :close-depth="1" @select='(pid) => $1t.playlists.addTracks(pid, toolsTargetPaths)' />
        </q-btn>
    </div>

    <!-- A loaded playlist: harmony and similarity with the playing track, as on the Playlists
         screen, in a block of their own -->
    <div v-if='isPlaylistLoaded' class='qt-batch-bar row items-center no-wrap q-px-sm q-py-xs' data-test='qt-match-block'>
        <MatchHighlightControls :hl='matches.hl' :match-count='matches.matchCount.value' />
    </div>
</div>
</template>

<script lang='ts' setup>
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import MatchHighlightControls from '../playlists/MatchHighlightControls.vue';
import { useQuickTagView } from './context';

const {
    $1t, t, onSpectrogram, toolsBatch, batchTools, selectedTrackPath, toolsTargetPaths, openInEdit,
    openSimilarDialog, onEditTags, isPlaylistLoaded, matches,
} = useQuickTagView();
</script>
