import { beforeEach, describe, expect, it, vi } from 'vitest';

const notify = vi.fn();
vi.mock('quasar', () => ({ Notify: { create: (o: any) => notify(o) } }));
vi.mock('./onetagger', () => ({ get1t: () => ({ settings: { value: { language: 'en' } } }) }));

const PREFS_KEY = 'waxlab_transfer_prefs';

async function load(prefs?: unknown) {
    vi.resetModules();
    localStorage.clear();
    if (prefs !== undefined) localStorage.setItem(PREFS_KEY, typeof prefs === 'string' ? prefs : JSON.stringify(prefs));
    return await import('./transfers');
}

function job(over: Partial<import('./transfers').TransferJobSummary> = {}): import('./transfers').TransferJobSummary {
    return {
        jobId: 'j1', op: 'move', status: 'running', sources: ['/a'], destDir: '/b', destLabel: 'b',
        options: { conflictPolicy: 'rename', verifyChecksum: false, sanitizeFatNames: true },
        totalFiles: 2, doneFiles: 0, skippedFiles: 0, failedFiles: 0, totalBytes: 10, doneBytes: 0,
        speedBps: 0, currentFileBytes: 0, currentFileTotalBytes: 0, warnings: [], recentErrors: [],
        createdAt: 0, updatedAt: 0, uiSynced: false, canResume: false, ...over,
    };
}

beforeEach(() => notify.mockClear());

describe('transfer preferences (6.5)', () => {
    it('the safe defaults: rename on conflict, FAT names cleaned, no checksum', async () => {
        const { transferState } = await load();
        expect(transferState.value.preferences).toEqual({ conflictPolicy: 'rename', verifyChecksum: false, sanitizeFatNames: true });
    });

    it('an unknown or broken saved policy falls back to rename, never to overwrite', async () => {
        expect((await load({ conflictPolicy: 'replaceAll' })).transferState.value.preferences.conflictPolicy).toBe('rename');
        expect((await load('{not json')).transferState.value.preferences.conflictPolicy).toBe('rename');
        expect((await load({ conflictPolicy: 'overwrite' })).transferState.value.preferences.conflictPolicy).toBe('overwrite');
    });

    it('saved preferences come back on the next start', async () => {
        const first = await load();
        first.saveTransferPreferences({ conflictPolicy: 'skipIdentical', verifyChecksum: true, sanitizeFatNames: false });
        const saved = localStorage.getItem(PREFS_KEY);
        expect((await load(saved!)).transferState.value.preferences).toEqual({ conflictPolicy: 'skipIdentical', verifyChecksum: true, sanitizeFatNames: false });
    });
});

describe('transfer jobs (6.5)', () => {
    async function setup() {
        const mod = await load();
        const sent: [string, any][] = [];
        const batches: [string, [string, string][], string[]][] = [];
        let refreshes = 0;
        const actions = mod.useTransferActions(((a: string, p?: any) => { sent.push([a, p]); }) as any, {
            onSyncBatch: (op, pairs, deleted) => batches.push([op, pairs, deleted]),
            onRefreshExplorer: () => { refreshes += 1; },
        });
        return { mod, actions, sent, batches, refreshes: () => refreshes };
    }

    it('a job that ends refreshes the explorer and is marked as seen by the interface, once', async () => {
        const { actions, sent, refreshes } = await setup();
        actions.handleTransferEvent({ action: 'transferJobUpdated', job: job() } as any);
        expect(sent).toEqual([]);
        actions.handleTransferEvent({ action: 'transferJobUpdated', job: job({ status: 'completed', doneFiles: 2 }) } as any);
        actions.handleTransferEvent({ action: 'transferJobUpdated', job: job({ status: 'completed', doneFiles: 2 }) } as any);
        expect(sent).toEqual([['transferMarkUiSynced', { jobId: 'j1' }]]);
        expect(refreshes()).toBe(1);
    });

    it('a job with errors or failed opens the drawer', async () => {
        const { mod, actions } = await setup();
        actions.handleTransferEvent({ action: 'transferJobUpdated', job: job() } as any);
        actions.handleTransferEvent({ action: 'transferJobUpdated', job: job({ status: 'completedWithErrors', failedFiles: 1 }) } as any);
        expect(mod.transferState.value.drawerOpen).toBe(true);
        expect(notify).toHaveBeenCalledWith(expect.objectContaining({ color: 'warning' }));
    });

    it('jobs that ended while the window was closed are synced from the snapshot', async () => {
        const { actions, sent, refreshes } = await setup();
        actions.handleTransferEvent({ action: 'transferSnapshot', jobs: [job({ status: 'completed' }), job({ jobId: 'j2', status: 'completed', uiSynced: true })] } as any);
        expect(sent).toEqual([['transferMarkUiSynced', { jobId: 'j1' }]]);
        expect(refreshes()).toBe(1);
    });

    it('an interrupted job (app closed in the middle) opens the drawer once to offer resuming', async () => {
        const { mod, actions } = await setup();
        actions.handleTransferEvent({ action: 'transferSnapshot', jobs: [job({ status: 'interrupted', canResume: true })] } as any);
        expect(mod.transferState.value.drawerOpen).toBe(true);
        expect(mod.attentionJobs.value.map(j => j.jobId)).toEqual(['j1']);
        mod.transferState.value.drawerOpen = false;
        actions.handleTransferEvent({ action: 'transferSnapshot', jobs: [job({ status: 'interrupted', canResume: true })] } as any);
        expect(mod.transferState.value.drawerOpen).toBe(false);
    });

    it('each synced batch moves the saved paths, and the last one marks the job', async () => {
        const { actions, sent, batches } = await setup();
        actions.handleTransferEvent({ action: 'transferBatchSynced', batch: { jobId: 'j1', op: 'move', pairs: [['/a/x', '/b/x']], deleted: [], finished: false } } as any);
        actions.handleTransferEvent({ action: 'transferBatchSynced', batch: { jobId: 'j1', op: 'move', pairs: [], deleted: [], finished: true } } as any);
        expect(batches).toEqual([['move', [['/a/x', '/b/x']], []]]);
        expect(sent).toEqual([['transferMarkUiSynced', { jobId: 'j1' }]]);
    });

    it('cancel only cleans up partial files when asked', async () => {
        const { actions, sent } = await setup();
        actions.cancel('j1');
        actions.cancel('j1', true);
        expect(sent).toEqual([
            ['transferCancel', { jobId: 'j1', cleanupPartial: false }],
            ['transferCancel', { jobId: 'j1', cleanupPartial: true }],
        ]);
    });

    it('a removed job leaves the list', async () => {
        const { mod, actions } = await setup();
        actions.handleTransferEvent({ action: 'transferJobUpdated', job: job() } as any);
        actions.handleTransferEvent({ action: 'transferJobRemoved', jobId: 'j1' } as any);
        expect(mod.transferState.value.jobs).toEqual([]);
        expect(actions.hasActiveJobs()).toBe(false);
    });

    it('speed and time left read well', async () => {
        const { formatSpeed, formatEta } = await load();
        expect(formatSpeed(0)).toBe('—');
        expect(formatSpeed(1536)).toBe('1.5 KB/s');
        expect(formatSpeed(200 * 1024 * 1024)).toBe('200 MB/s');
        expect(formatEta(null)).toBe('—');
        expect(formatEta(42.2)).toBe('43s');
        expect(formatEta(125)).toBe('2m 05s');
        expect(formatEta(3 * 3600 + 7 * 60)).toBe('3h 07m');
    });
});
