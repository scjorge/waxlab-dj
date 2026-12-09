// Join clips (spec docs/specs/edit-join-clips.md): which selected clips join, whether a join needs
// a render, what the render must bake, and the clip that replaces them.

import type { MixdownClip } from '../generated/protocol';
import { clipTimelineDuration, DawClip, defaultClipFx, mixdownClipOf } from './editModel';

/** Seconds two clip edges may differ and still touch (the timeline rounds to milliseconds) */
const TOUCH = 0.005;

/** The selected clips grouped by track, each group in timeline order; only groups of two or more */
export function joinGroups(clips: DawClip[], selectedIds: string[]): DawClip[][] {
    const selected = new Set(selectedIds);
    const byTrack = new Map<string, DawClip[]>();
    for (const c of clips) {
        if (!selected.has(c.id)) continue;
        byTrack.set(c.trackId, [...(byTrack.get(c.trackId) ?? []), c]);
    }
    return [...byTrack.values()]
        .filter(g => g.length > 1)
        .map(g => [...g].sort((a, b) => a.timelineStart - b.timelineStart));
}

/** The settings a joined clip can keep instead of baking: gain and effects */
function effectsOf(c: DawClip) {
    return {
        gainDb: c.gainDb,
        normalize: c.normalize,
        loudnessLufs: c.normalize ? c.loudnessLufs : undefined,
        comp: c.comp,
        hpfHz: c.hpfHz,
        lpfHz: c.lpfHz,
        eqLowDb: c.eqLowDb,
        eqMidDb: c.eqMidDb,
        eqHighDb: c.eqHighDb,
        delayMix: c.delayMix,
        delayMs: c.delayMix > 0 ? c.delayMs : undefined,
        reverbMix: c.reverbMix,
    };
}

/** Tempo and key: always baked by a render (the file is at the timeline's speed) */
function tempoOf(c: DawClip) {
    return { origBpm: c.origBpm, clipBpm: c.clipBpm, preservePitch: c.preservePitch, pitchSemitones: c.pitchSemitones || 0 };
}

const same = (a: object, b: object) => JSON.stringify(a) === JSON.stringify(b);

/** Every clip has the same gain and effects */
export function sameEffects(group: DawClip[]): boolean {
    return group.every(c => same(effectsOf(c), effectsOf(group[0])));
}

const end = (c: DawClip) => c.timelineStart + clipTimelineDuration(c);

/** Pieces of one file side by side, as a split leaves them: they join back without a render.
 *  The same file, sound, tempo and key; each starting where the last ends, on the timeline and
 *  in the file; no fades at the joints */
export function joinsWithoutRender(group: DawClip[]): boolean {
    return group.every((c, i) => {
        if (i === 0) return true;
        const prev = group[i - 1];
        return c.path === prev.path
            && same(effectsOf(c), effectsOf(prev))
            && same(tempoOf(c), tempoOf(prev))
            && Math.abs(c.timelineStart - end(prev)) <= TOUCH
            && Math.abs(c.trimStart - prev.trimEnd) <= TOUCH
            && prev.fadeOut <= 0.001
            && c.fadeIn <= 0.001;
    });
}

/** The pieces joined back into one clip: the first one, reaching to the end of the last */
export function joinedPieces(group: DawClip[]): DawClip {
    const first = group[0];
    const last = group[group.length - 1];
    return { ...first, trimEnd: last.trimEnd, fadeOut: last.fadeOut };
}

/** The clips a join render takes: as they sit on the timeline, with what the file must bake.
 *  Gain and effects only when they differ (`dry` keeps them on the new clip); tempo and key
 *  always; the fades between clips, but not the first clip's fade-in nor the last one's fade-out,
 *  which stay fades of the new clip. The track's volume and pan are never baked. */
export function joinRenderClips(group: DawClip[]): { dry: boolean; clips: MixdownClip[] } {
    const dry = sameEffects(group);
    const neutral = defaultClipFx();
    const clips = group.map((c, i) => {
        const m = mixdownClipOf(c);
        if (i === 0) m.fadeIn = 0;
        if (i === group.length - 1) m.fadeOut = 0;
        if (!dry) return m;
        return {
            ...m,
            gainDb: 0,
            normalize: false,
            comp: false,
            hpfHz: neutral.hpfHz,
            lpfHz: neutral.lpfHz,
            eqLowDb: 0,
            eqMidDb: 0,
            eqHighDb: 0,
            delayMix: 0,
            reverbMix: 0,
        };
    });
    return { dry, clips };
}

/** What of these clips reaches a joined file: where they are and how they sound. Not their name,
 *  colour or analysed key, which may change while the render runs; a clip gone counts as changed */
export function audibleState(group: Array<DawClip | undefined>): string {
    return group.map(c => (c ? JSON.stringify({ track: c.trackId, ...mixdownClipOf(c) }) : '-')).join('\n');
}

/** A clip named after its file loses the extension: "song.mp3" becomes "song (joined)" */
export function joinedName(name: string): string {
    return `${name.trim().replace(/\.[a-z0-9]{2,4}$/i, '')} (joined)`;
}

/** The clip a render puts in place of the group: the new file from its start, at the timeline's
 *  speed and key, keeping the effects of a dry render and the outer fades */
export function joinedClip(group: DawClip[], dry: boolean, file: { id: string; path: string; duration: number }): DawClip {
    const first = group[0];
    const last = group[group.length - 1];
    const span = Math.max(...group.map(end)) - first.timelineStart;
    const length = Math.min(span, file.duration);
    const keys = new Set(group.map(c => `${c.origCamelot ?? ''}|${c.origKey ?? ''}|${c.pitchSemitones || 0}`));
    const keepKey = keys.size === 1 && !(first.pitchSemitones || 0);
    const tempo = first.clipBpm > 0 ? first.clipBpm : first.origBpm;
    return {
        ...first,
        ...defaultClipFx(tempo),
        ...(dry ? effectsOf(first) : {}),
        // Not part of the neutral effects: a baked gain must not apply twice
        gainDb: dry ? first.gainDb : 0,
        loudnessLufs: dry ? first.loudnessLufs : defaultClipFx().loudnessLufs,
        delayMs: dry ? first.delayMs : defaultClipFx().delayMs,
        id: file.id,
        path: file.path,
        name: joinedName(first.name),
        duration: file.duration,
        trimStart: 0,
        trimEnd: length,
        fadeIn: first.fadeIn,
        fadeOut: last.fadeOut,
        origCamelot: keepKey ? first.origCamelot : undefined,
        origKey: keepKey ? first.origKey : undefined,
    };
}
