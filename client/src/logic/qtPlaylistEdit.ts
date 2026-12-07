// Editing a playlist from the Tag list. The list holds the playlist's tracks that exist on disk, in
// the playlist's order: row i of the list is the i-th available item. These map rows back to the
// playlist's items, keeping the missing items where they are.

export interface PlItemRef {
    itemId: string;
    path: string;
    available: boolean;
}

/** The available items, in order: the rows of the Tag list */
function availableItems(items: PlItemRef[]): PlItemRef[] {
    return items.filter(it => it.available);
}

/** True when the list's rows are the playlist's available items, in the same order */
export function rowsMatchPlaylist(items: PlItemRef[], rowPaths: string[]): boolean {
    const avail = availableItems(items);
    return avail.length === rowPaths.length && avail.every((it, i) => it.path === rowPaths[i]);
}

/** The item shown on a row, or null when the rows no longer match the playlist */
export function itemAtRow(items: PlItemRef[], row: number, path: string): PlItemRef | null {
    const it = availableItems(items)[row];
    return it && it.path === path ? it : null;
}

/** The playlist's item ids once its rows take `rowOrder` (the old row indices in their new order).
 *  Missing items keep their slots; null when `rowOrder` is not an order of every row. */
export function orderFromRows(items: PlItemRef[], rowOrder: number[]): string[] | null {
    const avail = availableItems(items);
    if (rowOrder.length !== avail.length) return null;
    const seen = new Set(rowOrder);
    if (seen.size !== avail.length || rowOrder.some(r => r < 0 || r >= avail.length)) return null;
    let next = 0;
    return items.map(it => (it.available ? avail[rowOrder[next++]].itemId : it.itemId));
}

/** Row indices 0..n-1 with the row at `from` moved to `to` (clamped) */
export function movedRowOrder(n: number, from: number, to: number): number[] {
    const order = Array.from({ length: n }, (_, i) => i);
    const target = Math.max(0, Math.min(n - 1, to));
    if (from < 0 || from >= n || target === from) return order;
    const [moved] = order.splice(from, 1);
    order.splice(target, 0, moved);
    return order;
}
