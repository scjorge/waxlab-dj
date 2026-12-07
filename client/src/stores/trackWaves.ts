// The tracks' mini waveforms (spec mini-waveform.md): asked for in batches as table rows appear,
// kept for the session. A track without one is stored as null, so it is not asked for again.
import { shallowReactive } from 'vue';
import { idsToFetch } from '../logic/trackWaves';
import { send, storeEvents } from './connection';

/** Waiting this long gathers the rows of one scroll into one request */
const BATCH_MS = 40;

/** Peaks (0–255) by track id; null when the track has none */
export const trackWaves = shallowReactive(new Map<string, number[] | null>());
const pending = new Set<string>();
let queued: string[] = [];
/** The requests sent and not answered yet, oldest first: the socket answers them in order */
const inFlight: string[][] = [];
let timer: ReturnType<typeof setTimeout> | null = null;

/** Ask for the waveforms of `ids` that are not known yet */
export function requestTrackWaves(ids: readonly string[]) {
    const fresh = idsToFetch(ids, trackWaves, pending);
    if (fresh.length === 0) return;
    fresh.forEach(id => pending.add(id));
    queued.push(...fresh);
    timer ??= setTimeout(flush, BATCH_MS);
}

function flush() {
    timer = null;
    const trackIds = queued;
    queued = [];
    if (trackIds.length === 0) return;
    inFlight.push(trackIds);
    send('libraryTrackWaves', { trackIds });
}

export function registerTrackWavesEvents() {
    storeEvents.on('libraryTrackWaves', (e) => {
        for (const w of e.waves) trackWaves.set(w.trackId, w.peaks);
        // The ids of the request this reply answers that it left out have no waveform
        for (const id of inFlight.shift() ?? []) {
            if (!trackWaves.has(id)) trackWaves.set(id, null);
            pending.delete(id);
        }
    });
}
