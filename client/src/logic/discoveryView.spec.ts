import { describe, expect, it } from 'vitest';
import {
    bpmRange, journeyChart, lockedSlots, pointColor, pointInPoly, summaryOf, withAlternative,
} from './discoveryView';

const track = (path: string, bpm: number | null, energy: number | null = null) => ({
    trackId: path, path, filename: path, artist: '', title: path, genre: '', bpm, key: null, energy,
    durationSec: 0, sonicSimilarity: 50, bpmScore: 0, keyScore: 0, energyScore: 0, score: 0,
    matchReasons: [], inPlaylistsCount: 0, available: true,
});
const step = (i: number, path: string, bpm: number | null, energy: number | null = null) => ({
    stepIndex: i, track: track(path, bpm, energy), bpmDelta: null, keyRelation: '', transitionScore: 0,
});

describe('discoveryView', () => {
    it('keeps only locked slots inside the journey', () => {
        expect(lockedSlots({ 0: '/a', 2: '/b', 9: '/c', 3: '' }, 5)).toEqual([{ index: 2, path: '/b' }]);
    });

    it('draws the journey curve across the 600px chart', () => {
        expect(journeyChart([step(1, '/a', 120)])).toEqual([]);
        const dots = journeyChart([step(1, '/a', 120, 0), step(2, '/b', 130, 1)]);
        expect(dots.map(d => d.x)).toEqual([10, 590]);
        expect(dots[0].bpmY).toBeGreaterThan(dots[1].bpmY);
        expect(dots[0].energyY).toBe(74);
        expect(dots[1].energyY).toBe(14);
        expect(dots[1].label).toBe('/b (130 BPM · E100)');
    });

    it('reports the BPM range, ignoring unknown BPMs', () => {
        expect(bpmRange([step(1, '/a', null)])).toBe('—');
        expect(bpmRange([step(1, '/a', 124.4), step(2, '/b', null), step(3, '/c', 118)])).toBe('118–124');
    });

    it('swaps an alternative into a slot and updates the next transition', () => {
        const steps = [step(1, '/a', 120), step(2, '/b', 122), step(3, '/c', 124)];
        const alt = {
            track: track('/x', 121), prevBpmDelta: 1, prevKeyRelation: 'same', prevSonic: 80,
            nextBpmDelta: 3, nextKeyRelation: '+1', nextSonic: 70, transitionScore: 90,
        };
        const out = withAlternative(steps, 1, alt);
        expect(out[1].track.path).toBe('/x');
        expect(out[1].transitionScore).toBe(90);
        expect(out[2].bpmDelta).toBe(3);
        expect(out[2].track.sonicSimilarity).toBe(70);
        expect(steps[1].track.path).toBe('/b');
        expect(withAlternative(steps, 7, alt)).toBe(steps);
    });

    it('colors galaxy points', () => {
        const pt = { trackId: 'a', path: 'a', title: '', artist: '', genre: 'House', bpm: 75, key: '8A', energy: null, similarity: null, x: 0, y: 0 } as any;
        expect(pointColor(pt, 'similarity')).toBe('#667085');
        expect(pointColor(pt, 'bpm')).toBe('hsl(220, 82%, 60%)');
        expect(pointColor(pt, 'key')).toBe('hsl(240, 80%, 60%)');
        expect(pointColor({ ...pt, key: null }, 'key')).toBe('#667085');
        expect(pointColor(pt, 'genre')).toBe(pointColor({ ...pt, genre: 'house' }, 'genre'));
    });

    it('tests points against the lasso polygon', () => {
        const square = [{ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 10, y: 10 }, { x: 0, y: 10 }];
        expect(pointInPoly(5, 5, square)).toBe(true);
        expect(pointInPoly(15, 5, square)).toBe(false);
    });

    it('strips result scores from a seed summary', () => {
        expect(Object.keys(summaryOf(track('/a', 120)))).toEqual(
            ['trackId', 'path', 'filename', 'artist', 'title', 'genre', 'bpm', 'key', 'energy', 'durationSec']);
    });
});
