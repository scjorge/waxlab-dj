// Playlist editing in the Tag list. Dragging rows: onto a playlist in the left panel's tree adds
// them to it (the selected rows when the dragged row is one of them); within a loaded playlist
// (unsorted, unfiltered) it moves one row. A loaded playlist's rows also have move up / down and
// remove buttons, and C enters the keyboard reorder mode (arrows or J/K move, Enter or C keeps,
// Escape puts the order back), as on the Playlists screen.
import { ComputedRef, Ref, onBeforeUnmount, onMounted, ref, shallowRef, toRaw, watch } from 'vue';
import { quickTagHooks } from '../../stores/quicktag';
import { notify } from '../../scripts/notify';
import type { OneTagger } from '../../scripts/onetagger';
import type { QTTrack } from '../../scripts/quicktag';
import type { PlaylistNode } from '../../scripts/playlists';
import { itemAtRow, movedRowOrder, orderFromRows, rowsMatchPlaylist } from '../../logic/qtPlaylistEdit';
import { dropAt } from '../../logic/playlistView';
import type { QtRuntime } from './context';

/** The playlist of the left panel's tree under a dragged row, for its highlight */
export const qtTreeDropNodeId = ref<string | null>(null);

const NO_DRAG = {
    active: false, fromIdx: -1, name: '', x: 0, y: 0, paths: [] as string[],
    overIdx: null as number | null, position: null as 'before' | 'after' | null,
};

export function useQtPlaylistDrag(d: {
    $1t: OneTagger;
    t: (key: string, data?: Record<string, string | number>) => string;
    rt: QtRuntime;
    canReorderPlaylist: ComputedRef<boolean>;
    activePlaylistNode: ComputedRef<PlaylistNode | null>;
    filterTracks: (keepSelection?: boolean) => void;
    trackClick: (track: QTTrack, event: MouseEvent) => void;
    refreshActivePlaylist: () => void;
    scrollToIndex: (index: number) => void;
    /** The rows shown (filtered and sorted) */
    tracks: Ref<QTTrack[]>;
}) {
    const { $1t, t, rt, canReorderPlaylist, activePlaylistNode, filterTracks, trackClick } = d;
    const plTrackDrag = ref({ ...NO_DRAG });
    let lastClickedRow = -1;
    /** The list's tracks as plain objects: rows are compared by identity, and a reactive proxy
     *  of a track is not the track (only plain objects are written back to the list) */
    const rows = (): QTTrack[] => toRaw($1t.quickTag.value.tracks).map(tr => toRaw(tr));
    // Shallow: the rows are compared by identity, so the tracks must stay the list's own objects
    const qtReorder = shallowRef<{ active: boolean; track: QTTrack | null; original: QTTrack[] }>({ active: false, track: null, original: [] });

    /** The loaded playlist's items, when the playlist state holds that playlist */
    function playlistItems() {
        const node = activePlaylistNode.value;
        const st = $1t.playlistState.value;
        return node && st.selectedNodeId === node.nodeId ? st.tracks : null;
    }

    /** Gives the rows of `base` the order `rowOrder` (old indices), on screen and in the playlist.
     *  When the list no longer matches the playlist (changed elsewhere), it is loaded again. */
    function applyRowOrder(rowOrder: number[], base: QTTrack[]): boolean {
        const node = activePlaylistNode.value;
        const items = playlistItems();
        if (!node || node.kind !== 'playlist' || !items || !rowsMatchPlaylist(items, base.map(tr => tr.path))) {
            d.refreshActivePlaylist();
            return false;
        }
        const ids = orderFromRows(items, rowOrder);
        if (!ids) return false;
        $1t.quickTag.value.tracks = rowOrder.map(i => base[i]);
        filterTracks(true);
        // The playlist state follows at once, so the next move matches before the server answers
        const byId = new Map(items.map(it => [it.itemId, it]));
        $1t.playlistState.value.tracks = ids.map(id => byId.get(id)!).filter(Boolean);
        $1t.playlists.reorderItems(node.nodeId, ids);
        return true;
    }

    function moveRow(idx: number, delta: number) {
        const n = rows().length;
        if (!canReorderPlaylist.value || idx + delta < 0 || idx + delta >= n) return;
        if (applyRowOrder(movedRowOrder(n, idx, idx + delta), rows()) && lastClickedRow === idx) lastClickedRow = idx + delta;
    }

    /** Takes a shown row's track out of the playlist. Unfiltered, the shown row is the list's row;
     *  filtered, it is found in the list by identity or path */
    function removeRow(row: number, track: QTTrack) {
        const node = activePlaylistNode.value;
        const items = playlistItems();
        const list = rows();
        const unfiltered = d.tracks.value.length === list.length;
        const idx = unfiltered ? row : list.findIndex(tr => tr === toRaw(track) || tr.path === track.path);
        const item = items && idx >= 0 ? itemAtRow(items, idx, list[idx].path) : null;
        if (!node || node.kind !== 'playlist' || !item) {
            d.refreshActivePlaylist();
            return;
        }
        $1t.quickTag.value.tracks = list.filter((_, i) => i !== idx);
        lastClickedRow = -1;
        filterTracks(true);
        $1t.playlistState.value.tracks = $1t.playlistState.value.tracks.filter(it => it.itemId !== item.itemId);
        $1t.playlists.removeItems(node.nodeId, [item.itemId]);
    }

    // ---- Keyboard reorder mode ----
    function enterReorder() {
        const list = rows();
        if (!canReorderPlaylist.value || list.length < 2) return;
        // The row last clicked (unsorted and unfiltered, a shown row's index is the list's), else
        // the selected track's row, else the first. Not by path: a selected row is replaced by its
        // read copy, whose path may be spelled differently (through a symlink)
        const sel = $1t.quickTag.value.track.tracks[0];
        let at = lastClickedRow;
        if (at < 0 && sel) at = list.findIndex(tr => tr.path === sel.path);
        const track = list[at >= 0 && at < list.length ? at : 0];
        qtReorder.value = { active: true, track, original: list.slice() };
    }
    function stepReorder(delta: number) {
        const r = qtReorder.value;
        if (!r.active || !r.track) return;
        const list = rows();
        const from = list.indexOf(r.track);
        const order = movedRowOrder(list.length, from, from + delta);
        $1t.quickTag.value.tracks = order.map(i => list[i]);
        filterTracks(true);
        d.scrollToIndex(rows().indexOf(r.track));
    }
    function cancelReorder() {
        const r = qtReorder.value;
        if (r.active) {
            $1t.quickTag.value.tracks = r.original;
            filterTracks(true);
        }
        qtReorder.value = { active: false, track: null, original: [] };
    }
    function commitReorder() {
        const r = qtReorder.value;
        if (!r.active) return;
        const rowOrder = rows().map(tr => r.original.indexOf(tr));
        qtReorder.value = { active: false, track: null, original: [] };
        if (r.track) lastClickedRow = rowOrder.indexOf(r.original.indexOf(r.track));
        if (applyRowOrder(rowOrder, r.original)) notify(t('playlists.orderSaved'), { tone: 'success', timeout: 2000 });
    }

    /** The Tag list's keys for a loaded playlist; true when the key was used. `boundByUser`: a
     *  Tag keybind (mood, genre, custom value) uses this key, which then keeps it. */
    function onPlaylistKey(e: KeyboardEvent, boundByUser: boolean): boolean {
        const mod = e.metaKey || e.ctrlKey;
        const plain = !mod && !e.altKey && !e.shiftKey;
        if (qtReorder.value.active) {
            const step = (e.altKey || mod) ? 10 : 1;
            if (e.key === 'ArrowUp' || (e.code === 'KeyK' && !mod)) stepReorder(-step);
            else if (e.key === 'ArrowDown' || (e.code === 'KeyJ' && !mod)) stepReorder(step);
            else if (e.key === 'Enter' || (e.code === 'KeyC' && plain)) commitReorder();
            else if (e.key === 'Escape') cancelReorder();
            else return false;
            return true;
        }
        if (e.code === 'KeyC' && plain && !boundByUser && canReorderPlaylist.value) {
            enterReorder();
            return true;
        }
        return false;
    }

    // Another list, or leaving the screen, ends the reorder mode without keeping it
    watch(() => $1t.quickTag.value.loadedPath, () => { qtReorder.value = { active: false, track: null, original: [] }; });
    onMounted(() => { quickTagHooks.onPlaylistKey = onPlaylistKey; });
    onBeforeUnmount(() => {
        cancelReorder();
        quickTagHooks.onPlaylistKey = null;
    });

    // ---- Dragging rows ----
    function onTrackRowClick(item: QTTrack, e: MouseEvent, row = -1) {
        if (rt.suppressNextTrackClick) return;
        lastClickedRow = row;
        trackClick(item, e);
    }

    /** What is under the pointer: a playlist of the tree, or a row to move before or after */
    function dropTarget(ev: MouseEvent, idx: number) {
        const el = document.elementFromPoint(ev.clientX, ev.clientY);
        const treeId = el?.closest<HTMLElement>('[data-pl-node-id]')?.dataset.plNodeId;
        const treeNode = treeId ? $1t.playlistState.value.nodes.find(n => n.nodeId === treeId) : undefined;
        qtTreeDropNodeId.value = treeNode && treeNode.kind === 'playlist' && treeNode.nodeId !== activePlaylistNode.value?.nodeId ? treeNode.nodeId : null;
        const none = { overIdx: null, position: null };
        if (qtTreeDropNodeId.value || !canReorderPlaylist.value || plTrackDrag.value.paths.length !== 1) return none;
        const rowEl = el?.closest<HTMLElement>('[data-qt-pl-idx]');
        const overIdx = Number(rowEl?.dataset.qtPlIdx);
        if (!rowEl || Number.isNaN(overIdx) || overIdx === idx) return none;
        const rect = rowEl.getBoundingClientRect();
        return { overIdx, position: (ev.clientY - rect.top) < rect.height * 0.5 ? 'before' as const : 'after' as const };
    }

    function onPlaylistTrackMouseDown(idx: number, track: QTTrack, e: MouseEvent) {
        if (e.button !== 0 || qtReorder.value.active) return;
        // Something to drop onto: the tree (Playlists tab of the left panel) or the playlist's own rows
        if (!canReorderPlaylist.value && !document.querySelector('[data-pl-node-id]')) return;
        if ((e.target as HTMLElement)?.closest('button, .q-btn, .q-chip, .q-rating')) return;
        const selected = $1t.quickTag.value.track.tracks;
        const dragged = selected.length > 1 && selected.some(tr => tr.path === track.path) ? selected : [track];
        const startX = e.clientX;
        const startY = e.clientY;
        plTrackDrag.value = {
            ...NO_DRAG,
            fromIdx: idx,
            paths: dragged.map(tr => tr.path),
            name: dragged.length > 1 ? t('playlists.dragTracksCount', { count: dragged.length }) : (track.title || track.path.split(/[\\/]/).pop() || ''),
            x: startX,
            y: startY,
        };

        const onMove = (ev: MouseEvent) => {
            if (!plTrackDrag.value.active) {
                if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
                plTrackDrag.value.active = true;
            }
            Object.assign(plTrackDrag.value, { x: ev.clientX, y: ev.clientY }, dropTarget(ev, idx));
        };

        const onUp = () => {
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
            const drag = plTrackDrag.value;
            const target = qtTreeDropNodeId.value;
            if (drag.active) {
                rt.suppressNextTrackClick = true;
                setTimeout(() => { rt.suppressNextTrackClick = false; }, 60);
                if (target) {
                    $1t.playlists.addTracks(target, drag.paths);
                } else if (drag.overIdx !== null && drag.position) {
                    const n = rows().length;
                    const order = dropAt(Array.from({ length: n }, (_, i) => String(i)), idx, drag.overIdx, drag.position).map(Number);
                    applyRowOrder(order, rows());
                }
            }
            qtTreeDropNodeId.value = null;
            plTrackDrag.value = { ...NO_DRAG };
        };

        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    return { plTrackDrag, qtReorder, onTrackRowClick, onPlaylistTrackMouseDown, moveRow, removeRow, onPlaylistKey, cancelReorder };
}
