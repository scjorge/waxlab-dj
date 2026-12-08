<!-- Tag › where the list comes from (Library, Saved Tracks, the playlist or the folder), and for a
     folder the library button: lit when the folder is in the library (added here or in the
     explorer), a click adds it or, when it is a library root, takes it out -->
<template>
<div v-if='place.kind !== "none"' class='row items-center no-wrap qpl' data-test='qt-place'>
    <q-icon :name='icon' size='18px' color='wl-2' />
    <span class='qpl__name ellipsis wl-text-1 text-weight-medium'>
        {{ name }}
        <q-tooltip v-if='place.kind === "folder"'>{{ place.path }}</q-tooltip>
    </span>
    <q-btn
        v-if='place.kind === "folder" && !streaming'
        flat dense round size='sm'
        icon='mdi-bookshelf'
        :color='inLibrary ? "primary" : "wl-2"'
        :aria-pressed='inLibrary'
        data-test='qt-library-toggle'
        @click='onLibraryClick'
    >
        <q-tooltip>{{ libraryTip }}</q-tooltip>
    </q-btn>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { qtPlace } from '../../logic/qtView';
import { isExactLibraryRoot, isFolderInLibrary, toggleLibraryRoot } from '../../scripts/library';
import { useQuickTagView } from './context';

const { $1t, t, activePlaylistNode } = useQuickTagView();

const place = computed(() => qtPlace($1t.quickTag.value.loadedPath, activePlaylistNode.value?.name));
const folderPath = computed(() => (place.value.kind === 'folder' ? place.value.path : ''));
const streaming = computed(() => Boolean(folderPath.value) && $1t.quickTag.value.isStreamingPath(folderPath.value));

const ICONS = { library: 'mdi-music-box-multiple-outline', saved: 'mdi-bookmark-outline', playlist: 'mdi-playlist-music', folder: 'mdi-folder-outline', none: '' } as const;
const icon = computed(() => ICONS[place.value.kind]);
const name = computed(() => {
    const p = place.value;
    if (p.kind === 'library') return t('nav.library');
    if (p.kind === 'saved') return t('explorer.savedTracks');
    if (p.kind === 'playlist' || p.kind === 'folder') return p.name;
    return '';
});

// The settings' roots are reactive, so the button follows changes made in the explorer
const inLibrary = computed(() => Boolean(folderPath.value) && isFolderInLibrary(folderPath.value));
const isRoot = computed(() => Boolean(folderPath.value) && isExactLibraryRoot(folderPath.value));
const libraryTip = computed(() => {
    if (!inLibrary.value) return t('explorer.addToLibrary');
    return isRoot.value ? t('explorer.removeFromLibrary') : t('qt.place.inLibraryByParent');
});

function onLibraryClick() {
    // A folder inside a library root is already in: nothing to add, and the root stays
    if (inLibrary.value && !isRoot.value) return;
    toggleLibraryRoot(folderPath.value);
}
</script>

<style scoped>
.qpl { gap: var(--space-3); min-width: 0; }
/* On its own line: a long folder name takes the width it has, then an ellipsis */
.qpl__name { min-width: 0; }
</style>
