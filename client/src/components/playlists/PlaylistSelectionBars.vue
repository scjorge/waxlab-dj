<!-- Playlists: reorder-mode banner and the bar of actions on a multiple selection -->
<template>
<div v-if="selectedNode">
    <div
        v-if="selectedNode.kind !== 'folder' && reorderMode.active"
        class="row items-center justify-start wrap q-px-sm q-py-xs pl-reorder-bar"
        style="gap: var(--space-4);"
    >
        <div class="row items-center q-gutter-xs">
            <q-icon name="mdi-swap-vertical" size="xs" color="amber-5" />
            <span class="text-caption text-weight-medium text-amber-2">
                {{ t('playlists.reorderBanner') }}
            </span>
        </div>
        <div class="row items-center q-gutter-xs">
            <q-btn
                dense unelevated no-caps size="xs"
                color="amber-5" text-color="black"
                icon="mdi-check"
                :label="t('playlists.confirmOrder')"
                @click="commitReorderMode"
            />
            <q-btn
                dense flat no-caps size="xs"
                color="grey-4"
                icon="mdi-close"
                :label="t('common.cancel')"
                @click="cancelReorderMode"
            />
        </div>
    </div>

    <!-- Batch Selection Bar -->
    <div
        v-if="selectedNode.kind !== 'folder' && selectedItemIds.length > 1 && !reorderMode.active"
        class="row items-center justify-start wrap q-px-sm q-py-xs pl-batch-bar"
        style="gap: var(--space-4);"
    >
        <div class="row items-center q-gutter-xs">
            <q-icon name="mdi-checkbox-multiple-marked-outline" size="xs" color="primary" />
            <span class="text-caption text-weight-medium text-white">
                {{ t('playlists.selectedCount', { count: selectedItemIds.length }) }}
            </span>
        </div>
        <div class="row items-center wrap" style="gap: var(--space-2);">
            <q-btn flat dense no-caps size="sm" icon="mdi-playlist-plus" color="primary" :label="t('playlists.addToPlaylist')">
                <PlaylistAddMenu :close-depth="1" @select="(pid) => addSelectedToPlaylist(pid)" />
            </q-btn>
            <q-btn
                v-if="selectedNode.kind === 'playlist'"
                flat dense no-caps size="sm" icon="mdi-playlist-edit" color="grey-3"
                :label="t('playlists.moveToPlaylist')"
            >
                <PlaylistAddMenu :close-depth="1" @select="(pid) => moveSelectedToPlaylist(pid)" />
            </q-btn>
            <q-btn
                v-if="selectedNode.kind === 'playlist'"
                flat dense no-caps size="sm" icon="mdi-delete-outline" color="negative"
                :label="t('playlists.removeSelected')"
                @click="removeSelectedItems"
            />
            <q-btn flat round dense size="xs" icon="mdi-close" color="grey-5" @click="clearSelection">
                <q-tooltip>{{ t('playlists.clearSelection') }}</q-tooltip>
            </q-btn>
        </div>
    </div>
</div>
</template>

<script lang="ts" setup>
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import { usePlaylistsView } from './context';

const { t, reorderMode, selectedNode, selectedItemIds, clearSelection, addSelectedToPlaylist, moveSelectedToPlaylist, removeSelectedItems, commitReorderMode, cancelReorderMode } = usePlaylistsView();
</script>

<style scoped src='./PlaylistSelectionBars.css'></style>
