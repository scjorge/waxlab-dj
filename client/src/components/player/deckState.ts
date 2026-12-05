// State of the DJ deck (PlayerBar) shared by its parts: reactive deck values, the non-reactive
// audio runtime (`rt`), and per-track metadata kept in localStorage and in the file's tags.
import { computed, ref } from 'vue';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { httpUrl } from '../../scripts/utils';
import { formatCamelotWithNote, transposeCamelot } from '../../scripts/camelot';
import {
    buildCuePayload, CueSavePayload, loopBarsLabel as barsLabel, parseTagBpm, RgbWaveData, WaveThemeId,
} from '../../logic/playerDeck';

const STORAGE_KEY = 'waxlab_dj_deck_meta_v1';
const WAVE_THEME_KEY = 'waxlab_dj_wave_theme_v1';
export const KEEP_PITCH_KEY = 'waxlab_dj_keep_pitch_v1';
export { WAVE_THEME_KEY };

interface DeckMeta {
    cuePoint?: number | null;
    hotCues: (number | null)[];
    hotCueColors?: (string | null)[];
    hotCueNames?: (string | null)[];
    gridOffsetSec: number;
    customBpm?: number;
    customKey?: string;
}

/// Audio-engine values that must not be reactive (Web Audio nodes, buffers, sequence counters)
function createRuntime() {
    return {
        audioCtx: null as AudioContext | null,
        audioCtxEpoch: 0,
        playStartSeq: 0,
        cancelClockWatch: null as (() => void) | null,
        gainNode: null as GainNode | null,
        sourceNode: null as AudioBufferSourceNode | null,
        activeBuffer: null as AudioBuffer | null,
        activeWave: null as RgbWaveData | null,
        stretchedBuffer: null as AudioBuffer | null,
        stretchedRate: 1,
        stretchedForPath: '',
        stretchTimer: undefined as number | undefined,
        /** Watchdog of a native load that never starts (6.8) */
        nativeStallTimer: undefined as ReturnType<typeof setTimeout> | undefined,
        stretchSeq: 0,
        loadedPath: '',
        loadSeq: 0,
        startCtxTime: 0,
        startOffsetSec: 0,
        isScrubbing: false,
        hasSavedGridOffset: false,
        rafId: undefined as number | undefined,
        tapTimes: [] as number[],
        // Streaming mode (<audio> element instead of a decoded buffer)
        mediaEl: null as HTMLAudioElement | null,
        streamWaveDuration: false,
        pendingAutoPlay: false,
        cuePreviewing: false,
        beatGridDirty: false,
        pendingCueSaveTimer: undefined as number | undefined,
        pendingCueSavePayload: null as CueSavePayload | null,
        // Scratch audio
        activeReverseBuffer: null as AudioBuffer | null,
        reverseBufferFor: null as AudioBuffer | null,
        scratchSrc: null as AudioBufferSourceNode | null,
        scratchNodeGain: null as GainNode | null,
        scratchDir: 0 as 1 | -1 | 0,
        scratchStartPos: 0,
        scratchStartCtx: 0,
        scratchRate: 1,
        scratchSmoothVel: 0,
        scratchLastMoveMs: 0,
    };
}
export type DeckRuntime = ReturnType<typeof createRuntime>;

export function isLocalTrackPath(path: string): boolean {
    return !!path && !path.startsWith('http://') && !path.startsWith('https://');
}

export function createDeckState() {
    const $1t = get1t();
    const { t } = useI18n();
    const rt = createRuntime();

    const similarOpen = ref(false);
    const playButton = ref<any>();
    const scrollWrap = ref<HTMLDivElement | null>(null);
    const scrollCanvas = ref<HTMLCanvasElement | null>(null);
    const overviewWrap = ref<HTMLDivElement | null>(null);
    const overviewCanvas = ref<HTMLCanvasElement | null>(null);

    const decoding = ref(false);
    const durationSec = ref(0);
    const currentSec = ref(0);
    const zoomSec = ref(10); // visible window width in seconds
    const pitchRange = ref<8 | 16>(8);
    const pitchPct = ref(0);
    const loopBarsIdx = ref(6); // 4 bars default
    const loopActive = ref(false);
    const loopStartSec = ref<number | null>(null);
    const loopEndSec = ref<number | null>(null);
    const cuePointSec = ref<number | null>(null);
    const hotCues = ref<(number | null)[]>(Array(8).fill(null));
    const hotCueColors = ref<(string | null)[]>(Array(8).fill(null));
    const hotCueNames = ref<(string | null)[]>(Array(8).fill(null));
    const gridOffsetSec = ref(0);
    const detectedBpm = ref(0);
    const customBpm = ref<number | undefined>(undefined);
    const customKey = ref<string | undefined>(undefined);
    const pitchSemitones = ref(0);
    const keepPitch = ref(localStorage.getItem(KEEP_PITCH_KEY) !== 'false');
    const waveTheme = ref<WaveThemeId>((localStorage.getItem(WAVE_THEME_KEY) as WaveThemeId) || 'rgb');
    // Long tracks (or every track, with Settings > Player > "always stream") play the original file
    // through an <audio> element instead of being decoded whole into memory (~21 MB per minute).
    // Scratch audio and semitone key shifting need the decoded buffer, so they are off in this mode.
    const streamMode = ref(false);

    const hasTrack = computed(() => !!$1t.player.value.path && durationSec.value > 0);
    const art = computed(() => `${httpUrl()}/thumb?path=${encodeURIComponent($1t.player.value.path ?? '')}`);

    const activeQtTrack = computed(() => {
        const p = $1t.player.value.path;
        if (!p) return undefined;
        return $1t.quickTag.value.tracks.find(t => t.path === p)
            || $1t.quickTag.value.track.tracks.find(t => t.path === p);
    });

    const baseBpm = computed(() => {
        if (customBpm.value && customBpm.value > 0) return customBpm.value;
        const tagBpm = parseTagBpm(activeQtTrack.value?.bpm);
        if (tagBpm > 0) return tagBpm;
        return detectedBpm.value;
    });

    const effectiveBpm = computed(() => baseBpm.value * (1 + pitchPct.value / 100));
    const trackKey = computed(() => customKey.value ?? activeQtTrack.value?.key ?? '');
    const displayedKey = computed(() => {
        if (!trackKey.value) return '';
        return transposeCamelot(trackKey.value, pitchSemitones.value);
    });
    const displayedKeyLabel = computed(() => formatCamelotWithNote(displayedKey.value).label);
    const loopBarsLabel = computed(() => barsLabel(loopBarsIdx.value));
    const showHours = computed(() => durationSec.value >= 3600 || currentSec.value >= 3600);

    function setTrackDuration(sec: number) {
        durationSec.value = sec;
        $1t.player.value.duration = Math.round(sec * 1000);
    }

    function loadDeckMeta(path: string) {
        rt.hasSavedGridOffset = false;
        pitchSemitones.value = 0;
        try {
            const raw = localStorage.getItem(STORAGE_KEY);
            const map = raw ? JSON.parse(raw) : {};
            const m: DeckMeta | undefined = map[path];
            if (m) {
                cuePointSec.value = typeof m.cuePoint === 'number' ? m.cuePoint : null;
                hotCues.value = Array.isArray(m.hotCues) && m.hotCues.length === 8 ? m.hotCues : Array(8).fill(null);
                hotCueColors.value = Array.isArray(m.hotCueColors) && m.hotCueColors.length === 8 ? m.hotCueColors : Array(8).fill(null);
                hotCueNames.value = Array.isArray(m.hotCueNames) && m.hotCueNames.length === 8 ? m.hotCueNames : Array(8).fill(null);
                rt.hasSavedGridOffset = typeof m.gridOffsetSec === 'number';
                gridOffsetSec.value = rt.hasSavedGridOffset ? m.gridOffsetSec : 0;
                customBpm.value = typeof m.customBpm === 'number' ? m.customBpm : undefined;
                customKey.value = typeof m.customKey === 'string' ? m.customKey : undefined;
                return;
            }
        } catch { /* corrupt or unavailable storage: start clean */ }
        cuePointSec.value = null;
        hotCues.value = Array(8).fill(null);
        hotCueColors.value = Array(8).fill(null);
        hotCueNames.value = Array(8).fill(null);
        gridOffsetSec.value = 0;
        customBpm.value = undefined;
        customKey.value = undefined;
    }

    function saveDeckMeta() {
        if (!rt.loadedPath) return;
        try {
            const raw = localStorage.getItem(STORAGE_KEY);
            const map = raw ? JSON.parse(raw) : {};
            map[rt.loadedPath] = {
                cuePoint: cuePointSec.value,
                hotCues: hotCues.value,
                hotCueColors: hotCueColors.value,
                hotCueNames: hotCueNames.value,
                gridOffsetSec: gridOffsetSec.value,
                customBpm: customBpm.value,
                customKey: customKey.value,
            } as DeckMeta;
            localStorage.setItem(STORAGE_KEY, JSON.stringify(map));
        } catch { /* storage unavailable */ }
    }

    function flushPendingCueSave() {
        if (rt.pendingCueSaveTimer !== undefined) {
            clearTimeout(rt.pendingCueSaveTimer);
            rt.pendingCueSaveTimer = undefined;
        }
        if (rt.pendingCueSavePayload && isLocalTrackPath(rt.pendingCueSavePayload.path)) {
            $1t.send('trackCuesSave', rt.pendingCueSavePayload);
        }
        rt.pendingCueSavePayload = null;
        rt.beatGridDirty = false;
    }

    function scheduleSaveCuesToFile() {
        if (!isLocalTrackPath(rt.loadedPath)) return;
        rt.pendingCueSavePayload = buildCuePayload(
            rt.loadedPath, cuePointSec.value, hotCues.value, hotCueColors.value, hotCueNames.value,
            rt.beatGridDirty ? { offsetSec: gridOffsetSec.value, bpm: baseBpm.value } : null,
        );
        if (rt.pendingCueSaveTimer !== undefined) {
            clearTimeout(rt.pendingCueSaveTimer);
        }
        rt.pendingCueSaveTimer = window.setTimeout(() => {
            flushPendingCueSave();
        }, 250);
    }

    return {
        $1t, t, rt,
        similarOpen, playButton, scrollWrap, scrollCanvas, overviewWrap, overviewCanvas,
        decoding, durationSec, currentSec, zoomSec, pitchRange, pitchPct, loopBarsIdx, loopActive,
        loopStartSec, loopEndSec, cuePointSec, hotCues, hotCueColors, hotCueNames, gridOffsetSec,
        detectedBpm, customBpm, customKey, pitchSemitones, keepPitch, waveTheme, streamMode,
        hasTrack, art, activeQtTrack, baseBpm, effectiveBpm, trackKey, displayedKey, displayedKeyLabel,
        loopBarsLabel, showHours,
        setTrackDuration, loadDeckMeta, saveDeckMeta, flushPendingCueSave, scheduleSaveCuesToFile,
    };
}
export type DeckState = ReturnType<typeof createDeckState>;
