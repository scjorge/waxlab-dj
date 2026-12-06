// Background tasks (ADR 002): the pure rules of the batch tool jobs panel. The jobs and the pages
// of their log come from the backend; this decides what the icon, the pill and the panel show.
import type { ItemState, ToolJobItem, ToolJobStatus, ToolJobSummary } from '../generated/protocol';

/** Files the job is through (done, skipped, failed or not found) */
export function processed(job: ToolJobSummary): number {
    return job.done + job.skipped + job.failed + job.missing;
}

/** 0–1; 0 while the total is unknown (still listing files) */
export function progressOf(job: ToolJobSummary): number {
    return job.total > 0 ? Math.min(1, processed(job) / job.total) : 0;
}

/** A job made of phases (standardize, an export sync): its children are its phases */
export function hasPhases(job: ToolJobSummary | null): boolean {
    return (job?.plan.length ?? 0) > 0;
}

/** The job has rows of its own: every tool job, and a standardize run (its listing); an export
 *  sync has its rows in its phases only */
export function listsFiles(job: ToolJobSummary): boolean {
    return job.kind !== 'export';
}

export function isRunning(job: ToolJobSummary): boolean {
    return job.status === 'running';
}

/** Jobs the user should look at: interrupted, or finished with failed / not found files */
export function needsAttention(job: ToolJobSummary): boolean {
    return job.status === 'interrupted' || job.status === 'completedWithErrors';
}

/** Whether the panel may clear it (a running job can't be) */
export function canClear(status: ToolJobStatus): boolean {
    return status !== 'running';
}

/** Whether it can start again from where it stopped (interrupted or stopped) */
export function canResume(status: ToolJobStatus): boolean {
    return status === 'interrupted' || status === 'stopped';
}

/** Seconds left from the pace so far; null until there is a pace to go by */
export function etaSec(job: ToolJobSummary, nowSec: number): number | null {
    const done = processed(job);
    const elapsed = nowSec - job.createdAt;
    if (!isRunning(job) || done === 0 || job.total <= done || elapsed <= 0) return null;
    return Math.round(((job.total - done) * elapsed) / done);
}

/** `jobs` with `job` put in its place (or first, when new): newest first */
export function upsertJob(jobs: ToolJobSummary[], job: ToolJobSummary): ToolJobSummary[] {
    const i = jobs.findIndex(j => j.jobId === job.jobId);
    if (i < 0) return [job, ...jobs];
    const out = jobs.slice();
    out[i] = job;
    return out;
}

/** `items` followed by the rows of a page that are past the last one (a page may repeat rows) */
export function appendPage(items: ToolJobItem[], page: ToolJobItem[]): ToolJobItem[] {
    const last = items.length ? items[items.length - 1].seq : -1;
    const fresh = page.filter(r => r.seq > last);
    return fresh.length ? items.concat(fresh) : items;
}

/** Where the next page starts */
export function nextAfterSeq(items: ToolJobItem[]): number | null {
    return items.length ? items[items.length - 1].seq : null;
}

/** The file name of a path, and its folder (either separator) */
export function splitPath(path: string): { name: string; folder: string } {
    const cut = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));
    return cut < 0 ? { name: path, folder: '' } : { name: path.slice(cut + 1), folder: path.slice(0, cut) };
}

/** The filter buttons of the log, in order (null: every state) */
export const LOG_FILTERS: (ItemState | null)[] = [null, 'failed', 'missing', 'done', 'skipped'];

/** Colour of a row state (Quasar palette) */
export function stateColor(state: ItemState): string {
    switch (state) {
        case 'done': return 'positive';
        case 'skipped': return 'grey-5';
        case 'failed': return 'negative';
        case 'missing': return 'amber-6';
    }
}
