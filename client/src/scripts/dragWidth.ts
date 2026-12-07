// Resizing by dragging an edge: table columns (Explorer, Playlists) and side panels (Discovery,
// Playlists)

/** Follow the mouse from `e` until it is released: the new width (`grow` 1 when dragging right
 *  widens, -1 when dragging left does), within `min` and `max`, goes to `set`; `done` runs on
 *  release (to save the width). */
export function dragWidth(
    e: MouseEvent,
    opts: { start: number, min: number, max: number, grow: 1 | -1, set: (width: number) => void, done: () => void },
) {
    const startX = e.clientX;
    const onMove = (ev: MouseEvent) => {
        opts.set(Math.max(opts.min, Math.min(opts.max, opts.start + opts.grow * (ev.clientX - startX))));
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        opts.done();
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

/** A side panel's resize handle (a child of the panel, `e`'s target): from the panel's width on
 *  screen, at most `max` and a third of the page that holds it (the panels' CSS caps them at 33%),
 *  so the edge always follows the mouse. */
export function dragSidePanel(
    e: MouseEvent,
    opts: { min: number, max: number, set: (width: number) => void, done: () => void },
) {
    const panel = (e.currentTarget as HTMLElement | null)?.parentElement;
    const start = panel?.getBoundingClientRect().width ?? opts.min;
    const page = panel?.parentElement?.getBoundingClientRect().width ?? 0;
    const max = page > 0 ? Math.max(opts.min, Math.min(opts.max, page / 3)) : opts.max;
    dragWidth(e, { start, min: opts.min, max, grow: 1, set: (w) => opts.set(Math.round(w)), done: opts.done });
}
