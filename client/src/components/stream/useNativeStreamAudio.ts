// The dock's own <audio> for native streams: TIDAL, and direct previews (Beatport, Bandcamp)
// (6.3, from StreamPlayerDock)
import { onBeforeUnmount, onMounted, watch } from 'vue';
import { streamPlayer as sp, playStream, claimAudio, requestTidalStream } from '../../scripts/streamplayer';

const isNative = () => sp.value.mode == 'tidal' || sp.value.mode == 'audio';

export function useNativeStreamAudio() {
    const audio = new Audio();
    audio.preload = 'auto';
    // While dragging the time slider, time updates don't move it
    let dragging = false;

    function toggle() {
        if (!sp.value.track) return;
        if (sp.value.playing) {
            audio.pause();
        } else if (audio.getAttribute('src')) {
            claimAudio();
            audio.play().catch((e) => {
                sp.value.error = `Unable to play TIDAL audio: ${e?.message ?? e}`;
                sp.value.playing = false;
            });
        } else {
            playStream(sp.value.track);
        }
    }

    function drag(ms: number | null) {
        dragging = true;
        sp.value.position = ms ?? 0;
    }

    function seek(ms: number) {
        dragging = false;
        const position = Math.min(Math.max(ms, 0), sp.value.duration || ms);
        sp.value.position = position;
        if (isFinite(audio.duration) && audio.duration > 0) {
            audio.currentTime = position / 1000;
        }
    }

    function volume(v: number | null) {
        const value = v ?? 0;
        sp.value.volume = value;
        audio.volume = Math.min(Math.max(value / 100, 0), 1);
    }

    watch(() => sp.value.tidalStreamUrl, (url) => {
        if (!url || !isNative()) return;
        dragging = false;
        audio.src = url;
        audio.volume = Math.min(Math.max((sp.value.volume ?? 80) / 100, 0), 1);
        claimAudio();
        audio.play().catch((e) => {
            sp.value.busy = false;
            sp.value.playing = false;
            if (e?.name !== 'NotAllowedError') {
                sp.value.error = `Unable to play TIDAL audio: ${e?.message ?? e}`;
            }
        });
    });

    const handlers: Record<string, () => void> = {
        loadedmetadata: () => {
            if (isNative() && isFinite(audio.duration) && audio.duration > 0) {
                sp.value.duration = Math.round(audio.duration * 1000);
            }
        },
        timeupdate: () => {
            if (isNative() && !dragging) sp.value.position = Math.round(audio.currentTime * 1000);
        },
        playing: () => {
            if (!isNative()) return;
            sp.value.busy = false;
            sp.value.playing = true;
            claimAudio();
        },
        pause: () => {
            if (isNative()) sp.value.playing = false;
        },
        waiting: () => {
            if (isNative()) sp.value.busy = true;
        },
        canplay: () => {
            if (isNative()) sp.value.busy = false;
        },
        ended: () => {
            if (!isNative()) return;
            sp.value.playing = false;
            sp.value.position = 0;
        },
        error: () => {
            if (!isNative() || !audio.getAttribute('src')) return;
            // LOSSLESS the webview can't play: try once more in HIGH
            if (sp.value.mode == 'tidal' && sp.value.tidalAudioQuality == 'LOSSLESS' && !sp.value.tidalFallbackTried && sp.value.track) {
                sp.value.tidalFallbackTried = true;
                requestTidalStream(sp.value.track.id, 'HIGH');
                return;
            }
            sp.value.busy = false;
            sp.value.playing = false;
            sp.value.error = 'Failed to play audio stream';
        },
    };
    onMounted(() => {
        for (const [ev, h] of Object.entries(handlers)) audio.addEventListener(ev, h);
    });
    onBeforeUnmount(() => {
        for (const [ev, h] of Object.entries(handlers)) audio.removeEventListener(ev, h);
    });

    return { audio, toggle, drag, seek, volume };
}
