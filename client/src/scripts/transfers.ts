import { computed, ref } from 'vue';
import { Notify } from 'quasar';
import { t } from './i18n';
import type { Send , EventsWithPrefix } from './protocol';

export type TransferOp = 'copy' | 'move' | 'duplicate' | 'delete' | 'deletePermanent';
export type ConflictPolicy = 'rename' | 'skipIdentical' | 'overwrite';
export type JobStatus =
    | 'queued'
    | 'scanning'
    | 'running'
    | 'deletingSource'
    | 'paused'
    | 'interrupted'
    | 'completed'
    | 'completedWithErrors'
    | 'failed'
    | 'cancelled';

export interface TransferJobOptions {
    conflictPolicy: ConflictPolicy;
    verifyChecksum: boolean;
    sanitizeFatNames: boolean;
}

export interface TransferItemError {
    path: string;
    message: string;
}

export interface TransferJobSummary {
    jobId: string;
    op: TransferOp;
    status: JobStatus;
    sources: string[];
    destDir: string;
    destLabel: string;
    paneId?: string;
    options: TransferJobOptions;
    totalFiles: number;
    doneFiles: number;
    skippedFiles: number;
    failedFiles: number;
    totalBytes: number;
    doneBytes: number;
    speedBps: number;
    etaSec?: number | null;
    currentFile?: string | null;
    currentFileBytes: number;
    currentFileTotalBytes: number;
    errorMessage?: string | null;
    warnings: string[];
    recentErrors: TransferItemError[];
    createdAt: number;
    updatedAt: number;
    startedAt?: number | null;
    finishedAt?: number | null;
    uiSynced: boolean;
    canResume: boolean;
    missingVolume?: string | null;
}

export interface SyncBatch {
    jobId: string;
    op: TransferOp;
    pairs: [string, string][];
    deleted: string[];
    finished: boolean;
}

const PREFS_KEY = 'waxlab_transfer_prefs';

function loadPreferences(): TransferJobOptions {
    try {
        const raw = localStorage.getItem(PREFS_KEY);
        if (raw) {
            const p = JSON.parse(raw);
            return {
                conflictPolicy: p.conflictPolicy === 'skipIdentical' || p.conflictPolicy === 'overwrite' ? p.conflictPolicy : 'rename',
                verifyChecksum: Boolean(p.verifyChecksum),
                sanitizeFatNames: p.sanitizeFatNames !== false,
            };
        }
    } catch (_) {}
    return {
        conflictPolicy: 'rename',
        verifyChecksum: false,
        sanitizeFatNames: true,
    };
}

export function saveTransferPreferences(prefs: TransferJobOptions) {
    try {
        localStorage.setItem(PREFS_KEY, JSON.stringify(prefs));
    } catch (_) {}
}

export function isActiveStatus(s: JobStatus): boolean {
    return s === 'queued' || s === 'scanning' || s === 'running' || s === 'deletingSource';
}

export function isTerminalStatus(s: JobStatus): boolean {
    return s === 'completed' || s === 'completedWithErrors' || s === 'failed' || s === 'cancelled';
}

export function formatSpeed(bps?: number): string {
    if (!bps || bps <= 0) return '—';
    const units = ['B/s', 'KB/s', 'MB/s', 'GB/s'];
    let v = bps;
    let u = 0;
    while (v >= 1024 && u < units.length - 1) {
        v /= 1024;
        u++;
    }
    return `${v >= 100 || u === 0 ? v.toFixed(0) : v.toFixed(1)} ${units[u]}`;
}

export function formatEta(sec?: number | null): string {
    if (sec == null || sec < 0 || !Number.isFinite(sec)) return '—';
    if (sec < 60) return `${Math.ceil(sec)}s`;
    const m = Math.floor(sec / 60);
    const s = Math.floor(sec % 60);
    if (m < 60) return `${m}m ${s.toString().padStart(2, '0')}s`;
    const h = Math.floor(m / 60);
    const rm = m % 60;
    return `${h}h ${rm.toString().padStart(2, '0')}m`;
}

export const transferState = ref({
    jobs: [] as TransferJobSummary[],
    drawerOpen: false,
    preferences: loadPreferences(),
    firstSeenAt: {} as Record<string, number>,
    nowMs: Date.now(),
    recoveryPrompted: false,
});

let debounceTimer: ReturnType<typeof setInterval> | null = null;

function ensureDebounceTicker() {
    const now = Date.now();
    const hasYoungActive = transferState.value.jobs.some((j) => {
        if (!isActiveStatus(j.status)) return false;
        const first = transferState.value.firstSeenAt[j.jobId] ?? now;
        return now - first < 450;
    });
    if (hasYoungActive && !debounceTimer) {
        debounceTimer = setInterval(() => {
            transferState.value.nowMs = Date.now();
            const stillYoung = transferState.value.jobs.some((j) => {
                if (!isActiveStatus(j.status)) return false;
                const first = transferState.value.firstSeenAt[j.jobId] ?? transferState.value.nowMs;
                return transferState.value.nowMs - first < 450;
            });
            if (!stillYoung && debounceTimer) {
                clearInterval(debounceTimer);
                debounceTimer = null;
            }
        }, 120);
    }
}

export const activeJobs = computed(() =>
    transferState.value.jobs.filter((j) => isActiveStatus(j.status))
);

export const pausedJobs = computed(() =>
    transferState.value.jobs.filter((j) => j.status === 'paused')
);

export const interruptedJobs = computed(() =>
    transferState.value.jobs.filter((j) => j.status === 'interrupted')
);

export const attentionJobs = computed(() =>
    transferState.value.jobs.filter(
        (j) => j.status === 'interrupted' || j.status === 'failed' || j.status === 'completedWithErrors'
    )
);

export const finishedJobs = computed(() =>
    transferState.value.jobs.filter((j) => isTerminalStatus(j.status))
);

export const visibleDockJobs = computed(() => {
    const now = transferState.value.nowMs;
    return transferState.value.jobs.filter((j) => {
        if (j.status === 'paused' || j.status === 'interrupted' || j.status === 'failed' || j.status === 'completedWithErrors') {
            return true;
        }
        if (isActiveStatus(j.status)) {
            const first = transferState.value.firstSeenAt[j.jobId] ?? now;
            return now - first >= 400 || j.totalBytes >= 64 * 1024 * 1024;
        }
        return false;
    });
});

export const showFloatingPill = computed(
    () => !transferState.value.drawerOpen && visibleDockJobs.value.length > 0
);

export const totalSpeedBps = computed(() =>
    activeJobs.value.reduce((acc, j) => acc + (j.speedBps || 0), 0)
);

export const aggregateProgress = computed(() => {
    const list = [...activeJobs.value, ...pausedJobs.value];
    if (list.length === 0) return 0;
    const total = list.reduce((acc, j) => acc + (j.totalBytes || 0), 0);
    const done = list.reduce((acc, j) => acc + (j.doneBytes || 0), 0);
    if (total <= 0) return 0;
    return Math.max(0, Math.min(1, done / total));
});

export function useTransferActions(
    send: Send,
    hooks?: {
        onSyncBatch?: (op: string, pairs: [string, string][], deleted: string[]) => void;
        onRefreshExplorer?: () => void;
    }
) {
    function trackFirstSeen(job: TransferJobSummary) {
        if (!transferState.value.firstSeenAt[job.jobId]) {
            transferState.value.firstSeenAt[job.jobId] = Date.now();
        }
    }

    function upsertJob(job: TransferJobSummary) {
        trackFirstSeen(job);
        const list = transferState.value.jobs;
        const idx = list.findIndex((j) => j.jobId === job.jobId);
        const prevStatus = idx >= 0 ? list[idx].status : null;
        if (idx >= 0) {
            list[idx] = job;
        } else {
            list.unshift(job);
        }
        ensureDebounceTicker();

        if (prevStatus && !isTerminalStatus(prevStatus) && isTerminalStatus(job.status)) {
            onJobReachedTerminal(job);
        }
    }

    function onJobReachedTerminal(job: TransferJobSummary) {
        hooks?.onRefreshExplorer?.();
        if (!job.uiSynced) {
            send('transferMarkUiSynced', { jobId: job.jobId });
        }
        if (job.status === 'completed') {
            const count = job.doneFiles || job.skippedFiles;
            if (count > 0) {
                Notify.create({
                    message: t('notify.explorerSynced', { op: (t(`transfer.op.${job.op}`) !== `transfer.op.${job.op}` ? t(`transfer.op.${job.op}`) : job.op), count }),
                    color: 'primary',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 2000,
                });
            }
        } else if (job.status === 'completedWithErrors') {
            transferState.value.drawerOpen = true;
            Notify.create({
                message: t('notify.transferErrors', { count: job.failedFiles }),
                color: 'warning',
                textColor: 'black',
                position: 'top-right',
                timeout: 3500,
            });
        } else if (job.status === 'failed') {
            transferState.value.drawerOpen = true;
            Notify.create({
                message: job.errorMessage || 'Transfer failed',
                color: 'negative',
                position: 'top-right',
                timeout: 4000,
            });
        }
    }

    function requestList() {
        send('transferList');
    }

    function pause(jobId: string) {
        send('transferPause', { jobId });
    }

    function resume(jobId: string) {
        send('transferResume', { jobId });
    }

    function cancel(jobId: string, cleanupPartial = false) {
        send('transferCancel', { jobId, cleanupPartial });
    }

    function retryFailed(jobId: string) {
        send('transferRetryFailed', { jobId });
    }

    function prioritize(jobId: string) {
        send('transferPrioritize', { jobId });
    }

    function dismiss(jobId: string) {
        send('transferDismiss', { jobId });
    }

    function clearFinished() {
        send('transferClearFinished');
    }

    function handleTransferEvent(json: EventsWithPrefix<'transfer'>) {
        if (json.action === 'transferSnapshot' && Array.isArray(json.jobs)) {
            const jobs = json.jobs as TransferJobSummary[];
            for (const j of jobs) {
                trackFirstSeen(j);
                if (isTerminalStatus(j.status) && !j.uiSynced) {
                    hooks?.onRefreshExplorer?.();
                    send('transferMarkUiSynced', { jobId: j.jobId });
                }
            }
            transferState.value.jobs = jobs;
            ensureDebounceTicker();

            if (
                !transferState.value.recoveryPrompted &&
                jobs.some((j) => j.status === 'interrupted')
            ) {
                transferState.value.recoveryPrompted = true;
                transferState.value.drawerOpen = true;
            }
            return;
        }

        if (json.action === 'transferJobUpdated' && json.job) {
            upsertJob(json.job as TransferJobSummary);
            return;
        }

        if (json.action === 'transferBatchSynced' && json.batch) {
            const batch = json.batch as SyncBatch;
            if (batch.pairs.length > 0 || batch.deleted.length > 0) {
                hooks?.onSyncBatch?.(batch.op, batch.pairs, batch.deleted);
            }
            if (batch.finished) {
                hooks?.onRefreshExplorer?.();
                send('transferMarkUiSynced', { jobId: batch.jobId });
            }
            return;
        }

        if (json.action === 'transferJobRemoved' && json.jobId) {
            transferState.value.jobs = transferState.value.jobs.filter(
                (j) => j.jobId !== json.jobId
            );
            delete transferState.value.firstSeenAt[json.jobId];
        }
    }

    return {
        requestList,
        pause,
        resume,
        cancel,
        retryFailed,
        prioritize,
        dismiss,
        clearFinished,
        handleTransferEvent,
        hasActiveJobs: () => activeJobs.value.length > 0,
        activeJobsCount: () => activeJobs.value.length,
    };
}
