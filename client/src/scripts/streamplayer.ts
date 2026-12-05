import { ref } from 'vue';
import { get1t } from './onetagger';
import { translateError } from './i18n';
import type { StreamTrack } from './stream';
import type { EventOf } from './protocol';

interface SpotifyDevice {
    id: string;
    name: string;
    kind: string;
    active: boolean;
}

/// youtube = IFrame API player, embed = Spotify widget, app = Spotify Connect (plays in the user's Spotify app),
/// tidal = TIDAL direct audio stream (playbackinfopostpaywall), tidal-embed = TIDAL iframe widget fallback
type PlaybackMode = 'youtube' | 'embed' | 'app' | 'tidal' | 'tidal-embed' | 'soundcloud' | 'audio';

const streamPlayer = ref({
    track: undefined as StreamTrack | undefined,
    mode: 'embed' as PlaybackMode,
    playing: false,
    /// ms, app, youtube and tidal modes
    position: 0,
    duration: 0,
    /// App mode: what the Spotify app plays (user can change it there)
    appTrack: undefined as StreamTrack | undefined,
    device: undefined as string | undefined,
    deviceId: undefined as string | undefined,
    devices: [] as SpotifyDevice[],
    devicesLoading: false,
    volume: undefined as number | undefined,
    /// TIDAL stream playback info
    tidalStreamUrl: undefined as string | undefined,
    tidalAudioQuality: undefined as string | undefined,
    tidalMimeType: undefined as string | undefined,
    tidalFallbackTried: false,
    busy: false,
    error: undefined as string | undefined,
    minimized: false,
    /// Recreates the embed
    embedKey: 0,
    /// For layout of the Stream sidebar
    dockHeight: 0,
});

/// Pause / resume the embedded / HTML5 audio players, set by the dock component
let pauseEmbed: (() => void) | undefined;
let resumeEmbed: (() => void) | undefined;
let poll: ReturnType<typeof setInterval> | undefined;
let tick: ReturnType<typeof setInterval> | undefined;

function canPlayFlac(): boolean {
    try {
        const a = document.createElement('audio');
        return !!a.canPlayType && a.canPlayType('audio/flac') !== '';
    } catch {
        return false;
    }
}

function preferredTidalQuality(): 'LOSSLESS' | 'HIGH' {
    const pref = get1t().settings.value.streamTidalQuality ?? 'LOSSLESS';
    if (pref === 'LOSSLESS' && !canPlayFlac()) return 'HIGH';
    return pref;
}

function sendPlayer(player: any) {
    streamPlayer.value.busy = true;
    get1t().send('streamPlayer', { player });
}

/// Stream audio starts, stop the local player
function claimAudio() {
    const local = get1t().player.value;
    if (local.playing || !local.audio.paused) local.pause();
}

/// Other audio starts (local player or another stream track)
function pauseStream() {
    const sp = streamPlayer.value;
    if (!sp.track) return;
    if (sp.mode == 'app') {
        if (sp.playing) sendPlayer({ command: 'pause' });
        sp.playing = false;
        return;
    }
    pauseEmbed?.();
}

/// Continue the current track where it was paused
function resumeStream() {
    const sp = streamPlayer.value;
    if (!sp.track) return;
    claimAudio();
    if (sp.mode == 'app') {
        if (!sp.playing) appToggle();
        return;
    }
    resumeEmbed?.();
}

function modeFor(track: StreamTrack): PlaybackMode {
    if (track.platform == 'youtube') return 'youtube';
    if (track.platform == 'soundcloud') return 'soundcloud';
    if (track.platform == 'bandcamp') return 'audio';
    if (track.platform == 'tidal') {
        return get1t().settings.value.streamTidalPlayback == 'embed' ? 'tidal-embed' : 'tidal';
    }
    if (track.platform == 'spotify' && get1t().settings.value.streamSpotifyPlayback == 'app') return 'app';
    return 'embed';
}

function requestTidalStream(trackId: string, audioQuality: 'LOSSLESS' | 'HIGH') {
    streamPlayer.value.busy = true;
    streamPlayer.value.error = undefined;
    get1t().send('streamTidalPlay', { trackId, audioQuality });
}

function playStream(track: StreamTrack) {
    const sp = streamPlayer.value;
    const mode = modeFor(track);
    // Leaving Spotify app mode, stop it there
    if (sp.track && sp.mode == 'app' && mode != 'app' && sp.playing) sendPlayer({ command: 'pause' });
    sp.track = track;
    sp.mode = mode;
    sp.playing = false;
    sp.error = undefined;
    sp.minimized = false;
    sp.busy = false;
    sp.embedKey++;
    sp.position = 0;
    sp.tidalStreamUrl = undefined;
    sp.tidalAudioQuality = undefined;
    sp.tidalMimeType = undefined;
    sp.tidalFallbackTried = false;
    claimAudio();
    stopPolling();
    if (mode == 'app') {
        sp.appTrack = undefined;
        sp.duration = track.duration ?? 0;
        sendPlayer({ command: 'play', uri: `spotify:track:${track.id}`, device: get1t().settings.value.streamSpotifyDevice ?? null });
        startPolling();
    } else if (mode == 'tidal') {
        sp.duration = track.duration ?? 0;
        if (sp.volume == null) sp.volume = 80;
        requestTidalStream(track.id, preferredTidalQuality());
    } else if (mode == 'tidal-embed') {
        sp.busy = true;
    } else if (mode == 'audio') {
        sp.duration = track.duration ?? 0;
        if (sp.volume == null) sp.volume = 80;
        sp.busy = true;
        get1t().send('streamAudioPlay', { platform: track.platform, trackId: track.id, url: track.url });
    }
}

/// Switch Spotify between the app and the embedded player
function setSpotifyPlayback(value: 'app' | 'embed') {
    get1t().settings.value.streamSpotifyPlayback = value;
    get1t().saveSettings(false);
    const track = streamPlayer.value.track;
    if (track?.platform == 'spotify') playStream(track);
}

/// Switch TIDAL between native stream playback and the embedded widget
function setTidalPlayback(value: 'native' | 'embed') {
    get1t().settings.value.streamTidalPlayback = value;
    get1t().saveSettings(false);
    const track = streamPlayer.value.track;
    if (track?.platform == 'tidal') playStream(track);
}

/// Change preferred TIDAL audio quality and reload current track if active
function setTidalQuality(quality: 'LOSSLESS' | 'HIGH') {
    get1t().settings.value.streamTidalQuality = quality;
    get1t().saveSettings(false);
    const sp = streamPlayer.value;
    if (sp.track?.platform == 'tidal' && sp.mode == 'tidal') {
        playStream(sp.track);
    }
}

function closeStream() {
    const sp = streamPlayer.value;
    if (sp.mode == 'app' && sp.playing) sendPlayer({ command: 'pause' });
    stopPolling();
    sp.track = undefined;
    sp.appTrack = undefined;
    sp.playing = false;
    sp.busy = false;
    sp.error = undefined;
    sp.tidalStreamUrl = undefined;
    sp.tidalAudioQuality = undefined;
    sp.tidalMimeType = undefined;
}

/// App mode commands
function appToggle() {
    const sp = streamPlayer.value;
    if (sp.playing) {
        sendPlayer({ command: 'pause' });
    } else {
        claimAudio();
        // Nothing loaded in the app yet (eg. after an error)
        sendPlayer(sp.appTrack
            ? { command: 'resume' }
            : { command: 'play', uri: `spotify:track:${sp.track!.id}`, device: get1t().settings.value.streamSpotifyDevice ?? null });
    }
}

function appCommand(command: 'next' | 'previous') {
    claimAudio();
    sendPlayer({ command });
}

function appSeek(position: number) {
    streamPlayer.value.position = position;
    sendPlayer({ command: 'seek', position: Math.round(position) });
}

function appVolume(volume: number) {
    streamPlayer.value.volume = volume;
    sendPlayer({ command: 'volume', volume: Math.round(volume) });
}

function loadDevices() {
    streamPlayer.value.devicesLoading = true;
    sendPlayer({ command: 'devices' });
}

/// Play on another Spotify device, remembered for next time
function selectDevice(id: string) {
    const sp = streamPlayer.value;
    get1t().settings.value.streamSpotifyDevice = id;
    get1t().saveSettings(false);
    sp.error = undefined;
    if (sp.appTrack) {
        // Keeps the current track and position
        sendPlayer({ command: 'transfer', device: id, play: sp.playing });
    } else if (sp.track) {
        claimAudio();
        sendPlayer({ command: 'play', uri: `spotify:track:${sp.track.id}`, device: id });
    }
}

/// State of the Spotify app, it can also be controlled from the app itself
function startPolling() {
    if (!poll) {
        poll = setInterval(() => {
            const sp = streamPlayer.value;
            if (sp.track && sp.mode == 'app' && !sp.busy && !sp.error) sendPlayer({ command: 'state' });
        }, 2500);
    }
    startTick();
}

/// Position between Spotify app updates
function startTick() {
    if (tick) return;
    tick = setInterval(() => {
        const sp = streamPlayer.value;
        if (sp.playing && sp.mode == 'app') sp.position = Math.min(sp.position + 250, sp.duration || Infinity);
    }, 250);
}

function stopPolling() {
    if (poll) clearInterval(poll);
    if (tick) clearInterval(tick);
    poll = undefined;
    tick = undefined;
}

/// `streamPlayer` / `streamError` (context player) events
function onStreamPlayerEvent(json: EventOf<'streamPlayer' | 'streamError'>) {
    const sp = streamPlayer.value;
    sp.busy = false;
    sp.devicesLoading = false;
    if (json.action == 'streamError') {
        sp.error = translateError(json.message);
        sp.playing = false;
        return;
    }
    if (sp.mode != 'app') return;
    const state = json.state;
    if (state.devices) sp.devices = state.devices;
    sp.error = undefined;
    sp.playing = state.playing;
    sp.position = state.position;
    sp.appTrack = state.track ?? undefined;
    sp.duration = state.track?.duration ?? sp.track?.duration ?? 0;
    sp.device = state.device ?? undefined;
    sp.deviceId = state.deviceId ?? undefined;
    sp.volume = state.volume ?? undefined;
    // Started from the Spotify app
    if (sp.playing) claimAudio();
}

/// `streamTidalPlay` manifest event
function onStreamTidalEvent(json: EventOf<'streamTidalPlay' | 'streamError'>) {
    const sp = streamPlayer.value;
    if (sp.track?.platform != 'tidal' || sp.track.id != json.trackId || sp.mode != 'tidal') return;
    const playback = json.action === 'streamTidalPlay' ? json.playback : undefined;
    const url = playback?.urls?.[0];
    if (!url) {
        sp.busy = false;
        sp.error = 'TIDAL did not return a playable stream URL';
        return;
    }
    sp.error = undefined;
    sp.tidalAudioQuality = playback.audioQuality ?? undefined;
    sp.tidalMimeType = playback.mimeType ?? undefined;
    sp.tidalStreamUrl = url;
}

/// `streamAudioPlay` event (Beatport preview / Bandcamp stream)
function onStreamAudioEvent(json: EventOf<'streamAudioPlay' | 'streamError'>) {
    const sp = streamPlayer.value;
    if (sp.track?.platform != json.platform || sp.track?.id != json.trackId || sp.mode != 'audio') return;
    const url = json.action === 'streamAudioPlay' ? json.url : undefined;
    if (!url) {
        sp.busy = false;
        sp.error = 'No playable audio stream URL returned';
        return;
    }
    sp.error = undefined;
    sp.tidalStreamUrl = url;
}

/// Called once by the dock component
function registerStreamPlayer(pause: () => void, resume: () => void) {
    pauseEmbed = pause;
    resumeEmbed = resume;
    get1t().onLocalAudioPlay = pauseStream;
}

export type { PlaybackMode, SpotifyDevice };
export {
    streamPlayer, playStream, closeStream, pauseStream, resumeStream, claimAudio,
    setSpotifyPlayback, setTidalPlayback, setTidalQuality, requestTidalStream,
    appToggle, appCommand, loadDevices, selectDevice, appSeek, appVolume,
    onStreamPlayerEvent, onStreamTidalEvent, onStreamAudioEvent, registerStreamPlayer,
};
