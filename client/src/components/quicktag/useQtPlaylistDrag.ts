// Drag to reorder the tracks of a loaded playlist in the Tag list (only unsorted and unfiltered)
import { ComputedRef, ref } from 'vue';
import type { OneTagger } from '../../scripts/onetagger';
import type { QTTrack } from '../../scripts/quicktag';
import type { PlaylistNode } from '../../scripts/playlists';
import type { QtRuntime } from './context';

export function useQtPlaylistDrag(d: {
    $1t: OneTagger;
    rt: QtRuntime;
    canReorderPlaylist: ComputedRef<boolean>;
    activePlaylistNode: ComputedRef<PlaylistNode | null>;
    filterTracks: (keepSelection?: boolean) => void;
    trackClick: (track: QTTrack, event: MouseEvent) => void;
}) {
    const { $1t, rt, canReorderPlaylist, activePlaylistNode, filterTracks, trackClick } = d;
    const plTrackDrag = ref<{
        active: boolean;
        fromIdx: number;
        name: string;
        x: number;
        y: number;
        overIdx: number | null;
        position: 'before' | 'after' | null;
    }>({ active: false, fromIdx: -1, name: '', x: 0, y: 0, overIdx: null, position: null });

    function onTrackRowClick(item: QTTrack, e: MouseEvent) {
        if (rt.suppressNextTrackClick) return;
        trackClick(item, e);
    }

    function onPlaylistTrackMouseDown(idx: number, track: QTTrack, e: MouseEvent) {
        if (e.button !== 0 || !canReorderPlaylist.value) return;
        if ((e.target as HTMLElement)?.closest('button, .q-btn, .q-chip, .q-rating')) return;
        const startX = e.clientX;
        const startY = e.clientY;
        const label = track.title || track.path.split(/[\\/]/).pop() || '';
        plTrackDrag.value = { active: false, fromIdx: idx, name: label, x: startX, y: startY, overIdx: null, position: null };

        const onMove = (ev: MouseEvent) => {
            if (!plTrackDrag.value.active) {
                if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
                plTrackDrag.value.active = true;
            }
            plTrackDrag.value.x = ev.clientX;
            plTrackDrag.value.y = ev.clientY;
            const rowEl = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('[data-qt-pl-idx]') as HTMLElement | null;
            if (!rowEl || rowEl.dataset.qtPlIdx === undefined) {
                plTrackDrag.value.overIdx = null;
                plTrackDrag.value.position = null;
                return;
            }
            const overIdx = Number(rowEl.dataset.qtPlIdx);
            if (Number.isNaN(overIdx) || overIdx === idx) {
                plTrackDrag.value.overIdx = null;
                plTrackDrag.value.position = null;
                return;
            }
            const rect = rowEl.getBoundingClientRect();
            plTrackDrag.value.overIdx = overIdx;
            plTrackDrag.value.position = (ev.clientY - rect.top) < rect.height * 0.5 ? 'before' : 'after';
        };

        const onUp = () => {
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
            if (plTrackDrag.value.active) {
                rt.suppressNextTrackClick = true;
                setTimeout(() => { rt.suppressNextTrackClick = false; }, 60);
                if (plTrackDrag.value.overIdx !== null && activePlaylistNode.value) {
                    const list = [...$1t.quickTag.value.tracks];
                    const [moved] = list.splice(idx, 1);
                    let insertAt = plTrackDrag.value.overIdx;
                    if (idx < insertAt) insertAt -= 1;
                    if (plTrackDrag.value.position === 'after') insertAt += 1;
                    insertAt = Math.max(0, Math.min(list.length, insertAt));
                    list.splice(insertAt, 0, moved);
                    $1t.quickTag.value.tracks = list;
                    filterTracks();

                    const itemByPath = new Map($1t.playlistState.value.tracks.map(t => [t.path, t.itemId]));
                    const orderedIds = list.map(t => itemByPath.get(t.path)).filter((id): id is string => !!id);
                    if (orderedIds.length === list.length && orderedIds.length > 0) {
                        $1t.playlists.reorderItems(activePlaylistNode.value.nodeId, orderedIds);
                    }
                }
            }
            plTrackDrag.value = { active: false, fromIdx: -1, name: '', x: 0, y: 0, overIdx: null, position: null };
        };

        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    return { plTrackDrag, onTrackRowClick, onPlaylistTrackMouseDown };
}
