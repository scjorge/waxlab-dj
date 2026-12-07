// Open the info dialog of some Explorer items (docs/specs/explorer-info.md)
import { Dialog } from 'quasar';
import ExplorerInfoDialog from './ExplorerInfoDialog.vue';

/** Each dialog's request id: the backend stops the walk of any older one */
let nextId = 1;

export function openExplorerInfo(paths: string[]) {
    if (paths.length === 0) return;
    Dialog.create({ component: ExplorerInfoDialog, componentProps: { paths, requestId: nextId++ } });
}
