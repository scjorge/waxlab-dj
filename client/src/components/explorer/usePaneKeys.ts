// Keyboard shortcuts of one explorer pane.
import type { ComputedRef } from 'vue';
import { get1t } from '../../scripts/onetagger';
import { ExplorerEntry, explorerState } from '../../scripts/explorer';
import type { PaneId, usePaneActions } from './usePaneActions';
import { openExplorerInfo } from './openExplorerInfo';

export function usePaneKeys(
    paneId: () => PaneId,
    actions: ReturnType<typeof usePaneActions>,
    entries: ComputedRef<ExplorerEntry[]>,
) {
    const $1t = get1t();
    const { pane, activeTab } = actions;

    function stop(e: KeyboardEvent) {
        e.preventDefault();
        e.stopPropagation();
    }

    return function onPaneKeyDown(e: KeyboardEvent) {
        const target = e.target as HTMLElement | null;
        if (target && (target.nodeName === 'INPUT' || target.nodeName === 'TEXTAREA' || target.isContentEditable)) {
            return;
        }
        const mod = e.ctrlKey || e.metaKey;
        const selected = activeTab.value.selected;
        if (e.key === 'Escape') {
            if (explorerState.value.clipboard) {
                explorerState.value.clipboard = null;
                stop(e);
            } else if (selected.length > 0) {
                activeTab.value.selected = [];
                stop(e);
            }
            return;
        }
        if (e.key === 'F2' && selected.length === 1) {
            e.preventDefault();
            actions.promptRename(selected[0]);
            return;
        }
        // Info: ⌘I (macOS) or Alt+Enter (Windows, Linux), as in their file managers
        if (selected.length > 0 && ((e.metaKey && e.code === 'KeyI') || (e.altKey && e.key === 'Enter'))) {
            e.preventDefault();
            openExplorerInfo([...selected]);
            return;
        }
        if (e.key === 'Enter' && selected.length === 1) {
            const item = entries.value.find(x => x.path === selected[0]);
            if (item) {
                e.preventDefault();
                actions.openEntry(item);
            }
            return;
        }
        if (e.key === 'Backspace' && !mod && !e.altKey) {
            e.preventDefault();
            $1t.explorer.goBack(paneId());
            return;
        }
        const modActions: Record<string, (() => void) | undefined> = {
            KeyA: () => { activeTab.value.selected = entries.value.map(x => x.path); },
            KeyC: () => $1t.explorer.copySelected(paneId()),
            KeyX: () => $1t.explorer.cutSelected(paneId()),
            KeyV: () => $1t.explorer.pasteTo(paneId()),
            KeyD: selected.length > 0 ? () => $1t.explorer.duplicatePaths([...selected], paneId()) : undefined,
            KeyT: () => $1t.explorer.addTab(paneId()),
            KeyW: pane.value.tabs.length > 1 ? () => $1t.explorer.closeTab(paneId(), activeTab.value.id) : undefined,
        };
        const action = mod ? modActions[e.code] : undefined;
        if (action) {
            e.preventDefault();
            action();
            return;
        }
        if ((e.key === 'Delete' || (e.metaKey && e.key === 'Backspace')) && selected.length > 0) {
            e.preventDefault();
            actions.confirmDelete(e.shiftKey);
        }
    };
}
