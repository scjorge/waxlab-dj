// DJ deck waveforms: the zoomed scrolling view (beat grid, cues, loop, centre playhead) and the
// whole-track overview, both drawn on canvases.
import { HOT_CUE_COLORS, waveColor, WaveThemeId } from '../../logic/playerDeck';
import { DeckState, WAVE_THEME_KEY } from './deckState';

export function createDeckRender(d: DeckState) {
    const {
        rt, scrollWrap, scrollCanvas, overviewWrap, overviewCanvas, durationSec, currentSec, zoomSec,
        loopActive, loopStartSec, loopEndSec, cuePointSec, hotCues, hotCueColors, gridOffsetSec, waveTheme,
        baseBpm
    } = d;

    function setWaveTheme(id: WaveThemeId) {
        waveTheme.value = id;
        try { localStorage.setItem(WAVE_THEME_KEY, id); } catch { /* storage unavailable */ }
        drawAll();
    }

    function drawScrollingWaveform() {
        const canvas = scrollCanvas.value;
        const wrap = scrollWrap.value;
        if (!canvas || !wrap) return;
        const w = wrap.clientWidth;
        const h = wrap.clientHeight;
        if (w <= 0 || h <= 0) return;
        const dpr = window.devicePixelRatio || 1;
        if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
            canvas.width = Math.floor(w * dpr);
            canvas.height = Math.floor(h * dpr);
        }
        const ctx = canvas.getContext('2d');
        if (!ctx) return;
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

        ctx.fillStyle = '#121316';
        ctx.fillRect(0, 0, w, h);

        const centerSec = currentSec.value;
        const halfWin = zoomSec.value * 0.5;
        const viewStart = centerSec - halfWin;
        const viewEnd = centerSec + halfWin;
        const pxPerSec = w / zoomSec.value;
        const midY = h * 0.5;

        // Loop region highlight
        if (loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null) {
            const lx0 = (loopStartSec.value - viewStart) * pxPerSec;
            const lx1 = (loopEndSec.value - viewStart) * pxPerSec;
            ctx.fillStyle = 'rgba(0, 210, 191, 0.18)';
            ctx.fillRect(lx0, 0, lx1 - lx0, h);
        }

        // Center hairline
        ctx.strokeStyle = 'rgba(255,255,255,0.07)';
        ctx.beginPath();
        ctx.moveTo(0, midY);
        ctx.lineTo(w, midY);
        ctx.stroke();

        // RGB Waveform (peak-max per pixel column to prevent aliasing / moire when zoomed out)
        if (rt.activeWave) {
            const { low, mid, high, bucketsPerSec } = rt.activeWave;
            const n = low.length;
            for (let x = 0; x < w; x++) {
                const t0 = viewStart + x / pxPerSec;
                const t1 = viewStart + (x + 1) / pxPerSec;
                if (t1 < 0 || t0 >= durationSec.value) continue;
                const i0 = Math.max(0, Math.floor(t0 * bucketsPerSec));
                const i1 = Math.min(n - 1, Math.max(i0, Math.floor(t1 * bucketsPerSec)));
                let l = 0;
                let m = 0;
                let hi = 0;
                for (let i = i0; i <= i1; i++) {
                    if (low[i] > l) l = low[i];
                    if (mid[i] > m) m = mid[i];
                    if (high[i] > hi) hi = high[i];
                }
                const amp = Math.min(1, Math.max(l, m, hi)) * (h * 0.44);
                if (amp < 0.5) continue;

                ctx.fillStyle = waveColor(waveTheme.value, l, m, hi);
                ctx.fillRect(x, midY - amp, 1, amp * 2);
            }
        }

        // Beatgrid
        const bpmVal = baseBpm.value;
        if (bpmVal > 0 && durationSec.value > 0) {
            const beatSec = 60 / bpmVal;
            const firstBeat = Math.floor((viewStart - gridOffsetSec.value) / beatSec);
            const lastBeat = Math.ceil((viewEnd - gridOffsetSec.value) / beatSec);
            ctx.font = 'bold 9px monospace';
            for (let b = firstBeat; b <= lastBeat; b++) {
                const bt = gridOffsetSec.value + b * beatSec;
                if (bt < 0 || bt > durationSec.value) continue;
                const x = (bt - viewStart) * pxPerSec;
                const isDownbeat = ((b % 4) + 4) % 4 === 0;
                ctx.strokeStyle = isDownbeat ? 'rgba(255,255,255,0.45)' : 'rgba(255,255,255,0.14)';
                ctx.beginPath();
                ctx.moveTo(x, 0);
                ctx.lineTo(x, h);
                ctx.stroke();
                if (isDownbeat && b >= 0) {
                    const barNum = Math.floor(b / 4) + 1;
                    ctx.fillStyle = 'rgba(255,255,255,0.65)';
                    ctx.fillText(String(barNum), x + 3, 10);
                }
            }
        }

        // Hot Cue flags
        for (let i = 0; i < 8; i++) {
            const hc = hotCues.value[i];
            if (hc === null || hc < viewStart || hc > viewEnd) continue;
            const hx = (hc - viewStart) * pxPerSec;
            const col = hotCueColors.value[i] || HOT_CUE_COLORS[i];
            ctx.strokeStyle = col;
            ctx.lineWidth = 1.5;
            ctx.beginPath();
            ctx.moveTo(hx, 0);
            ctx.lineTo(hx, h);
            ctx.stroke();
            ctx.fillStyle = col;
            ctx.fillRect(hx, 0, 14, 13);
            ctx.fillStyle = '#000';
            ctx.font = 'bold 9px monospace';
            ctx.fillText(String(i + 1), hx + 4, 10);
        }

        // Main CUE marker (bottom badge)
        if (cuePointSec.value !== null && cuePointSec.value >= viewStart && cuePointSec.value <= viewEnd) {
            const cx = (cuePointSec.value - viewStart) * pxPerSec;
            ctx.strokeStyle = '#f59e0b';
            ctx.lineWidth = 1.5;
            ctx.beginPath();
            ctx.moveTo(cx, 0);
            ctx.lineTo(cx, h);
            ctx.stroke();
            ctx.fillStyle = '#f59e0b';
            ctx.fillRect(cx, h - 13, 24, 13);
            ctx.fillStyle = '#000';
            ctx.font = 'bold 9px monospace';
            ctx.fillText('CUE', cx + 3, h - 3);
        }

        // Center Playhead
        ctx.strokeStyle = '#ffffff';
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.moveTo(w * 0.5, 0);
        ctx.lineTo(w * 0.5, h);
        ctx.stroke();
        ctx.lineWidth = 1;
    }

    function drawOverviewWaveform() {
        const canvas = overviewCanvas.value;
        const wrap = overviewWrap.value;
        if (!canvas || !wrap) return;
        const w = wrap.clientWidth;
        const h = wrap.clientHeight;
        if (w <= 0 || h <= 0) return;
        const dpr = window.devicePixelRatio || 1;
        if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
            canvas.width = Math.floor(w * dpr);
            canvas.height = Math.floor(h * dpr);
        }
        const ctx = canvas.getContext('2d');
        if (!ctx) return;
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

        ctx.fillStyle = '#0e0f12';
        ctx.fillRect(0, 0, w, h);

        if (rt.activeWave && durationSec.value > 0) {
            const { low, mid, high } = rt.activeWave;
            const n = low.length;
            for (let x = 0; x < w; x++) {
                const i0 = Math.max(0, Math.floor((x / w) * n));
                const i1 = Math.min(n - 1, Math.max(i0, Math.floor(((x + 1) / w) * n)));
                let l = 0;
                let m = 0;
                let hi = 0;
                for (let i = i0; i <= i1; i++) {
                    if (low[i] > l) l = low[i];
                    if (mid[i] > m) m = mid[i];
                    if (high[i] > hi) hi = high[i];
                }
                const amp = Math.min(1, Math.max(l, m, hi)) * (h - 2);
                ctx.fillStyle = waveColor(waveTheme.value, l, m, hi);
                ctx.fillRect(x, h - amp, 1, amp);
            }

            // Loop region
            if (loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null) {
                const lx0 = (loopStartSec.value / durationSec.value) * w;
                const lx1 = (loopEndSec.value / durationSec.value) * w;
                ctx.fillStyle = 'rgba(0, 210, 191, 0.28)';
                ctx.fillRect(lx0, 0, lx1 - lx0, h);
            }

            // Hot cues
            for (let i = 0; i < 8; i++) {
                const hc = hotCues.value[i];
                if (hc === null) continue;
                const hx = (hc / durationSec.value) * w;
                ctx.fillStyle = hotCueColors.value[i] || HOT_CUE_COLORS[i];
                ctx.fillRect(hx - 1, 0, 2, h);
            }

            // Main CUE marker
            if (cuePointSec.value !== null) {
                const cx = (cuePointSec.value / durationSec.value) * w;
                ctx.fillStyle = '#f59e0b';
                ctx.fillRect(cx - 1, 0, 2, h);
            }

            // Playhead
            const px = (currentSec.value / durationSec.value) * w;
            ctx.fillStyle = '#ffffff';
            ctx.fillRect(px - 1, 0, 2, h);
        }
    }

    function drawAll() {
        drawScrollingWaveform();
        drawOverviewWaveform();
    }

    return { setWaveTheme, drawAll };
}
export type DeckRender = ReturnType<typeof createDeckRender>;
