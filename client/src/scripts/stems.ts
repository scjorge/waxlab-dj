import { ref } from 'vue';
import { get1t } from './onetagger';
import type { EventsWithPrefix } from './protocol';
import { events } from './events';

export interface StemModelInfo {
    id: string;
    name: string;
    category: string;
    description: string;
    filename: string;
    bytes: number;
    stems: string[];
    downloaded: boolean;
}

export interface StemFile {
    name: string;
    path: string;
}

export interface StemJob {
    jobId: string;
    path: string;
    modelId: string;
    context: 'player' | 'edit';
    clipId?: string;
    stage: string;
    progress: number;
    downloadedBytes: number;
    totalBytes: number;
    running: boolean;
}

/// Display metadata per stem name
export const STEM_META: Record<string, { label: string; short: string; color: string }> = {
    drums: { label: 'Drums', short: 'D', color: '#ff5252' },
    bass: { label: 'Bass', short: 'B', color: '#ff9d00' },
    other: { label: 'Other', short: 'O', color: '#00d2ff' },
    vocals: { label: 'Vocals', short: 'V', color: '#a855f7' },
    instrumental: { label: 'Instrumental', short: 'I', color: '#22c55e' },
};

export function stemMeta(name: string) {
    return STEM_META[name] ?? { label: name, short: name.slice(0, 1).toUpperCase(), color: '#9e9e9e' };
}

export const stemsState = ref({
    models: [] as StemModelInfo[],
    selectedModelId: 'htdemucs-4s-fp16',
    jobs: {} as Record<string, StemJob>,
});

type DoneListener = (job: StemJob, stems: StemFile[]) => void;
type ErrorListener = (job: StemJob | undefined, error: string, cancelled: boolean) => void;
type CacheListener = (path: string, modelId: string, stems: StemFile[] | null) => void;

const doneListeners = new Set<DoneListener>();
const errorListeners = new Set<ErrorListener>();
const cacheListeners = new Set<CacheListener>();

export function onStemsDone(cb: DoneListener) { doneListeners.add(cb); return () => doneListeners.delete(cb); }
export function onStemsError(cb: ErrorListener) { errorListeners.add(cb); return () => errorListeners.delete(cb); }
export function onStemsCache(cb: CacheListener) { cacheListeners.add(cb); return () => cacheListeners.delete(cb); }

let jobCounter = 0;
function newJobId() {
    jobCounter += 1;
    return `stems_${Date.now()}_${jobCounter}`;
}

function handleStemsEvent(json: EventsWithPrefix<'stems'>) {
    switch (json.action) {
        case 'stemsModels':
            stemsState.value.models = json.models ?? [];
            if (!stemsState.value.models.some(m => m.id === stemsState.value.selectedModelId) && stemsState.value.models.length) {
                stemsState.value.selectedModelId = stemsState.value.models[0].id;
            }
            break;
        case 'stemsCacheResult':
            cacheListeners.forEach(cb => cb(json.path, json.modelId, json.ready ? (json.stems ?? []) : null));
            break;
        case 'stemsStart': {
            stemsState.value.jobs[json.jobId] = {
                jobId: json.jobId,
                path: json.path,
                modelId: json.modelId,
                context: (json.context ?? 'player') as 'player' | 'edit',
                clipId: json.clipId ?? undefined,
                stage: 'starting',
                progress: 0,
                downloadedBytes: 0,
                totalBytes: 0,
                running: true,
            };
            break;
        }
        case 'stemsProgress': {
            const job = stemsState.value.jobs[json.jobId];
            if (job) {
                job.stage = json.stage;
                job.progress = json.progress;
                job.downloadedBytes = json.downloadedBytes ?? 0;
                job.totalBytes = json.totalBytes ?? 0;
            }
            break;
        }
        case 'stemsDone': {
            const job = stemsState.value.jobs[json.jobId];
            if (job) {
                job.running = false;
                job.progress = 1;
                job.stage = 'done';
                doneListeners.forEach(cb => cb(job, json.stems ?? []));
                delete stemsState.value.jobs[json.jobId];
            }
            fetchStemModels();
            break;
        }
        case 'stemsError': {
            const job = stemsState.value.jobs[json.jobId];
            if (job) job.running = false;
            errorListeners.forEach(cb => cb(job, json.error ?? 'Unknown error', !!json.cancelled));
            delete stemsState.value.jobs[json.jobId];
            break;
        }
    }
}

/// Idempotent, safe to call from any component (kept after unmount like stream events)
let stemsRegistered = false;
export function registerStemsEvents() {
    if (stemsRegistered) return;
    stemsRegistered = true;
    events.onPrefix('stems', handleStemsEvent);
}

export function fetchStemModels() {
    registerStemsEvents();
    get1t().send('stemsListModels');
}

export function checkStemsCache(path: string, modelId: string) {
    registerStemsEvents();
    get1t().send('stemsCheckCache', { path, modelId });
}

export function startStemsSeparation(opts: { path: string; modelId: string; context: 'player' | 'edit'; clipId?: string; force?: boolean }): string {
    registerStemsEvents();
    const jobId = newJobId();
    get1t().send('stemsSeparate', {
        path: opts.path,
        modelId: opts.modelId,
        jobId,
        context: opts.context,
        clipId: opts.clipId ?? null,
        force: !!opts.force,
    });
    return jobId;
}

export function cancelStemsJob(jobId: string) {
    get1t().send('stemsCancel', { jobId });
}

export function stageLabelKey(stage: string): string {
    switch (stage) {
        case 'downloading': return 'stems.stageDownloading';
        case 'decoding': return 'stems.stageDecoding';
        case 'separating': return 'stems.stageSeparating';
        case 'saving': return 'stems.stageSaving';
        default: return 'stems.stageStarting';
    }
}

export function formatModelSize(bytes: number): string {
    return `${Math.round(bytes / (1024 * 1024))} MB`;
}
