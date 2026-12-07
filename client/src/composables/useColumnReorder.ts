// Reordering a table's columns by dragging their header cells (Tag's list and the playlist table).
// The cells are children of one row and carry data-col-id; a drag of more than 6 px picks the
// column up, the cell under the mouse is where it drops, and `onMove(from, to)` applies it. The
// click that ends a drag is swallowed (`takeClick`), so it doesn't also sort.
import { ref } from 'vue';

export function useColumnReorder(onMove: (from: string, to: string) => void) {
    const draggingId = ref<string | undefined>();
    const dragOverId = ref<string | undefined>();
    let suppressClick = false;

    function startReorder(e: MouseEvent, sourceId: string) {
        if (e.button !== 0) return;
        const headerRow = (e.currentTarget as HTMLElement).parentElement;
        if (!headerRow) return;
        const startX = e.clientX;
        let active = false;

        const findTarget = (clientX: number): string | undefined => {
            for (const cell of Array.from(headerRow.querySelectorAll<HTMLElement>('[data-col-id]'))) {
                const rect = cell.getBoundingClientRect();
                if (clientX >= rect.left && clientX <= rect.right) return cell.dataset.colId;
            }
            return undefined;
        };
        const move = (ev: MouseEvent) => {
            if (!active && Math.abs(ev.clientX - startX) > 6) {
                active = true;
                draggingId.value = sourceId;
                document.body.classList.add('qt-reordering');
            }
            if (!active) return;
            const hit = findTarget(ev.clientX);
            dragOverId.value = hit && hit !== sourceId ? hit : undefined;
        };
        const up = () => {
            window.removeEventListener('mousemove', move);
            window.removeEventListener('mouseup', up);
            document.body.classList.remove('qt-reordering');
            if (active) {
                suppressClick = true;
                setTimeout(() => { suppressClick = false; }, 50);
                const target = dragOverId.value;
                if (target && target !== sourceId) onMove(sourceId, target);
            }
            draggingId.value = undefined;
            dragOverId.value = undefined;
        };
        window.addEventListener('mousemove', move);
        window.addEventListener('mouseup', up);
    }

    /** False for the click that ends a drag (swallowed), true for a real click */
    function takeClick(): boolean {
        if (!suppressClick) return true;
        suppressClick = false;
        return false;
    }

    return { draggingId, dragOverId, startReorder, takeClick };
}
