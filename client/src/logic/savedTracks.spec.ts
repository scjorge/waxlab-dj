import { describe, expect, it } from 'vitest';
import { followFileOp } from './savedTracks';

describe('followFileOp', () => {
    it('a moved or renamed file keeps its place in the saved tracks', () => {
        const saved = ['/m/a.mp3', '/m/b.mp3'];
        expect(followFileOp(saved, 'move', [['/m/a.mp3', '/n/a.mp3']], [])).toEqual(['/n/a.mp3', '/m/b.mp3']);
        expect(followFileOp(saved, 'rename', [['/m/b.mp3', '/m/c.mp3']], [])).toEqual(['/m/a.mp3', '/m/c.mp3']);
    });

    it('files inside a moved folder follow it, and a similar name does not', () => {
        const saved = ['/m/set/a.mp3', '/m/set/sub/b.mp3', '/m/settings.mp3'];
        expect(followFileOp(saved, 'move', [['/m/set', '/x/set']], []))
            .toEqual(['/x/set/a.mp3', '/x/set/sub/b.mp3', '/m/settings.mp3']);
    });

    it('a Windows folder moved keeps its separators', () => {
        expect(followFileOp(['C:\\M\\set\\a.mp3'], 'move', [['C:\\M\\set', 'D:\\set']], [])).toEqual(['D:\\set\\a.mp3']);
    });

    it('deleting a file or a folder drops what was inside', () => {
        const saved = ['/m/a.mp3', '/m/set/b.mp3', '/m/settings.mp3'];
        expect(followFileOp(saved, 'delete', [], ['/m/a.mp3'])).toEqual(['/m/set/b.mp3', '/m/settings.mp3']);
        expect(followFileOp(saved, 'deletePermanent', [], ['/m/set'])).toEqual(['/m/a.mp3', '/m/settings.mp3']);
    });

    it('r040_deleting_a_windows_folder_drops_the_saved_tracks_inside_it', () => {
        const saved = ['C:\\M\\set\\a.mp3', 'C:\\M\\settings.mp3'];
        expect(followFileOp(saved, 'delete', [], ['C:\\M\\set'])).toEqual(['C:\\M\\settings.mp3']);
    });

    it('nothing changed is null (no settings write)', () => {
        expect(followFileOp(['/m/a.mp3'], 'move', [['/x/y.mp3', '/x/z.mp3']], [])).toBeNull();
        expect(followFileOp(['/m/a.mp3'], 'delete', [], ['/x'])).toBeNull();
        expect(followFileOp(['/m/a.mp3'], 'copy', [['/m/a.mp3', '/n/a.mp3']], [])).toBeNull();
    });
});
