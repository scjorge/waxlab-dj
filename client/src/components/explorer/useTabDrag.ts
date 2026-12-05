// Reordering explorer tabs by dragging them.
import { ref } from 'vue';
import { get1t } from '../../scripts/onetagger';
import { explorerState } from '../../scripts/explorer';
import { useClickSuppressor } from './useRowDrag';
import type { PaneId } from './usePaneActions';

export function useTabDrag(paneId: () => PaneId) {
    const $1t = get1t();
    const draggingTabId = ref('');
    const tabClicks = useClickSuppressor();

    function onTabMouseDown(tabId: string, idx: number, e: MouseEvent) {
        if (e.button !== 0 || explorerState.value.panes[paneId()].tabs.length <= 1) return;
        if ((e.target as HTMLElement | null)?.closest('.q-btn')) return;
        const startX = e.clientX;
        let currentIdx = idx;
        let dragging = false;

        const onMove = (ev: MouseEvent) => {
            if ((ev.buttons & 1) === 0) {
                onUp();
                return;
            }
            if (!dragging && Math.abs(ev.clientX - startX) < 6) return;
            if (!dragging) {
                dragging = true;
                draggingTabId.value = tabId;
            }
            for (const el of document.elementsFromPoint(ev.clientX, ev.clientY)) {
                const idxAttr = el.getAttribute('data-tab-index');
                if (idxAttr === null) continue;
                const targetIdx = Number(idxAttr);
                if (Number.isInteger(targetIdx) && targetIdx !== currentIdx) {
                    $1t.explorer.reorderTab(paneId(), currentIdx, targetIdx);
                    currentIdx = targetIdx;
                }
                break;
            }
        };

        const onUp = () => {
            window.removeEventListener('mousemove', onMove, true);
            window.removeEventListener('mouseup', onUp, true);
            window.removeEventListener('pointerup', onUp, true);
            if (dragging) tabClicks.arm();
            draggingTabId.value = '';
        };

        window.addEventListener('mousemove', onMove, true);
        window.addEventListener('mouseup', onUp, true);
        window.addEventListener('pointerup', onUp, true);
    }

    return { draggingTabId, onTabMouseDown, tabClicks };
}
