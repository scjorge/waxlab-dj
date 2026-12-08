import { describe, expect, it, vi } from 'vitest';
import type { DestinationView, ExportDestination } from '../generated/protocol';
import { newDestination } from '../logic/export';

const sent: [string, unknown][] = [];

vi.mock('quasar', () => ({ Notify: { create: vi.fn() } }));
vi.mock('../scripts/i18n', () => ({ t: (k: string) => k }));
vi.mock('./toolJobs', () => ({ busyWithJob: () => false, notifyStartedInBackground: vi.fn(), openJobLog: vi.fn() }));
vi.mock('./connection', async () => {
    const { EventBus } = await import('../scripts/protocol');
    return { send: (a: string, p?: unknown) => sent.push([a, p]), storeEvents: new EventBus() };
});

const { addDestination, backupFolder, editDestination, exportState, registerExportEvents, saveDraft, setPlaylistChoice, syncDestination } = await import('./export');
const { storeEvents } = await import('./connection');
registerExportEvents();

function view(id: string, name: string, nodes: string[] = []): DestinationView {
    const destination: ExportDestination = { ...newDestination('m3u', name), id };
    destination.selection = { library: false, playlists: { kind: 'chosen', nodes } };
    return { destination, state: 'never', unavailable: null, changes: [], missingChoices: [], last: null, runningJob: null, copies: [] };
}

function list(destinations: DestinationView[]) {
    storeEvents.emit({ action: 'exportDestinations', destinations, kinds: ['m3u'] } as never);
}

describe('the destination editor', () => {
    it('the playlists chosen are kept while looking at the other kinds, for that destination only', () => {
        editDestination(view('a', 'A', ['fri']));
        setPlaylistChoice('all');
        setPlaylistChoice('chosen');
        expect(exportState.value.editor.draft?.selection.playlists).toEqual({ kind: 'chosen', nodes: ['fri'] });
        setPlaylistChoice('none');
        // Bug: another destination opened next started with A's playlists
        addDestination('m3u');
        setPlaylistChoice('chosen');
        expect(exportState.value.editor.draft?.selection.playlists).toEqual({ kind: 'chosen', nodes: [] });
    });

    it('the editor closes on the destination its window saved, not on another list', () => {
        list([view('old', 'USB')]);
        addDestination('m3u');
        exportState.value.editor.draft!.name = 'USB';
        saveDraft();
        expect(sent.at(-1)?.[0]).toBe('exportSave');
        // Bug: a list from elsewhere (another window, a sync ending) closed it before the answer
        list([view('old', 'USB')]);
        expect(exportState.value.editor.open).toBe(true);
        list([view('old', 'USB'), view('new', 'USB')]);
        storeEvents.emit({ action: 'exportSaved', destId: 'new' } as never);
        expect(exportState.value.editor.open).toBe(false);
        expect(exportState.value.selectedId).toBe('new');
    });
});

describe('backups', () => {
    it('"Back up to…" opens a new backup of that folder, and empty copy rows are not saved', () => {
        list([]);
        backupFolder('/Volumes/Music/Sets/');
        const draft = exportState.value.editor.draft!;
        expect(draft.kind).toBe('backup');
        expect(draft.backup?.reference).toBe('/Volumes/Music/Sets/');
        expect(draft.name).toContain('Sets');
        draft.backup!.copies = ['', ' /usb ', ''];
        saveDraft();
        expect(sent.at(-1)).toEqual(['exportSave', { destination: expect.objectContaining({ backup: expect.objectContaining({ copies: ['/usb'] }) }) }]);
    });

    it('keeps a backup preview and asks the backend to confirm the copies that wait', () => {
        const copies = [{ path: '/usb', state: 'new', confirm: 'firstSync', create: 1, update: 0, rename: 0, remove: 2, unchanged: 0, collisions: 0, samples: [], error: null }];
        storeEvents.emit({ action: 'exportBackupPreview', destId: 'b', copies, refused: null } as never);
        expect(exportState.value.backupPreview.b?.copies[0].confirm).toBe('firstSync');
        syncDestination('b', false, false, true);
        expect(sent.at(-1)).toEqual(['exportSync', { id: 'b', retryFailed: false, fullCheck: false, confirm: true }]);
    });
});
