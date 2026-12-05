<template>
    <q-menu ref='menuRef' touch-position no-parent-event>
        <q-list v-if='item' dense style='min-width: 210px;'>
            <q-item v-if='item.dir' clickable v-close-popup @click='$1t.explorer.openInActiveTab(paneId, item.path)'>
                <q-item-section avatar><q-icon name='mdi-folder-open' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.open') }}</q-item-section>
            </q-item>
            <q-item v-if='item.dir' clickable v-close-popup @click='$1t.explorer.addTab(paneId, item.path)'>
                <q-item-section avatar><q-icon name='mdi-tab-plus' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.openInNewTab') }}</q-item-section>
            </q-item>
            <q-item v-if='item.dir || item.playlist' clickable v-close-popup @click='openInQuickTag(item.path, item.dir)'>
                <q-item-section avatar><q-icon name='mdi-tag-multiple' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.openInQuickTag') }}</q-item-section>
            </q-item>
            <q-item v-if='item.dir' clickable v-close-popup @click='toggleFavorite(item.path)'>
                <q-item-section avatar>
                    <q-icon :name='isFavorite(item.path) ? "mdi-star" : "mdi-star-outline"' color='amber' size='xs' />
                </q-item-section>
                <q-item-section>{{ isFavorite(item.path) ? t('explorer.removeFav') : t('explorer.addFav') }}</q-item-section>
            </q-item>
            <q-item v-if='item.dir' clickable v-close-popup @click='toggleLibraryRootFromExplorer(item.path)'>
                <q-item-section avatar>
                    <q-icon :name='isExactLibraryRoot(item.path) ? "mdi-bookshelf" : "mdi-folder-plus-outline"' color='primary' size='xs' />
                </q-item-section>
                <q-item-section>{{ isExactLibraryRoot(item.path) ? t('explorer.removeFromLibrary') : t('explorer.addToLibrary') }}</q-item-section>
            </q-item>
            <q-item v-if='item.dir' clickable v-close-popup @click='toggleLibraryExcludeFromExplorer(item.path)'>
                <q-item-section avatar>
                    <q-icon name='mdi-folder-off-outline' color='amber-5' size='xs' />
                </q-item-section>
                <q-item-section>{{ isExactLibraryExclusion(item.path) ? t('library.removeExcluded') : t('explorer.excludeFromLibrary') }}</q-item-section>
            </q-item>
            <q-item v-if='item.isAudio' clickable v-close-popup @click='playTrack(item.path)'>
                <q-item-section avatar><q-icon name='mdi-play' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.play') }}</q-item-section>
            </q-item>
            <q-item v-if='item.isAudio' clickable v-close-popup @click='$1t.toggleSavedTrack(item.path)'>
                <q-item-section avatar>
                    <q-icon :name='$1t.isTrackSaved(item.path) ? "mdi-bookmark" : "mdi-bookmark-outline"' color='primary' size='xs' />
                </q-item-section>
                <q-item-section>{{ $1t.isTrackSaved(item.path) ? t('player.unsaveTrack') : t('player.saveTrack') }}</q-item-section>
            </q-item>
            <q-item v-if='item.isAudio' clickable>
                <q-item-section avatar><q-icon name='mdi-playlist-plus' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('playlists.addToPlaylist') }}</q-item-section>
                <q-item-section side><q-icon name='mdi-chevron-right' size='xs' /></q-item-section>
                <PlaylistAddMenu @select='(pid) => item && addSelectionToPlaylist(pid, item.path)' />
            </q-item>
            <q-item v-if='item.isAudio' clickable v-close-popup @click='sendExplorerToDiscovery(item.path)'>
                <q-item-section avatar><q-icon name='mdi-compass-outline' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('discovery.sendToDiscovery') }}</q-item-section>
            </q-item>
            <q-item v-if='item.isAudio' clickable v-close-popup @click='sendExplorerToJourney(item.path, "start")'>
                <q-item-section avatar><q-icon name='mdi-flag-outline' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('discovery.sendJourneyStart') }}</q-item-section>
            </q-item>
            <q-item v-if='item.isAudio' clickable v-close-popup @click='sendExplorerToJourney(item.path, "end")'>
                <q-item-section avatar><q-icon name='mdi-flag-checkered' color='amber-5' size='xs' /></q-item-section>
                <q-item-section>{{ t('discovery.sendJourneyEnd') }}</q-item-section>
            </q-item>
            <q-separator />
            <q-item clickable v-close-popup @click='ensureSelected(item.path); $1t.explorer.copySelected(paneId)'>
                <q-item-section avatar><q-icon name='mdi-content-copy' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.copy') }}</q-item-section>
            </q-item>
            <q-item clickable v-close-popup @click='ensureSelected(item.path); $1t.explorer.cutSelected(paneId)'>
                <q-item-section avatar><q-icon name='mdi-content-cut' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.cut') }}</q-item-section>
            </q-item>
            <q-item v-if='explorerState.clipboard' clickable v-close-popup @click='$1t.explorer.pasteTo(paneId, item.dir ? item.path : activeTab.path)'>
                <q-item-section avatar><q-icon name='mdi-content-paste' color='primary' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.paste') }}</q-item-section>
            </q-item>
            <q-item clickable v-close-popup @click='ensureSelected(item.path); $1t.explorer.duplicatePaths(activeTab.selected, paneId)'>
                <q-item-section avatar><q-icon name='mdi-content-duplicate' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.duplicate') }}</q-item-section>
            </q-item>
            <q-item clickable v-close-popup @click='promptRename(item.path)'>
                <q-item-section avatar><q-icon name='mdi-rename-box' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.rename') }}</q-item-section>
            </q-item>
            <q-separator />
            <q-item clickable v-close-popup @click='$1t.explorer.revealInOS(item.path)'>
                <q-item-section avatar><q-icon name='mdi-open-in-new' size='xs' /></q-item-section>
                <q-item-section>{{ t('exp.revealOS') }}</q-item-section>
            </q-item>
            <q-separator />
            <q-item clickable v-close-popup @click='ensureSelected(item.path); confirmDelete(false)'>
                <q-item-section avatar><q-icon name='mdi-delete-outline' color='red-4' size='xs' /></q-item-section>
                <q-item-section class='text-red-4'>{{ t('exp.moveToTrash') }}</q-item-section>
            </q-item>
            <q-item clickable v-close-popup @click='ensureSelected(item.path); confirmDelete(true)'>
                <q-item-section avatar><q-icon name='mdi-delete-forever' color='red' size='xs' /></q-item-section>
                <q-item-section class='text-red'>{{ t('exp.deletePermanent') }}</q-item-section>
            </q-item>
        </q-list>
    </q-menu>
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { ExplorerEntry, explorerState } from '../../scripts/explorer';
import { addTracksToDiscoverySeeds, setDiscoveryJourneyTrack } from '../../scripts/discovery';
import {
    addLibraryExclusion,
    addLibraryRoot,
    isExactLibraryExclusion,
    isExactLibraryRoot,
    removeLibraryExclusion,
    removeLibraryRoot,
} from '../../scripts/library';
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import { usePaneActions } from './usePaneActions';
import { useFavorites } from './useFavorites';

const props = defineProps<{ paneId: 'left' | 'right'; compact?: boolean }>();

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const { activeTab, ensureSelected, playTrack, openInQuickTag, promptRename, confirmDelete } = usePaneActions(props);
const { isFavorite, toggleFavorite } = useFavorites();

const menuRef = ref<any>(null);
const item = ref<ExplorerEntry | null>(null);

function show(entry: ExplorerEntry, e: MouseEvent) {
    item.value = entry;
    ensureSelected(entry.path);
    menuRef.value?.show(e);
}
defineExpose({ show });

function notify(message: string, color: string, timeout = 1600) {
    $q.notify({ message, color, textColor: color === 'grey-8' ? undefined : 'black', timeout, position: 'top-right' });
}

function toggleLibraryRootFromExplorer(path: string) {
    if (isExactLibraryRoot(path)) {
        removeLibraryRoot(path);
        notify(t('explorer.removeFromLibrary'), 'grey-8');
    } else {
        addLibraryRoot(path);
        notify(t('explorer.addToLibrary'), 'primary', 1800);
    }
}

function toggleLibraryExcludeFromExplorer(path: string) {
    if (isExactLibraryExclusion(path)) {
        removeLibraryExclusion(path);
        notify(t('library.removeExcluded'), 'primary');
    } else {
        addLibraryExclusion(path);
        notify(t('explorer.excludeFromLibrary'), 'amber-6');
    }
}

/** The selected audio files when the clicked one is part of the selection, else just the clicked one. */
function audioTargets(fallbackPath: string): string[] {
    const selected = activeTab.value.selected.length > 0 && activeTab.value.selected.includes(fallbackPath)
        ? activeTab.value.selected
        : [fallbackPath];
    const audio = new Set(activeTab.value.entries.filter(e => e.isAudio).map(e => e.path));
    const paths = selected.filter(p => audio.has(p));
    return paths.length ? paths : [fallbackPath];
}

function addSelectionToPlaylist(playlistId: string, fallbackPath: string) {
    $1t.playlists.addTracks(playlistId, audioTargets(fallbackPath));
}

function pathToDiscoverySummary(p: string) {
    const filename = p.split(/[\\/]/).pop() || p;
    return { trackId: p, path: p, filename, artist: '', title: filename, genre: '', bpm: null, key: null, energy: null, durationSec: 0 };
}

function sendExplorerToDiscovery(fallbackPath: string) {
    const paths = audioTargets(fallbackPath);
    addTracksToDiscoverySeeds(paths.map(pathToDiscoverySummary), 'pos');
    notify(`${t('discovery.sendToDiscovery')} (${paths.length})`, 'primary', 1800);
}

function sendExplorerToJourney(path: string, which: 'start' | 'end') {
    setDiscoveryJourneyTrack(pathToDiscoverySummary(path), which);
    notify(which === 'start' ? t('discovery.sendJourneyStart') : t('discovery.sendJourneyEnd'), which === 'start' ? 'primary' : 'amber-5', 1800);
}
</script>
