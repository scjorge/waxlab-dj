// Resizable columns of the playlist table, persisted in localStorage.
import { ref } from 'vue';
import type { ResizableCol } from './context';

const KEY = 'waxlab_pl_col_widths';
const LIMITS: Record<ResizableCol, [number, number, number]> = {
    // min, max, default
    title: [100, 600, 260],
    artist: [80, 450, 190],
    genre: [70, 300, 120],
    bpm: [52, 160, 72],
    key: [52, 160, 68],
    energy: [68, 160, 96],
    mood: [72, 200, 105],
    comments: [90, 450, 180],
    duration: [60, 180, 80],
};

function load(): Record<ResizableCol, number> {
    const out = {} as Record<ResizableCol, number>;
    let saved: Record<string, unknown> = {};
    try { saved = JSON.parse(localStorage.getItem(KEY) || '{}'); } catch { /* bad or no saved widths */ }
    for (const [col, [min, max, def]] of Object.entries(LIMITS) as [ResizableCol, [number, number, number]][]) {
        out[col] = Math.max(min, Math.min(max, Number(saved[col]) || def));
    }
    return out;
}

export function usePlaylistColumns() {
    const colWidths = ref(load());

    function startColResize(col: ResizableCol, e: MouseEvent) {
        const startX = e.clientX;
        const startW = colWidths.value[col];
        const minW = ['bpm', 'key', 'duration', 'energy'].includes(col) ? 52 : 72;
        const onMove = (ev: MouseEvent) => {
            colWidths.value[col] = Math.max(minW, Math.min(600, startW + (ev.clientX - startX)));
        };
        const onUp = () => {
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
            try { localStorage.setItem(KEY, JSON.stringify(colWidths.value)); } catch { /* storage unavailable */ }
        };
        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    return { colWidths, startColResize };
}
