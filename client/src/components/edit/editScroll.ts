// Timeline scrollbars and wheel scrolling (horizontal view and vertical track scroll).
import { computed, nextTick, watch } from 'vue';
import { RULER_H, TRACK_H } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditScroll(d: EditState & EditorLinks) {
    const {
        tracks, viewStart, viewEnd, canvasWrap, hscrollTrack, vscrollTrack, trackScrollRef, scrollY,
        arrangementEndSec, rt,
    } = d;

    watch(canvasWrap, (wrap) => {
        rt.canvasResizeObserver?.disconnect();
        rt.canvasResizeObserver = null;
        if (wrap) {
            rt.canvasResizeObserver = new ResizeObserver(() => {
                d.draw();
            });
            rt.canvasResizeObserver.observe(wrap);
            nextTick(() => d.draw());
        }
    });

    const timelineTotalSec = computed(() => Math.max(60, arrangementEndSec.value * 1.15, viewEnd.value));

    const hscrollThumbStyle = computed(() => {
        const total = Math.max(1, timelineTotalSec.value);
        const leftPct = Math.max(0, Math.min(100, (viewStart.value / total) * 100));
        const widthPct = Math.max(4, Math.min(100 - leftPct, ((viewEnd.value - viewStart.value) / total) * 100));
        return {
            left: `${leftPct}%`,
            width: `${widthPct}%`,
        };
    });

    function onHScrollMouseDown(e: MouseEvent) {
        const track = hscrollTrack.value;
        if (!track) return;
        const rect = track.getBoundingClientRect();
        const span = viewEnd.value - viewStart.value;
        const total = timelineTotalSec.value;

        const updateFromClientX = (clientX: number) => {
            const frac = Math.max(0, Math.min(1, (clientX - rect.left) / Math.max(1, rect.width)));
            const maxStart = Math.max(0, total - span);
            const nextStart = Math.max(0, Math.min(maxStart, frac * total - span / 2));
            viewStart.value = nextStart;
            viewEnd.value = nextStart + span;
            d.draw();
        };

        updateFromClientX(e.clientX);
        const onMove = (ev: MouseEvent) => updateFromClientX(ev.clientX);
        const onUp = () => {
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
        };
        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    const totalTracksPx = computed(() => tracks.value.length * TRACK_H);

    const vscrollThumbStyle = computed(() => {
        const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
        const total = Math.max(viewH, totalTracksPx.value);
        const topPct = Math.max(0, Math.min(100, (scrollY.value / total) * 100));
        const heightPct = Math.max(8, Math.min(100 - topPct, (viewH / total) * 100));
        return {
            top: `${topPct}%`,
            height: `${heightPct}%`,
        };
    });

    let ignoreNextTrackScroll = false;

    // Alt + scroll (or Cmd + scroll, since PC-layout keyboards on macOS send the
    // "Alt" key as Meta) scrolls the tracks vertically. The keydown-tracked flags
    // cover webviews that drop modifiers from (smoothed) wheel events.
    function isAltScroll(e: WheelEvent): boolean {
        return e.altKey || e.metaKey || rt.altKeyDown || rt.metaKeyDown
            || (typeof e.getModifierState === 'function' && (e.getModifierState('Alt') || e.getModifierState('Meta')));
    }

    function wheelDeltaPx(e: WheelEvent): number {
        const scale = e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? 400 : 1;
        const dy = e.deltaY * scale;
        const dx = e.deltaX * scale;
        return dy !== 0 ? dy : dx;
    }

    function onArrangementWheel(e: WheelEvent) {
        if (!isAltScroll(e)) return;
        e.preventDefault();
        e.stopPropagation();
        setScrollY(scrollY.value + wheelDeltaPx(e));
    }

    function setScrollY(next: number) {
        const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
        const panelMaxY = trackScrollRef.value
            ? Math.max(0, trackScrollRef.value.scrollHeight - trackScrollRef.value.clientHeight)
            : 0;
        const maxY = Math.max(0, totalTracksPx.value - viewH, panelMaxY);
        const clamped = Math.max(0, Math.min(maxY, next));
        scrollY.value = clamped;
        if (trackScrollRef.value) {
            const targetTop = Math.round(clamped);
            if (trackScrollRef.value.scrollTop !== targetTop) {
                ignoreNextTrackScroll = true;
                trackScrollRef.value.scrollTop = targetTop;
                requestAnimationFrame(() => { ignoreNextTrackScroll = false; });
            }
        }
        d.draw();
    }

    function onTrackScroll() {
        if (!trackScrollRef.value || ignoreNextTrackScroll) return;
        scrollY.value = trackScrollRef.value.scrollTop;
        d.draw();
    }

    function onVScrollMouseDown(e: MouseEvent) {
        const track = vscrollTrack.value;
        if (!track) return;
        const rect = track.getBoundingClientRect();
        const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
        const total = Math.max(viewH, totalTracksPx.value);

        const updateFromClientY = (clientY: number) => {
            const frac = Math.max(0, Math.min(1, (clientY - rect.top) / Math.max(1, rect.height)));
            setScrollY(frac * total - viewH / 2);
        };

        updateFromClientY(e.clientY);
        const onMove = (ev: MouseEvent) => updateFromClientY(ev.clientY);
        const onUp = () => {
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
        };
        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    return {
        timelineTotalSec, hscrollThumbStyle, onHScrollMouseDown, totalTracksPx, vscrollThumbStyle,
        isAltScroll, wheelDeltaPx, onArrangementWheel, setScrollY, onTrackScroll, onVScrollMouseDown,
    };
}
export type EditScroll = ReturnType<typeof createEditScroll>;
