// The playlist table's columns (logic/plColumns.ts): their order, which are shown and their widths,
// kept in localStorage and shared by the header and the rows.
import { computed, ref } from 'vue';
import { dragWidth } from '../../scripts/dragWidth';
import {
    defaultPlColumnState, lockedPlColumn, movePlColumn, plColumn, plColumnWidth, plRowHeight,
    togglePlColumn, visiblePlColumns, type PlColumnId, type PlColumnState,
} from '../../logic/plColumns';

const KEY = 'waxlab_pl_columns';
/** Widths saved before the columns could be ordered and hidden */
const OLD_WIDTHS_KEY = 'waxlab_pl_col_widths';

function load(): PlColumnState {
    const state = defaultPlColumnState();
    try {
        const saved = JSON.parse(localStorage.getItem(KEY) || 'null');
        if (saved && typeof saved === 'object') {
            if (Array.isArray(saved.order)) state.order = saved.order.map(String);
            if (Array.isArray(saved.hidden)) state.hidden = saved.hidden.map(String);
            if (saved.widths && typeof saved.widths === 'object') state.widths = { ...saved.widths };
        } else {
            const old = JSON.parse(localStorage.getItem(OLD_WIDTHS_KEY) || '{}');
            if (old && typeof old === 'object') state.widths = { ...old };
        }
    } catch { /* bad or no saved columns: the defaults */ }
    return state;
}

const state = ref<PlColumnState>(load());

function save() {
    try { localStorage.setItem(KEY, JSON.stringify(state.value)); } catch { /* storage unavailable */ }
}

export function usePlaylistColumns() {
    const visible = computed(() => visiblePlColumns(state.value));
    const rowHeight = computed(() => plRowHeight(visible.value));
    /** The widths as CSS variables on the table (--plw-<id>), read by header and row cells, and
     *  the row height (--plt-row-h) */
    const widthVars = computed(() => ({
        ...Object.fromEntries(visible.value.map(id => [`--plw-${id}`, `${plColumnWidth(state.value, id)}px`])),
        '--plt-row-h': `${rowHeight.value}px`,
    }));
    const locked = computed(() => lockedPlColumn(state.value));

    function startColResize(id: PlColumnId, e: MouseEvent) {
        dragWidth(e, {
            start: plColumnWidth(state.value, id),
            min: plColumn(id).min,
            max: 800,
            grow: 1,
            set: (w) => { state.value.widths = { ...state.value.widths, [id]: Math.round(w) }; },
            done: save,
        });
    }
    function resetWidth(id: PlColumnId) {
        const { [id]: _drop, ...rest } = state.value.widths;
        state.value.widths = rest;
        save();
    }
    function move(from: string, to: string) {
        state.value.order = movePlColumn(state.value, from, to);
        save();
    }
    function toggle(id: string) {
        state.value.hidden = togglePlColumn(state.value, id);
        save();
    }
    function reset() {
        state.value = defaultPlColumnState();
        save();
    }
    const isShown = (id: string) => !state.value.hidden.includes(id);

    return { visible, rowHeight, widthVars, locked, isShown, startColResize, resetWidth, move, toggle, reset };
}
