import { describe, expect, it } from 'vitest';
import { idsToFetch, waveBars } from './trackWaves';

describe('idsToFetch', () => {
    it('skips known, pending, empty and repeated ids', () => {
        const known = new Map<string, unknown>([['a', [1]], ['b', null]]);
        expect(idsToFetch(['a', 'b', 'c', '', 'c', 'd', 'e'], known, new Set(['d']))).toEqual(['c', 'e']);
    });
});

describe('waveBars', () => {
    it('pools the peaks into the bars, scaled to 0–1', () => {
        expect(waveBars([0, 255, 51, 102], 2)).toEqual([1, 0.4]);
    });

    it('repeats peaks when there are more bars than peaks', () => {
        expect(waveBars([255, 0], 4)).toEqual([1, 1, 0, 0]);
    });

    it('gives no bars for no peaks or no width', () => {
        expect(waveBars([], 10)).toEqual([]);
        expect(waveBars([10], 0)).toEqual([]);
    });
});
