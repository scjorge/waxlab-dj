// Edit (DAW) data model and pure helpers: tracks, clips and their effects, grid and export options.

import { formatCamelotWithNote, parseCamelot, transposeCamelot } from '../scripts/camelot';
import type { MixdownClip } from '../generated/protocol';

export const RULER_H = 34;

export const TRACK_H = 96;

export const TRACK_COLORS = ['#ff9d00', '#00d2ff', '#a855f7', '#4ade80', '#f472b6', '#facc15'];

export const CLIP_COLORS = [...TRACK_COLORS, '#ef4444', '#3b82f6', '#14b8a6', '#e5e7eb', '#f97316', '#6366f1', '#84cc16'];


export const GRID_OPTIONS = [
    { label: '1 Bar', value: 4 },
    { label: '1/2', value: 2 },
    { label: '1/4', value: 1 },
    { label: '1/8', value: 0.5 },
    { label: '1/16', value: 0.25 },
    { label: '1/32', value: 0.125 },
];


export interface DawClip {
    id: string;
    trackId: string;
    path: string;
    name: string;
    duration: number;
    timelineStart: number;
    trimStart: number;
    trimEnd: number;
    fadeIn: number;
    fadeOut: number;
    gainDb: number;
    normalize: boolean;
    loudnessLufs?: number;
    comp: boolean;
    hpfHz: number;
    lpfHz: number;
    eqLowDb: number;
    eqMidDb: number;
    eqHighDb: number;
    delayMix: number;
    delayMs: number;
    reverbMix: number;
    origBpm: number;
    clipBpm: number;
    preservePitch: boolean;
    origCamelot?: string;
    origKey?: string;
    pitchSemitones?: number;
    color?: string;
}


export function defaultClipFx(baseBpm = 120) {
    return {
        normalize: false,
        loudnessLufs: -14,
        comp: false,
        hpfHz: 20,
        lpfHz: 20000,
        eqLowDb: 0,
        eqMidDb: 0,
        eqHighDb: 0,
        delayMix: 0,
        delayMs: 250,
        reverbMix: 0,
        origBpm: baseBpm,
        clipBpm: baseBpm,
        preservePitch: true,
        pitchSemitones: 0,
    };
}


/** What a copied clip keeps of the original's sound: gain, effects, tempo and key */
export function copiedClipSound(c: DawClip) {
    return {
        gainDb: c.gainDb,
        normalize: c.normalize,
        loudnessLufs: c.loudnessLufs,
        comp: c.comp,
        hpfHz: c.hpfHz,
        lpfHz: c.lpfHz,
        eqLowDb: c.eqLowDb,
        eqMidDb: c.eqMidDb,
        eqHighDb: c.eqHighDb,
        delayMix: c.delayMix,
        delayMs: c.delayMs,
        reverbMix: c.reverbMix,
        origBpm: c.origBpm,
        clipBpm: c.clipBpm,
        preservePitch: c.preservePitch,
        origCamelot: c.origCamelot,
        origKey: c.origKey,
        pitchSemitones: c.pitchSemitones || 0,
    };
}

export function clipTempoRatio(c: DawClip): number {
    if (c.origBpm > 0 && c.clipBpm > 0) {
        return Math.max(0.25, Math.min(4.0, c.clipBpm / c.origBpm));
    }
    return 1;
}


export function clipTimelineDuration(c: DawClip): number {
    return Math.max(0.05, (c.trimEnd - c.trimStart) / clipTempoRatio(c));
}


/** A clip as a render takes it, with the track's volume and pan when it plays through one */
export function mixdownClipOf(c: DawClip, track?: { id: string; name: string; volumeDb: number; pan: number }): MixdownClip {
    return {
        path: c.path,
        trackId: track?.id,
        trackName: track?.name,
        timelineStart: c.timelineStart,
        trimStart: c.trimStart,
        trimEnd: c.trimEnd,
        fadeIn: c.fadeIn,
        fadeOut: c.fadeOut,
        gainDb: c.gainDb + (track?.volumeDb ?? 0),
        pan: track?.pan ?? 0,
        normalize: c.normalize,
        loudnessLufs: c.loudnessLufs ?? -14,
        comp: c.comp,
        hpfHz: c.hpfHz,
        lpfHz: c.lpfHz,
        eqLowDb: c.eqLowDb,
        eqMidDb: c.eqMidDb,
        eqHighDb: c.eqHighDb,
        delayMix: c.delayMix,
        delayMs: c.delayMs,
        reverbMix: c.reverbMix,
        tempoRatio: clipTempoRatio(c),
        preservePitch: c.preservePitch,
        pitchSemitones: c.pitchSemitones || 0,
    };
}


export interface DawTrack {
    id: string;
    name: string;
    color: string;
    muted: boolean;
    solo: boolean;
    volumeDb: number;
    pan: number;
}


let nextId = 1;

export const uid = (p: string) => `${p}-${Date.now().toString(36)}-${nextId++}`;


export interface EditSnapshot {
    tracks: DawTrack[];
    clips: DawClip[];
    selectedClipIds: string[];
}

/** A saved project as the list shows it, and a folder of the list: the backend's own types */
export type { EditProjectSummary, EditProjectFolder as ProjectFolder } from '../generated/protocol';

export type ClipFxKey = 'normalize' | 'loudnessLufs' | 'comp' | 'hpfHz' | 'lpfHz' | 'eqLowDb' | 'eqMidDb' | 'eqHighDb' | 'delayMix' | 'delayMs' | 'reverbMix';


export type DragMode = 'playhead' | 'marker' | 'pan' | 'select' | 'rangeL' | 'rangeR' | 'marquee' | 'move' | 'trimL' | 'trimR' | 'fadeIn' | 'fadeOut' | null;


/** mm:ss.mmm (or hh:mm:ss.mmm when forced or past an hour). */
export function fmtTime(sec: number, forceHours = false) {
    if (!Number.isFinite(sec) || sec < 0) sec = 0;
    const totalSec = Math.floor(sec);
    const h = Math.floor(totalSec / 3600);
    const m = Math.floor((totalSec % 3600) / 60);
    const s = totalSec % 60;
    const ms = Math.floor((sec % 1) * 1000);
    if (forceHours || h > 0) {
        return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(ms).padStart(3, '0')}`;
    }
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${String(ms).padStart(3, '0')}`;
}

/** "8B · C" style label for a key (Camelot or standard notation) shifted by semitones; falls back to the raw key. */
export function transposeKeyStr(camelot?: string, standard?: string, semitones = 0): string {
    if (!camelot && !standard) return '...';
    const key = [camelot, standard].find((k) => parseCamelot(k)) ?? '';
    if (!key) return camelot || standard || '-';
    return formatCamelotWithNote(transposeCamelot(key, semitones)).label;
}

/** Gain (0.25–4) bringing the trimmed region's RMS to the target loudness (approximate LUFS). */
export function estimateNormGain(buf: Pick<AudioBuffer, 'sampleRate' | 'length' | 'getChannelData'>, trimStart: number, trimEnd: number, targetLufs = -14): number {
    const sr = buf.sampleRate;
    const i0 = Math.max(0, Math.floor(trimStart * sr));
    const i1 = Math.min(buf.length, Math.floor(trimEnd * sr));
    if (i1 <= i0) return 1;
    let sumSq = 0;
    let count = 0;
    const step = Math.max(1, Math.floor((i1 - i0) / 16000));
    const ch0 = buf.getChannelData(0);
    for (let i = i0; i < i1; i += step) {
        sumSq += ch0[i] * ch0[i];
        count++;
    }
    const rms = Math.sqrt(sumSq / Math.max(1, count));
    if (rms < 0.0005) return 1;
    const lufs = Math.max(-30, Math.min(-5, Number.isFinite(targetLufs) ? targetLufs : -14));
    const targetRms = Math.pow(10, lufs / 20);
    return Math.min(4.0, Math.max(0.25, targetRms / rms));
}

/** Last path component, for / and \\ separators. */
export function filenameOf(p: string): string {
    return p.split(/[/\\]/).filter(Boolean).pop() || p;
}
