// Pointer drag of explorer rows: move/copy onto a folder (any pane) or add to a playlist.
import { get1t } from '../../scripts/onetagger';
import { ExplorerEntry, explorerState, playlistDrop, PLAYLIST_DROP_TARGET } from '../../scripts/explorer';
import { dropDecision } from '../../logic/explorerPaths';
import type { PaneId, usePaneActions } from './usePaneActions';

/** Tracks whether the click right after a drag must be ignored. */
export function useClickSuppressor() {
    let suppressed = false;
    return {
        arm() {
            suppressed = true;
            setTimeout(() => { suppressed = false; }, 50);
        },
        /** True (once) when the current click should be ignored. */
        take(): boolean {
            const was = suppressed;
            suppressed = false;
            return was;
        },
    };
}

function findDropTarget(x: number, y: number): { dir: string; pane: PaneId | '' } {
    for (const el of document.elementsFromPoint(x, y)) {
        if (playlistDrop.handler && el.hasAttribute('data-drop-playlist')) {
            return { dir: PLAYLIST_DROP_TARGET, pane: '' };
        }
        const dir = el.getAttribute('data-drop-dir');
        if (dir) {
            const p = el.getAttribute('data-drop-pane');
            return { dir, pane: p === 'right' || p === 'left' ? p : '' };
        }
    }
    return { dir: '', pane: '' };
}

function resetDragState() {
    explorerState.value.dragPayload = null;
    explorerState.value.dragCursor = null;
    explorerState.value.dropTargetDir = '';
    explorerState.value.dropTargetPaneId = '';
}

export function useRowDrag(
    paneId: () => PaneId,
    actions: ReturnType<typeof usePaneActions>,
    clicks: ReturnType<typeof useClickSuppressor>,
) {
    const $1t = get1t();
    const { activeTab, isSelected } = actions;

    function drop(mode: 'copy' | 'move') {
        const payload = explorerState.value.dragPayload;
        const destDir = explorerState.value.dropTargetDir;
        const destPane = explorerState.value.dropTargetPaneId || paneId();
        if (!payload?.paths.length) return;
        if (destDir === PLAYLIST_DROP_TARGET) {
            playlistDrop.handler?.(payload.paths);
        } else if (dropDecision(payload.paths, destDir, mode) === 'transfer') {
            $1t.explorer.moveOrCopyTo(mode, payload.paths, destDir, destPane);
        }
    }

    return function onRowMouseDown(item: ExplorerEntry, e: MouseEvent) {
        if (e.button !== 0) return;
        e.preventDefault();
        (e.currentTarget as HTMLElement | null)?.closest<HTMLElement>('.exp-pane')?.focus({ preventScroll: true });
        const startX = e.clientX;
        const startY = e.clientY;
        let dragging = false;
        let finished = false;
        const paths = isSelected(item.path) ? [...activeTab.value.selected] : [item.path];

        const finish = () => {
            finished = true;
            window.removeEventListener('mousemove', onMove, true);
            window.removeEventListener('mouseup', onUp, true);
            window.removeEventListener('pointerup', onUp, true);
            window.removeEventListener('keydown', onKeyDown, true);
            window.removeEventListener('blur', onCancel);
            if (dragging) clicks.arm();
        };

        const onCancel = () => {
            if (finished) return;
            finish();
            resetDragState();
        };

        const onKeyDown = (ev: KeyboardEvent) => {
            if (ev.key === 'Escape') {
                ev.preventDefault();
                ev.stopPropagation();
                onCancel();
            }
        };

        const onMove = (ev: MouseEvent) => {
            if (finished) return;
            if ((ev.buttons & 1) === 0) {
                onUp(ev);
                return;
            }
            if (!dragging && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
            if (!dragging) {
                dragging = true;
                if (!isSelected(item.path)) activeTab.value.selected = [item.path];
                explorerState.value.dragPayload = { paneId: paneId(), paths };
            }
            explorerState.value.dragCursor = { x: ev.clientX, y: ev.clientY, count: paths.length, copy: ev.altKey };
            const target = findDropTarget(ev.clientX, ev.clientY);
            explorerState.value.dropTargetDir = target.dir;
            explorerState.value.dropTargetPaneId = target.pane;
        };

        const onUp = (ev: MouseEvent) => {
            if (finished) return;
            const wasDragging = dragging;
            finish();
            if (wasDragging) drop(ev.altKey ? 'copy' : 'move');
            resetDragState();
        };

        window.addEventListener('mousemove', onMove, true);
        window.addEventListener('mouseup', onUp, true);
        window.addEventListener('pointerup', onUp, true);
        window.addEventListener('keydown', onKeyDown, true);
        window.addEventListener('blur', onCancel);
    };
}
