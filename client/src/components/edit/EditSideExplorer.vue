<!-- Left panel, Explorer mode: browse folders, library and saved tracks; drag or double-click to add (Edit screen) -->
<template>
<div class='col column no-wrap edit-side-browser' style='min-height: 0; overflow: hidden;'>
    <!-- Nav bar -->
    <div class='edit-side-nav row items-center no-wrap q-px-xs q-py-xs' style='gap: var(--space-1); flex-shrink: 0;'>
        <q-btn flat dense round size='xs' icon='mdi-arrow-left' color='grey-4' :disable='editExpSpecialView === "none" && editExpTab.historyIndex <= 0' @click='editExpGoBack'>
            <q-tooltip>{{ t('exp.back') }}</q-tooltip>
        </q-btn>
        <q-btn flat dense round size='xs' icon='mdi-arrow-up' color='grey-4' :disable='editExpSpecialView !== "none" || !editExpTab.path || editExpTab.path === "/"' @click='$1t.explorer.goUp("left")'>
            <q-tooltip>{{ t('exp.up') }}</q-tooltip>
        </q-btn>
        <q-btn flat dense round size='xs' icon='mdi-home-outline' :color='!editExpTab.path && editExpSpecialView === "none" ? "primary" : "grey-4"' @click='editExpGoHome'>
            <q-tooltip>{{ t('exp.homePlaces') }}</q-tooltip>
        </q-btn>
        <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-4' :loading='editExpTab.loading || (editExpSpecialView === "library" && libraryState.loading)' @click='editExpRefresh'>
            <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
        </q-btn>
        <span class='col text-caption text-grey-3 ellipsis q-px-xs' style='min-width: 0; font-size: var(--fs-xs);'>
            {{ editExpHeaderLabel }}
            <q-tooltip v-if='editExpTab.path || editExpSpecialView !== "none"'>{{ editExpSpecialView !== "none" ? editExpHeaderLabel : editExpTab.path }}</q-tooltip>
        </span>
        <q-btn
            flat
            dense
            round
            size='xs'
            :icon='editExpAudioOnly ? "mdi-music-note" : "mdi-music-note-off"'
            :color='editExpAudioOnly ? "primary" : "grey-5"'
            @click='editExpAudioOnly = !editExpAudioOnly'
        >
            <q-tooltip>{{ t('exp.toggleAudioOnly') }}</q-tooltip>
        </q-btn>
    </div>

    <!-- Filter input -->
    <div v-if='editExpTab.path || editExpSpecialView !== "none"' class='q-px-xs q-pb-xs' style='flex-shrink: 0;'>
        <q-input
            v-model='editExpFilter'
            dense
            filled
            clearable
            :placeholder='t("exp.filterPlaceholder")'
            class='edit-side-filter'
        >
            <template #prepend><q-icon name='mdi-magnify' size='14px' color='grey-5' /></template>
        </q-input>
    </div>

    <!-- Home / Places -->
    <div v-if='!editExpTab.path && editExpSpecialView === "none"' class='col edit-tracks-scroll q-pa-xs'>
        <div class='column no-wrap' style='gap: var(--space-4);'>
            <div>
                <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.oneTagger') }}</div>
                <div class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenLibrary'>
                    <q-icon name='mdi-bookshelf' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('nav.library') }}</span>
                </div>
                <div class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpSpecialView = "saved"; editExpFilter = ""'>
                    <q-icon name='mdi-bookmark-music' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</span>
                </div>
                <div v-if='editStreamDownloadDir' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editStreamDownloadDir)'>
                    <q-icon name='mdi-folder-download' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloadStream') }}</span>
                </div>
                <div v-if='editEditsExportDir' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editEditsExportDir)'>
                    <q-icon name='mdi-content-cut' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.edits') }}</span>
                </div>
            </div>

            <div>
                <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.quickAccess') }}</div>
                <div v-if='editSystemDirs.music' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.music)'>
                    <q-icon name='mdi-folder-music' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.music') }}</span>
                </div>
                <div v-if='editSystemDirs.downloads' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.downloads)'>
                    <q-icon name='mdi-download' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloads') }}</span>
                </div>
                <div v-if='editSystemDirs.documents' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.documents)'>
                    <q-icon name='mdi-file-document-outline' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.documents') }}</span>
                </div>
                <div v-if='editSystemDirs.desktop' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(editSystemDirs.desktop)'>
                    <q-icon name='mdi-monitor' size='15px' color='primary' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.desktop') }}</span>
                </div>
            </div>

            <div v-if='explorerState.externalStorages.length > 0'>
                <div class='row items-center justify-between q-px-xs q-mb-xs'>
                    <span class='text-caption text-grey-6 text-uppercase' style='font-size: var(--fs-2xs);'>{{ t('explorer.externalStorage') }}</span>
                    <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-6' @click='$1t.send("externalStorages")' />
                </div>
                <div v-for='drv in explorerState.externalStorages' :key='drv.path' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(drv.path)'>
                    <q-icon name='mdi-harddisk' size='15px' :color='drv.readOnly ? "amber-5" : "primary"' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ drv.name }}</span>
                </div>
            </div>

            <div v-if='editExpFavorites.length > 0'>
                <div class='text-caption text-grey-6 text-uppercase q-px-xs q-mb-xs' style='font-size: var(--fs-2xs);'>{{ t('explorer.favorites') }}</div>
                <div v-for='fav in editExpFavorites' :key='fav' class='edit-side-item row items-center no-wrap clickable q-px-xs q-py-xs rounded-borders' @click='editExpOpenDir(fav)'>
                    <q-icon name='mdi-star' size='15px' color='amber' class='q-mr-xs' />
                    <span class='col text-caption text-grey-3 ellipsis'>{{ filenameOf(fav) }}</span>
                    <q-tooltip>{{ fav }}</q-tooltip>
                </div>
            </div>
        </div>
    </div>

    <!-- Library / Saved Tracks listing -->
    <div v-else-if='editExpSpecialView !== "none"' class='col relative-position overflow-hidden'>
        <div v-if='editExpSpecialView === "library" && libraryState.loading && editExpFilteredSpecialTracks.length === 0' class='row flex-center q-pa-lg'>
            <q-spinner color='primary' size='24px' />
        </div>
        <div v-else-if='editExpFilteredSpecialTracks.length === 0' class='q-pa-md text-center text-caption text-grey-6'>
            {{ t('exp.empty') }}
        </div>
        <q-virtual-scroll
            v-else
            class='full-height edit-tracks-scroll'
            :items='editExpFilteredSpecialTracks'
            :virtual-scroll-item-size='32'
            v-slot='{ item }'
        >
            <div
                :key='item.path'
                class='edit-side-item edit-side-draggable row items-center no-wrap q-px-xs'
                @mousedown.left='startExternalTrackDrag(item.path, item.label, $event)'
                @dblclick='addClipFromPath(activeTrackId, item.path)'
            >
                <q-btn
                    flat
                    dense
                    round
                    size='xs'
                    :icon='$1t.player.value.path === item.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                    :color='$1t.player.value.path === item.path ? "primary" : "grey-5"'
                    style='flex-shrink: 0;'
                    @click.stop='togglePreviewTrack(item.path)'
                />
                <span class='col text-caption text-grey-3 ellipsis q-ml-xs' style='min-width: 0;'>
                    {{ item.label }}
                    <q-tooltip>{{ item.path }} · {{ t('edit.dragToTimeline') }}</q-tooltip>
                </span>
                <q-btn
                    flat
                    dense
                    round
                    size='xs'
                    icon='mdi-plus'
                    color='primary'
                    class='edit-side-add-btn'
                    @click.stop='addClipFromPath(activeTrackId, item.path)'
                >
                    <q-tooltip>{{ t('edit.addToTrack') }}</q-tooltip>
                </q-btn>
            </div>
        </q-virtual-scroll>
    </div>

    <!-- Directory listing -->
    <div v-else class='col relative-position overflow-hidden'>
        <div v-if='editExpTab.loading && editExpEntries.length === 0' class='row flex-center q-pa-lg'>
            <q-spinner color='primary' size='24px' />
        </div>
        <div v-else-if='editExpEntries.length === 0' class='q-pa-md text-center text-caption text-grey-6'>
            {{ t('exp.empty') }}
        </div>
        <q-virtual-scroll
            v-else
            class='full-height edit-tracks-scroll'
            :items='editExpEntries'
            :virtual-scroll-item-size='30'
            v-slot='{ item }'
        >
            <div
                :key='item.path'
                class='edit-side-item row items-center no-wrap q-px-xs clickable'
                :class='{ "edit-side-draggable": item.isAudio }'
                @mousedown.left='item.isAudio && startExternalTrackDrag(item.path, item.filename, $event)'
                @click='item.dir && editExpOpenDir(item.path)'
                @dblclick='item.isAudio && addClipFromPath(activeTrackId, item.path)'
            >
                <q-icon
                    v-if='item.dir'
                    name='mdi-folder'
                    color='primary'
                    size='15px'
                    class='q-mx-xs'
                    style='flex-shrink: 0;'
                />
                <q-btn
                    v-else-if='item.isAudio'
                    flat
                    dense
                    round
                    size='xs'
                    :icon='$1t.player.value.path === item.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                    :color='$1t.player.value.path === item.path ? "primary" : "grey-5"'
                    style='flex-shrink: 0;'
                    @click.stop='togglePreviewTrack(item.path)'
                />
                <q-icon
                    v-else
                    name='mdi-file-outline'
                    color='grey-6'
                    size='14px'
                    class='q-mx-xs'
                    style='flex-shrink: 0;'
                />
                <span
                    class='col text-caption ellipsis q-ml-xs'
                    :class='item.dir ? "text-grey-2 text-weight-medium" : (item.isAudio ? "text-grey-3" : "text-grey-6")'
                    style='min-width: 0;'
                >
                    {{ item.filename }}
                    <q-tooltip>{{ item.filename }}{{ item.isAudio ? ` · ${t('edit.dragToTimeline')}` : '' }}</q-tooltip>
                </span>
                <q-btn
                    v-if='item.isAudio'
                    flat
                    dense
                    round
                    size='xs'
                    icon='mdi-plus'
                    color='primary'
                    class='edit-side-add-btn'
                    @click.stop='addClipFromPath(activeTrackId, item.path)'
                >
                    <q-tooltip>{{ t('edit.addToTrack') }}</q-tooltip>
                </q-btn>
            </div>
        </q-virtual-scroll>
    </div>
</div>
</template>

<script lang='ts' setup>
import { libraryState } from '../../scripts/library';
import { explorerState } from '../../scripts/explorer';
import { useEditor } from './context';

const {
    $1t, t, activeTrackId, addClipFromPath, filenameOf, togglePreviewTrack, editExpTab,
    editSystemDirs, editStreamDownloadDir, editEditsExportDir, editExpFavorites, editExpAudioOnly,
    editExpFilter, editExpSpecialView, editExpHeaderLabel, editExpFilteredSpecialTracks, editExpEntries,
    editExpOpenLibrary, editExpOpenDir, editExpGoBack, editExpGoHome, editExpRefresh,
    startExternalTrackDrag,
} = useEditor();
</script>

<style scoped src='../../views/Edit.css'></style>
