// Editor state: tracks and clips, selection, undo/redo, transport values, view and canvas refs,
// the project being edited, and the values derived from them (LCD, arrangement length).
import { computed, ref, watchEffect } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { stemsState, stageLabelKey, formatModelSize } from '../../scripts/stems';
import { TRACK_COLORS, DawClip, defaultClipFx, clipTimelineDuration, DawTrack, uid, EditSnapshot, EditProjectSummary, fmtTime } from '../../logic/editModel';
import type { EditorLinks } from './links';
import type { ExportTags } from '../../generated/protocol';

export function createEditState(d: EditorLinks) {
    const $1t = get1t();
    const { t } = useI18n();
    const $q = useQuasar();
    /// Values shared by several parts that must not be reactive (audio nodes, timers, flags)
    const rt = {
        pendingPickTrackId: '',
        audioCtx: undefined as AudioContext | undefined,
        audioCtxEpoch: 0,
        cancelClockWatch: null as (() => void) | null,
        activeSources: [] as AudioBufferSourceNode[],
        rafId: undefined as number | undefined,
        playFromPlayheadOnce: false,
        playStartCtxTime: 0,
        playStartTimelineSec: 0,
        lastMetronomeBeat: -1,
        metroNodes: [] as AudioNode[],
        tapTimes: [] as number[],
        tapPulseTimer: undefined as number | undefined,
        currentProjectCreatedAt: Date.now(),
        pendingQuickTagPath: undefined as string | undefined,
        autoSaveTimer: undefined as number | undefined,
        suppressAutoSave: false,
        offEditStemsListeners: [] as Array<() => void>,
        reverbIr: undefined as AudioBuffer | undefined,
        fxNodes: [] as AudioNode[],
        pruneTimer: undefined as number | undefined,
        audioCacheEpoch: 0,
        leftResizeCleanup: null as (() => void) | null,
        externalDragCleanup: null as (() => void) | null,
        canvasResizeObserver: null as ResizeObserver | null,
        altKeyDown: false,
        metaKeyDown: false,
        staticLayer: null as HTMLCanvasElement | null,
        pendingCreateFolderId: null as string | null,
    };
    const tracks = ref<DawTrack[]>([
        { id: uid('tr'), name: 'Audio 1', color: TRACK_COLORS[0], muted: false, solo: false, volumeDb: 0, pan: 0 },
        { id: uid('tr'), name: 'Audio 2', color: TRACK_COLORS[1], muted: false, solo: false, volumeDb: 0, pan: 0 },
    ]);

    const clips = ref<DawClip[]>([]);

    const activeTrackId = ref<string>(tracks.value[0].id);

    const selectedClipIds = ref<string[]>([]);

    const selectedClipId = computed({
        get: () => selectedClipIds.value[0],
        set: (v: string | undefined) => {
            selectedClipIds.value = v ? [v] : [];
        },
    });

    const rangeSelection = ref<{ trackId: string; startSec: number; endSec: number } | undefined>(undefined);

    const marqueeBox = ref<{ x0: number; y0: number; x1: number; y1: number } | undefined>(undefined);

    const clipboardClips = ref<(Omit<DawClip, 'id' | 'trackId'> & { trackOffset?: number })[]>([]);

    const undoStack = ref<EditSnapshot[]>([]);

    const redoStack = ref<EditSnapshot[]>([]);

    function cloneSnapshot(): EditSnapshot {
        return {
            tracks: tracks.value.map(t => ({ ...t })),
            clips: clips.value.map(c => ({ ...c })),
            selectedClipIds: [...selectedClipIds.value],
        };
    }

    function pushHistory(snapshot?: EditSnapshot) {
        undoStack.value.push(snapshot ?? cloneSnapshot());
        if (undoStack.value.length > 50) undoStack.value.shift();
        redoStack.value = [];
    }

    function applySnapshot(snapshot: EditSnapshot) {
        tracks.value = snapshot.tracks.map(t => ({ ...t }));
        clips.value = snapshot.clips.map(c => ({ ...c }));
        selectedClipIds.value = [...snapshot.selectedClipIds];
        rangeSelection.value = undefined;
        if (!tracks.value.some(t => t.id === activeTrackId.value) && tracks.value[0]) {
            activeTrackId.value = tracks.value[0].id;
        }
        if (playing.value) d.startPlayback();
        else d.draw();
    }

    function undo() {
        const prev = undoStack.value.pop();
        if (!prev) return;
        redoStack.value.push(cloneSnapshot());
        applySnapshot(prev);
    }

    function redo() {
        const next = redoStack.value.pop();
        if (!next) return;
        undoStack.value.push(cloneSnapshot());
        applySnapshot(next);
    }

    const bufferCache = new Map<string, AudioBuffer>();

    const trackMixNodes = new Map<string, { gain: GainNode; pan: StereoPannerNode }>();

    const decodingCount = ref(0);

    const pickingFile = ref(false);

    const exporting = ref(false);

    /** What a mixdown renders: the whole arrangement or the loop region */
    const exportRange = ref<'all' | 'loop'>('all');

    const playing = ref(false);

    const loop = ref(false);

    const metronome = ref(false);

    const playheadSec = ref(0);

    const markerSec = ref(0);

    const bpm = ref(120);

    const tapPulse = ref(false);

    const snapToGrid = ref(true);

    const gridDiv = ref(1);

    const exportFileName = ref('');

    /** The tags the open project exports with, saved in it; null: none given yet */
    const exportTags = ref<ExportTags | null>(null);

    const exportDialog = ref(false);

    const showFx = ref(true);

    const projectsList = ref<EditProjectSummary[]>([]);

    const currentProjectId = ref<string | undefined>($1t.editProjectId.value);

    const currentProjectName = ref('');

    const currentProjectCopyAudio = ref(true);

    const savingProject = ref(false);

    const newProjectName = ref('New Edit');

    const importWaiters = new Map<string, ((finalPath: string) => void)[]>();

    const editStemsJobId = ref<string | null>(null);

    const editStemsJob = computed(() => editStemsJobId.value ? stemsState.value.jobs[editStemsJobId.value] : undefined);

    const editStemsProgressLabel = computed(() => {
        const job = editStemsJob.value;
        if (!job) return '';
        let label = t(stageLabelKey(job.stage));
        if (job.stage === 'downloading' && job.totalBytes > 0) {
            label += ` ${Math.round(job.progress * 100)}% (${formatModelSize(job.downloadedBytes)} / ${formatModelSize(job.totalBytes)})`;
        } else if (job.stage === 'separating') {
            label += ` ${Math.round(job.progress * 100)}%`;
        }
        return label;
    });

    const canRunEditStems = computed(() => selectedClipIds.value.length === 1 && !!selectedClip.value && !editStemsJob.value?.running);

    const stretchCache = new Map<string, AudioBuffer>();

    const viewStart = ref(0);

    const viewEnd = ref(60);

    const canvasRef = ref<HTMLCanvasElement | null>(null);

    const canvasWrap = ref<HTMLDivElement | null>(null);

    const hscrollTrack = ref<HTMLDivElement | null>(null);

    const vscrollTrack = ref<HTMLDivElement | null>(null);

    const trackScrollRef = ref<HTMLDivElement | null>(null);

    const scrollY = ref(0);

    const allClips = computed(() => clips.value);

    const selectedClip = computed(() => clips.value.find(c => c.id === selectedClipId.value));

    const emptyClipPlaceholder = ref<DawClip>({
        id: '',
        trackId: '',
        path: '',
        name: 'No clip selected',
        duration: 0,
        timelineStart: 0,
        trimStart: 0,
        trimEnd: 0,
        fadeIn: 0,
        fadeOut: 0,
        gainDb: 0,
        ...defaultClipFx(),
    });

    const clipModel = computed(() => selectedClip.value ?? emptyClipPlaceholder.value);

    const arrangementEndSec = computed(() => {
        let maxEnd = 0;
        for (const c of clips.value) {
            const end = c.timelineStart + clipTimelineDuration(c);
            if (end > maxEnd) maxEnd = end;
        }
        return maxEnd;
    });

    const hasRange = computed(() => !!rangeSelection.value && (rangeSelection.value.endSec - rangeSelection.value.startSec) > 0.02);

    const canCopyOrCut = computed(() => hasRange.value || !!selectedClip.value);

    const canSplit = computed(() => {
        if (selectedClipIds.value.length > 1) return false;
        if (hasRange.value) return true;
        const c = selectedClip.value;
        if (!c) return false;
        const end = c.timelineStart + clipTimelineDuration(c);
        return markerSec.value > c.timelineStart + 0.02 && markerSec.value < end - 0.02;
    });

    const showHours = computed(() => arrangementEndSec.value >= 3600 || playheadSec.value >= 3600);

    // The playhead changes every frame while playing. Writing the LCD text directly keeps
    // that from re-rendering the whole (very large) Edit template 60x per second.
    const lcdTimeEl = ref<HTMLSpanElement | null>(null);

    const lcdBarEl = ref<HTMLSpanElement | null>(null);

    watchEffect(() => {
        const timeText = fmtTime(playheadSec.value, showHours.value);
        const barText = fmtBarBeat(playheadSec.value);
        if (lcdTimeEl.value && lcdTimeEl.value.textContent !== timeText) lcdTimeEl.value.textContent = timeText;
        if (lcdBarEl.value && lcdBarEl.value.textContent !== barText) lcdBarEl.value.textContent = barText;
    }, { flush: 'post' });

    
    function fmtBarBeat(sec: number) {
        const b = Number(bpm.value);
        if (!Number.isFinite(b) || b <= 0 || !Number.isFinite(sec) || sec < 0) return '1.1';
        const beat = (sec * b) / 60;
        const bar = Math.floor(beat / 4) + 1;
        const beatInBar = Math.floor(beat % 4) + 1;
        return `${bar}.${beatInBar}`;
    }

    rt.pendingPickTrackId = tracks.value[0].id;

    return {
        $1t, t, $q, rt, tracks, clips, activeTrackId, selectedClipIds, selectedClipId, rangeSelection,
        marqueeBox, clipboardClips, undoStack, redoStack, cloneSnapshot, pushHistory, applySnapshot, undo,
        redo, bufferCache, trackMixNodes, decodingCount, pickingFile, exporting, exportRange, playing, loop, metronome,
        playheadSec, markerSec, bpm, tapPulse, snapToGrid, gridDiv, exportFileName, exportTags,
        exportDialog, showFx, projectsList, currentProjectId, currentProjectName, currentProjectCopyAudio,
        savingProject, newProjectName, importWaiters, editStemsJobId, editStemsJob, editStemsProgressLabel,
        canRunEditStems, stretchCache, viewStart, viewEnd, canvasRef, canvasWrap, hscrollTrack,
        vscrollTrack, trackScrollRef, scrollY, allClips, selectedClip, emptyClipPlaceholder, clipModel,
        arrangementEndSec, hasRange, canCopyOrCut, canSplit, showHours, lcdTimeEl, lcdBarEl, fmtTime,
        fmtBarBeat,
    };
}
export type EditState = ReturnType<typeof createEditState>;
