import { describe, expect, it } from 'vitest';
import {
    bpmRange, clusterLabel, energyPolyline, journeyChart, lockedSlots, mapKey, mapLegend, mapReference, NO_VALUE_COLOR, pointColor, pointInPoly,
    summaryOf, withAlternative,
} from './discoveryView';
import { discoveryState } from '../scripts/discovery';

const track = (path: string, bpm: number | null, energy: number | null = null) => ({
    trackId: path, path, filename: path, artist: '', title: path, genre: '', bpm, key: null, energy,
    durationSec: 0, sonicSimilarity: 50, bpmScore: 0, keyScore: 0, energyScore: 0, score: 0,
    matchReasons: [], inPlaylistsCount: 0, available: true,
});
const step = (i: number, path: string, bpm: number | null, energy: number | null = null) => ({
    stepIndex: i, track: track(path, bpm, energy), bpmDelta: null, keyRelation: '', transitionScore: 0,
});

describe('discoveryView', () => {
    // The galaxy measured similarity to the positive seeds only, while the seed list also pulls
    // away from the negatives: the two "% similar" disagreed
    it('measures the galaxy against the same seeds as the seed search', () => {
        const s: typeof discoveryState = JSON.parse(JSON.stringify(discoveryState));
        const sum = (path: string) => summaryOf(track(path, null));
        expect(mapReference(s, '/playing')).toEqual({ seeds: ['/playing'], negatives: [] });
        s.positiveSeeds = [sum('/p')];
        s.negativeSeeds = [sum('/n')];
        expect(mapReference(s, '/playing')).toEqual({ seeds: ['/p'], negatives: ['/n'] });
        const before = mapKey(mapReference(s, null), s);
        s.negativeSeeds = [];
        expect(mapKey(mapReference(s, null), s)).not.toBe(before);
        s.mapRefTrack = sum('/ref');
        s.negativeSeeds = [sum('/n')];
        expect(mapReference(s, '/playing')).toEqual({ seeds: ['/ref'], negatives: [] });
    });

    // The backend named label-less clusters "N faixas" in Portuguese for every language
    it('names a cluster without a label by its track count, translated', () => {
        expect(clusterLabel('124 BPM · House', 9, n => `${n} tracks`)).toBe('124 BPM · House');
        expect(clusterLabel('', 9, n => `${n} tracks`)).toBe('9 tracks');
    });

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

    it('leaves tracks without energy out of the energy line', () => {
        // They were drawn at 0.5: with no energy anywhere the chart was one flat line
        const dots = journeyChart([step(1, '/a', 120, 0.2), step(2, '/b', 124), step(3, '/c', 128, 0.8)]);
        expect(dots.map(d => d.energyY)).toEqual([62, null, 26]);
        expect(dots[1].label).toBe('/b (124 BPM)');
        expect(energyPolyline(dots)).toBe('10,62 590,26');
        expect(energyPolyline(journeyChart([step(1, '/a', 120), step(2, '/b', 124)]))).toBe('');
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
        expect(pointColor(pt, 'similarity')).toBe(NO_VALUE_COLOR);
        expect(pointColor(pt, 'bpm')).toBe('hsl(220, 82%, 60%)');
        expect(pointColor({ ...pt, key: null }, 'key')).toBe(NO_VALUE_COLOR);
        expect(pointColor(pt, 'genre')).toBe(pointColor({ ...pt, genre: 'house' }, 'genre'));
        expect(pointColor({ ...pt, genre: ' ' }, 'genre')).toBe(NO_VALUE_COLOR);
    });

    it('colors a key the same in Camelot, standard and OpenKey notation, minor apart from major', () => {
        const pt = { trackId: 'a', path: 'a', title: '', artist: '', genre: '', bpm: null, key: '8A', energy: null, similarity: null, x: 0, y: 0 } as any;
        const camelot = pointColor(pt, 'key');
        expect(camelot).not.toBe(NO_VALUE_COLOR);
        expect(pointColor({ ...pt, key: 'Am' }, 'key')).toBe(camelot);
        expect(pointColor({ ...pt, key: '1m' }, 'key')).toBe(camelot);
        // 8B (C major) shares the wheel position but not the color
        expect(pointColor({ ...pt, key: '8B' }, 'key')).not.toBe(camelot);
        expect(pointColor({ ...pt, key: 'C' }, 'key')).toBe(pointColor({ ...pt, key: '8B' }, 'key'));
        expect(pointColor({ ...pt, key: 'nonsense' }, 'key')).toBe(NO_VALUE_COLOR);
    });

    it('shows a track without BPM as having no value, not as 120 BPM', () => {
        const pt = { trackId: 'a', path: 'a', title: '', artist: '', genre: '', bpm: null, key: null, energy: null, similarity: null, x: 0, y: 0 } as any;
        expect(pointColor(pt, 'bpm')).toBe(NO_VALUE_COLOR);
        expect(pointColor({ ...pt, bpm: 0 }, 'bpm')).toBe(NO_VALUE_COLOR);
        expect(pointColor({ ...pt, bpm: 120 }, 'bpm')).not.toBe(NO_VALUE_COLOR);
    });

    it('builds the map legend for each coloring, with the same colors as the points', () => {
        const pt = (genre: string) => ({ trackId: genre, path: genre, title: '', artist: '', genre, bpm: null, key: null, energy: null, similarity: null, x: 0, y: 0 }) as any;
        const points = [pt('House'), pt('house'), pt('Techno'), pt(''), ...Array.from({ length: 9 }, (_, i) => pt(`G${i}`))];

        const genre = mapLegend(points, 'genre');
        if (genre.kind !== 'swatches') throw new Error(genre.kind);
        expect(genre.items[0]).toEqual({ label: 'House', color: pointColor(pt('House'), 'genre'), count: 2 });
        expect(genre.items.length).toBe(8);
        expect(genre.others).toBe(13 - 1 - genre.items.reduce((n, i) => n + i.count, 0));
        expect(genre.noValue).toBe(1);

        const bpm = mapLegend(points, 'bpm');
        if (bpm.kind !== 'gradient') throw new Error(bpm.kind);
        expect(bpm.from).toBe('75');
        expect(bpm.to).toBe('160 BPM');
        expect(bpm.stops[0]).toBe(pointColor({ ...pt('x'), bpm: 75 }, 'bpm'));
        expect(bpm.noValue).toBe(13);

        const key = mapLegend(points, 'key');
        if (key.kind !== 'keys') throw new Error(key.kind);
        expect(key.items.length).toBe(12);
        expect(key.items[7]).toEqual({ num: 8, minor: pointColor({ ...pt('x'), key: '8A' }, 'key'), major: pointColor({ ...pt('x'), key: '8B' }, 'key') });

        const sim = mapLegend(points, 'similarity');
        if (sim.kind !== 'gradient') throw new Error(sim.kind);
        expect(sim.from).toBe('40%');
        expect(sim.to).toBe('100%');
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
