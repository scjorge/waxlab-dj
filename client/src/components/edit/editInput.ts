// Timeline mouse input: zoom, playhead / marker, range and marquee selection, moving and trimming
// clips, panning, with auto-scroll at the edges.
import { RULER_H, TRACK_H, DawClip, clipTempoRatio, clipTimelineDuration, EditSnapshot, DragMode } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditInput(d: EditState & EditorLinks) {
    const {
        tracks, clips, activeTrackId, selectedClipIds, rangeSelection, marqueeBox, cloneSnapshot,
        pushHistory, playing, playheadSec, markerSec, viewStart, viewEnd, canvasRef, scrollY,
        arrangementEndSec, rt,
    } = d;

    function zoomIn() {
        const span = viewEnd.value - viewStart.value;
        const center = (playheadSec.value >= viewStart.value && playheadSec.value <= viewEnd.value)
            ? playheadSec.value
            : (viewStart.value + viewEnd.value) / 2;
        const nextSpan = Math.max(0.25, span * 0.65);
        viewStart.value = Math.max(0, center - nextSpan / 2);
        viewEnd.value = viewStart.value + nextSpan;
        d.draw();
    }

    function zoomOut() {
        const span = viewEnd.value - viewStart.value;
        const maxSpan = Math.max(300, arrangementEndSec.value * 2.5);
        const nextSpan = Math.min(maxSpan, span / 0.65);
        viewStart.value = Math.max(0, viewStart.value - (nextSpan - span) / 2);
        viewEnd.value = viewStart.value + nextSpan;
        d.draw();
    }

    function zoomFit() {
        viewStart.value = 0;
        viewEnd.value = Math.max(15, arrangementEndSec.value * 1.08);
        d.draw();
    }

    function onCanvasWheel(e: WheelEvent) {
        if (!canvasRef.value) return;
        if (d.isAltScroll(e)) {
            d.setScrollY(scrollY.value + d.wheelDeltaPx(e));
            return;
        }
        const scale = e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? 400 : 1;
        const dx = e.deltaX * scale;
        const dy = e.deltaY * scale;
        const rect = canvasRef.value.getBoundingClientRect();
        const span = viewEnd.value - viewStart.value;
        if (e.shiftKey || Math.abs(dx) > Math.abs(dy)) {
            const delta = ((dx || dy) / rect.width) * span * 0.5;
            viewStart.value = Math.max(0, viewStart.value + delta);
            viewEnd.value = viewStart.value + span;
        } else {
            const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
            const anchor = viewStart.value + ratio * span;
            const factor = dy > 0 ? 1.2 : 0.8;
            const maxSpan = Math.max(300, arrangementEndSec.value * 2.5);
            const nextSpan = Math.max(0.25, Math.min(maxSpan, span * factor));
            viewStart.value = Math.max(0, anchor - ratio * nextSpan);
            viewEnd.value = viewStart.value + nextSpan;
        }
        d.draw();
    }

    function xFromSec(sec: number, w: number): number {
        return ((sec - viewStart.value) / Math.max(0.001, viewEnd.value - viewStart.value)) * w;
    }

    function secFromX(x: number, w: number): number {
        return viewStart.value + (x / Math.max(1, w)) * (viewEnd.value - viewStart.value);
    }

    let dragMode: DragMode = null;

    let dragClip: DawClip | null = null;

    let dragStartSec = 0;

    let dragStartX = 0;

    let dragStartY = 0;

    let panOrigViewStart = 0;

    let panOrigViewEnd = 60;

    let dragTrackId = '';

    let dragOrigTrackIdx = 0;

    let origTimelineStart = 0;

    let origTrimStart = 0;

    let origTrimEnd = 0;

    let dragOrigClips: { clip: DawClip; origStart: number; origTrackIdx: number }[] = [];

    let marqueeBaseIds: string[] = [];

    let dragSnapshot: EditSnapshot | null = null;

    let pendingClickCollapseId: string | null = null;

    let dragMoved = false;

    let lastDragClientX = 0;

    let lastDragClientY = 0;

    let autoScrollRaf: number | undefined;

    function startWindowDragListeners() {
        window.addEventListener('mousemove', onCanvasMouseMove);
        window.addEventListener('mouseup', onCanvasMouseUp);
    }

    function stopAutoScroll() {
        if (autoScrollRaf) {
            cancelAnimationFrame(autoScrollRaf);
            autoScrollRaf = undefined;
        }
    }

    function autoScrollTick() {
        if (!canvasRef.value || (dragMode !== 'move' && dragMode !== 'marquee')) {
            autoScrollRaf = undefined;
            return;
        }
        const rect = canvasRef.value.getBoundingClientRect();
        const y = lastDragClientY - rect.top;
        const topZone = RULER_H + 24;
        const bottomZone = rect.height - 24;
        let deltaY = 0;
        if (y < topZone) {
            deltaY = -Math.min(18, Math.max(4, (topZone - y) * 0.25));
        } else if (y > bottomZone) {
            deltaY = Math.min(18, Math.max(4, (y - bottomZone) * 0.25));
        }
        if (deltaY !== 0) {
            const prevY = scrollY.value;
            d.setScrollY(prevY + deltaY);
            const applied = scrollY.value - prevY;
            if (applied !== 0) {
                if (dragMode === 'marquee') dragStartY -= applied;
                applyDragAt(lastDragClientX, lastDragClientY);
            }
        }
        autoScrollRaf = requestAnimationFrame(autoScrollTick);
    }

    function onCanvasMouseDown(e: MouseEvent) {
        if (!canvasRef.value) return;
        const rect = canvasRef.value.getBoundingClientRect();
        const x = e.clientX - rect.left;
        const y = e.clientY - rect.top;
        const w = rect.width;
        lastDragClientX = e.clientX;
        lastDragClientY = e.clientY;
        startWindowDragListeners();

        if (e.button === 2) {
            e.preventDefault();
            dragMode = 'pan';
            dragStartX = x;
            panOrigViewStart = viewStart.value;
            panOrigViewEnd = viewEnd.value;
            return;
        }
        if (e.button !== 0) return;

        const multiKey = e.ctrlKey || e.metaKey;

        if (y < RULER_H) {
            dragMode = 'playhead';
            playheadSec.value = Math.max(0, secFromX(x, w));
            if (playing.value) {
                rt.playFromPlayheadOnce = false;
                d.startPlayback();
            } else {
                rt.playFromPlayheadOnce = true;
                d.draw();
            }
            return;
        }

        const mx = xFromSec(markerSec.value, w);
        if (!multiKey && y >= RULER_H && y <= RULER_H + 10 && Math.abs(x - mx) <= 8) {
            dragMode = 'marker';
            markerSec.value = Math.max(0, d.snap(secFromX(x, w)));
            rt.playFromPlayheadOnce = false;
            d.draw();
            return;
        }

        const trackIdx = Math.floor((y - RULER_H + scrollY.value) / TRACK_H);
        const tr = tracks.value[trackIdx];
        const clickSec = secFromX(x, w);

        if (tr) {
            activeTrackId.value = tr.id;
            if (rangeSelection.value && rangeSelection.value.trackId === tr.id && rangeSelection.value.endSec > rangeSelection.value.startSec) {
                const rx0 = xFromSec(rangeSelection.value.startSec, w);
                const rx1 = xFromSec(rangeSelection.value.endSec, w);
                if (Math.abs(x - rx0) <= 8) {
                    dragMode = 'rangeL';
                    dragTrackId = tr.id;
                    dragStartSec = rangeSelection.value.endSec;
                    d.draw();
                    return;
                }
                if (Math.abs(x - rx1) <= 8) {
                    dragMode = 'rangeR';
                    dragTrackId = tr.id;
                    dragStartSec = rangeSelection.value.startSec;
                    d.draw();
                    return;
                }
                if (e.shiftKey) {
                    const curSnapped = Math.max(0, d.snap(clickSec));
                    const distL = Math.abs(curSnapped - rangeSelection.value.startSec);
                    const distR = Math.abs(curSnapped - rangeSelection.value.endSec);
                    if (distL < distR) {
                        dragMode = 'rangeL';
                        dragStartSec = rangeSelection.value.endSec;
                    } else {
                        dragMode = 'rangeR';
                        dragStartSec = rangeSelection.value.startSec;
                    }
                    dragTrackId = tr.id;
                    rangeSelection.value = {
                        trackId: tr.id,
                        startSec: Math.min(dragStartSec, curSnapped),
                        endSec: Math.max(dragStartSec, curSnapped),
                    };
                    markerSec.value = rangeSelection.value.startSec;
                    rt.playFromPlayheadOnce = false;
                    d.draw();
                    return;
                }
            }
            const edgeTolSec = (7 / Math.max(1, w)) * Math.max(0.001, viewEnd.value - viewStart.value);
            const revClips = [...clips.value].reverse();
            const hit = revClips.find(c => {
                if (c.trackId !== tr.id) return false;
                const end = c.timelineStart + clipTimelineDuration(c);
                return clickSec >= c.timelineStart && clickSec <= end;
            }) ?? revClips.find(c => {
                if (c.trackId !== tr.id) return false;
                const end = c.timelineStart + clipTimelineDuration(c);
                return clickSec >= c.timelineStart - edgeTolSec && clickSec <= end + edgeTolSec;
            });

            const laneTop = RULER_H + trackIdx * TRACK_H - scrollY.value + 4;
            const headBottom = laneTop + 18;
            pendingClickCollapseId = null;
            dragMoved = false;
            dragStartX = x;
            dragStartY = y;

            if (hit) {
                const onHeader = y >= laneTop && y <= headBottom;
                if (multiKey) {
                    if (selectedClipIds.value.includes(hit.id)) {
                        selectedClipIds.value = selectedClipIds.value.filter(id => id !== hit.id);
                    } else {
                        selectedClipIds.value = [...selectedClipIds.value, hit.id];
                        d.bringClipToFront(hit.id);
                    }
                    rangeSelection.value = undefined;
                    if (!selectedClipIds.value.includes(hit.id)) {
                        d.draw();
                        return;
                    }
                } else if (onHeader && selectedClipIds.value.length > 1 && selectedClipIds.value.includes(hit.id)) {
                    pendingClickCollapseId = hit.id;
                    d.bringClipToFront(hit.id);
                } else {
                    selectedClipIds.value = [hit.id];
                    d.bringClipToFront(hit.id);
                }

                dragClip = hit;
                dragStartSec = clickSec;
                dragOrigTrackIdx = trackIdx;
                origTimelineStart = hit.timelineStart;
                origTrimStart = hit.trimStart;
                origTrimEnd = hit.trimEnd;

                const hitLen = clipTimelineDuration(hit);
                const sx = xFromSec(hit.timelineStart, w);
                const ex = xFromSec(hit.timelineStart + hitLen, w);
                const fix = xFromSec(hit.timelineStart + hit.fadeIn, w);
                const fox = xFromSec(hit.timelineStart + hitLen - hit.fadeOut, w);

                if (!multiKey && y >= laneTop && y <= headBottom + 8 && Math.abs(x - fix) < 8) {
                    dragSnapshot = cloneSnapshot();
                    dragMode = 'fadeIn';
                    d.draw();
                    return;
                }
                if (!multiKey && y >= laneTop && y <= headBottom + 8 && Math.abs(x - fox) < 8) {
                    dragSnapshot = cloneSnapshot();
                    dragMode = 'fadeOut';
                    d.draw();
                    return;
                }
                if (!multiKey && Math.abs(x - sx) < 7) {
                    dragSnapshot = cloneSnapshot();
                    dragMode = 'trimL';
                    d.draw();
                    return;
                }
                if (!multiKey && Math.abs(x - ex) < 7) {
                    dragSnapshot = cloneSnapshot();
                    dragMode = 'trimR';
                    d.draw();
                    return;
                }
                if (y >= laneTop && y <= headBottom) {
                    dragSnapshot = cloneSnapshot();
                    dragMode = 'move';
                    rangeSelection.value = undefined;
                    dragOrigClips = clips.value
                        .filter(c => selectedClipIds.value.includes(c.id))
                        .map(c => ({
                            clip: c,
                            origStart: c.timelineStart,
                            origTrackIdx: Math.max(0, tracks.value.findIndex(t => t.id === c.trackId)),
                        }));
                    d.draw();
                    return;
                }
                if (multiKey) {
                    d.draw();
                    return;
                }

                // Dragging on the waveform body creates a DAW range selection on this track
                dragMode = 'select';
                dragTrackId = tr.id;
                const snapped = Math.max(0, d.snap(clickSec));
                dragStartSec = snapped;
                rangeSelection.value = { trackId: tr.id, startSec: snapped, endSec: snapped };
                markerSec.value = snapped;
                rt.playFromPlayheadOnce = false;
                d.draw();
                return;
            }
        }

        // Dragging from outside any clip (empty lane or below tracks) grabs the marker or starts a multi-track marquee box
        if (!multiKey && Math.abs(x - mx) <= 6) {
            dragMode = 'marker';
            markerSec.value = Math.max(0, d.snap(secFromX(x, w)));
            rt.playFromPlayheadOnce = false;
            d.draw();
            return;
        }
        rangeSelection.value = undefined;
        marqueeBaseIds = multiKey ? [...selectedClipIds.value] : [];
        if (!multiKey) selectedClipIds.value = [];
        dragMode = 'marquee';
        dragStartX = x;
        dragStartY = y;
        marqueeBox.value = { x0: x, y0: y, x1: x, y1: y };
        d.draw();
    }

    function updateMarqueeSelection(w: number) {
        if (!marqueeBox.value) return;
        const { x0, y0, x1, y1 } = marqueeBox.value;
        const hitIds: string[] = [];
        for (const c of clips.value) {
            const ti = tracks.value.findIndex(t => t.id === c.trackId);
            if (ti === -1) continue;
            const cy0 = RULER_H + ti * TRACK_H - scrollY.value + 4;
            const cy1 = cy0 + TRACK_H - 8;
            const cx0 = xFromSec(c.timelineStart, w);
            const cx1 = xFromSec(c.timelineStart + clipTimelineDuration(c), w);
            if (cx1 >= x0 && cx0 <= x1 && cy1 >= y0 && cy0 <= y1) {
                hitIds.push(c.id);
            }
        }
        const merged = new Set([...marqueeBaseIds, ...hitIds]);
        selectedClipIds.value = Array.from(merged);
    }

    function onCanvasMouseMove(e: MouseEvent) {
        if (!canvasRef.value) return;
        if (!dragMode) {
            const rect = canvasRef.value.getBoundingClientRect();
            const x = e.clientX - rect.left;
            const y = e.clientY - rect.top;
            const mx = xFromSec(markerSec.value, rect.width);
            if (y >= RULER_H && y <= RULER_H + 10 && Math.abs(x - mx) <= 8) {
                canvasRef.value.style.cursor = 'ew-resize';
                return;
            }
            if (rangeSelection.value && rangeSelection.value.endSec > rangeSelection.value.startSec) {
                const ti = Math.floor((y - RULER_H + scrollY.value) / TRACK_H);
                const tr = tracks.value[ti];
                if (tr && tr.id === rangeSelection.value.trackId) {
                    const rx0 = xFromSec(rangeSelection.value.startSec, rect.width);
                    const rx1 = xFromSec(rangeSelection.value.endSec, rect.width);
                    if (Math.abs(x - rx0) <= 8 || Math.abs(x - rx1) <= 8) {
                        canvasRef.value.style.cursor = 'ew-resize';
                        return;
                    }
                }
            }
            canvasRef.value.style.cursor = '';
            return;
        }
        lastDragClientX = e.clientX;
        lastDragClientY = e.clientY;
        applyDragAt(e.clientX, e.clientY);
        if ((dragMode === 'move' || dragMode === 'marquee') && !autoScrollRaf) {
            const rect = canvasRef.value.getBoundingClientRect();
            const y = e.clientY - rect.top;
            if (y < RULER_H + 24 || y > rect.height - 24) {
                autoScrollRaf = requestAnimationFrame(autoScrollTick);
            }
        }
    }

    function applyDragAt(clientX: number, clientY: number) {
        if (!dragMode || !canvasRef.value) return;
        const rect = canvasRef.value.getBoundingClientRect();
        const x = clientX - rect.left;
        const y = clientY - rect.top;
        if (Math.abs(x - dragStartX) > 3 || Math.abs(y - dragStartY) > 3) {
            dragMoved = true;
        }
        const curSec = secFromX(x, rect.width);

        if (dragMode === 'playhead') {
            playheadSec.value = Math.max(0, curSec);
            d.draw();
            return;
        }

        if (dragMode === 'marker') {
            markerSec.value = Math.max(0, d.snap(curSec));
            rt.playFromPlayheadOnce = false;
            d.draw();
            return;
        }

        if (dragMode === 'pan') {
            const span = panOrigViewEnd - panOrigViewStart;
            const dxSec = ((dragStartX - x) / Math.max(1, rect.width)) * span;
            const maxStart = Math.max(0, d.timelineTotalSec.value - span);
            const nextStart = Math.max(0, Math.min(maxStart, panOrigViewStart + dxSec));
            viewStart.value = nextStart;
            viewEnd.value = nextStart + span;
            d.draw();
            return;
        }

        if (dragMode === 'marquee') {
            marqueeBox.value = {
                x0: Math.min(dragStartX, x),
                y0: Math.min(dragStartY, y),
                x1: Math.max(dragStartX, x),
                y1: Math.max(dragStartY, y),
            };
            updateMarqueeSelection(rect.width);
            d.draw();
            return;
        }

        if (dragMode === 'select' || dragMode === 'rangeL' || dragMode === 'rangeR') {
            const curSnapped = Math.max(0, d.snap(curSec));
            rangeSelection.value = {
                trackId: dragTrackId,
                startSec: Math.min(dragStartSec, curSnapped),
                endSec: Math.max(dragStartSec, curSnapped),
            };
            if (dragMode !== 'select') {
                markerSec.value = rangeSelection.value.startSec;
                rt.playFromPlayheadOnce = false;
            }
            d.draw();
            return;
        }

        if (!dragClip) return;
        const delta = curSec - dragStartSec;

        if (dragMode === 'move') {
            const snappedAnchor = Math.max(0, d.snap(origTimelineStart + delta));
            let deltaSec = snappedAnchor - origTimelineStart;
            const minOrigStart = Math.min(...dragOrigClips.map(i => i.origStart));
            if (minOrigStart + deltaSec < 0) deltaSec = -minOrigStart;

            const curTrackIdx = Math.max(0, Math.min(tracks.value.length - 1, Math.floor((y - RULER_H + scrollY.value) / TRACK_H)));
            let deltaTrack = curTrackIdx - dragOrigTrackIdx;
            const minTi = Math.min(...dragOrigClips.map(i => i.origTrackIdx));
            const maxTi = Math.max(...dragOrigClips.map(i => i.origTrackIdx));
            if (minTi + deltaTrack < 0) deltaTrack = -minTi;
            if (maxTi + deltaTrack >= tracks.value.length) deltaTrack = tracks.value.length - 1 - maxTi;

            for (const item of dragOrigClips) {
                item.clip.timelineStart = Number(Math.max(0, item.origStart + deltaSec).toFixed(3));
                const targetTr = tracks.value[item.origTrackIdx + deltaTrack];
                if (targetTr) item.clip.trackId = targetTr.id;
            }
            if (tracks.value[curTrackIdx]) {
                activeTrackId.value = tracks.value[curTrackIdx].id;
            }
        } else if (dragMode === 'trimL') {
            const ratio = clipTempoRatio(dragClip);
            const maxTimelineShift = (origTrimEnd - origTrimStart - 0.05) / ratio;
            const minTimelineShift = -origTrimStart / ratio;
            const tlShift = Math.max(minTimelineShift, Math.min(maxTimelineShift, delta));
            dragClip.timelineStart = Number(Math.max(0, origTimelineStart + tlShift).toFixed(3));
            dragClip.trimStart = Number((origTrimStart + tlShift * ratio).toFixed(3));
        } else if (dragMode === 'trimR') {
            const ratio = clipTempoRatio(dragClip);
            const minEnd = origTrimStart + 0.05;
            dragClip.trimEnd = Number(Math.max(minEnd, Math.min(dragClip.duration, origTrimEnd + delta * ratio)).toFixed(3));
        } else if (dragMode === 'fadeIn') {
            const len = clipTimelineDuration(dragClip);
            dragClip.fadeIn = Number(Math.max(0, Math.min(len, curSec - dragClip.timelineStart)).toFixed(2));
        } else if (dragMode === 'fadeOut') {
            const len = clipTimelineDuration(dragClip);
            const end = dragClip.timelineStart + len;
            dragClip.fadeOut = Number(Math.max(0, Math.min(len, end - curSec)).toFixed(2));
        }
        d.draw();
    }

    function onCanvasMouseUp() {
        window.removeEventListener('mousemove', onCanvasMouseMove);
        window.removeEventListener('mouseup', onCanvasMouseUp);
        stopAutoScroll();
        if (pendingClickCollapseId && !dragMoved) {
            selectedClipIds.value = [pendingClickCollapseId];
            d.draw();
        }
        const wasMoved = dragMoved;
        pendingClickCollapseId = null;
        dragMoved = false;
        if (dragSnapshot && ['move', 'trimL', 'trimR', 'fadeIn', 'fadeOut'].includes(dragMode ?? '')) {
            if (JSON.stringify(dragSnapshot.clips) !== JSON.stringify(clips.value)) {
                pushHistory(dragSnapshot);
            }
        }
        dragSnapshot = null;
        if (dragMode === 'marquee') {
            if (!wasMoved && canvasRef.value) {
                markerSec.value = Math.max(0, d.snap(secFromX(dragStartX, canvasRef.value.getBoundingClientRect().width)));
                rt.playFromPlayheadOnce = false;
            }
            marqueeBox.value = undefined;
            marqueeBaseIds = [];
            d.draw();
        } else if ((dragMode === 'select' || dragMode === 'rangeL' || dragMode === 'rangeR') && rangeSelection.value) {
            if (rangeSelection.value.endSec - rangeSelection.value.startSec < 0.02) {
                rangeSelection.value = undefined;
            } else {
                markerSec.value = rangeSelection.value.startSec;
                rt.playFromPlayheadOnce = false;
            }
            d.draw();
        } else if (dragMode && dragMode !== 'marker' && dragMode !== 'pan' && playing.value) {
            d.startPlayback();
        }
        dragMode = null;
        dragClip = null;
        dragOrigClips = [];
    }

    return {
        zoomIn, zoomOut, zoomFit, onCanvasWheel, xFromSec, secFromX, startWindowDragListeners,
        stopAutoScroll, autoScrollTick, onCanvasMouseDown, updateMarqueeSelection, onCanvasMouseMove,
        applyDragAt, onCanvasMouseUp,
    };
}
export type EditInput = ReturnType<typeof createEditInput>;
