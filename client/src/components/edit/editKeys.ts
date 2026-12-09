// Keyboard shortcuts of the editor.
import { GRID_OPTIONS } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditKeys(d: EditState & EditorLinks) {
    const {
        tracks, clips, activeTrackId, selectedClipIds, rangeSelection, undo, redo, loop, metronome,
        snapToGrid, gridDiv, allClips, canCopyOrCut, rt,
    } = d;

    function selectAllClips() {
        if (clips.value.length === 0) return;
        rangeSelection.value = undefined;
        selectedClipIds.value = clips.value.map(c => c.id);
        d.draw();
    }

    function stepGrid(delta: number) {
        const idx = GRID_OPTIONS.findIndex(o => o.value === gridDiv.value);
        const next = Math.max(0, Math.min(GRID_OPTIONS.length - 1, (idx === -1 ? 2 : idx) + delta));
        gridDiv.value = GRID_OPTIONS[next].value;
        d.draw();
    }

    function onEditKeyUp(e: KeyboardEvent) {
        rt.altKeyDown = e.altKey && e.key !== 'Alt';
        rt.metaKeyDown = e.metaKey && e.key !== 'Meta';
    }

    function onEditWindowBlur() {
        rt.altKeyDown = false;
        rt.metaKeyDown = false;
    }

    function onKeyDown(e: KeyboardEvent) {
        rt.altKeyDown = e.altKey || e.key === 'Alt';
        rt.metaKeyDown = e.metaKey || e.key === 'Meta';
        if (e.target && ['INPUT', 'TEXTAREA'].includes((e.target as HTMLElement).tagName)) return;
        const mod = e.metaKey || e.ctrlKey;
        if (e.code === 'Space') {
            e.preventDefault();
            d.togglePlay();
        } else if (e.key === 'Escape') {
            selectedClipIds.value = [];
            rangeSelection.value = undefined;
            d.draw();
        } else if ((mod && (e.key === 'l' || e.key === 'L')) || (!mod && (e.key === 'l' || e.key === 'L'))) {
            if (mod) e.preventDefault();
            loop.value = !loop.value;
            d.draw();
        } else if (mod && e.shiftKey && (e.key === 'r' || e.key === 'R')) {
            e.preventDefault();
            if (allClips.value.length > 0) d.openExportDialog();
        } else if (mod && (e.key === 't' || e.key === 'T')) {
            e.preventDefault();
            d.addTrack();
        } else if (mod && e.key === '1') {
            e.preventDefault();
            stepGrid(1);
        } else if (mod && e.key === '2') {
            e.preventDefault();
            stepGrid(-1);
        } else if (mod && e.key === '4') {
            e.preventDefault();
            snapToGrid.value = !snapToGrid.value;
        } else if (mod && (e.key === 's' || e.key === 'S')) {
            e.preventDefault();
            d.saveCurrentProject();
        } else if (mod && (e.key === 'z' || e.key === 'Z')) {
            e.preventDefault();
            if (e.shiftKey) redo();
            else undo();
        } else if (mod && (e.key === 'y' || e.key === 'Y')) {
            e.preventDefault();
            redo();
        } else if (mod && (e.key === 'c' || e.key === 'C')) {
            e.preventDefault();
            d.copySelection();
        } else if (mod && (e.key === 'x' || e.key === 'X')) {
            e.preventDefault();
            d.cutSelection();
        } else if (mod && (e.key === 'v' || e.key === 'V')) {
            e.preventDefault();
            d.pasteClipboard();
        } else if (mod && (e.key === 'e' || e.key === 'E')) {
            e.preventDefault();
            d.splitAtPlayheadOrSelection();
        } else if (mod && (e.key === 'j' || e.key === 'J')) {
            e.preventDefault();
            d.joinSelectedClips();
        } else if (mod && (e.key === 'd' || e.key === 'D')) {
            e.preventDefault();
            d.duplicateSelectedClip();
        } else if (mod && (e.key === 'a' || e.key === 'A')) {
            e.preventDefault();
            selectAllClips();
        } else if (!mod && (e.key === '+' || e.key === '=')) {
            e.preventDefault();
            d.zoomIn();
        } else if (!mod && e.key === '-') {
            e.preventDefault();
            d.zoomOut();
        } else if (!mod && (e.key === 'w' || e.key === 'W')) {
            e.preventDefault();
            d.zoomFit();
        } else if (!mod && (e.key === 'k' || e.key === 'K')) {
            metronome.value = !metronome.value;
        } else if (!mod && (e.key === 'm' || e.key === 'M')) {
            const tr = tracks.value.find(t => t.id === activeTrackId.value);
            if (tr) d.toggleMute(tr);
        } else if (!mod && (e.key === 's' || e.key === 'S')) {
            const tr = tracks.value.find(t => t.id === activeTrackId.value);
            if (tr) d.toggleSolo(tr);
        } else if (!mod && (e.key === '0' || e.key === 'Home')) {
            e.preventDefault();
            d.stopPlayback();
        } else if ((e.key === 'Backspace' || e.key === 'Delete') && canCopyOrCut.value) {
            e.preventDefault();
            d.deleteSelectionOrClip();
        }
    }

    return {
        selectAllClips, stepGrid, onEditKeyUp, onEditWindowBlur, onKeyDown,
    };
}
export type EditKeys = ReturnType<typeof createEditKeys>;
