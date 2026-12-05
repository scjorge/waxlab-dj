// Timeline canvas rendering (lanes, waveforms, clips, grid, selection, playhead), one frame at a time.
import { RULER_H, TRACK_H, clipTimelineDuration } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditRender(d: EditState & EditorLinks) {
    const {
        tracks, clips, activeTrackId, selectedClipIds, rangeSelection, marqueeBox, bufferCache, playing,
        playheadSec, markerSec, bpm, gridDiv, viewStart, viewEnd, canvasRef, canvasWrap, scrollY, fmtTime,
        $1t, t, rt,
    } = d;

    // draw() is called from many handlers (often several times per input event), so it only
    // schedules one render per animation frame. During playback, tick() reuses a cached copy
    // of everything except the playhead instead of repainting all lanes and waveforms.
    let drawRaf: number | undefined;

    let staticDirty = true;

    let playFrameCount = 0;

    const PLAY_FULL_REDRAW_EVERY = 15;

    function draw() {
        staticDirty = true;
        if (drawRaf !== undefined) return;
        drawRaf = requestAnimationFrame(() => {
            drawRaf = undefined;
            renderCanvas();
        });
    }

    function cancelScheduledDraw() {
        if (drawRaf !== undefined) {
            cancelAnimationFrame(drawRaf);
            drawRaf = undefined;
        }
    }

    /// Render for one playback frame: full repaint only when something else changed
    function renderPlaybackFrame() {
        const canvas = canvasRef.value;
        const wrap = canvasWrap.value;
        playFrameCount++;
        if (!canvas || !wrap || staticDirty || !rt.staticLayer
            || rt.staticLayer.width !== canvas.width || rt.staticLayer.height !== canvas.height
            || playFrameCount % PLAY_FULL_REDRAW_EVERY === 0) {
            cancelScheduledDraw();
            renderCanvas();
            return;
        }
        const ctx = canvas.getContext('2d');
        if (!ctx) return;
        const dpr = window.devicePixelRatio || 1;
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.drawImage(rt.staticLayer, 0, 0);
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        drawPlayhead(ctx, canvas.width / dpr, canvas.height / dpr);
    }

    function drawPlayhead(ctx: CanvasRenderingContext2D, w: number, h: number) {
        const px = d.xFromSec(playheadSec.value, w);
        ctx.strokeStyle = '#ffffff';
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.moveTo(px, 0);
        ctx.lineTo(px, h);
        ctx.stroke();
        ctx.fillStyle = '#ffffff';
        ctx.beginPath();
        ctx.moveTo(px - 5, 0);
        ctx.lineTo(px + 5, 0);
        ctx.lineTo(px, 8);
        ctx.closePath();
        ctx.fill();
        ctx.lineWidth = 1;
    }

    function renderCanvas() {
        staticDirty = false;
        const canvas = canvasRef.value;
        const wrap = canvasWrap.value;
        if (!canvas || !wrap) return;

        const dpr = window.devicePixelRatio || 1;
        const w = wrap.clientWidth;
        const h = wrap.clientHeight;
        if (w <= 0 || h <= 0) return;
        if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
            canvas.width = Math.floor(w * dpr);
            canvas.height = Math.floor(h * dpr);
        }

        const ctx = canvas.getContext('2d');
        if (!ctx) return;
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

        // Background
        ctx.fillStyle = '#121316';
        ctx.fillRect(0, 0, w, h);

        // Track lanes
        tracks.value.forEach((tr, ti) => {
            const y0 = RULER_H + ti * TRACK_H - scrollY.value;
            if (y0 + TRACK_H < RULER_H || y0 > h) return;
            const isActiveTrack = tr.id === activeTrackId.value;
            ctx.fillStyle = isActiveTrack ? '#1a1d22' : (ti % 2 === 0 ? '#141518' : '#121316');
            ctx.fillRect(0, y0, w, TRACK_H);
            if (isActiveTrack) {
                ctx.fillStyle = d.getTrackVerticalColor(tr);
                ctx.fillRect(0, y0, 3, TRACK_H);
            }
            ctx.strokeStyle = isActiveTrack ? 'rgba(0, 210, 191, 0.35)' : 'rgba(255, 255, 255, 0.06)';
            ctx.beginPath();
            ctx.moveTo(0, y0 + TRACK_H);
            ctx.lineTo(w, y0 + TRACK_H);
            ctx.stroke();
        });

        // Ruler (drawn over top of scrolled lanes so it stays sticky)
        ctx.fillStyle = '#141518';
        ctx.fillRect(0, 0, w, RULER_H);
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
        ctx.beginPath();
        ctx.moveTo(0, RULER_H);
        ctx.lineTo(w, RULER_H);
        ctx.stroke();

        // Adaptive Beat/Bar grid & Bar numbers + Time ruler (always visible at any zoom level)
        const span = Math.max(0.001, viewEnd.value - viewStart.value);
        const bpmVal = Number(bpm.value);
        if (Number.isFinite(bpmVal) && bpmVal > 0) {
            const beatSec = 60 / bpmVal;
            const barSec = beatSec * 4;
            let stepSec = beatSec * gridDiv.value;
            while (span / stepSec > 360) {
                stepSec *= 2;
            }
            const firstLine = Math.floor(viewStart.value / stepSec);
            const lastLine = Math.ceil(viewEnd.value / stepSec);
            for (let b = firstLine; b <= lastLine; b++) {
                const t = b * stepSec;
                if (t < 0) continue;
                const x = d.xFromSec(t, w);
                ctx.strokeStyle = 'rgba(255,255,255,0.06)';
                ctx.beginPath();
                ctx.moveTo(x, RULER_H);
                ctx.lineTo(x, h);
                ctx.stroke();
            }

            // Bar lines + bar numbers on top of ruler (adaptive to pixel spacing)
            let barStep = 1;
            while ((w * (barSec * barStep)) / span < 42) {
                barStep *= 2;
            }
            const showBeats = barStep === 1 && (w * beatSec) / span >= 34;
            const firstBar = Math.max(0, Math.floor(viewStart.value / barSec));
            const lastBar = Math.ceil(viewEnd.value / barSec);
            for (let b = firstBar; b <= lastBar; b++) {
                const t = b * barSec;
                const x = d.xFromSec(t, w);
                ctx.strokeStyle = b % barStep === 0 ? 'rgba(255,255,255,0.2)' : 'rgba(255,255,255,0.09)';
                ctx.beginPath();
                ctx.moveTo(x, b % barStep === 0 ? 0 : RULER_H);
                ctx.lineTo(x, h);
                ctx.stroke();
                if (b % barStep === 0) {
                    ctx.fillStyle = '#8e8e8e';
                    ctx.font = 'bold 10px monospace';
                    ctx.fillText(String(b + 1), x + 3, 12);
                }
                if (showBeats) {
                    ctx.fillStyle = '#8e8e8e';
                    ctx.font = '10px monospace';
                    for (let beat = 1; beat < 4; beat++) {
                        const bt = t + beat * beatSec;
                        if (bt < viewStart.value || bt > viewEnd.value) continue;
                        const bx = d.xFromSec(bt, w);
                        ctx.fillText(`${b + 1}.${beat + 1}`, bx + 2, 12);
                    }
                }
            }
        }

        // Time ruler ticks & labels on bottom half of ruler
        const timeSteps = [0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600];
        const targetTickSec = span / Math.max(4, Math.floor(w / 85));
        const timeStep = timeSteps.find(s => s >= targetTickSec) ?? 3600;
        const firstTick = Math.floor(viewStart.value / timeStep);
        const lastTick = Math.ceil(viewEnd.value / timeStep);
        ctx.fillStyle = '#8e8e8e';
        ctx.font = '10px monospace';
        for (let i = firstTick; i <= lastTick; i++) {
            const t = i * timeStep;
            if (t < 0) continue;
            const x = d.xFromSec(t, w);
            ctx.strokeStyle = '#555';
            ctx.beginPath();
            ctx.moveTo(x, RULER_H - 5);
            ctx.lineTo(x, RULER_H);
            ctx.stroke();
            const totalSec = Math.floor(t);
            const h = Math.floor(totalSec / 3600);
            const m = Math.floor((totalSec % 3600) / 60);
            const s = totalSec % 60;
            const label = h > 0
                ? `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
                : `${m}:${String(s).padStart(2, '0')}`;
            ctx.fillText(label, x + 3, 27);
        }

        // Clip clips & overlays below the sticky ruler
        ctx.save();
        ctx.beginPath();
        ctx.rect(0, RULER_H, w, Math.max(0, h - RULER_H));
        ctx.clip();

        // Clips (later items in clips.value are drawn on top / in front)
        for (let ci = 0; ci < clips.value.length; ci++) {
            const c = clips.value[ci];
            const ti = tracks.value.findIndex(t => t.id === c.trackId);
            if (ti === -1) continue;
            const tr = tracks.value[ti];
            const len = clipTimelineDuration(c);
            const cx = d.xFromSec(c.timelineStart, w);
            const cw = d.xFromSec(c.timelineStart + len, w) - cx;
            if (cx + cw < 0 || cx > w) continue;

            const cy = RULER_H + ti * TRACK_H - scrollY.value + 4;
            const ch = TRACK_H - 8;
            if (cy + ch < RULER_H || cy > h) continue;
            const headH = 18;
            const waveH = ch - headH;
            const isSel = selectedClipIds.value.includes(c.id);
            const cEnd = c.timelineStart + len;
            const isInFrontOfOther = clips.value.some((other, oi) => {
                if (oi >= ci || other.trackId !== c.trackId) return false;
                const oEnd = other.timelineStart + clipTimelineDuration(other);
                return c.timelineStart < oEnd - 0.002 && cEnd > other.timelineStart + 0.002;
            });

            // Clip body (semi-transparent so grid shows through, darker & shadowed when overlapping in front)
            const audible = d.isTrackAudible(tr);
            ctx.save();
            if (isInFrontOfOther || isSel) {
                ctx.shadowColor = isSel ? 'rgba(0, 210, 191, 0.45)' : 'rgba(0, 0, 0, 0.75)';
                ctx.shadowBlur = isSel ? 10 : 8;
                ctx.shadowOffsetX = isInFrontOfOther ? -2 : 0;
            }
            ctx.fillStyle = isInFrontOfOther
                ? (audible ? 'rgba(28, 32, 38, 0.80)' : 'rgba(35, 35, 35, 0.65)')
                : (audible ? 'rgba(38, 42, 48, 0.52)' : 'rgba(45, 45, 45, 0.35)');
            ctx.fillRect(cx, cy, cw, ch);
            ctx.restore();

            // Clip header
            const clipColor = c.color || tr.color;
            ctx.fillStyle = clipColor;
            ctx.fillRect(cx, cy, cw, headH);
            if (isSel) {
                ctx.fillStyle = 'rgba(255, 255, 255, 0.25)';
                ctx.fillRect(cx, cy, cw, headH);
            }
            ctx.fillStyle = '#000';
            ctx.font = 'bold 11px sans-serif';
            if (cw > 24) {
                ctx.save();
                ctx.beginPath();
                ctx.rect(cx + 3, cy, cw - 6, headH);
                ctx.clip();
                ctx.fillText(c.name, cx + 4, cy + 13);
                ctx.restore();
            }

            // Waveform inside clip (uses lightweight peaksCache so graphics never disappear on AudioBuffer eviction)
            const pk = d.peaksCache.get(c.path);
            const buf = pk ? undefined : bufferCache.get(c.path);
            if (!pk && !buf && !d.peakPromises.has(c.path) && !d.peakFailures.has(c.path)) {
                d.loadPeaks(c.path).then(() => draw());
            }
            if ((pk || buf) && cw > 2) {
                const gainScale = Math.min(2.2, Math.pow(10, (c.gainDb + tr.volumeDb) / 20));
                const midY = cy + headH + waveH / 2;
                const drawStart = Math.max(0, Math.floor(cx));
                const drawEnd = Math.min(w, Math.ceil(cx + cw));
                ctx.fillStyle = tr.muted ? '#777' : clipColor;
                const srcLen = Math.max(0.05, c.trimEnd - c.trimStart);

                if (pk && pk.duration > 0) {
                    const { peaks, bins, duration, rms } = pk;
                    const amp = waveH * 0.44;
                    // One column per device pixel: sharp on Retina instead of 2px-wide steps
                    const dpr = Math.max(1, Math.min(3, Math.round(window.devicePixelRatio || 1)));
                    const colW = 1 / dpr;
                    const n = Math.max(0, Math.ceil((drawEnd - drawStart) * dpr));
                    const mins = new Float32Array(n);
                    const maxs = new Float32Array(n);
                    const rmss = rms ? new Float32Array(n) : undefined;
                    const cwSafe = Math.max(1, cw);
                    for (let k = 0; k < n; k++) {
                        const x0 = drawStart + k * colW;
                        const bf0 = ((c.trimStart + ((x0 - cx) / cwSafe) * srcLen) / duration) * bins;
                        const bf1 = ((c.trimStart + ((x0 + colW - cx) / cwSafe) * srcLen) / duration) * bins;
                        let min: number;
                        let max: number;
                        let r = 0;
                        if (bf1 - bf0 < 1) {
                            // Zoomed in past the peak resolution: interpolate instead of drawing steps
                            const pos = Math.max(0, Math.min(bins - 1, (bf0 + bf1) / 2 - 0.5));
                            const i0 = Math.floor(pos);
                            const i1 = Math.min(bins - 1, i0 + 1);
                            const f = pos - i0;
                            min = peaks[i0 * 2] + (peaks[i1 * 2] - peaks[i0 * 2]) * f;
                            max = peaks[i0 * 2 + 1] + (peaks[i1 * 2 + 1] - peaks[i0 * 2 + 1]) * f;
                            if (rms) r = rms[i0] + (rms[i1] - rms[i0]) * f;
                        } else {
                            const b0 = Math.max(0, Math.min(bins - 1, Math.floor(bf0)));
                            const b1 = Math.max(b0 + 1, Math.min(bins, Math.ceil(bf1)));
                            min = 1;
                            max = -1;
                            let sq = 0;
                            for (let b = b0; b < b1; b++) {
                                const lo = peaks[b * 2];
                                const hi = peaks[b * 2 + 1];
                                if (lo < min) min = lo;
                                if (hi > max) max = hi;
                                if (rms) sq += rms[b] * rms[b];
                            }
                            if (min > max) { min = 0; max = 0; }
                            if (rms) r = Math.sqrt(sq / (b1 - b0));
                        }
                        mins[k] = min;
                        maxs[k] = max;
                        if (rmss) rmss[k] = r;
                    }
                    // Peaks as a darker opaque envelope (the grid must not show through the
                    // waveform), RMS in the full clip color as the body, like a DAW waveform
                    const baseColor = tr.muted ? '#777777' : clipColor;
                    ctx.fillStyle = rmss ? d.shadeColor(baseColor, 0.45) : baseColor;
                    for (let k = 0; k < n; k++) {
                        const yt = midY - Math.min(1, maxs[k] * gainScale) * amp;
                        const yb = midY - Math.max(-1, mins[k] * gainScale) * amp;
                        ctx.fillRect(drawStart + k * colW, yt, colW, Math.max(colW, yb - yt));
                    }
                    if (rmss) {
                        ctx.fillStyle = baseColor;
                        for (let k = 0; k < n; k++) {
                            const h = Math.min(1, rmss[k] * gainScale * 1.15) * amp;
                            if (h < 0.25) continue;
                            ctx.fillRect(drawStart + k * colW, midY - h, colW, h * 2);
                        }
                    }
                } else if (buf) {
                    const data = buf.getChannelData(0);
                    const sr = buf.sampleRate;
                    for (let px = drawStart; px < drawEnd; px++) {
                        const frac = (px - cx) / Math.max(1, cw);
                        const fileSec = c.trimStart + frac * srcLen;
                        const s0 = Math.max(0, Math.floor(fileSec * sr));
                        const s1 = Math.min(data.length, s0 + Math.max(1, Math.floor((srcLen / Math.max(1, cw)) * sr)));
                        let min = 1;
                        let max = -1;
                        const step = Math.max(1, Math.floor((s1 - s0) / 10));
                        for (let i = s0; i < s1; i += step) {
                            const v = data[i];
                            if (v < min) min = v;
                            if (v > max) max = v;
                        }
                        if (min > max) { min = 0; max = 0; }
                        const yt = midY - Math.min(1, max * gainScale) * (waveH * 0.44);
                        const yb = midY - Math.max(-1, min * gainScale) * (waveH * 0.44);
                        ctx.fillRect(px, yt, 1, Math.max(1, yb - yt));
                    }
                }
            }

            // Fade-in & Fade-out lines
            const fix = d.xFromSec(c.timelineStart + c.fadeIn, w);
            const fox = d.xFromSec(c.timelineStart + len - c.fadeOut, w);
            ctx.strokeStyle = '#ffffff';
            ctx.lineWidth = 1.5;
            ctx.beginPath();
            ctx.moveTo(cx, cy + ch);
            ctx.lineTo(fix, cy + headH + 2);
            ctx.lineTo(fox, cy + headH + 2);
            ctx.lineTo(cx + cw, cy + ch);
            ctx.stroke();
            ctx.fillStyle = '#ffffff';
            ctx.fillRect(fix - 3, cy + headH, 6, 6);
            ctx.fillRect(fox - 3, cy + headH, 6, 6);

            // Selection / Front-clip border
            if (isSel) {
                ctx.fillStyle = 'rgba(0, 210, 191, 0.08)';
                ctx.fillRect(cx, cy + headH, cw, waveH);
                ctx.strokeStyle = '#ffffff';
                ctx.lineWidth = 2.5;
                ctx.strokeRect(cx, cy, cw, ch);
            } else if (isInFrontOfOther) {
                ctx.strokeStyle = 'rgba(255, 255, 255, 0.55)';
                ctx.lineWidth = 1.5;
                ctx.strokeRect(cx, cy, cw, ch);
            } else {
                ctx.strokeStyle = 'rgba(255,255,255,0.22)';
                ctx.lineWidth = 1;
                ctx.strokeRect(cx, cy, cw, ch);
            }
            ctx.lineWidth = 1;
        }

        // Marquee multi-track box selection
        if (marqueeBox.value) {
            const { x0, y0, x1, y1 } = marqueeBox.value;
            ctx.fillStyle = 'rgba(0, 210, 255, 0.14)';
            ctx.fillRect(x0, y0, x1 - x0, y1 - y0);
            ctx.strokeStyle = '#00d2ff';
            ctx.lineWidth = 1;
            ctx.setLineDash([4, 3]);
            ctx.strokeRect(x0, y0, x1 - x0, y1 - y0);
            ctx.setLineDash([]);
        }

        // Time range selection overlay (DAW style)
        if (rangeSelection.value && rangeSelection.value.endSec > rangeSelection.value.startSec) {
            const ti = tracks.value.findIndex(t => t.id === rangeSelection.value!.trackId);
            if (ti !== -1) {
                const rx0 = d.xFromSec(rangeSelection.value.startSec, w);
                const rx1 = d.xFromSec(rangeSelection.value.endSec, w);
                const ry = RULER_H + ti * TRACK_H - scrollY.value;
                ctx.fillStyle = 'rgba(0, 210, 255, 0.22)';
                ctx.fillRect(rx0, ry, rx1 - rx0, TRACK_H);
                ctx.strokeStyle = '#00d2ff';
                ctx.lineWidth = 1.5;
                ctx.strokeRect(rx0, ry, rx1 - rx0, TRACK_H);
                ctx.fillStyle = '#00d2ff';
                const handleH = 18;
                const handleY = ry + (TRACK_H - handleH) / 2;
                ctx.fillRect(rx0 - 2, handleY, 4, handleH);
                ctx.fillRect(rx1 - 2, handleY, 4, handleH);
                ctx.lineWidth = 1;
            }
        }

        // Track lane name pills on bottom edge of timeline when Explorer / Playlists is active in left sidebar
        if (d.leftPanelMode.value !== 'tracks') {
            tracks.value.forEach((tr, ti) => {
                const y0 = RULER_H + ti * TRACK_H - scrollY.value;
                if (y0 + TRACK_H < RULER_H || y0 > h) return;
                const label = d.formatTrackDisplayName(tr.name);
                ctx.font = 'bold 11px sans-serif';
                const tw = Math.min(180, Math.ceil(ctx.measureText(label).width));
                const pillW = tw + 18;
                const pillH = 18;
                const pillY = y0 + TRACK_H - pillH - 4;
                ctx.fillStyle = 'rgba(18, 19, 22, 0.82)';
                ctx.fillRect(6, pillY, pillW, pillH);
                ctx.fillStyle = d.getTrackVerticalColor(tr);
                ctx.fillRect(6, pillY, 3, pillH);
                ctx.fillStyle = '#e5e7eb';
                ctx.fillText(label, 14, pillY + 13, tw);
            });
        }

        // External track drag-and-drop insertion overlay
        if (d.externalDrag.value?.active && d.externalDrag.value.overCanvas) {
            const ti = d.externalDrag.value.targetTrackIdx;
            const y0 = RULER_H + ti * TRACK_H - scrollY.value;
            const dx = Math.max(0, Math.min(w, d.xFromSec(d.externalDrag.value.targetSec, w)));
            const dropCol = $1t.settings.value.primaryColor || '#00D2BF';
            ctx.fillStyle = 'rgba(0, 210, 191, 0.14)';
            ctx.fillRect(0, y0 + 1, w, TRACK_H - 2);
            ctx.strokeStyle = dropCol;
            ctx.lineWidth = 1.5;
            ctx.setLineDash([5, 4]);
            ctx.strokeRect(1, y0 + 1, w - 2, TRACK_H - 2);
            ctx.setLineDash([]);

            ctx.lineWidth = 2;
            ctx.beginPath();
            ctx.moveTo(dx, y0);
            ctx.lineTo(dx, y0 + TRACK_H);
            ctx.stroke();

            const targetLabel = `${tracks.value[ti]?.name || t('edit.newTrackDrop')} · ${fmtTime(d.externalDrag.value.targetSec)}`;
            ctx.font = 'bold 11px monospace';
            const pillW = Math.min(240, ctx.measureText(targetLabel).width + 14);
            const pillX = dx + 8 + pillW > w ? Math.max(4, dx - pillW - 8) : dx + 8;
            const pillY = Math.max(RULER_H + 4, y0 + 8);
            ctx.fillStyle = 'rgba(15, 17, 21, 0.92)';
            ctx.fillRect(pillX, pillY, pillW, 20);
            ctx.strokeStyle = dropCol;
            ctx.lineWidth = 1;
            ctx.strokeRect(pillX, pillY, pillW, 20);
            ctx.fillStyle = '#ffffff';
            ctx.fillText(targetLabel, pillX + 7, pillY + 14, pillW - 14);
            ctx.lineWidth = 1;
        }

        ctx.restore();

        // Edit / Marker cursor (Audacity-style)
        const primaryCol = $1t.settings.value.primaryColor || '#00D2BF';
        const mx = d.xFromSec(markerSec.value, w);
        ctx.strokeStyle = primaryCol;
        ctx.lineWidth = 1.5;
        ctx.setLineDash([4, 3]);
        ctx.beginPath();
        ctx.moveTo(mx, RULER_H);
        ctx.lineTo(mx, h);
        ctx.stroke();
        ctx.setLineDash([]);
        ctx.fillStyle = primaryCol;
        ctx.beginPath();
        ctx.moveTo(mx, RULER_H - 6);
        ctx.lineTo(mx + 5, RULER_H);
        ctx.lineTo(mx, RULER_H + 6);
        ctx.lineTo(mx - 5, RULER_H);
        ctx.closePath();
        ctx.fill();

        // Keep a copy of everything but the playhead for cheap playback frames
        if (playing.value) {
            if (!rt.staticLayer) rt.staticLayer = document.createElement('canvas');
            if (rt.staticLayer.width !== canvas.width || rt.staticLayer.height !== canvas.height) {
                rt.staticLayer.width = canvas.width;
                rt.staticLayer.height = canvas.height;
            }
            const sctx = rt.staticLayer.getContext('2d');
            if (sctx) {
                sctx.setTransform(1, 0, 0, 1, 0, 0);
                sctx.clearRect(0, 0, rt.staticLayer.width, rt.staticLayer.height);
                sctx.drawImage(canvas, 0, 0);
            }
        }

        drawPlayhead(ctx, w, h);
    }

    return {
        PLAY_FULL_REDRAW_EVERY, draw, cancelScheduledDraw, renderPlaybackFrame, drawPlayhead, renderCanvas,
    };
}
export type EditRender = ReturnType<typeof createEditRender>;
