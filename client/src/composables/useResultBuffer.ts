// Results of a long run (thousands of files) shown in a virtual list (6.2)
import { reactive, ref, shallowRef } from 'vue';

/** Plain buffer + batched publish: huge runs (100k files) must not deep-proxy the list or
 *  re-render per event. A virtual list only notices a new array reference, so each flush
 *  publishes a copy (R-013: mutating the published array in place showed 0 rows). */
export function useResultBuffer<S extends string, T extends { state: S }>(
    states: readonly S[],
    schedule: (fn: () => void, ms: number) => unknown = setTimeout,
) {
    let buffer: T[] = [];
    let flushQueued = false;
    const results = shallowRef<T[]>([]);
    const counts = reactive(Object.fromEntries(states.map(s => [s, 0]))) as Record<S, number>;
    const processed = ref(0);

    function flush() {
        flushQueued = false;
        results.value = buffer.slice();
    }

    function push(r: T) {
        buffer.push(r);
        counts[r.state] = (counts[r.state] ?? 0) + 1;
        processed.value++;
        if (!flushQueued) {
            flushQueued = true;
            // Copy cost grows with the list: publish less often on very large runs
            schedule(flush, buffer.length > 20000 ? 500 : 100);
        }
    }

    function reset() {
        buffer = [];
        results.value = [];
        for (const s of states) counts[s] = 0;
        processed.value = 0;
    }

    return { results, counts, processed, push, flush, reset };
}
