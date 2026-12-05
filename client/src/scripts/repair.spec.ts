import { describe, expect, it } from 'vitest';
import { handleRepairSocketEvent, repairState, resetRepairRun } from './repair';

const item = (path: string, state: string) => ({ path, state } as any);

describe('repair run state (6.5)', () => {
    it('a dry run counts what needs fixing and lists problems before the healthy files', () => {
        resetRepairRun(true);
        handleRepairSocketEvent({ action: 'repairStart', files: 3 } as any);
        handleRepairSocketEvent({ action: 'repairProgressBatch', okDelta: 1, items: [item('/ok.mp3', 'ok'), item('/bad.mp3', 'needs_fix')] } as any);
        handleRepairSocketEvent({ action: 'repairProgressBatch', okDelta: 0, items: [item('/broken.mp3', 'failed')] } as any);
        expect(repairState).toMatchObject({ total: 3, okCount: 1, needsFixCount: 1, failedCount: 1, fixedCount: 0, resultsFilter: 'issues' });
        expect(repairState.results.map(r => r.path)).toEqual(['/broken.mp3', '/bad.mp3', '/ok.mp3']);
        handleRepairSocketEvent({ action: 'repairDone', stopped: false } as any);
        expect(repairState.running).toBe(false);
        expect(repairState.resultsFilter).toBe('issues');
    });

    it('a clean dry run shows every file', () => {
        resetRepairRun(true);
        handleRepairSocketEvent({ action: 'repairProgressBatch', okDelta: 2, items: [] } as any);
        handleRepairSocketEvent({ action: 'repairDone' } as any);
        expect(repairState.resultsFilter).toBe('all');
    });

    it('a real run that fixed everything shows the fixed files', () => {
        resetRepairRun(false);
        handleRepairSocketEvent({ action: 'repairProgressBatch', okDelta: 0, items: [item('/a.mp3', 'fixed')] } as any);
        handleRepairSocketEvent({ action: 'repairDone' } as any);
        expect(repairState).toMatchObject({ fixedCount: 1, resultsFilter: 'fixed', lastDryRun: false });
    });

    it('after Stop, late batches from the old run are not counted', () => {
        resetRepairRun(false);
        repairState.stopping = true;
        handleRepairSocketEvent({ action: 'repairProgressBatch', okDelta: 5, items: [item('/a.mp3', 'fixed')] } as any);
        handleRepairSocketEvent({ action: 'repairScanning', filesFound: 9, currentDir: '/x' } as any);
        expect(repairState).toMatchObject({ okCount: 0, fixedCount: 0, scanFilesFound: 0 });
        handleRepairSocketEvent({ action: 'repairDone', stopped: true } as any);
        expect(repairState).toMatchObject({ running: false, stopping: false });
    });

    it('a folder dropped on the screen becomes the path', () => {
        handleRepairSocketEvent({ action: 'browse', path: '/music' } as any);
        expect(repairState.path).toBe('/music');
    });
});
