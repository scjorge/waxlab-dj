// Small pieces of the tool screens' result lists (6.2)

/** File name of a path (either separator) */
export function baseName(p: string): string {
    return p.split(/[\\/]/).pop() || p;
}

/** Add `item` on top of a list that keeps only the newest `max` */
export function pushRecent<T>(list: T[], item: T, max: number): void {
    list.unshift(item);
    if (list.length > max) list.length = max;
}

/** An analyzer result counts as failed when the file or its similarity analysis failed */
export function isAnalyzerFailure(item: { state?: string | null; similarityStatus?: string | null }): boolean {
    return item.state === 'failed' || !!item.similarityStatus?.startsWith('failed');
}

export type RepairFilter = 'issues' | 'fixed' | 'failed' | 'all';
const REPAIR_STATE: Record<Exclude<RepairFilter, 'all'>, string> = { issues: 'needs_fix', fixed: 'fixed', failed: 'failed' };

/** The repair results a filter shows */
export function filterRepairResults<T extends { state: string }>(results: T[], filter: string): T[] {
    const state = REPAIR_STATE[filter as Exclude<RepairFilter, 'all'>];
    return state ? results.filter(r => r.state === state) : results;
}
