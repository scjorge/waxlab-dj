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

const { addDestination, editDestination, exportState, registerExportEvents, saveDraft, setPlaylistChoice } = await import('./export');
const { storeEvents } = await import('./connection');
registerExportEvents();

function view(id: string, name: string, nodes: string[] = []): DestinationView {
    const destination: ExportDestination = { ...newDestination('m3u', name), id };
    destination.selection = { library: false, playlists: { kind: 'chosen', nodes } };
    return { destination, state: 'never', unavailable: null, changes: [], missingChoices: [], last: null, runningJob: null };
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
