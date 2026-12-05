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
