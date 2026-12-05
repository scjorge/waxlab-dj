import { describe, expect, it, vi } from 'vitest';
import { ref } from 'vue';

const sent: [string, any][] = [];
const errors: unknown[] = [];

vi.mock('quasar', () => ({ Notify: { create: vi.fn() } }));
vi.mock('../scripts/onetagger', () => ({ get1t: () => ({ settings: { value: { language: 'en' } } }) }));
vi.mock('../scripts/router', () => ({ default: { push: vi.fn() } }));
vi.mock('./player', () => ({ player: ref({ path: '', playing: false, loadTrack: vi.fn() }) }));
vi.mock('./files', () => ({ playlists: {} }));
vi.mock('./app', () => ({ lock: ref({ locked: false }), onError: (m: unknown) => errors.push(m) }));
vi.mock('./settings', () => ({ settings: ref({ quickTag: { separators: {} }, savedTracks: [] }), saveSettings: vi.fn() }));
vi.mock('./connection', async () => {
    const { EventBus } = await import('../scripts/protocol');
    return { send: (a: string, p?: any) => sent.push([a, p]), storeEvents: new EventBus() };
});

const { quickTag, saveQTTrack, quickTagSaveFailed, registerQuickTagEvents } = await import('./quicktag');
const { storeEvents } = await import('./connection');
registerQuickTagEvents();

/// Two tracks with changes waiting to be saved
function stageChanges(paths: string[]) {
    sent.length = 0;
    errors.length = 0;
    quickTag.value.track.getOutputs = () => paths.map(path => ({ path, changes: [] }) as any);
}

describe('saving tags from the Tag view (6.5)', () => {
    it('one save message per track, and the save ends when every track answered', async () => {
        stageChanges(['/m/a.mp3', '/m/b.mp3']);
        const saving = saveQTTrack();
        expect(sent.map(([a, p]) => [a, p.changes.path])).toEqual([['quickTagSave', '/m/a.mp3'], ['quickTagSave', '/m/b.mp3']]);
        expect(quickTag.value.saving).toBe(2);
        storeEvents.emit({ action: 'quickTagSaved', path: '/m/a.mp3' } as any);
        expect(quickTag.value.saving).toBe(1);
        storeEvents.emit({ action: 'quickTagSaved', path: '/m/b.mp3' } as any);
        expect(await saving).toBe(true);
    });

    it('a track that fails to save makes the whole save report failure and shows the error', async () => {
        stageChanges(['/m/a.mp3', '/m/b.mp3']);
        const saving = saveQTTrack();
        storeEvents.emit({ action: 'quickTagSaved', path: '/m/a.mp3' } as any);
        storeEvents.emit({ action: 'quickTagSaveError', path: '/m/b.mp3', message: 'Permission denied' } as any);
        expect(await saving).toBe(false);
        expect(errors).toEqual(['Permission denied']);
    });

    it('a failure from the last save does not stick to the next one', async () => {
        stageChanges(['/m/a.mp3']);
        const saving = saveQTTrack();
        storeEvents.emit({ action: 'quickTagSaved', path: '/m/a.mp3' } as any);
        expect(await saving).toBe(true);
    });

    it('an error that ends the pending saves (backend gone) releases the wait as a failure', async () => {
        stageChanges(['/m/a.mp3']);
        const saving = saveQTTrack();
        quickTagSaveFailed();
        expect(await saving).toBe(false);
        expect(quickTag.value.saving).toBe(0);
    });

    it('a stray answer never makes the counter negative', () => {
        quickTag.value.saving = 0;
        storeEvents.emit({ action: 'quickTagSaved', path: '/m/x.mp3' } as any);
        expect(quickTag.value.saving).toBe(0);
    });
});
