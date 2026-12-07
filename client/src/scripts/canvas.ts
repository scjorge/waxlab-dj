// Drawing on a <canvas> that fills its wrapper, sharp on high-density screens
// (the player deck's waveforms, the Edit timeline)

/** Size `canvas` to its wrapper at the screen's pixel density and scale its context to CSS pixels.
 *  The context, the size in CSS pixels and the canvas; null when there is nothing to draw on (no canvas,
 *  hidden wrapper). */
export function fitCanvas(canvas: HTMLCanvasElement | null | undefined, wrap: HTMLElement | null | undefined) {
    if (!canvas || !wrap) return null;
    const w = wrap.clientWidth;
    const h = wrap.clientHeight;
    if (w <= 0 || h <= 0) return null;
    const dpr = window.devicePixelRatio || 1;
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
        canvas.width = Math.floor(w * dpr);
        canvas.height = Math.floor(h * dpr);
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return null;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    return { ctx, w, h, canvas };
}

/** The value of a colour token (`--accent`, `--bg-1`…) for drawing on a canvas, which cannot read
 *  `var()`. Read from the document root, so it follows the palette (ADR 005). */
export function token(name: string): string {
    return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}
