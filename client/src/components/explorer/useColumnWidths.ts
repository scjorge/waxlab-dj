// Resizable explorer columns, persisted in localStorage.
import { ref } from 'vue';

type Col = 'ext' | 'size' | 'date';
const KEY = 'waxlab_exp_col_widths';

function load(): Record<Col, number> {
    try {
        const raw = localStorage.getItem(KEY);
        if (raw) {
            const p = JSON.parse(raw);
            return {
                ext: Math.max(48, Math.min(260, Number(p.ext) || 72)),
                size: Math.max(56, Math.min(260, Number(p.size) || 82)),
                date: Math.max(80, Math.min(320, Number(p.date) || 120)),
            };
        }
    } catch { /* storage unavailable */ }
    return { ext: 72, size: 82, date: 120 };
}

export function useColumnWidths() {
    const colWidths = ref(load());

    function startColResize(col: Col, e: MouseEvent) {
        const startX = e.clientX;
        const startW = colWidths.value[col];
        const minW = col === 'date' ? 80 : 48;
        const onMove = (ev: MouseEvent) => {
            colWidths.value[col] = Math.max(minW, Math.min(340, startW + (startX - ev.clientX)));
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
