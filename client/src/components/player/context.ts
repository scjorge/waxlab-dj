// The DJ deck (PlayerBar) as one shared object: state, waveform render, scratch audio, audio engine
// and controls, built in that order (each part only uses the parts before it). PlayerBar creates
// it once (`providePlayerDeck`); its child components use `usePlayerDeck()`.
import { inject, InjectionKey, onDeactivated, onMounted, onUnmounted, provide } from 'vue';
import { useServerEvents } from '../../scripts/events';
import { createDeckState } from './deckState';
import { createDeckRender } from './deckRender';
import { createDeckScratch } from './deckScratch';
import { createDeckEngine } from './deckEngine';
import { createDeckControls } from './deckControls';

function createPlayerDeck() {
    const state = createDeckState();
    const withRender = { ...state, ...createDeckRender(state) };
    const withScratch = { ...withRender, ...createDeckScratch(state) };
    const withEngine = { ...withScratch, ...createDeckEngine(withScratch) };
    return { ...withEngine, ...createDeckControls(withEngine) };
}
export type PlayerDeck = ReturnType<typeof createPlayerDeck>;

const KEY: InjectionKey<PlayerDeck> = Symbol('playerDeck');

export function providePlayerDeck(): PlayerDeck {
    const deck = createPlayerDeck();
    const { $1t, rt, playButton } = deck;

    onMounted(() => {
        $1t.quickTagUnfocus = () => {
            playButton.value?.$el?.focus();
            playButton.value?.$el?.blur();
        };
        useServerEvents('trackCues', deck.onTrackCuesEvent);
        $1t.player.value._djEngine = {
            loadTrack: deck.engineLoadTrack,
            play: deck.enginePlay,
            pause: deck.enginePause,
            seek: deck.engineSeek,
            setVolume: deck.engineSetVolume,
            stop: deck.engineStop,
        };
        if ($1t.player.value.path) {
            deck.engineLoadTrack($1t.player.value.path);
        }
        deck.startRenderLoop();
    });

    onDeactivated(() => {
        $1t.quickTagUnfocus = () => {};
    });

    onUnmounted(() => {
        deck.flushPendingCueSave();
        if (rt.rafId) cancelAnimationFrame(rt.rafId);
        deck.stopScratchAudio(true);
        deck.stopSource();
        deck.releaseMedia();
        rt.mediaEl = null;
        if ($1t.player.value._djEngine) {
            $1t.player.value._djEngine = undefined;
        }
    });

    provide(KEY, deck);
    return deck;
}

export function usePlayerDeck(): PlayerDeck {
    const deck = inject(KEY);
    if (!deck) throw new Error('usePlayerDeck() needs providePlayerDeck() in PlayerBar');
    return deck;
}
