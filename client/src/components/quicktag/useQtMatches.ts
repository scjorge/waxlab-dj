// Harmony and similarity highlights for a playlist loaded in the Tag list, as on the Playlists
// screen: the rows are matched to the playlist's items by path for their key, BPM and track id.
import { computed, ComputedRef, onBeforeUnmount } from 'vue';
import type { OneTagger } from '../../scripts/onetagger';
import type { PlaylistNode, PlaylistTrackItem } from '../../scripts/playlists';
import { useServerEvent } from '../../scripts/events';
import { useMatchHighlights } from '../../composables/useMatchHighlights';

export function useQtMatches($1t: OneTagger, activePlaylistNode: ComputedRef<PlaylistNode | null>) {
    /** The loaded playlist's items (none when the list is not a playlist) */
    const items = computed<PlaylistTrackItem[]>(() => {
        const node = activePlaylistNode.value;
        const st = $1t.playlistState.value;
        return node && st.selectedNodeId === node.nodeId ? st.tracks : [];
    });
    const byPath = computed(() => new Map(items.value.map(it => [it.path, it])));

    const hl = useMatchHighlights({
        tracks: () => items.value,
        playingPath: () => $1t.player.value.path,
        playingMeta: (p) => {
            const qt = $1t.quickTag.value.tracks.find(tr => tr.path === p);
            return qt ? { key: qt.key, bpm: qt.bpm } : null;
        },
        requestScores: (sourcePath, targetTrackIds) => $1t.send('similarityScoreTracks', { sourcePath, targetTrackIds }),
    });
    onBeforeUnmount(hl.dispose);
    useServerEvent('similarityTrackScores', (json) => {
        if (items.value.length > 0) hl.receiveSimilarityScores(json.data, json.ok);
    });

    /** The row's highlight: harmony ('perfect' / 'key') and similarity, or nothing */
    function matchFor(path: string) {
        const it = byPath.value.get(path);
        if (!it) return null;
        const harmony = hl.harmonicMatchFor(it);
        const similarity = hl.similarityMatchFor(it);
        return harmony || similarity ? { harmony, similarity } : null;
    }
    const matchCount = computed(() => items.value.filter(it => hl.similarityMatchFor(it) !== null).length);

    return { hl, matchFor, matchCount };
}
