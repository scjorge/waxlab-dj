// Pure parts of the DJ deck (PlayerBar): waveform analysis and colours, beat-grid phase, time and
// loop labels, tap tempo, cue (de)serialisation. No Vue, no Web Audio: tested with vitest.

export const HOT_CUE_COLORS = [
    '#ef4444', // 1 Red
    '#f97316', // 2 Orange
    '#eab308', // 3 Yellow
    '#22c55e', // 4 Green
    '#06b6d4', // 5 Cyan
    '#3b82f6', // 6 Blue
    '#a855f7', // 7 Purple
    '#ec4899', // 8 Pink
];
export const LOOP_BAR_STEPS = [1 / 16, 1 / 8, 1 / 4, 0.5, 1, 2, 4, 8, 16, 32];

export const WAVE_THEMES = [
    { id: 'rgb', label: 'RGB (3-Band)', swatch: 'linear-gradient(135deg, #ff4d2e, #22d3ee)' },
    { id: 'blue', label: 'Pioneer Blue', swatch: 'linear-gradient(135deg, #1d4ed8, #38bdf8)' },
    { id: 'amber', label: 'Amber Gold', swatch: 'linear-gradient(135deg, #ea580c, #fde047)' },
    { id: 'emerald', label: 'Emerald', swatch: 'linear-gradient(135deg, #059669, #5eead4)' },
    { id: 'purple', label: 'Ultraviolet', swatch: 'linear-gradient(135deg, #7c3aed, #f472b6)' },
    { id: 'mono', label: 'Mono White', swatch: 'linear-gradient(135deg, #9ca3af, #ffffff)' },
] as const;
export type WaveThemeId = typeof WAVE_THEMES[number]['id'];

export interface RgbWaveData {
    low: Float32Array;
    mid: Float32Array;
    high: Float32Array;
    bucketsPerSec: number;
}

/// What computeRgbWave needs from an AudioBuffer (lets tests pass plain arrays)
export interface PcmBuffer {
    sampleRate: number;
    length: number;
    numberOfChannels: number;
    getChannelData(ch: number): Float32Array;
}

export interface HotCuePoint { index: number; positionMs: number; color: string; name: string }
export interface CueSavePayload {
    path: string;
    mainCueMs: number | null;
    hotCues: HotCuePoint[];
    beatgrid?: { nonTerminal: { positionSec: number; beatsTillNext: number }[]; terminal: { positionSec: number; bpm: number } };
}

export function waveColor(theme: WaveThemeId, l: number, m: number, hi: number): string {
    const energy = Math.min(1, Math.max(l, m, hi));
    const bright = Math.min(1, 0.35 + energy * 0.65);
    switch (theme) {
        case 'blue': {
            const r = Math.round((20 + 170 * hi) * bright);
            const g = Math.round((110 + 135 * (m * 0.6 + hi * 0.4)) * bright);
            const b = Math.round((220 + 35 * l) * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'amber': {
            const r = Math.round(255 * bright);
            const g = Math.round((95 + 145 * (m * 0.5 + hi * 0.5)) * bright);
            const b = Math.round((15 + 90 * hi) * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'emerald': {
            const r = Math.round((16 + 110 * hi) * bright);
            const g = Math.round((210 + 45 * l) * bright);
            const b = Math.round((110 + 130 * (m * 0.4 + hi * 0.6)) * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'purple': {
            const r = Math.round((145 + 110 * (l * 0.5 + hi * 0.5)) * bright);
            const g = Math.round((45 + 145 * hi) * bright);
            const b = Math.round(255 * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'mono': {
            const v = Math.min(255, Math.round(150 + 105 * energy));
            return `rgb(${v},${v},${v})`;
        }
        default: {
            // Serato / Rekordbox style 3-band RGB: normalize band ratios for vivid Red (Bass), Green (Mid), Cyan-Blue (High)
            const lW = l * 1.15;
            const mW = m * 1.15;
            const hW = hi * 2.2;
            const sum = lW + mW + hW + 1e-6;
            const rl = lW / sum;
            const rm = mW / sum;
            const rh = hW / sum;
            const boost = 0.45 + 0.55 * energy;
            const r = Math.min(255, Math.round((255 * rl + 55 * rm + 35 * rh) * boost * 1.35));
            const g = Math.min(255, Math.round((55 * rl + 235 * rm + 185 * rh) * boost * 1.35));
            const b = Math.min(255, Math.round((30 * rl + 75 * rm + 255 * rh) * boost * 1.35));
            return `rgb(${r},${g},${b})`;
        }
    }
}

export function computeRgbWave(buf: PcmBuffer): RgbWaveData {
    const sr = buf.sampleRate;
    const ch0 = buf.getChannelData(0);
    const ch1 = buf.numberOfChannels > 1 ? buf.getChannelData(1) : ch0;
    const bucketsPerSec = 240;
    const step = Math.max(1, Math.floor(sr / bucketsPerSec));
    const count = Math.max(1, Math.ceil(buf.length / step));
    const low = new Float32Array(count);
    const mid = new Float32Array(count);
    const high = new Float32Array(count);

    const stride = Math.max(1, Math.floor(sr / 22050));
    const effSr = sr / stride;
    const aLow = (2 * Math.PI * 220) / (effSr + 2 * Math.PI * 220);
    const aHigh = (2 * Math.PI * 2200) / (effSr + 2 * Math.PI * 2200);
    let lp1 = 0;
    let lp2 = 0;
    let maxVal = 0.001;

    for (let b = 0; b < count; b++) {
        const i0 = b * step;
        const i1 = Math.min(buf.length, i0 + step);
        let sL = 0;
        let sM = 0;
        let sH = 0;
        let n = 0;
        for (let i = i0; i < i1; i += stride) {
            const x = 0.5 * (ch0[i] + ch1[i]);
            lp1 += aLow * (x - lp1);
            lp2 += aHigh * (x - lp2);
            const l = lp1;
            const m = lp2 - lp1;
            const h = x - lp2;
            sL += l * l;
            sM += m * m;
            sH += h * h;
            n++;
        }
        const inv = 1 / Math.max(1, n);
        const vL = Math.sqrt(sL * inv);
        const vM = Math.sqrt(sM * inv);
        const vH = Math.sqrt(sH * inv);
        low[b] = vL;
        mid[b] = vM;
        high[b] = vH;
        const tot = vL + vM + vH;
        if (tot > maxVal) maxVal = tot;
    }

    const scale = 1 / maxVal;
    for (let b = 0; b < count; b++) {
        low[b] = Math.min(1, low[b] * scale * 1.45);
        mid[b] = Math.min(1, mid[b] * scale * 1.45);
        high[b] = Math.min(1, high[b] * scale * 1.65);
    }
    // Real bucket rate: step is floored, so at 44.1 kHz it is 44100/183 = 240.98/s, not 240.
    // Using the nominal 240 made the scrolling waveform drift ~0.4% behind the audio.
    return { low, mid, high, bucketsPerSec: sr / step };
}

export function estimateGridPhase(wave: RgbWaveData, bpmVal: number): number {
    if (bpmVal <= 0 || wave.low.length < 100) return 0;
    const { low, bucketsPerSec } = wave;
    const n = low.length;
    const beatSec = 60 / bpmVal;
    const steps = 160;
    const dur = n / bucketsPerSec;

    // Sample from the main body of the track (skipping very start/end if long)
    const winStart = dur > 30 ? dur * 0.1 : 0;
    const winEnd = Math.min(dur - 0.1, winStart + 75);

    let bestPhi = 0;
    let bestScore = -1;
    for (let s = 0; s < steps; s++) {
        const phi = (s / steps) * beatSec;
        let score = 0;
        const firstK = Math.ceil((winStart - phi) / beatSec);
        for (let k = firstK; ; k++) {
            const t = phi + k * beatSec;
            if (t >= winEnd) break;
            const idx = Math.floor(t * bucketsPerSec);
            if (idx >= 3 && idx < n - 1) {
                const onset = Math.max(0, low[idx] - low[Math.max(0, idx - 4)] * 0.75);
                score += low[idx] * 0.5 + onset * 1.5;
            }
        }
        if (score > bestScore) {
            bestScore = score;
            bestPhi = phi;
        }
    }

    // Pick which of the 4 beats in a bar has strongest downbeat kick energy
    let bestBar = 0;
    let bestBarScore = -1;
    for (let bar = 0; bar < 4; bar++) {
        let s = 0;
        for (let k = Math.ceil((winStart - bestPhi) / (beatSec * 4)); ; k++) {
            const t = bestPhi + (k * 4 + bar) * beatSec;
            if (t >= winEnd) break;
            const idx = Math.floor(t * bucketsPerSec);
            if (idx >= 3 && idx < n - 1) {
                s += low[idx];
            }
        }
        if (s > bestBarScore) {
            bestBarScore = s;
            bestBar = bar;
        }
    }
    return bestPhi + bestBar * beatSec;
}

export function parseServerWave(arr: ArrayBuffer): RgbWaveData | null {
    if (arr.byteLength < 8) return null;
    const view = new DataView(arr);
    const bucketsPerSec = view.getFloat32(0, true);
    const count = view.getUint32(4, true);
    if (!(bucketsPerSec > 0) || arr.byteLength < 8 + count * 3) return null;
    const bytes = new Uint8Array(arr, 8, count * 3);
    const low = new Float32Array(count);
    const mid = new Float32Array(count);
    const high = new Float32Array(count);
    for (let i = 0, j = 0; i < count; i++, j += 3) {
        low[i] = bytes[j] / 255;
        mid[i] = bytes[j + 1] / 255;
        high[i] = bytes[j + 2] / 255;
    }
    return { low, mid, high, bucketsPerSec };
}

export function fmtTime(sec: number, forceHours = false) {
    if (!Number.isFinite(sec) || sec < 0) sec = 0;
    const totalSec = Math.floor(sec);
    const h = Math.floor(totalSec / 3600);
    const m = Math.floor((totalSec % 3600) / 60);
    const s = totalSec % 60;
    const d = Math.floor((sec % 1) * 10);
    if (forceHours || h > 0) {
        return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${d}`;
    }
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${d}`;
}

export function loopBarsLabel(idx: number): string {
    const b = LOOP_BAR_STEPS[idx];
    return b < 1 ? `1/${Math.round(1 / b)}` : String(b);
}

/// Loop length in seconds for `bars` bars of 4 beats (120 BPM when the tempo is unknown)
export function loopLengthSec(bpm: number, bars: number): number {
    const bpmVal = bpm > 0 ? bpm : 120;
    return (60 / bpmVal) * 4 * bars;
}

/// Tap tempo: keeps the last 6 taps (a gap over 2 s starts again) and averages their intervals.
/// `bpm` is set only when it lands in 50–220.
export function tapTempo(times: number[], now: number): { times: number[]; bpm?: number } {
    let next = times.length > 0 && now - times[times.length - 1] > 2000 ? [] : [...times];
    next.push(now);
    if (next.length > 6) next = next.slice(next.length - 6);
    if (next.length < 2) return { times: next };
    let sum = 0;
    for (let i = 1; i < next.length; i++) sum += next[i] - next[i - 1];
    const bpm = 60000 / (sum / (next.length - 1));
    return bpm >= 50 && bpm <= 220 ? { times: next, bpm: Math.round(bpm * 10) / 10 } : { times: next };
}

/// Cues as the backend saves them in the file's tags (`trackCuesSave`)
export function buildCuePayload(
    path: string, mainCueSec: number | null, hotCues: (number | null)[], colors: (string | null)[],
    names: (string | null)[], beatgrid: { offsetSec: number; bpm: number } | null,
): CueSavePayload {
    const pts: HotCuePoint[] = [];
    for (let i = 0; i < 8; i++) {
        const sec = hotCues[i];
        if (typeof sec === 'number' && Number.isFinite(sec) && sec >= 0) {
            pts.push({
                index: i,
                positionMs: Math.max(0, Math.round(sec * 1000)),
                color: colors[i] || HOT_CUE_COLORS[i],
                name: names[i] || '',
            });
        }
    }
    const payload: CueSavePayload = {
        path,
        mainCueMs: typeof mainCueSec === 'number' && Number.isFinite(mainCueSec)
            ? Math.max(0, Math.round(mainCueSec * 1000))
            : null,
        hotCues: pts,
    };
    if (beatgrid && beatgrid.bpm > 0) {
        payload.beatgrid = {
            nonTerminal: [],
            terminal: {
                positionSec: Math.max(0, beatgrid.offsetSec),
                bpm: Math.round(beatgrid.bpm * 100) / 100,
            },
        };
    }
    return payload;
}

/// Hot cues read from the file's tags (`trackCuesLoaded`): 8 slots, default colours, no empty names
export function hotCuesFromTags(list: { index?: unknown; positionMs?: unknown; color?: unknown; name?: unknown }[]) {
    const cues: (number | null)[] = Array(8).fill(null);
    const colors: (string | null)[] = Array(8).fill(null);
    const names: (string | null)[] = Array(8).fill(null);
    for (const hc of list || []) {
        if (typeof hc.index === 'number' && hc.index >= 0 && hc.index < 8 && typeof hc.positionMs === 'number') {
            cues[hc.index] = hc.positionMs / 1000;
            colors[hc.index] = typeof hc.color === 'string' && hc.color ? hc.color : HOT_CUE_COLORS[hc.index];
            names[hc.index] = typeof hc.name === 'string' && hc.name ? hc.name : null;
        }
    }
    return { cues, colors, names };
}

/// BPM written as a tag ("128", "127,5"); 0 when missing or invalid
export function parseTagBpm(raw: unknown): number {
    return raw !== undefined && raw !== null ? parseFloat(String(raw).replace(',', '.')) || 0 : 0;
}
