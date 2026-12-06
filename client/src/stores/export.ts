// Library Export & Sync (spec docs/specs/library-export.md): the destinations with their state, the
// one open in the tab, its history and preview, the editor, and the syncs handed to the backend
// (they run in the background, followed in the Background tasks panel).
import { Notify } from 'quasar';
import { computed, ref } from 'vue';
import type {
    DestinationKind, DestinationView, ExportDestination, ExportPlaylistChoice, ExportSyncSummary, PreviewRow,
    ExportRefusal,
} from '../generated/protocol';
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

export function editDestination(v: DestinationView) {
    openEditor(JSON.parse(JSON.stringify(v.destination)) as ExportDestination);
    send('playlistListTree');
}

export function saveDraft() {
    const e = exportState.value.editor;
    if (!e.draft) return;
    e.saving = true;
    e.refused = null;
    send('exportSave', { destination: e.draft });
}

export function deleteDestination(id: string) {
    send('exportDelete', { id });
    if (exportState.value.selectedId === id) exportState.value.selectedId = null;
}

/** Sync now, or only what failed last time */
export function syncDestination(id: string, retryFailed = false) {
    if (busyWithJob()) return;
    send('exportSync', { id, retryFailed });
    notifyStartedInBackground();
}

export function stopSync() {
    send('exportStop');
}

export function previewDestination(id: string) {
    exportState.value.preview[id] = undefined;
    send('exportPreview', { id });
}

export function openSyncLog(jobId: string) {
    openJobLog(jobId);
}

function notify(message: string, kind: 'info' | 'warn' | 'error' = 'info', jobId?: string) {
    Notify.create({
        message,
        position: 'top-right',
        timeout: kind === 'info' ? 4000 : 7000,
        color: kind === 'error' ? 'negative' : kind === 'warn' ? 'warning' : 'grey-9',
        textColor: kind === 'warn' ? 'black' : 'white',
        actions: jobId ? [{ label: t('jobs.openLog'), color: kind === 'warn' ? 'black' : 'white', handler: () => openJobLog(jobId) }] : [],
    });
}

export function registerExportEvents() {
    storeEvents.on('exportDestinations', (e) => {
        const s = exportState.value;
        const known = s.destinations.map(d => d.destination.id);
        s.destinations = e.destinations;
        s.kinds = e.kinds;
        s.loaded = true;
        const ids = e.destinations.map(d => d.destination.id);
        if (s.editor.saving && s.editor.draft) {
            // Saved: the editor closes on the destination it saved (a new one: the id not seen
            // before, as names may repeat)
            const name = s.editor.draft.name.trim();
            const saved = s.editor.draft.id
                || e.destinations.find(d => !known.includes(d.destination.id) && d.destination.name === name)?.destination.id;
            s.editor = closedEditor();
            if (saved) selectDestination(saved);
        } else if (!s.selectedId || !ids.includes(s.selectedId)) {
            selectDestination(ids[0] ?? null);
        }
    });
    storeEvents.on('exportHistory', (e) => {
        exportState.value.history[e.destId] = e.history;
    });
    storeEvents.on('exportPreview', (e) => {
        exportState.value.preview[e.destId] = e.rows;
    });
    storeEvents.on('exportRefused', (e) => {
        const editor = exportState.value.editor;
        if (editor.saving) {
            editor.saving = false;
            editor.refused = e.reason;
            return;
        }
        notify(t(`export.refused.${e.reason}`), 'warn');
    });
    storeEvents.on('exportDone', (e) => {
        const s = e.summary;
        if (exportState.value.selectedId === e.destId) send('exportHistory', { id: e.destId });
        // What it previewed is done (or out of date)
        exportState.value.preview[e.destId] = undefined;
        const kind = s.result === 'failed' ? 'error' : s.result === 'warnings' ? 'warn' : 'info';
        notify(t(`export.done.${s.result}`, { name: e.name }), kind, s.jobId);
    });
}
