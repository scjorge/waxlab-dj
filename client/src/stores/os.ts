// Messages from the webview / OS: a folder dropped on the window, closing the window (6.1)
import { Dialog } from 'quasar';
import router from '../scripts/router';
import { events } from '../scripts/events';
import ExitDialog from '../components/ExitDialog.vue';
import { send } from './connection';
import { lock } from './app';
import { settings, saveSettings } from './settings';
import { config, taggerStatus } from './autotagger';
import { quickTag, loadQuickTag } from './quicktag';
import { transfers } from './files';

// A folder dropped on a tool's screen: as if picked there
const TOOL_CONTEXTS: Record<string, string> = {
    audiofeatures: 'af',
    renamer: 'rn',
    loudness: 'ln',
    converter: 'cv',
    analyzer: 'an',
};

function exitDialog(props: Record<string, unknown>) {
    Dialog.create({
        component: ExitDialog,
        componentProps: props,
        persistent: true,
        ok: false,
        cancel: false,
    });
}

export function onOSMessage(json: any) {
    const route = router.currentRoute.value.path.substring(1).split('/')[0].toLowerCase();

    switch (json.action) {
        // Drag and drop path
        case 'browse':
            if (TOOL_CONTEXTS[route]) {
                events.emit({ action: 'browse', path: json.path, context: TOOL_CONTEXTS[route] });
                break;
            }
            switch (route) {
                case 'autotagger':
                    config.value.path = json.path;
                    break;
                case 'quicktag':
                    settings.value.path = json.path;
                    loadQuickTag();
                    break;
                case 'downloads':
                    settings.value.streamDownloadDir = json.path;
                    saveSettings(false);
                    break;
                case 'edits':
                    settings.value.editsExportDir = json.path;
                    saveSettings(false);
                    break;
                default:
                    settings.value.path = json.path;
                    break;
            }
            break;

        // Exit app
        case 'exit':
            // QT pending changes
            if (route == 'library' && quickTag.value.track.isChanged()) {
                exitDialog({ isQt: true });
            }
            // AT
            else if (lock.value.locked && !taggerStatus.value.done) {
                exitDialog({ isQt: false });
            }
            // Active detached transfers
            else if (transfers.hasActiveJobs()) {
                exitDialog({ isQt: false, activeTransfers: transfers.activeJobsCount() });
            }
            // Exit anyway
            else {
                try {
                    // @ts-ignore
                    window.ipc.postMessage('exit');
                } catch (e) {
                    send('exit');
                }
            }
            break;
        default:
            console.log(`Unknown OS action: ${json}`);
            break;
    }
}
