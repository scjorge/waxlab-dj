import type { UIPlaylist } from '../generated/protocol';
// Returns the WebSocket server URL
// Backend port in dev mode (`VITE_BACKEND_PORT` env, matches `ONETAGGER_PORT` of the backend)
const DEV_PORT = import.meta.env.VITE_BACKEND_PORT ?? '36913';

function wsUrl(): string {
    return import.meta.env.DEV ? `ws://${window.location.hostname}:${DEV_PORT}/ws` : `ws://${window.location.host}/ws`;
}

// Returns the HTTP server URL
function httpUrl(): string {
    return import.meta.env.DEV ? `http://${window.location.hostname}:${DEV_PORT}` : `${window.location.origin}`;
}

// Returns the Spotify redirect URL
function spotifyUrl(): string {
    return `${httpUrl()}/spotify`;
}

// Tag value separators
class Separators {
    id3: string = ', ';
    vorbis?: string;
    mp4: string = ', ';

    constructor(id3?: string, vorbis?: string, mp4?: string) {
        this.id3 = id3??', ';
        this.vorbis = vorbis;
        this.mp4 = mp4??', ';
    }
}

// Frame name in different formats
class FrameName {
    constructor(public id3: string, public vorbis: string, public mp4: string) {}

    // Create new FrameName where the name is same for all formats
    public static same(name: string): FrameName {
        return new FrameName(name, name, name);
    }

    // Create class from JSON
    public static fromJson(json: any): FrameName {
        return Object.assign(FrameName.same(''), json);
    }

    // Get value by audio or tag format
    byFormat(format: string) {
        switch (format) {
            case 'mp3':
            case 'aiff':
            case 'aif':
            case 'id3':
            case 'wav':
                return this.id3;
            case 'flac':
            case 'ogg':
            case 'vorbis':
                return this.vorbis;
            case 'mp4':
            case 'm4a':
                return this.mp4;
            default:
                throw new Error(`Invalid format: ${format}`);
        }
    }
}

// Keybind data
class Keybind {
    ctrl: boolean = false;
    key?: string;
    alt: boolean = false;
    shift: boolean = false;

    // Create class from JSON
    public static fromJson(json: any): Keybind {
        return Object.assign(new Keybind(), json);
    }

    // Check if keybind pressed
    public static check(e: KeyboardEvent, keybind?: Keybind) {
        if (!keybind) return false;
        if (e.code.match(/F\d{1,2}/) || e.code.startsWith('Key') || e.code.startsWith("Digit") || e.code.startsWith("Numpad")) {
            const key = e.code.toLowerCase().replace("key", "").replace("digit", "").replace("numpad", "");
            return (key == keybind.key && 
                e.altKey == keybind.alt && 
                e.shiftKey == keybind.shift && 
                (e.ctrlKey || e.metaKey) == keybind.ctrl);
        }
    }

    // Clear the keybind
    clear() {
        this.ctrl = false;
        this.alt = false;
        this.shift = false;
        this.key = undefined;
    }
}

// Spotify auth data
class Spotify {
    clientId?: string;
    clientSecret?: string;
    authorized: boolean = false;
}

// Playlist data
interface Playlist {
    data?: string;
    format?: string;
    filename?: string;
}

/// Duration from Rust
interface RustDuration {
    secs: number;
    nanos: number;
}

function formatBpm(bpm: number | string | null | undefined): string {
    if (bpm === null || bpm === undefined || bpm === '') return '';
    const n = typeof bpm === 'number' ? bpm : Number(String(bpm).replace(',', '.').trim());
    if (!Number.isFinite(n) || n <= 0) return String(bpm);
    return String(Number(n.toFixed(2)));
}

export type { Playlist, RustDuration };

/// The playlist as the backend reads it (null while it has no data)
export function toUIPlaylist(p: Playlist | null | undefined): UIPlaylist | null {
    if (!p?.data) return null;
    return { data: p.data, filename: p.filename ?? '', format: 'm3u' };
}
export { wsUrl, httpUrl, spotifyUrl, Separators, FrameName, Keybind, Spotify, formatBpm };