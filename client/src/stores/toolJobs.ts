// Background tasks (ADR 002): the batch tool jobs, the open job's log (one page at a time) and the
// panel. Live updates reach every window from the backend; the log is never loaded whole.
import { Notify } from 'quasar';
import { computed, ref } from 'vue';
import type { ItemState, ToolJobItem, ToolJobSummary } from '../generated/protocol';
import { currentPhase, phasesOf, runProgress, type PhaseView } from '../logic/standardize';
import { appendPage, isRunning, needsAttention, nextAfterSeq, progressOf, upsertJob } from '../logic/toolJobs';
import { t } from '../scripts/i18n';
import { send, storeEvents } from './connection';

export const toolJobsState = ref({
    jobs: [] as ToolJobSummary[],
    /** Latest file of each running job */
    current: {} as Record<string, string | null>,
    panelOpen: false,
    /** The job whose log is open in the panel */
    openJobId: null as string | null,
    filter: null as ItemState | null,
    search: '',
    items: [] as ToolJobItem[],
    /** No rows after the loaded ones (for now: a running job adds more) */
    end: false,
    /** A page request is on its way */
    loading: false,
    /** The filter changed while a page was on its way: load again from the start */
    stale: false,
});

/** The jobs the list shows: a standardize run's phases are inside it, not beside it */
export const topJobs = computed(() => toolJobsState.value.jobs.filter(j => j.parentId === null));
/** The batch running now (one at a time, ADR 002): a standardize run rather than its phase */
export const runningJob = computed(() =>
    topJobs.value.find(isRunning) ?? toolJobsState.value.jobs.find(isRunning) ?? null,
);
export const attentionJobs = computed(() => topJobs.value.filter(needsAttention));

/** The phases of a standardize job */
export function phasesOfJob(parent: ToolJobSummary): PhaseView[] {
    return phasesOf(parent, toolJobsState.value.jobs);
}

/** The phase a standardize job is on (running now, or the last one that ran); null for a tool job */
export function phaseOfJob(job: ToolJobSummary | null): PhaseView | null {
    return job?.kind === 'standardize' ? currentPhase(phasesOfJob(job)) : null;
}

/** 0–1: a standardize run over all its phases, a tool job over its files */
export function jobProgress(job: ToolJobSummary): number {
    return job.kind === 'standardize' ? runProgress(phasesOfJob(job)) : progressOf(job);
}

/** The job whose progress and file show for `job`: the phase running for a standardize run */
export function progressJob(job: ToolJobSummary): ToolJobSummary {
    return phaseOfJob(job)?.job ?? job;
}
export const openJob = computed(() =>
    toolJobsState.value.jobs.find(j => j.jobId === toolJobsState.value.openJobId) ?? null,
);

function requestPage() {
    const s = toolJobsState.value;
    if (!s.openJobId || s.loading) return;
    s.loading = true;
    send('toolJobItems', {
        jobId: s.openJobId,
        query: { state: s.filter, search: s.search || null, afterSeq: nextAfterSeq(s.items), limit: 0 },
    });
}

function restartLog() {
    const s = toolJobsState.value;
    s.items = [];
    s.end = false;
    if (s.loading) s.stale = true;
    else requestPage();
}

export function togglePanel(open = !toolJobsState.value.panelOpen) {
    toolJobsState.value.panelOpen = open;
    if (open) send('toolJobsList');
}

/** Open a job's log in the panel (null: back to the list) */
export function openJobLog(jobId: string | null) {
    const s = toolJobsState.value;
    s.openJobId = jobId;
    s.filter = null;
    s.search = '';
    s.panelOpen = true;
    restartLog();
}

/** Next page, when the list scrolls near its end */
export function loadMore() {
    if (!toolJobsState.value.end) requestPage();
}

export function setLogFilter(filter: ItemState | null) {
    toolJobsState.value.filter = filter;
    restartLog();
}

export function setLogSearch(search: string) {
    toolJobsState.value.search = search;
    restartLog();
}

/** Stop a job; a phase stops its whole standardize run */
export function stopJob(jobId: string) {
    const job = toolJobsState.value.jobs.find(j => j.jobId === jobId);
    send('toolJobStop', { jobId: job?.parentId ?? jobId });
}

export function clearJob(jobId: string) {
    send('toolJobDelete', { jobId });
}

/** Start an interrupted or stopped job again from where it stopped (one batch at a time) */
export function resumeJob(jobId: string) {
    if (busyWithJob()) return;
    send('toolJobResume', { jobId });
}

export function clearFinishedJobs() {
    send('toolJobsClearFinished');
}

/** A batch went to the background: the dialog that started it closes, the user follows it in the
 *  panel (the icon and the pill) */
export function notifyStartedInBackground() {
    Notify.create({ message: t('jobs.startedHint'), color: 'grey-9', position: 'top-right', timeout: 3000 });
}

/** One batch tool at a time (ADR 002): true, after telling the user, when one is running */
export function busyWithJob(): boolean {
    const job = runningJob.value;
    if (!job) return false;
    const phase = phaseOfJob(job);
    const message = job.kind === 'standardize'
        ? t('jobs.busyStandardize', { n: phase?.phase ?? 1, total: job.plan.length })
        : t('jobs.busy', { tool: t(`jobs.kind.${job.kind}`), pct: Math.round(progressOf(job) * 100) });
    Notify.create({
        message,
        color: 'warning',
        textColor: 'black',
        position: 'top-right',
        timeout: 4000,
        actions: [{ label: t('jobs.openLog'), color: 'black', handler: () => openJobLog(job.jobId) }],
    });
    return true;
}

export function registerToolJobsEvents() {
    storeEvents.on('toolJobsList', (e) => {
        toolJobsState.value.jobs = e.jobs;
    });
    storeEvents.on('toolJobUpdated', (e) => {
        const s = toolJobsState.value;
        s.jobs = upsertJob(s.jobs, e.job);
        if (isRunning(e.job)) s.current[e.job.jobId] = e.current ?? s.current[e.job.jobId] ?? null;
        else delete s.current[e.job.jobId];
        // The open log follows the running job: rows it added after the last page
        if (s.openJobId === e.job.jobId && s.end) {
            s.end = false;
            requestPage();
        }
    });
    storeEvents.on('toolJobRemoved', (e) => {
        const s = toolJobsState.value;
        // A standardize run's phases go with it
        const gone = new Set(s.jobs.filter(j => j.jobId === e.jobId || j.parentId === e.jobId).map(j => j.jobId));
        s.jobs = s.jobs.filter(j => !gone.has(j.jobId));
        if (s.openJobId && gone.has(s.openJobId)) openJobLog(null);
    });
    storeEvents.on('toolJobResumeRefused', (e) => {
        Notify.create({ message: t(`jobs.resumeRefused.${e.reason}`), color: 'warning', textColor: 'black', position: 'top-right', timeout: 4000 });
    });
    storeEvents.on('toolJobItems', (e) => {
        const s = toolJobsState.value;
        s.loading = false;
        if (s.stale) {
            s.stale = false;
            requestPage();
            return;
        }
        if (e.jobId !== s.openJobId || e.afterSeq !== nextAfterSeq(s.items)) return;
        s.items = appendPage(s.items, e.items);
        s.end = e.end;
    });
    // A window that opens late still sees the running batch
    send('toolJobsList');
}
