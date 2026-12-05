<!-- Left panel, Playlists mode: playlist tree and its tracks; drag or double-click to add (Edit screen) -->
<template>
<div class='col column no-wrap edit-side-browser' style='min-height: 0; overflow: hidden;'>
    <!-- Collapsible Playlist Tree Header -->
    <div
        class='edit-side-nav row items-center justify-between no-wrap q-px-xs q-py-xs clickable'
        style='flex-shrink: 0;'
        @click='editPlTreeCollapsed = !editPlTreeCollapsed'
    >
        <div class='row items-center no-wrap col' style='min-width: 0;'>
            <q-icon :name='editPlTreeCollapsed ? "mdi-chevron-right" : "mdi-chevron-down"' size='15px' color='grey-5' class='q-mr-xs' />
            <span class='text-caption text-grey-3 text-weight-medium ellipsis'>
                {{ editPlSelectedNode && editPlSelectedNode.kind !== 'folder' ? editPlSelectedNode.name : t('playlists.title') }}
            </span>
        </div>
        <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-5' @click.stop='$1t.playlists.loadTree()'>
            <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
        </q-btn>
    </div>

    <!-- Playlist Tree -->
    <div v-if='!editPlTreeCollapsed' class='edit-side-pl-tree edit-tracks-scroll q-px-xs q-py-xs'>
        <div v-if='playlistState.loadingTree && editPlFlatTree.length === 0' class='row flex-center q-pa-sm'>
            <q-spinner color='primary' size='18px' />
        </div>
        <div v-else-if='editPlFlatTree.length === 0' class='text-caption text-grey-6 q-pa-sm text-center'>
            {{ t('playlists.emptyTree') }}
        </div>
        <div
            v-for='item in editPlFlatTree'
            :key='item.node.nodeId'
            class='edit-side-item row items-center no-wrap clickable rounded-borders q-pr-xs'
            :class='{ "edit-side-item-active": playlistState.selectedNodeId === item.node.nodeId }'
            :style='{ paddingLeft: `${4 + item.depth * 12}px` }'
            @click='onSelectEditPlaylistNode(item.node)'
        >
            <q-icon
                v-if='item.node.kind === "folder"'
                :name='editPlExpandedFolders[item.node.nodeId] !== false ? "mdi-chevron-down" : "mdi-chevron-right"'
                size='14px'
                color='grey-5'
                class='q-mr-xs'
            />
            <q-icon
                :name='item.node.kind === "folder" ? "mdi-folder-open" : (item.node.kind === "smart" ? "mdi-auto-fix" : "mdi-playlist-music")'
                size='14px'
                :style='item.node.color ? { color: item.node.color } : {}'
                :color='item.node.color ? undefined : (item.node.kind === "smart" ? "amber-5" : item.node.kind === "folder" ? "grey-4" : "primary")'
                class='q-mr-xs'
                style='flex-shrink: 0;'
            />
            <span class='col text-caption text-grey-3 ellipsis' style='min-width: 0;'>{{ item.node.name }}</span>
            <span v-if='item.node.kind === "playlist" && item.node.itemCount != null' class='text-caption text-grey-6 monospace q-ml-xs' style='font-size: var(--fs-2xs);'>
                {{ item.node.itemCount }}
            </span>
        </div>
    </div>

    <!-- Selected Playlist Tracks -->
    <div class='col column no-wrap' style='min-height: 0; border-top: 1px solid rgba(255,255,255,0.08);'>
        <template v-if='!editPlSelectedNode || editPlSelectedNode.kind === "folder"'>
            <div class='col column flex-center q-pa-md text-center text-caption text-grey-6'>
                <q-icon name='mdi-playlist-music-outline' size='28px' color='grey-7' class='q-mb-xs' />
                <span>{{ t('edit.selectPlaylistHint') }}</span>
            </div>
        </template>
        <template v-else>
            <div class='q-pa-xs' style='flex-shrink: 0;'>
                <q-input
                    v-model='editPlFilter'
                    dense
                    filled
                    clearable
                    :placeholder='t("playlists.filterPlaceholder")'
                    class='edit-side-filter'
                >
                    <template #prepend><q-icon name='mdi-magnify' size='14px' color='grey-5' /></template>
                </q-input>
            </div>
            <div class='col relative-position overflow-hidden'>
                <div v-if='playlistState.loadingTracks' class='row flex-center q-pa-lg'>
                    <q-spinner color='primary' size='24px' />
                </div>
                <div v-else-if='editPlFilteredTracks.length === 0' class='q-pa-md text-center text-caption text-grey-6'>
                    {{ t('playlists.noTracks') }}
                </div>
                <q-virtual-scroll
                    v-else
                    class='full-height edit-tracks-scroll'
                    :items='editPlFilteredTracks'
                    :virtual-scroll-item-size='38'
                    v-slot='{ item: track }'
                >
                    <div
                        :key='track.itemId'
                        class='edit-side-pl-track row items-center no-wrap q-px-xs'
                        :class='{ "edit-side-draggable": track.available, "edit-side-track-missing": !track.available }'
                        @mousedown.left='track.available && startExternalTrackDrag(track.path, track.title || track.filename, $event)'
                        @dblclick='track.available && addClipFromPath(activeTrackId, track.path)'
                    >
                        <q-btn
                            flat
                            dense
                            round
                            size='xs'
                            :icon='$1t.player.value.path === track.path && $1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                            :color='$1t.player.value.path === track.path ? "primary" : "grey-5"'
                            :disable='!track.available'
                            style='flex-shrink: 0;'
                            @click.stop='track.available && togglePreviewTrack(track.path)'
                        />
                        <div class='col column no-wrap q-ml-xs' style='min-width: 0;'>
                            <span class='text-caption text-grey-2 ellipsis' style='line-height: 15px;'>
                                {{ track.title || track.filename }}
                            </span>
                            <span class='text-caption text-grey-5 ellipsis' style='font-size: var(--fs-2xs); line-height: 13px;'>
                                {{ [track.artist, track.bpm ? `${Math.round(track.bpm)} BPM` : '', track.key || ''].filter(Boolean).join(' · ') || track.filename }}
                            </span>
                            <q-tooltip>
                                {{ track.title || track.filename }}{{ track.artist ? ` — ${track.artist}` : '' }}
                                · {{ track.available ? t('edit.dragToTimeline') : t('playlists.missingFile') }}
                            </q-tooltip>
                        </div>
                        <q-btn
                            flat
                            dense
                            round
                            size='xs'
                            icon='mdi-plus'
                            color='primary'
                            :disable='!track.available'
                            class='edit-side-add-btn'
                            @click.stop='track.available && addClipFromPath(activeTrackId, track.path)'
                        >
                            <q-tooltip>{{ t('edit.addToTrack') }}</q-tooltip>
                        </q-btn>
                    </div>
                </q-virtual-scroll>
            </div>
        </template>
    </div>
</div>
</template>

<script lang='ts' setup>
import { playlistState } from '../../scripts/playlists';
import { useEditor } from './context';

const {
    $1t, t, activeTrackId, addClipFromPath, togglePreviewTrack, editPlTreeCollapsed,
    editPlExpandedFolders, editPlFilter, editPlFlatTree, editPlSelectedNode, editPlFilteredTracks,
    onSelectEditPlaylistNode, startExternalTrackDrag,
} = useEditor();
</script>

<style scoped src='../../views/Edit.css'></style>
