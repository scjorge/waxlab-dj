import { describe, expect, it } from 'vitest';
import { choosePlaybackRoute, STREAM_AUTO_MIN_SEC } from './playbackRoute';

const webview = (plays: Record<string, CanPlayTypeResult>) => (mime: string) => plays[mime] ?? '';
const LONG = STREAM_AUTO_MIN_SEC + 1;

describe('choosePlaybackRoute (6.8)', () => {
    it('a format the webview cannot play always goes through the backend', () => {
        const canPlayType = webview({ 'audio/mpeg': 'probably' });
        expect(choosePlaybackRoute({ mime: 'audio/aiff', canPlayType, durationSec: LONG, alwaysStream: true })).toBe('decoded');
        expect(choosePlaybackRoute({ mime: 'audio/x-ms-wma', canPlayType, durationSec: LONG, alwaysStream: true })).toBe('decoded');
    });

    it('opus is asked with its codec: a webview that plays only Vorbis decodes it through the backend', () => {
        const vorbisOnly = webview({ 'audio/ogg': 'maybe', 'audio/ogg; codecs="vorbis"': 'probably' });
        expect(choosePlaybackRoute({ mime: 'audio/ogg; codecs="opus"', canPlayType: vorbisOnly, durationSec: LONG, alwaysStream: true })).toBe('decoded');
        const both = webview({ 'audio/ogg; codecs="opus"': 'probably' });
        expect(choosePlaybackRoute({ mime: 'audio/ogg; codecs="opus"', canPlayType: both, durationSec: LONG, alwaysStream: true })).toBe('native');
    });

    it('a playable format streams when long or when the user always streams', () => {
        const canPlayType = webview({ 'audio/mpeg': 'maybe' });
        expect(choosePlaybackRoute({ mime: 'audio/mpeg', canPlayType, durationSec: 180, alwaysStream: false })).toBe('decoded');
        expect(choosePlaybackRoute({ mime: 'audio/mpeg', canPlayType, durationSec: LONG, alwaysStream: false })).toBe('native');
        expect(choosePlaybackRoute({ mime: 'audio/mpeg', canPlayType, durationSec: 180, alwaysStream: true })).toBe('native');
    });

    it('no mime (unknown format, backend down) or a throwing canPlayType: decoded', () => {
        expect(choosePlaybackRoute({ mime: null, canPlayType: () => 'probably', durationSec: LONG, alwaysStream: true })).toBe('decoded');
        expect(choosePlaybackRoute({ mime: 'audio/mpeg', canPlayType: () => { throw new Error('no media'); }, durationSec: LONG, alwaysStream: true })).toBe('decoded');
    });
});
