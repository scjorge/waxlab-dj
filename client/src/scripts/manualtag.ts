import { AutotaggerConfig } from "./autotagger";
import { get1t } from "./onetagger";
import { wsUrl } from "./utils";
import type { TrackMatch as GeneratedTrackMatch } from '../generated/protocol';
import { encodeAction , type EventOf } from './protocol';

class ManualTag {

    ws?: WebSocket;
    busy = false;
    done = false;
    matches: TrackMatch[] = [];
    errors: ManualTagError[] = [];
    info?: ManualTagInfo;

    
    _resolveSaving?: (result: unknown) => void;

    constructor() {}

    /// Reset current state
    reset() {
        if (this.ws) {
            this.ws.close();
            this.ws = undefined;
        }
        this.matches = [];
        this.errors = [];
        this.info = undefined;
        this.busy = false;
        this.done = false;
    }

    /// Start tagging a track
    tagTrack(path: string, config: AutotaggerConfig) {
        this.reset();
        this.busy = true;

        // Open new WS connection because separate thread
        this.ws = new WebSocket(wsUrl());
        this.ws.addEventListener('message', (ev) => {
            this.onWsMessage(JSON.parse(ev.data));
        });
        this.ws.addEventListener('open', () => {
            this.ws!.send(encodeAction('manualTag', { config, path }))
        });
    }

    /// Apply matches
    async apply(matches: TrackMatch[], path: string, config: AutotaggerConfig) {
        // Send to socket and wait for response
        const $1t = get1t();
        const promise = new Promise((res) => this._resolveSaving = res);
        $1t.send('manualTagApply', { matches, path, config });
        const r = await promise;
        this._resolveSaving = undefined;
        return r;
    }

    /// WebSocket message handler
    onWsMessage(json: EventOf<'manualTagInfo' | 'manualTag' | 'manualTagDone' | 'error'>) {
        switch (json.action) {
            // Resolved track info (including whether Shazam was used)
            case 'manualTagInfo':
                this.info = {
                    usedShazam: !!json.usedShazam,
                    shazamEnabled: !!json.shazamEnabled,
                    forceShazam: !!json.forceShazam,
                    shazamError: json.shazamError ?? undefined,
                    title: json.title ?? undefined,
                    artists: json.artists ?? [],
                };
                break;

            // New result
            case 'manualTag':
                switch (json.status) {
                    case 'ok':
                        this.addMatches(json.matches, json.platform);
                        break;
                    case 'error':
                        this.errors.push({ platform: json.platform, error: json.error });
                        break;
                }
                break;
            
            // Finished
            case 'manualTagDone':
                this.busy = false;
                this.done = true;
                this.ws?.close();
                this.ws = undefined;
                break;
        }
    }

    /// Add new matches to array
    addMatches(matches: TrackMatch[], platform: string) {
        this.matches.push(...matches.map((m) => {
            m.track.platform = platform;
            return m;
        }));
        this.matches.sort((a, b) => b.accuracy - a.accuracy);
    }

}

/// Matched track (the tagger's `TrackMatch`, generated from Rust)
type TrackMatch = GeneratedTrackMatch;

interface ManualTagError {
    platform: string;
    error: string;
}

interface ManualTagInfo {
    usedShazam: boolean;
    shazamEnabled: boolean;
    forceShazam: boolean;
    shazamError?: string;
    title?: string;
    artists: string[];
}

export type { TrackMatch, ManualTagInfo };
export { ManualTag };
