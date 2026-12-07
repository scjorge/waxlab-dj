// App-wide state: backend info, the UI lock, dialogs, folder picking, errors (6.1)
import { Dialog } from 'quasar';
import { ref, type Ref } from 'vue';
import type { AutotaggerPlatform } from '../scripts/autotagger';
import { Spotify } from '../scripts/utils';
import { handleRepairSocketEvent } from '../scripts/repair';
import { t, translateError, backendError } from '../scripts/i18n';
import { PROTOCOL_VERSION } from '../generated/protocol';
import { send, storeEvents } from './connection';
import { settings, saveSettings } from './settings';
import { config, hidePlatformsDialog } from './autotagger';
import { quickTagSaveFailed, loadQuickTag } from './quicktag';
import { notify } from '../scripts/notify';
import { isMacPermissionError } from '../logic/privacyHint';

export interface AppInfo {
    version: string;
    os: string;
    arch: string;
    customPlatformCompat: number;
    ready: boolean;
    platforms: AutotaggerPlatform[];
    renamerDocs: any,
    commit: string,
    workDir: string,
    dataDir: string,
    systemDirs?: { music?: string, downloads?: string, documents?: string, desktop?: string, defaultStreamDir?: string, defaultEditsDir?: string },
    startContext: { serverMode: boolean, expose: boolean, startPath?: string, browser: boolean },
    log?: string,
}

export class FolderBrowser {
    open: boolean = false;
    basePath: string = '/';
    context?: string;
}

export interface BrowseEvent {
    path: string;
    context?: string | null;
    action: 'browse';
}

export const info: Ref<AppInfo> = ref({}) as Ref<AppInfo>;
export const lock: Ref<{ locked: boolean }> = ref({ locked: false });
export const spotify: Ref<Spotify> = ref(new Spotify());
export const helpDialog: Ref<{ open: boolean, route?: string }> = ref({ open: false });
export const folderBrowser: Ref<FolderBrowser> = ref(new FolderBrowser());
export const editPath: Ref<string | undefined> = ref(undefined);
export const editProjectId: Ref<string | undefined> = ref(undefined);
export const editViewStates: Record<string, any> = {};

/** `msg`: an `error` event (its code is translated) or a raw message */
export function onError(msg: any) {
    // Release any UI locks / pending modals or save waits on error
    lock.value.locked = false;
    quickTagSaveFailed();
    hidePlatformsDialog();

    // Show error dialog (allow closing with Enter / Escape regardless of focus)
    const text = msg && typeof msg === 'object' && 'action' in msg ? backendError(msg) : translateError(msg);
    // macOS never asks again for a folder refused once: say where to grant it, and open that page
    const privacy = isMacPermissionError(msg, info.value.os);
    const dlg = Dialog.create({
        title: t('common.error'),
        message: privacy ? `${text}\n\n${t('err.macPrivacyHint')}` : text,
        class: 'wl-dialog-paragraphs',
        focus: privacy ? 'cancel' : 'ok',
        ok: privacy
            ? { color: 'primary', label: t('err.openPrivacySettings') }
            : { color: 'primary', autofocus: true },
        ...(privacy ? { cancel: { color: 'primary', flat: true, label: t('common.close'), autofocus: true } } : {}),
    });
    // Enter / Escape below only hide the dialog: the settings open from the button alone
    if (privacy) dlg.onOk(() => send('openPrivacySettings'));
    const onKey = (e: KeyboardEvent) => {
        if (e.key === 'Enter' || e.key === 'Escape') {
            e.preventDefault();
            e.stopPropagation();
            dlg.hide();
        }
    };
    document.addEventListener('keydown', onKey, true);
    dlg.onDismiss(() => {
        document.removeEventListener('keydown', onKey, true);
    });

    console.error(msg);
}

/** Open a URL in the external browser */
export function url(url: string) {
    send('browser', { url });
}

let imageReadResolver: ((r: { data: string | null; error: string | null }) => void) | undefined;
let imageReadPath: string | undefined;

/** Read an image file chosen in the in-app picker; resolves with a data URL. A newer
 *  request supersedes one still waiting (resolved with no data). */
export function readImageFile(path: string): Promise<{ data: string | null; error: string | null }> {
    imageReadResolver?.({ data: null, error: null });
    return new Promise((resolve) => {
        imageReadResolver = resolve;
        imageReadPath = path;
        send('readImageFile', { path });
    });
}

/** Pick a folder (native dialog, or the in-app one) */
export function browse(context: string, path?: string) {
    if (settings.value.nonNativeBrowser) {
        folderBrowser.value.context = context;
        if (path)
            folderBrowser.value.basePath = path;
        folderBrowser.value.open = true;
        return;
    }
    send('browse', { context, path });
}

/** A folder was picked */
export function onBrowse(json: BrowseEvent) {
    // Autotagger path
    if (json.context == 'at')
        config.value.path = json.path;
    // Quicktag path
    if (json.context == 'qt') {
        settings.value.path = json.path;
        loadQuickTag();
    }
    // Tools (renamer, loudness, converter, analyzer, audio features) listen to `browse`
    // on `events` and take the contexts that are theirs
    if (json.context == 'rp') {
        handleRepairSocketEvent(json);
    }
    // Stream downloads folder
    if (json.context == 'dl') {
        settings.value.streamDownloadDir = json.path;
        saveSettings(false);
    }
    // Edits export folder
    if (json.context == 'edits') {
        settings.value.editsExportDir = json.path;
        saveSettings(false);
    }
}

export function registerAppEvents() {
    storeEvents.on('init', (json) => {
        // A UI built for another message contract (stale cache, mismatched build) breaks in
        // subtle ways: say so instead
        if (json.protocolVersion !== PROTOCOL_VERSION) {
            console.warn(`Protocol mismatch: server ${json.protocolVersion}, client ${PROTOCOL_VERSION}`);
            notify(t('notify.protocolMismatch'), { tone: 'warning', banner: true, timeout: 0, actions: [
                    { label: t('notify.protocolReload'), color: 'black', handler: () => window.location.reload() },
                    { icon: 'close', color: 'black' },
                ] });
        }
        // Fill AppInfo
        Object.assign(info.value, json);
        info.value.platforms = [];
        // Path from args
        if (json.startContext.startPath) {
            settings.value.path = json.startContext.startPath;
            config.value.path = json.startContext.startPath;
        }
        if (!settings.value.streamDownloadDir?.trim() && json.systemDirs?.defaultStreamDir) {
            settings.value.streamDownloadDir = json.systemDirs.defaultStreamDir;
        }
        if (!settings.value.editsExportDir?.trim() && json.systemDirs?.defaultEditsDir) {
            settings.value.editsExportDir = json.systemDirs.defaultEditsDir;
        }
        info.value.ready = true;
    });
    storeEvents.on('log', (json) => {
        info.value.log = json.log;
    });
    storeEvents.on('browse', (json) => onBrowse(json));
    storeEvents.on('error', (json) => onError(json));
    storeEvents.on('imageFileRead', (json) => {
        // Only the latest request matters (the picker previews as the selection moves)
        if (json.path !== imageReadPath) return;
        const resolve = imageReadResolver;
        imageReadResolver = undefined;
        imageReadPath = undefined;
        resolve?.({ data: json.data ?? null, error: json.error ?? null });
    });
    storeEvents.on('spotifyAuthorized', (json) => {
        spotify.value.authorized = json.value;
    });
    storeEvents.on('notify', (json) => {
        notify(json.message, { timeout: 5000, progress: true });
    });
}
