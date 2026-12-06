// Library standardize (spec docs/specs/library-standardize.md): the pure rules of the profiles
// (steps in a fixed order, each pointing at a tool profile), the request sent at Start (the tool
// profiles' configs copied in) and the phases of a running job as the panel shows them.
import type {
    StandardizeRequest, StandardizeScope, StandardizeSteps, TaggerConfigs, ToolJobStatus, ToolJobSummary, ToolKind,
} from '../generated/protocol';

/** The tools of a standardize profile, in the order they run (fixed: it can't be changed) */
export const STEP_ORDER = ['repair', 'autotag', 'analyzer', 'renamer', 'converter', 'loudness'] as const;
export type StepTool = typeof STEP_ORDER[number];
/** The steps that use a tool profile (Repair has none) */
export type ProfiledTool = Exclude<StepTool, 'repair'>;

/** A standardize profile as the settings keep it: Repair on/off, and the name of the tool profile
 *  of each other step (null: the step is off) */
export interface StandardizeProfile {
    name: string;
    repair: boolean;
    autotag: string | null;
    analyzer: string | null;
    renamer: string | null;
    converter: string | null;
    loudness: string | null;
}

interface NamedConfig { name: string; config: unknown }

/** The tool profiles a standardize profile can point at, per tool */
export type ToolProfiles = Record<ProfiledTool, NamedConfig[]>;

export function newProfile(name: string): StandardizeProfile {
    return { name, repair: true, autotag: null, analyzer: null, renamer: null, converter: null, loudness: null };
}

/** `base`, or `base (2)`, `base (3)`… : a name none of `names` has */
export function uniqueName(base: string, names: string[]): string {
    if (!names.includes(base)) return base;
    let i = 2;
    while (names.includes(`${base} (${i})`)) i++;
    return `${base} (${i})`;
}

export function isOn(p: StandardizeProfile, tool: StepTool): boolean {
    return tool === 'repair' ? p.repair : p[tool] !== null;
}

export function stepsOn(p: StandardizeProfile): StepTool[] {
    return STEP_ORDER.filter(tool => isOn(p, tool));
}

export type ProfileIssue =
    | { kind: 'noSteps' }
    | { kind: 'missingProfile'; tool: ProfiledTool; profile: string }
    | { kind: 'noPlatforms' };

/** What keeps a profile from starting: no step on, a step pointing at a deleted tool profile,
 *  Auto Tag without platforms */
export function profileIssues(p: StandardizeProfile, tools: ToolProfiles): ProfileIssue[] {
    const issues: ProfileIssue[] = [];
    if (stepsOn(p).length === 0) issues.push({ kind: 'noSteps' });
    for (const tool of STEP_ORDER) {
        if (tool === 'repair') continue;
        const name = p[tool];
        if (name === null) continue;
        const found = tools[tool].find(t => t.name === name);
        if (!found) issues.push({ kind: 'missingProfile', tool, profile: name });
        else if (tool === 'autotag' && !((found.config as { platforms?: string[] }).platforms?.length)) {
            issues.push({ kind: 'noPlatforms' });
        }
    }
    return issues;
}

/** A copy of a config without its own input folder (the run points it at the scope) */
function detached<T>(config: unknown): T {
    const copy = JSON.parse(JSON.stringify(config ?? {})) as Record<string, unknown>;
    delete copy.path;
    return copy as T;
}

/** The configs the tools get, as each tool screen sends them */
function stepConfig(tool: ProfiledTool, config: unknown): unknown {
    const c = detached<Record<string, unknown>>(config);
    const blank = (v: unknown) => (typeof v === 'string' && v.trim() ? v.trim() : null);
    switch (tool) {
        case 'autotag':
            return { ...c, type: 'autoTagger' } as TaggerConfigs;
        case 'renamer':
        case 'converter':
            return { ...c, outDir: blank(c.outDir) };
        case 'loudness': {
            // As the Loudness screen: no audio change in a dry run, tagged files skipped only for real
            const changesAudio = c.apply !== 'none' && !c.dryRun;
            return { ...c, skipTagged: !!c.skipTagged && !c.dryRun, apply: changesAudio ? c.apply : 'none', threads: 0 };
        }
        default:
            return c;
    }
}

/** The request of a Start: the tool profiles' configs copied in (later edits change nothing).
 *  Null when the profile has issues (see `profileIssues`) */
export function buildRequest(
    p: StandardizeProfile, tools: ToolProfiles, scope: StandardizeScope, simulate: boolean,
): StandardizeRequest | null {
    if (profileIssues(p, tools).length > 0) return null;
    const steps: StandardizeSteps = { repair: p.repair };
    for (const tool of STEP_ORDER) {
        if (tool === 'repair') continue;
        const name = p[tool];
        const found = name === null ? undefined : tools[tool].find(t => t.name === name);
        if (found) (steps as Record<string, unknown>)[tool] = stepConfig(tool, found.config);
    }
    return { profile: p.name, scope, steps, simulate };
}

/** Whether `path` is inside one of the library folders and not in an excluded one (either
 *  separator; case-insensitive on Windows paths) */
export function isInLibrary(path: string, roots: string[], excluded: string[]): boolean {
    const norm = (s: string) => {
        let n = s.trim().replace(/\\/g, '/');
        while (n.length > 1 && n.endsWith('/')) n = n.slice(0, -1);
        return /^[a-z]:/i.test(n) ? n.toLowerCase() : n;
    };
    const under = (p: string, dir: string) => p === dir || p.startsWith(dir === '/' ? '/' : `${dir}/`);
    const p = norm(path);
    if (!p) return false;
    return roots.some(r => under(p, norm(r))) && !excluded.some(e => under(p, norm(e)));
}

/** The steps that change files, for the confirmation before a real run */
export function changingSteps(p: StandardizeProfile, tools: ToolProfiles): StepTool[] {
    const config = (tool: ProfiledTool) =>
        (tools[tool].find(t => t.name === p[tool])?.config ?? {}) as Record<string, unknown>;
    return stepsOn(p).filter(tool => {
        if (tool === 'repair' || tool === 'autotag' || tool === 'renamer' || tool === 'converter') return true;
        return !config(tool).dryRun;
    });
}

export interface PhaseView {
    phase: number;
    kind: ToolKind;
    /** null: not started yet */
    job: ToolJobSummary | null;
    state: 'waiting' | ToolJobStatus;
}

/** A standardize job's phases, in order, with the job of each one that started (a resumed phase
 *  is the same job) */
export function phasesOf(parent: ToolJobSummary, jobs: ToolJobSummary[]): PhaseView[] {
    return parent.plan.map((kind, i) => {
        const job = jobs.filter(j => j.parentId === parent.jobId && j.phase === i + 1).pop() ?? null;
        return { phase: i + 1, kind, job, state: job ? job.status : 'waiting' };
    });
}

/** 0–1 over the whole run: each phase is an equal share, the running one by its own progress */
export function runProgress(phases: PhaseView[]): number {
    if (phases.length === 0) return 0;
    const share = (p: PhaseView) => {
        if (!p.job) return 0;
        if (p.job.status !== 'running') return 1;
        const n = p.job.done + p.job.skipped + p.job.failed + p.job.missing;
        return p.job.total > 0 ? Math.min(1, n / p.job.total) : 0;
    };
    return phases.reduce((sum, p) => sum + share(p), 0) / phases.length;
}

/** The phase running now, or the last one that ran */
export function currentPhase(phases: PhaseView[]): PhaseView | null {
    return phases.find(p => p.state === 'running') ?? [...phases].reverse().find(p => p.job) ?? null;
}
