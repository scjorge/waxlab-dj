import { reactive, ref } from 'vue';

export type PlaybackKey = 'continuePlayback' | 'playOnSeek' | 'autoPlayNext';
export type PlaybackScope = 'library' | 'playlist';

const STORE = 'waxlab_pl_playback_opts';

function loadPlaylist(): Record<PlaybackKey, boolean> {
    const def = { continuePlayback: true, playOnSeek: false, autoPlayNext: localStorage.getItem('waxlab_pl_autoplay') !== 'false' };
    try {
        const raw = localStorage.getItem(STORE);
        if (raw) return { ...def, ...JSON.parse(raw) };
    } catch (_) {}
    return def;
}

/// Playback options of the Playlists screen (independent from Library)
export const playlistPlaybackOpts = reactive<Record<PlaybackKey, boolean>>(loadPlaylist());
/// Screen currently driving the player
export const playbackScope = ref<PlaybackScope>('library');

export function savePlaylistPlaybackOpts() {
    try { localStorage.setItem(STORE, JSON.stringify(playlistPlaybackOpts)); } catch (_) {}
}

/// Effective option value for the screen currently in use
export function playbackOpt(settings: any, key: PlaybackKey): boolean {
    return playbackScope.value === 'playlist' ? playlistPlaybackOpts[key] : !!settings[key];
}
