import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('quasar', () => ({ Notify: { create: vi.fn() } }));
vi.mock('./onetagger', () => ({ get1t: () => ({ settings: { value: { language: 'en' } } }) }));

const { useExplorerActions, explorerState, getActiveTab } = await import('./explorer');
const { transferState } = await import('./transfers');

/// The explorer actions with a recording `send`
function setup(onListError?: (error: string, path: string) => boolean) {
    const sent: [string, any][] = [];
    const synced: [string, [string, string][], string[]][] = [];
    const actions = useExplorerActions(
        ((action: string, params?: any) => { sent.push([action, params]); }) as any,
        { onSavedPathsSync: (op, pairs, deleted) => synced.push([op, pairs, deleted]), onListError },
    );
    return { actions, sent, synced, ops: () => sent.filter(([a]) => a !== 'explorerList' && a !== 'externalStorages') };
}

beforeEach(() => {
    explorerState.value.clipboard = null;
    explorerState.value.activePaneId = 'left';
    transferState.value.preferences = { conflictPolicy: 'skipIdentical', verifyChecksum: true, sanitizeFatNames: false };
    const tab = getActiveTab('left');
    tab.path = '/music/in';
    tab.selected = ['/music/in/a.mp3', '/music/in/b.mp3'];
});

describe('explorer file operations (6.5)', () => {
    it('copy then paste sends a copy with the transfer preferences and empties the clipboard', () => {
        const { actions, ops } = setup();
        actions.copySelected('left');
        actions.pasteTo('right', '/music/out');
        expect(ops()).toEqual([['explorerCopy', {
            sources: ['/music/in/a.mp3', '/music/in/b.mp3'], destDir: '/music/out',
            conflictPolicy: 'skipIdentical', verifyChecksum: true, sanitizeFatNames: false, paneId: 'right',
        }]]);
        expect(explorerState.value.clipboard).toBeNull();
    });

    it('cut then paste is a move, and a second paste sends nothing', () => {
        const { actions, ops } = setup();
        actions.cutSelected('left');
        actions.pasteTo('left', '/music/out');
        actions.pasteTo('left', '/music/out');
        expect(ops().map(([a]) => a)).toEqual(['explorerMove']);
    });

    it('the clipboard holds a copy of the selection, not the live list', () => {
        const { actions, ops } = setup();
        actions.copySelected('left');
        getActiveTab('left').selected = ['/music/in/other.mp3'];
        actions.pasteTo('left', '/music/out');
        expect(ops()[0][1].sources).toEqual(['/music/in/a.mp3', '/music/in/b.mp3']);
    });

    it('nothing selected, no target or no sources: nothing is sent', () => {
        const { actions, ops } = setup();
        getActiveTab('left').selected = [];
        actions.copySelected('left');
        actions.pasteTo('left');
        actions.moveOrCopyTo('move', [], '/x');
        actions.moveOrCopyTo('copy', ['/a.mp3'], '');
        actions.deletePaths([]);
        actions.duplicatePaths([]);
        expect(ops()).toEqual([]);
    });

    it('delete goes to the trash unless asked to be permanent', () => {
        const { actions, ops } = setup();
        actions.deletePaths(['/music/in/a.mp3']);
        actions.deletePaths(['/music/in/b.mp3'], true, 'right');
        expect(ops()).toEqual([
            ['explorerDelete', { paths: ['/music/in/a.mp3'], permanent: false, paneId: 'left' }],
            ['explorerDelete', { paths: ['/music/in/b.mp3'], permanent: true, paneId: 'right' }],
        ]);
    });

    it('rename and new folder trim the name and refuse a blank one', () => {
        const { actions, ops } = setup();
        actions.renamePath('/music/in/a.mp3', '  b.mp3 ');
        actions.renamePath('/music/in/a.mp3', '   ');
        actions.createDir('/music/in', ' New ');
        actions.createDir('/music/in', '');
        expect(ops()).toEqual([
            ['explorerRename', { path: '/music/in/a.mp3', newName: 'b.mp3', paneId: 'left' }],
            ['explorerMkdir', { parent: '/music/in', name: 'New', paneId: 'left' }],
        ]);
    });

    it('move and duplicate carry the transfer preferences', () => {
        const { actions, ops } = setup();
        actions.moveOrCopyTo('move', ['/a.mp3'], '/out');
        actions.duplicatePaths(['/a.mp3']);
        for (const [, params] of ops()) {
            expect(params).toMatchObject({ conflictPolicy: 'skipIdentical', verifyChecksum: true, sanitizeFatNames: false });
        }
        expect(ops().map(([a]) => a)).toEqual(['explorerMove', 'explorerDuplicate']);
    });

    it('a finished operation updates the saved tracks and reloads the visible folders', () => {
        const { actions, synced, sent } = setup();
        actions.handleExplorerEvent({ action: 'explorerOpDone', op: 'rename', pairs: [['/music/in/a.mp3', '/music/in/c.mp3']] } as any);
        expect(synced).toEqual([['rename', [['/music/in/a.mp3', '/music/in/c.mp3']], []]]);
        expect(sent.some(([a, p]) => a === 'explorerList' && p.path === '/music/in')).toBe(true);
    });

    it('a slow folder listing that answers late never replaces the newer one', () => {
        const { actions } = setup();
        const tab = getActiveTab('left');
        tab.reqSeq = 5;
        const entry = (path: string) => ({ path, filename: path, dir: false, playlist: false, isAudio: true, ext: 'mp3', size: 1, mtimeSec: 0, readonly: false });
        actions.handleExplorerEvent({ action: 'explorerList', paneId: `left:${tab.id}#4`, path: '/old', entries: [entry('/old/x.mp3')] } as any);
        expect(tab.path).toBe('/music/in');
        actions.handleExplorerEvent({ action: 'explorerList', paneId: `left:${tab.id}#5`, path: '/new', entries: [entry('/new/y.mp3')] } as any);
        expect(tab.path).toBe('/new');
        expect(tab.entries.map(e => e.path)).toEqual(['/new/y.mp3']);
    });

    it('a listing error keeps the last good listing', () => {
        const { actions } = setup();
        const tab = getActiveTab('left');
        tab.reqSeq = undefined;
        tab.entries = [{ path: '/music/in/a.mp3' } as any];
        actions.handleExplorerEvent({ action: 'explorerList', paneId: `left:${tab.id}`, path: '/gone', error: 'No such file or directory' } as any);
        expect(tab.path).toBe('/music/in');
        expect(tab.entries.map(e => e.path)).toEqual(['/music/in/a.mp3']);
        expect(tab.loading).toBe(false);
    });

    // A folder refused by macOS showed only a toast, without the guide to grant access
    it('a listing error goes to onListError first, and a handled one shows no toast', async () => {
        const { Notify } = await import('quasar');
        vi.mocked(Notify.create).mockClear();
        const errors: string[] = [];
        const { actions } = setup((e, path) => { errors.push(`${e} ${path}`); return e.startsWith('permission'); });
        const tab = getActiveTab('left');
        tab.reqSeq = undefined;
        actions.handleExplorerEvent({ action: 'explorerList', paneId: `left:${tab.id}`, path: '/Volumes/DJ', error: 'permission denied: /Volumes/DJ' } as any);
        expect(errors).toEqual(['permission denied: /Volumes/DJ /Volumes/DJ']);
        expect(Notify.create).not.toHaveBeenCalled();
        actions.handleExplorerEvent({ action: 'explorerList', paneId: `left:${tab.id}`, path: '/gone', error: 'No such file or directory' } as any);
        expect(Notify.create).toHaveBeenCalledTimes(1);
    });
});
