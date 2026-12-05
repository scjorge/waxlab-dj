import { reactive } from 'vue';
import type { EventsWithPrefix } from './protocol';
import type { RepairFileResult } from '../generated/protocol';
import type { BrowseEvent } from './onetagger';

export type RepairResult = RepairFileResult;

export const repairState = reactive({
    path: '',
    subfolders: true,
    running: false,
    stopping: false,
    started: false,
    scanningDirs: false,
    scanFilesFound: 0,
    scanCurrentDir: '',
    lastDryRun: true,
    total: 0,
    okCount: 0,
    needsFixCount: 0,
    fixedCount: 0,
    failedCount: 0,
    resultsFilter: 'issues' as 'issues' | 'all' | 'fixed' | 'failed',
    results: [] as RepairResult[],
});

export function resetRepairRun(dryRun: boolean) {
    repairState.results = [];
    repairState.okCount = 0;
    repairState.needsFixCount = 0;
    repairState.fixedCount = 0;
    repairState.failedCount = 0;
    repairState.total = 0;
    repairState.lastDryRun = dryRun;
    repairState.resultsFilter = dryRun ? 'issues' : 'fixed';
    repairState.stopping = false;
    repairState.scanningDirs = false;
    repairState.scanFilesFound = 0;
    repairState.scanCurrentDir = '';
    repairState.started = true;
    repairState.running = true;
}

export function handleRepairSocketEvent(json: EventsWithPrefix<'repair'> | BrowseEvent) {
    if (json.action === 'browse') {
        repairState.path = json.path;
    } else if (json.action === 'repairScanning') {
        if (repairState.stopping) return;
        repairState.running = true;
        repairState.started = true;
        repairState.scanningDirs = true;
        repairState.scanFilesFound = json.filesFound ?? 0;
        repairState.scanCurrentDir = json.currentDir || '';
    } else if (json.action === 'repairStart') {
        if (repairState.stopping) return;
        repairState.running = true;
        repairState.started = true;
        repairState.scanningDirs = false;
        repairState.total = json.files ?? 0;
    } else if (json.action === 'repairProgressBatch') {
        if (repairState.stopping) return;
        const okDelta = Number(json.okDelta || 0);
        if (okDelta > 0) repairState.okCount += okDelta;
        const items: RepairResult[] = Array.isArray(json.items) ? json.items : [];
        if (items.length > 0) {
            const nonOk: RepairResult[] = [];
            const okSamples: RepairResult[] = [];
            for (const item of items) {
                if (item.state === 'ok') {
                    okSamples.push(item);
                } else {
                    if (item.state === 'needs_fix') repairState.needsFixCount += 1;
                    else if (item.state === 'fixed') repairState.fixedCount += 1;
                    else if (item.state === 'failed') repairState.failedCount += 1;
                    nonOk.push(item);
                }
            }
            if (nonOk.length > 0) {
                repairState.results.unshift(...nonOk);
            }
            if (okSamples.length > 0) {
                repairState.results.push(...okSamples);
            }
        }
    } else if (json.action === 'repairDone') {
        repairState.running = false;
        repairState.stopping = false;
        repairState.scanningDirs = false;
        if (!repairState.lastDryRun && repairState.fixedCount > 0 && repairState.needsFixCount === 0 && repairState.failedCount === 0) {
            repairState.resultsFilter = 'fixed';
        } else if (repairState.lastDryRun && repairState.needsFixCount === 0) {
            repairState.resultsFilter = 'all';
        }
    }
}
