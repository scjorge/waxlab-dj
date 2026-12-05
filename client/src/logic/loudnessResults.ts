// Results of a loudness run: per-track counts and the folder-grouped list (6.2)
import type { TrackLoudness } from '../generated/protocol';

export type LoudnessRow = { kind: 'folder', path: string, albumLoudness?: number, albumGain?: number }
    | { kind: 'cols', path: string }
    | { kind: 'track', track: TrackLoudness, odd: boolean };

export type LoudnessCounts = { analyzed: number, written: number, skipped: number, failed: number };

/** Plain (non reactive) store of the tracks seen. The same track is sent after analysis and
 *  again after writing: it replaces itself and the counts follow. */
export class LoudnessResults {
    private tracks = new Map<string, TrackLoudness>();

    /** `counts`/`processed` are updated in place (give a reactive object to show them) */
    constructor(public counts: LoudnessCounts, private onProcessed: (delta: number) => void, private dryRun: () => boolean) {}

    get size() {
        return this.tracks.size;
    }

    /** Done with this track: anything but "analyzed", which is final only in a dry run */
    isFinal(t: TrackLoudness): boolean {
        return t.state != 'analyzed' || this.dryRun();
    }

    private count(t: TrackLoudness, sign: 1 | -1) {
        this.counts[t.state] += sign;
        if (t.state == 'written') this.counts.analyzed += sign;
        if (this.isFinal(t)) this.onProcessed(sign);
    }

    update(t: TrackLoudness) {
        const old = this.tracks.get(t.path);
        if (old) this.count(old, -1);
        this.tracks.set(t.path, t);
        this.count(t, 1);
    }

    reset() {
        this.tracks = new Map();
        this.counts.analyzed = 0; this.counts.written = 0; this.counts.skipped = 0; this.counts.failed = 0;
    }

    /** Tracks grouped by folder (album), sorted, flattened for the virtual list */
    rows(): LoudnessRow[] {
        const byFolder = new Map<string, TrackLoudness[]>();
        for (const t of this.tracks.values()) {
            let list = byFolder.get(t.folder);
            if (!list) { list = []; byFolder.set(t.folder, list); }
            list.push(t);
        }
        const out: LoudnessRow[] = [];
        for (const folder of [...byFolder.keys()].sort((a, b) => a.localeCompare(b))) {
            const list = byFolder.get(folder)!.sort((a, b) => a.path.localeCompare(b.path));
            const album = list.find(t => t.albumLoudness != null);
            out.push({ kind: 'folder', path: folder, albumLoudness: album?.albumLoudness ?? undefined, albumGain: album?.albumGain ?? undefined });
            out.push({ kind: 'cols', path: folder });
            list.forEach((track, i) => out.push({ kind: 'track', track, odd: i % 2 == 0 }));
        }
        return out;
    }
}

/** Seconds left, estimated from progress so far (none until there is enough to go on) */
export function estimateEta(progress: number, elapsedSec: number): number | undefined {
    if (progress < 0.02 || elapsedSec < 2) return undefined;
    return elapsedSec / progress * (1 - progress);
}

/** m:ss */
export function fmtTime(seconds: number): string {
    const s = Math.max(0, Math.round(seconds));
    return `${Math.floor(s / 60)}:${(s % 60).toString().padStart(2, '0')}`;
}
