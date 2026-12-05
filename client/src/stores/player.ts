// The audio player (6.1)
import { ref, type Ref } from 'vue';
import { Player } from '../scripts/player';
import { playbackOpt } from '../scripts/playbackOptions';
import { storeEvents } from './connection';
import { settings } from './settings';

export const player: Ref<Player> = ref(new Player());

/** Callbacks between screens (one owner each) */
export const playerHooks: {
    onLocalAudioPlay: () => void;
    onPlayerTrackEnded: (() => boolean) | null;
} = {
    onLocalAudioPlay: () => {},
    onPlayerTrackEnded: null,
};

export function registerPlayerEvents() {
    storeEvents.on('playerLoad', (json) => {
        const p = player.value;
        p.duration = json.duration;
        p.position = 0;
        p.playing = false;
        p.title = json.title ?? undefined;
        p.artists = json.artists;
        p.updateCurrentHistoryMeta(json.title ?? undefined, json.artists);
        // Resolve promise
        if (p._playerLoadResolve) {
            p._playerLoadResolve();
            p._playerLoadResolve = undefined;
        }
    });
    storeEvents.on('playerSync', (json) => {
        player.value.playing = json.playing;
        // Play after seeking
        if (playbackOpt(settings.value, 'playOnSeek') && !json.playing)
            player.value.play();
    });
}
