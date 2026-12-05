// Keyboard on the Discovery screen: j/k or arrows walk the result list, h/l seek, space plays.
import type { DiscoveryContext } from './context';

export function useDiscoveryKeys(ctx: DiscoveryContext) {
    const { state, $1t, focusedIndex, selectedPaths } = ctx;
    const player = () => $1t.player.value;

    function stop(ev: KeyboardEvent) {
        ev.preventDefault();
        ev.stopPropagation();
    }

    function moveFocus(list: ReturnType<typeof ctx.currentList>, idx: number) {
        focusedIndex.value = idx;
        ctx.scrollFocusedIntoView(idx);
        const tr = list[idx];
        if (tr?.available) ctx.loadTrackWithAutoplayState(tr.path);
    }

    return function onDiscoveryKeyDown(ev: KeyboardEvent) {
        if (ev.key === 'Escape') {
            ctx.clearSuggestions();
            return;
        }
        const active = document.activeElement as HTMLElement | null;
        const tag = active?.tagName?.toUpperCase() || '';
        if (tag === 'INPUT' || tag === 'TEXTAREA' || active?.isContentEditable) return;
        if (document.querySelector('.q-dialog')) return;

        const { code, key } = ev;
        const list = ctx.currentList();
        // The galaxy map has no list to walk; an empty list neither
        if (state.mode === 'galaxy' || list.length === 0) {
            if (code === 'Space' && player().path) {
                stop(ev);
                ctx.togglePause();
            }
            return;
        }

        const mod = ev.ctrlKey || ev.metaKey;
        const plain = !mod && !ev.altKey;
        const step = (ev.altKey || mod) ? 10 : 1;
        const baseIdx = focusedIndex.value >= 0
            ? focusedIndex.value
            : list.findIndex(x => x.path === player().path);
        // Alt+J / Alt+K type "∆" / "˚" on macOS
        const keyCode = (ev as KeyboardEvent & { keyCode?: number }).keyCode;
        const isJ = code === 'KeyJ' || key === 'j' || key === 'J' || key === '∆' || keyCode === 74;
        const isK = code === 'KeyK' || key === 'k' || key === 'K' || key === '˚' || keyCode === 75;

        if (key === 'ArrowDown' || code === 'ArrowDown' || isJ) {
            stop(ev);
            moveFocus(list, Math.min(list.length - 1, Math.max(0, baseIdx + step)));
        } else if (key === 'ArrowUp' || code === 'ArrowUp' || isK) {
            stop(ev);
            moveFocus(list, Math.max(0, (baseIdx < 0 ? 0 : baseIdx) - step));
        } else if (key === 'ArrowLeft' || (code === 'KeyH' && plain)) {
            stop(ev);
            player().seek(Math.max(0, (player().position || 0) - 10000));
        } else if (key === 'ArrowRight' || (code === 'KeyL' && plain)) {
            stop(ev);
            const dur = player().duration || 0;
            player().seek(Math.min(dur > 0 ? dur : Infinity, (player().position || 0) + 30000));
        } else if (code === 'Space') {
            stop(ev);
            const cur = list[focusedIndex.value];
            if (player().path) ctx.togglePause();
            else if (cur?.available) ctx.playTrackNow(cur.path);
        } else if (key === 'Enter' && state.mode === 'seeds') {
            stop(ev);
            const cur = list[focusedIndex.value];
            if (cur) {
                const idx = selectedPaths.value.indexOf(cur.path);
                if (idx >= 0) selectedPaths.value.splice(idx, 1);
                else selectedPaths.value.push(cur.path);
            }
        }
    };
}
