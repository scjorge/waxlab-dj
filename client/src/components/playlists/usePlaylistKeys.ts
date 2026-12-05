// Keyboard on the Playlists screen. P switches between the playlist tree and the track list; in
// the tree, arrows/hjkl move and Enter opens; in the list, j/k or arrows walk, h/l seek, C enters
// the reorder mode, D duplicates, R/Delete removes.
import { playbackOpt } from '../../scripts/playbackOptions';
import type { PlaylistsView } from './context';

export function usePlaylistKeys(v: PlaylistsView) {
    const player = () => v.$1t.player.value;
    const tracks = () => v.displayedTracks.value;

    /** Runs `fn` for a key handled by the screen: no default action, keyboard look on */
    function handled(e: KeyboardEvent, fn: () => void, kbd = true) {
        e.preventDefault();
        if (kbd) v.keyboardNavActive.value = true;
        fn();
    }

    function onSidebarKey(e: KeyboardEvent, plain: boolean) {
        const tree = v.treePanelRef.value;
        if (e.key === 'ArrowDown' || (e.code === 'KeyJ' && plain)) return handled(e, () => tree?.moveFocus(1));
        if (e.key === 'ArrowUp' || (e.code === 'KeyK' && plain)) return handled(e, () => tree?.moveFocus(-1));
        if (e.key === 'ArrowRight' || (e.code === 'KeyL' && plain)) return handled(e, () => tree?.expandFocused());
        if (e.key === 'ArrowLeft' || (e.code === 'KeyH' && plain)) return handled(e, () => tree?.collapseFocused());
        if (e.code === 'KeyD' && plain) return handled(e, () => tree?.duplicateFocused());
        if (e.key === 'Enter') return handled(e, () => { if (tree?.activateFocused()) v.openTracksOnLoad(); });
        if (e.key === 'Escape') return handled(e, () => { v.focusArea.value = 'tracks'; }, false);
    }

    function onReorderKey(e: KeyboardEvent, mod: boolean) {
        const step = (e.altKey || mod) ? 10 : 1;
        if (e.key === 'ArrowUp' || (e.code === 'KeyK' && !mod)) return handled(e, () => v.stepReorderItem(-step));
        if (e.key === 'ArrowDown' || (e.code === 'KeyJ' && !mod)) return handled(e, () => v.stepReorderItem(step));
        if (e.key === 'Enter') return handled(e, v.commitReorderMode, false);
        if (e.key === 'Escape') return handled(e, v.cancelReorderMode, false);
    }

    /** Up/Down and K/J walk the list (Alt/Ctrl/Cmd jump 10); Shift extends the selection */
    function walk(e: KeyboardEvent, down: boolean, mod: boolean) {
        e.preventDefault();
        e.stopPropagation();
        v.keyboardNavActive.value = true;
        const list = tracks();
        const step = (e.altKey || mod) ? 10 : 1;
        const delta = down ? step : -step;
        const last = v.lastSelectedIndex.value;
        const baseIdx = last !== null ? last : list.findIndex(x => x.path === player().path);
        let nextIdx: number;
        if (baseIdx >= 0) nextIdx = Math.max(0, Math.min(list.length - 1, baseIdx + delta));
        else if (delta > 0) nextIdx = Math.min(list.length - 1, delta - 1);
        else nextIdx = list.length - 1;
        const target = list[nextIdx];
        if (!target) return;
        if (e.shiftKey && last !== null) {
            const merged = new Set(v.selectedItemIds.value);
            for (let i = Math.min(last, nextIdx); i <= Math.max(last, nextIdx); i++) merged.add(list[i].itemId);
            v.selectedItemIds.value = Array.from(merged);
        } else {
            v.selectedItemIds.value = [target.itemId];
        }
        v.lastSelectedIndex.value = nextIdx;
        v.scrollTo(nextIdx);
        // Switching tracks by keyboard loads the track, and keeps playing when the option is on
        if (!e.shiftKey && target.available && target.path !== player().path) {
            const keepPlaying = playbackOpt(v.$1t.settings.value, 'continuePlayback') && player().playing;
            player().loadTrack(target.path);
            if (keepPlaying) player().play();
        }
    }

    function selectedTrack() {
        const idx = v.lastSelectedIndex.value;
        return idx === null ? undefined : tracks()[idx];
    }

    return function onKeyDown(e: KeyboardEvent) {
        const target = e.target as HTMLElement | null;
        if (target && (['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName) || target.isContentEditable)) return;
        if (document.querySelector('.q-dialog')) return;

        const mod = e.metaKey || e.ctrlKey;
        const plain = !mod && !e.altKey;
        // Alt+J / Alt+K type "∆" / "˚" on macOS
        const keyCode = (e as KeyboardEvent & { keyCode?: number }).keyCode;
        const isJ = e.code === 'KeyJ' || e.key === 'j' || e.key === 'J' || e.key === '∆' || keyCode === 74;
        const isK = e.code === 'KeyK' || e.key === 'k' || e.key === 'K' || e.key === '˚' || keyCode === 75;
        const isDown = e.key === 'ArrowDown' || e.code === 'ArrowDown' || isJ;
        const isUp = e.key === 'ArrowUp' || e.code === 'ArrowUp' || isK;

        if (e.code === 'Space') {
            e.preventDefault();
            e.stopPropagation();
            if (player().path) {
                if (player().playing) player().pause();
                else player().play();
            } else {
                const tr = selectedTrack();
                if (tr?.available) v.playTrack(tr);
            }
            return;
        }
        if (e.code === 'KeyP' && plain) {
            return handled(e, () => {
                if (v.reorderMode.value.active) v.cancelReorderMode();
                if (v.focusArea.value === 'sidebar') {
                    v.focusArea.value = 'tracks';
                } else {
                    v.setSidebarTab('playlists');
                    v.focusArea.value = 'sidebar';
                    v.treePanelRef.value?.focusCurrentOrFirst();
                }
            });
        }
        // In the tree, unless Alt/Ctrl/Cmd + up/down jumps in a non-empty track list
        if (v.focusArea.value === 'sidebar' && !((e.altKey || mod) && (isUp || isDown) && tracks().length > 0)) {
            onSidebarKey(e, plain);
            return;
        }

        const node = v.selectedNode.value;
        if (!node || node.kind === 'folder' || tracks().length === 0) return;

        if (e.code === 'KeyC' && plain) {
            return handled(e, () => (v.reorderMode.value.active ? v.commitReorderMode() : v.enterReorderMode()));
        }
        if (v.reorderMode.value.active) {
            onReorderKey(e, mod);
            return;
        }
        if (mod && e.code === 'KeyA') {
            return handled(e, () => { v.selectedItemIds.value = tracks().map(tr => tr.itemId); }, false);
        }
        if (e.key === 'Escape') {
            v.clearSelection();
            return;
        }
        // Seek: Left/H back 10 s, Right/L forward 30 s (as in Library)
        if (e.key === 'ArrowLeft' || e.code === 'ArrowLeft' || (e.code === 'KeyH' && plain)) {
            e.preventDefault();
            e.stopPropagation();
            player().seek(Math.max(0, player().position - 10000));
            return;
        }
        if (e.key === 'ArrowRight' || e.code === 'ArrowRight' || (e.code === 'KeyL' && plain)) {
            e.preventDefault();
            e.stopPropagation();
            const pos = player().position + 30000;
            player().seek(pos > player().duration ? player().duration : pos);
            return;
        }
        if (isDown || isUp) {
            walk(e, isDown, mod);
            return;
        }
        if (e.key === 'Enter') {
            const tr = selectedTrack();
            if (tr?.available) {
                e.preventDefault();
                v.playTrack(tr);
            }
            return;
        }
        if (e.code === 'KeyD' && plain) return handled(e, v.duplicateSelectedItems);
        if (((e.code === 'KeyR' && plain) || e.key === 'Delete' || e.key === 'Backspace')
            && node.kind === 'playlist' && v.selectedItemIds.value.length > 0) {
            handled(e, v.removeSelectedItems);
        }
    };
}
