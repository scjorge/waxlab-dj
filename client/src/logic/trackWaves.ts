// The tracks' mini waveforms (spec mini-waveform.md): which ids to ask the backend for, and the
// bars a row draws

/** The ids of `ids` not known yet and not on their way, each once, in order */
export function idsToFetch(ids: readonly string[], known: ReadonlyMap<string, unknown>, pending: ReadonlySet<string>): string[] {
    const out: string[] = [];
    const seen = new Set<string>();
    for (const id of ids) {
        if (!id || known.has(id) || pending.has(id) || seen.has(id)) continue;
        seen.add(id);
        out.push(id);
    }
    return out;
}

/** `peaks` (0–255) as `bars` heights from 0 to 1, each the loudest of the peaks it covers. No bars
 *  for no peaks or no width. */
export function waveBars(peaks: readonly number[], bars: number): number[] {
    const n = Math.max(0, Math.floor(bars));
    if (peaks.length === 0 || n === 0) return [];
    return Array.from({ length: n }, (_, i) => {
        const start = Math.floor((i * peaks.length) / n);
        const end = Math.max(start + 1, Math.floor(((i + 1) * peaks.length) / n));
        let top = 0;
        for (let j = start; j < end && j < peaks.length; j++) top = Math.max(top, peaks[j]);
        return Math.min(1, Math.max(0, top / 255));
    });
}
