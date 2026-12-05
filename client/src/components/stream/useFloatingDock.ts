// Where the floating stream player sits: above the footer, next to open drawers, on the side
// it was dragged to (6.3, from StreamPlayerDock)
import { computed, onBeforeUnmount, onMounted, ref, watch, type Ref } from 'vue';
import { get1t } from '../../scripts/onetagger';
import { streamPlayer as sp } from '../../scripts/streamplayer';

export function useFloatingDock(dock: Ref<HTMLElement | undefined>, onStream: Ref<boolean>) {
    const $1t = get1t();
    const footerHeight = ref(0);
    // Visible Quick Tag drawers, the floating player sits next to them
    const drawerLeft = ref(0);
    const drawerRight = ref(0);
    const dragX = ref<number | undefined>(undefined);
    // The last pointer press moved the dock (so it wasn't a click)
    let dragged = false;

    const floatStyle = computed(() => {
        const side = $1t.settings.value.streamDockSide == 'left'
            ? `left: ${drawerLeft.value + 16}px;`
            : `right: ${drawerRight.value + 16}px;`;
        const drag = dragX.value != undefined ? `transform: translateX(${dragX.value}px); transition: none; cursor: grabbing;` : '';
        return `bottom: ${footerHeight.value + 12}px; ${side} ${drag}`;
    });

    function dragStart(e: PointerEvent) {
        dragged = false;
        if (onStream.value || e.button != 0 || (e.target as HTMLElement).closest('.q-btn')) return;
        const startX = e.clientX;
        const move = (e: PointerEvent) => {
            const dx = e.clientX - startX;
            if (!dragged && Math.abs(dx) < 5) return;
            dragged = true;
            dragX.value = dx;
        };
        const up = (e: PointerEvent) => {
            window.removeEventListener('pointermove', move);
            window.removeEventListener('pointerup', up);
            window.removeEventListener('pointercancel', up);
            dragX.value = undefined;
            if (!dragged) return;
            // Snap to the side the player was dropped on
            const rect = dock.value!.getBoundingClientRect();
            const side = rect.left + rect.width / 2 + (e.clientX - startX) < window.innerWidth / 2 ? 'left' : 'right';
            if (side != $1t.settings.value.streamDockSide) {
                $1t.settings.value.streamDockSide = side;
                $1t.saveSettings(false);
            }
        };
        window.addEventListener('pointermove', move);
        window.addEventListener('pointerup', up);
        window.addEventListener('pointercancel', up);
    }

    // Keep the floating dock above the footer (Quick Tag player) and give the Stream sidebar room
    let resize: ResizeObserver | undefined;
    let footerTimer: ReturnType<typeof setInterval> | undefined;
    watch(dock, (el) => {
        resize?.disconnect();
        if (!el) { sp.value.dockHeight = 0; return; }
        resize = new ResizeObserver(() => sp.value.dockHeight = el.offsetHeight);
        resize.observe(el);
    });
    onMounted(() => {
        footerTimer = setInterval(() => {
            footerHeight.value = (document.querySelector('.q-footer') as HTMLElement | null)?.offsetHeight ?? 0;
            // Closed drawers are moved off screen
            const left = document.querySelector('.q-drawer--left')?.getBoundingClientRect();
            const right = document.querySelector('.q-drawer--right')?.getBoundingClientRect();
            drawerLeft.value = left && left.right > 1 ? left.right : 0;
            drawerRight.value = right && right.left < window.innerWidth - 1 ? window.innerWidth - right.left : 0;
        }, 500);
    });
    onBeforeUnmount(() => {
        if (footerTimer) clearInterval(footerTimer);
        resize?.disconnect();
    });

    return { floatStyle, dragStart, wasDragged: () => dragged };
}
