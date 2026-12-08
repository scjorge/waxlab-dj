// Library Export & Sync (spec docs/specs/library-export.md): the destinations with their state, the
// one open in the tab, its history and preview, the editor, and the syncs handed to the backend
// (they run in the background, followed in the Background tasks panel).
import { notify, type NotifyTone } from '../scripts/notify';
import { computed, ref } from 'vue';
import type {
    BackupCopyPreview, DestinationKind, DestinationView, ExportDestination, ExportPlaylistChoice, ExportProblemCause,
    ExportSyncSummary, PreviewRow, ExportRefusal,
} from '../generated/protocol';
import { filledCopies, folderName, newBackup } from '../logic/backup';
import { newDestination, uniqueName } from '../logic/export';
import { t } from '../scripts/i18n';
import { send, storeEvents } from './connection';
import { busyWithJob, notifyStartedInBackground, openJobLog } from './toolJobs';

export const exportState = ref({
    destinations: [] as DestinationView[],
    /** The destination types this system supports (Apple Music only on macOS) */
    kinds: [] as DestinationKind[],
    loaded: false,
    selectedId: null as string | null,
    history: {} as Record<string, ExportSyncSummary[]>,
    preview: {} as Record<string, PreviewRow[] | undefined>,
    /** A backup's preview: per copy, or why nothing would happen */
    backupPreview: {} as Record<string, { copies: BackupCopyPreview[]; refused: ExportProblemCause | null } | undefined>,
    editor: {
        open: false,
        draft: null as ExportDestination | null,
        saving: false,
        refused: null as ExportRefusal | null,
        /** The playlists chosen in this draft, kept while the user looks at the other kinds */
        lastChosen: [] as string[],
    },
});

function closedEditor() {
    return { open: false, draft: null, saving: false, refused: null, lastChosen: [] };
}

export const selectedView = computed(() =>
    exportState.value.destinations.find(d => d.destination.id === exportState.value.selectedId) ?? null,
);

/** The list, and the playlist tree the choice is made from */
export function loadExport() {
    send('exportList');
    send('playlistListTree');
}

export function selectDestination(id: string | null) {
    exportState.value.selectedId = id;
    if (id) send('exportHistory', { id });
}

function openEditor(draft: ExportDestination) {
    exportState.value.editor = { ...closedEditor(), open: true, draft };
}

/** Export no playlists, all of them, or a choice (the last one of this draft comes back) */
export function setPlaylistChoice(kind: ExportPlaylistChoice['kind']) {
    const e = exportState.value.editor;
    const s = e.draft?.selection;
    if (!s) return;
    if (s.playlists.kind === 'chosen') e.lastChosen = s.playlists.nodes;
    s.playlists = kind === 'chosen' ? { kind, nodes: e.lastChosen } : { kind };
}

export function addDestination(kind: DestinationKind) {
    const taken = exportState.value.destinations.map(d => d.destination.name);
    openEditor(newDestination(kind, uniqueName(t(`export.kind.${kind}`), taken)));
    send('playlistListTree');
}

/** "Back up to…" on a folder (the Explorer): a new backup with that folder as its reference */
export function backupFolder(path: string) {
    const taken = exportState.value.destinations.map(d => d.destination.name);
    const name = folderName(path) || t('export.kind.backup');
    const draft = newDestination('backup', uniqueName(`${t('export.kind.backup')} · ${name}`, taken));
    draft.backup = newBackup(path);
    openEditor(draft);
}

export function editDestination(v: DestinationView) {
    openEditor(JSON.parse(JSON.stringify(v.destination)) as ExportDestination);
    send('playlistListTree');
}

export function saveDraft() {
    const e = exportState.value.editor;
    if (!e.draft) return;
    e.saving = true;
    e.refused = null;
    // A copy row left empty is not a copy
    if (e.draft.backup) e.draft.backup.copies = filledCopies(e.draft.backup);
    send('exportSave', { destination: e.draft });
}

export function deleteDestination(id: string) {
    send('exportDelete', { id });
    if (exportState.value.selectedId === id) exportState.value.selectedId = null;
}

/** Sync now, or only what failed last time; Apple Music: `fullCheck` also checks every track
 *  added before is still in Music (done weekly by itself); Backup: `confirm` lets the copies that
 *  wait for the user's word go ahead */
export function syncDestination(id: string, retryFailed = false, fullCheck = false, confirm = false) {
    if (busyWithJob()) return;
    send('exportSync', { id, retryFailed, fullCheck, confirm });
    notifyStartedInBackground();
}

/** Delete for good what a backup's removed-files folders hold */
export function emptyRemoved(id: string) {
    send('exportBackupEmptyRemoved', { id });
}

export function stopSync() {
    send('exportStop');
}

export function previewDestination(id: string) {
    exportState.value.preview[id] = undefined;
    exportState.value.backupPreview[id] = undefined;
    send('exportPreview', { id });
}

export function openSyncLog(jobId: string) {
    openJobLog(jobId);
}

function toast(message: string, tone: NotifyTone = 'neutral', jobId?: string) {
    notify(message, {
        tone,
        timeout: tone === 'neutral' ? 4000 : 7000,
        actions: jobId ? [{ label: t('jobs.openLog'), handler: () => openJobLog(jobId) }] : [],
    });
}

export function registerExportEvents() {
    storeEvents.on('exportDestinations', (e) => {
        const s = exportState.value;
        s.destinations = e.destinations;
        s.kinds = e.kinds;
        s.loaded = true;
        const ids = e.destinations.map(d => d.destination.id);
        if (!s.selectedId || !ids.includes(s.selectedId)) selectDestination(ids[0] ?? null);
    });
    // Only the window that saved gets this: its editor closes on the destination it saved
    storeEvents.on('exportSaved', (e) => {
        if (!exportState.value.editor.saving) return;
        exportState.value.editor = closedEditor();
        selectDestination(e.destId);
    });
    storeEvents.on('exportHistory', (e) => {
        exportState.value.history[e.destId] = e.history;
    });
    storeEvents.on('exportPreview', (e) => {
        exportState.value.preview[e.destId] = e.rows;
    });
    storeEvents.on('exportBackupPreview', (e) => {
        exportState.value.backupPreview[e.destId] = { copies: e.copies, refused: e.refused };
    });
    storeEvents.on('exportRefused', (e) => {
        const editor = exportState.value.editor;
        if (editor.saving) {
            editor.saving = false;
            editor.refused = e.reason;
            return;
        }
        toast(t(`export.refused.${e.reason}`), 'warning');
    });
    storeEvents.on('exportDone', (e) => {
        const s = e.summary;
        if (exportState.value.selectedId === e.destId) send('exportHistory', { id: e.destId });
        // What it previewed is done (or out of date)
        exportState.value.preview[e.destId] = undefined;
        exportState.value.backupPreview[e.destId] = undefined;
        const tone = s.result === 'failed' ? 'error' : s.result === 'warnings' ? 'warning' : 'neutral';
        toast(t(`export.done.${s.result}`, { name: e.name }), tone, s.jobId);
    });
}
