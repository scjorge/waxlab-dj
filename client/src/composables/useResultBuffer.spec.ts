import { describe, expect, it } from 'vitest';
import { useResultBuffer } from './useResultBuffer';

type R = { path: string; state: 'done' | 'skipped' | 'failed' };

describe('useResultBuffer', () => {
    /// R-013: the Converter list showed 0 rows: the shallowRef's array was changed in place, so
    /// the virtual list never saw the new rows
    it('r013_each_flush_publishes_a_new_array_with_every_row', () => {
        const pending: (() => void)[] = [];
        const b = useResultBuffer<R['state'], R>(['done', 'skipped', 'failed'], (fn) => pending.push(fn));
        const first = b.results.value;
        b.push({ path: 'a', state: 'done' });
        b.push({ path: 'b', state: 'failed' });
        // One publish scheduled for the burst
        expect(pending.length).toBe(1);
        pending.shift()!();
        const second = b.results.value;
        expect(second).not.toBe(first);
        expect(second.map(r => r.path)).toEqual(['a', 'b']);
        b.push({ path: 'c', state: 'skipped' });
        pending.shift()!();
        expect(b.results.value).not.toBe(second);
        expect(b.results.value.length).toBe(3);
        // The published copy does not change behind the list's back
        expect(second.length).toBe(2);
    });

    it('counts_and_reset', () => {
        const b = useResultBuffer<R['state'], R>(['done', 'skipped', 'failed'], () => {});
        b.push({ path: 'a', state: 'done' });
        b.push({ path: 'b', state: 'done' });
        b.push({ path: 'c', state: 'failed' });
        expect({ ...b.counts }).toEqual({ done: 2, skipped: 0, failed: 1 });
        expect(b.processed.value).toBe(3);
        b.flush();
        b.reset();
        expect({ ...b.counts }).toEqual({ done: 0, skipped: 0, failed: 0 });
        expect(b.processed.value).toBe(0);
        expect(b.results.value).toEqual([]);
    });
});
