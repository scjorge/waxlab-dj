// Join clips (spec docs/specs/edit-join-clips.md): the acceptance criteria the interface decides.
import { describe, expect, it } from 'vitest';
import { defaultClipFx, mixdownClipOf, type DawClip } from './editModel';
import { audibleState, joinedClip, joinedName, joinedPieces, joinGroups, joinRenderClips, joinsWithoutRender, sameEffects } from './editJoin';

function clip(over: Partial<DawClip> = {}): DawClip {
    return {
        id: 'c', trackId: 't1', path: '/song.mp3', name: 'song.mp3', duration: 10, timelineStart: 0,
        trimStart: 0, trimEnd: 4, fadeIn: 0, fadeOut: 0, gainDb: 0, ...defaultClipFx(120), ...over,
    } as DawClip;
}

/** The two halves a split at 2 s of `clip()` leaves */
function halves(): [DawClip, DawClip] {
    return [
        clip({ id: 'l', trimEnd: 2, fadeIn: 0.3 }),
        clip({ id: 'r', timelineStart: 2, trimStart: 2, trimEnd: 4, fadeOut: 0.5 }),
    ];
}

describe('editJoin', () => {
    it('groups the selected clips by track, in timeline order, leaving single clips alone', () => {
        const clips = [
            clip({ id: 'b', timelineStart: 8 }),
            clip({ id: 'a', timelineStart: 1 }),
            clip({ id: 'x', trackId: 't2' }),
            clip({ id: 'y', trackId: 't2', timelineStart: 5 }),
            clip({ id: 'alone', trackId: 't3' }),
            clip({ id: 'unselected', timelineStart: 4 }),
        ];
        const groups = joinGroups(clips, ['b', 'a', 'x', 'y', 'alone']);
        expect(groups.map(g => g.map(c => c.id))).toEqual([['a', 'b'], ['x', 'y']]);
        expect(joinGroups(clips, ['a', 'x'])).toEqual([]);
    });

    it('two halves of a split, unchanged, join back into the original clip without a render', () => {
        const [l, r] = halves();
        expect(joinsWithoutRender([l, r])).toBe(true);
        const back = joinedPieces([l, r]);
        expect(back).toMatchObject({ id: 'l', timelineStart: 0, trimStart: 0, trimEnd: 4, fadeIn: 0.3, fadeOut: 0.5 });
    });

    it('a gap, another file, other effects, a fade at the joint or another tempo need a render', () => {
        const [l, r] = halves();
        expect(joinsWithoutRender([l, { ...r, timelineStart: 3 }])).toBe(false);
        expect(joinsWithoutRender([l, { ...r, trimStart: 2.5 }])).toBe(false);
        expect(joinsWithoutRender([l, { ...r, path: '/other.mp3' }])).toBe(false);
        expect(joinsWithoutRender([l, { ...r, eqLowDb: 3 }])).toBe(false);
        expect(joinsWithoutRender([{ ...l, fadeOut: 0.2 }, r])).toBe(false);
        expect(joinsWithoutRender([l, { ...r, clipBpm: 126 }])).toBe(false);
    });

    it('clips with the same effects render dry and the new clip keeps the effects', () => {
        const a = clip({ id: 'a', eqLowDb: 4, gainDb: -2, reverbMix: 0.3, fadeIn: 0.4, fadeOut: 0.2 });
        const b = clip({ id: 'b', path: '/b.wav', timelineStart: 6, eqLowDb: 4, gainDb: -2, reverbMix: 0.3, fadeIn: 0.1, fadeOut: 0.6 });
        expect(sameEffects([a, b])).toBe(true);
        const { dry, clips } = joinRenderClips([a, b]);
        expect(dry).toBe(true);
        expect(clips[0]).toMatchObject({ gainDb: 0, eqLowDb: 0, reverbMix: 0, timelineStart: 0, pan: 0 });
        expect(clips[1]).toMatchObject({ timelineStart: 6, path: '/b.wav' });
        // The fades between the clips are baked; the outer ones stay fades of the new clip
        expect([clips[0].fadeIn, clips[0].fadeOut, clips[1].fadeIn, clips[1].fadeOut]).toEqual([0, 0.2, 0.1, 0]);
        const joined = joinedClip([a, b], dry, { id: 'n', path: '/p/audio/song (joined).wav', duration: 10 });
        expect(joined).toMatchObject({
            id: 'n', path: '/p/audio/song (joined).wav', name: 'song (joined)', timelineStart: 0, trimStart: 0,
            trimEnd: 10, fadeIn: 0.4, fadeOut: 0.6, eqLowDb: 4, gainDb: -2, reverbMix: 0.3, trackId: 't1',
        });
    });

    it('clips with different effects are baked and the new clip starts neutral', () => {
        const a = clip({ id: 'a', eqLowDb: 4, gainDb: 3 });
        const b = clip({ id: 'b', timelineStart: 5 });
        const { dry, clips } = joinRenderClips([a, b]);
        expect(dry).toBe(false);
        expect(clips[0]).toMatchObject({ gainDb: 3, eqLowDb: 4 });
        const joined = joinedClip([a, b], dry, { id: 'n', path: '/j.wav', duration: 9 });
        expect(joined).toMatchObject({ gainDb: 0, eqLowDb: 0, trimEnd: 9 });
    });

    it('tempo and key are always baked: the new clip plays at the speed it was rendered', () => {
        const a = clip({ id: 'a', clipBpm: 126, pitchSemitones: 2, origCamelot: '8A' });
        const b = clip({ id: 'b', timelineStart: 6, clipBpm: 126, pitchSemitones: 2, origCamelot: '8A' });
        expect(joinRenderClips([a, b]).clips[0].tempoRatio).toBeCloseTo(126 / 120);
        const joined = joinedClip([a, b], true, { id: 'n', path: '/j.wav', duration: 20 });
        expect(joined).toMatchObject({ origBpm: 126, clipBpm: 126, pitchSemitones: 0, origCamelot: undefined });
        // From 0 to the end of the last clip on the timeline (4 s at 126 bpm is 3.81 s)
        expect(joined.trimEnd).toBeCloseTo(6 + 4 / (126 / 120), 3);
    });

    it('the track volume and pan are never baked into a joined clip', () => {
        const a = clip({ gainDb: -1 });
        const track = { id: 't1', name: 'Drums', volumeDb: -6, pan: 0.5 };
        expect(mixdownClipOf(a, track)).toMatchObject({ gainDb: -7, pan: 0.5, trackName: 'Drums' });
        expect(joinRenderClips([a, clip({ timelineStart: 5, gainDb: -2 })]).clips[0]).toMatchObject({ gainDb: -1, pan: 0 });
    });

    it('a key found while the render runs is no change; a move, a new sound or a clip gone is', () => {
        const [l, r] = halves();
        const before = audibleState([l, r]);
        // The key analysis of a new clip arrives after the join started: the join still applies
        expect(audibleState([{ ...l, origCamelot: '8A', origKey: 'Am', name: 'Intro', color: '#fff' }, r])).toBe(before);
        expect(audibleState([{ ...l, timelineStart: 1 }, r])).not.toBe(before);
        expect(audibleState([{ ...l, trackId: 't2' }, r])).not.toBe(before);
        expect(audibleState([l, { ...r, gainDb: 3 }])).not.toBe(before);
        expect(audibleState([l, undefined])).not.toBe(before);
    });

    it('a clip named after its file loses the extension', () => {
        expect(joinedName('Intro.mp3')).toBe('Intro (joined)');
        expect(joinedName('Live set 2')).toBe('Live set 2 (joined)');
    });
});
