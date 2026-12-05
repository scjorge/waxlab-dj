// How the deck plays a file (task 6.8, A7): natively in the webview (<audio>, streamed from the
// backend as it is) or decoded by the backend into WAV, which every webview plays. Pure.

export type PlaybackRoute = 'native' | 'decoded';

/** Long tracks (over this, in seconds) are streamed instead of decoded whole */
export const STREAM_AUTO_MIN_SEC = 20 * 60;

/** A native load that neither starts nor fails in this time (some webviews stall on a format
 *  they claimed to play, without an error) falls back to the decoded route */
export const NATIVE_STALL_MS = 8000;

export interface RouteInput {
    /** The backend's `mime` for the file (`/audio_info`), with the codec when it matters */
    mime?: string | null;
    /** `HTMLMediaElement.canPlayType` of the webview */
    canPlayType: (mime: string) => CanPlayTypeResult;
    durationSec: number;
    /** Settings › General › "Always stream" */
    alwaysStream: boolean;
}

/** Native only when the webview says it can play the format, and the track is long (or the user
 *  asked to always stream). Anything else, or any doubt, goes through the backend. */
export function choosePlaybackRoute({ mime, canPlayType, durationSec, alwaysStream }: RouteInput): PlaybackRoute {
    if (!mime) return 'decoded';
    let answer: CanPlayTypeResult = '';
    try {
        answer = canPlayType(mime);
    } catch {
        return 'decoded';
    }
    if (answer === '') return 'decoded';
    return alwaysStream || durationSec > STREAM_AUTO_MIN_SEC ? 'native' : 'decoded';
}
