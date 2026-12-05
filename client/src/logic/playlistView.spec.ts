import { describe, expect, it } from 'vitest';
import { bpmRangeOf, dropAt, duplicateItemIds, formatDuration, harmonicMatch, moveTo } from './playlistView';

const tr = (itemId: string, path: string, bpm: number | null = null) => ({ itemId, path, bpm } as any);

describe('playlistView', () => {
    it('matches keys on the Camelot wheel, and BPM for a perfect match', () => {
        expect(harmonicMatch({ key: '8A', bpm: 124 }, { key: '8A', bpm: 126 })).toBe('perfect');
        expect(harmonicMatch({ key: '8A', bpm: 124 }, { key: '9A', bpm: 62 })).toBe('perfect');
        expect(harmonicMatch({ key: '8A', bpm: 124 }, { key: '7A', bpm: 140 })).toBe('key');
        expect(harmonicMatch({ key: '8A', bpm: 124 }, { key: '8B' })).toBe('key');
        expect(harmonicMatch({ key: '1A' }, { key: '12A' })).toBe('key');
        expect(harmonicMatch({ key: '8A' }, { key: '10A' })).toBeNull();
        expect(harmonicMatch({ key: '8A' }, { key: '9B' })).toBeNull();
        expect(harmonicMatch({ key: null }, { key: '8A' })).toBeNull();
    });

    it('formats durations', () => {
        expect(formatDuration(0)).toBe('0:00');
        expect(formatDuration(65.4)).toBe('1:05');
        expect(formatDuration(3725)).toBe('1:02:05');
    });

    it('finds repeated files, keeping the first', () => {
        expect(duplicateItemIds([tr('1', '/a'), tr('2', '/b'), tr('3', '/a '), tr('4', '/a')])).toEqual(['3', '4']);
    });

    it('reports the BPM range', () => {
        expect(bpmRangeOf([tr('1', '/a')])).toBeNull();
        expect(bpmRangeOf([tr('1', '/a', 120.4), tr('2', '/b', 128), tr('3', '/c', 0)])).toEqual({ min: 120, max: 128 });
    });

    it('moves an item by steps, clamped', () => {
        expect(moveTo(['a', 'b', 'c'], 0, 1)).toEqual(['b', 'a', 'c']);
        expect(moveTo(['a', 'b', 'c'], 2, -5)).toEqual(['c', 'a', 'b']);
        const ids = ['a', 'b'];
        expect(moveTo(ids, 1, 9)).toBe(ids);
    });

    it('drops an item before or after another row', () => {
        expect(dropAt(['a', 'b', 'c', 'd'], 0, 2, 'before')).toEqual(['b', 'a', 'c', 'd']);
        expect(dropAt(['a', 'b', 'c', 'd'], 0, 2, 'after')).toEqual(['b', 'c', 'a', 'd']);
        expect(dropAt(['a', 'b', 'c', 'd'], 3, 0, 'before')).toEqual(['d', 'a', 'b', 'c']);
        expect(dropAt(['a', 'b', 'c', 'd'], 3, 1, 'after')).toEqual(['a', 'b', 'd', 'c']);
    });
});
