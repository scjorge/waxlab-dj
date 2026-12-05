<template>
<div class='dj-deck row items-stretch no-wrap q-px-md q-pt-xs q-pb-xs' style='gap: var(--space-4);'>
    <PlayerTrackInfo />

    <!-- Right Column: Deck Controls + Dual Waveforms -->
    <div class='col column no-wrap' style='min-width: 0;'>
        <PlayerDeckControls />

    <!-- Dual Pro-DJ RGB Waveforms (Full Overview on top + Zoomed Scrolling below) -->
    <div class='column no-wrap q-mt-xs' style='gap: var(--space-2);'>
        <div class='dj-overview-wrap' ref='overviewWrap'>
            <canvas
                ref='overviewCanvas'
                class='dj-wave-canvas'
                @mousedown='onOverviewMouseDown'
            />
        </div>
        <div class='dj-wave-wrap' ref='scrollWrap'>
            <canvas
                ref='scrollCanvas'
                class='dj-wave-canvas'
                @mousedown='onScrollMouseDown'
                @wheel.prevent='onScrollWheel'
            />
            <div v-if='decoding' class='dj-wave-loading text-caption text-grey-5'>
                {{ t('player.analyzing') }}
            </div>
            <div v-if='streamMode' class='dj-stream-badge'>
                STREAM
                <q-tooltip>{{ t('player.streamBadge') }}</q-tooltip>
            </div>
        </div>
    </div>
    </div>

    <SimilarTracksDialog v-model='similarOpen' :track-path='$1t.player.value.path || null' />
</div>
</template>

<script lang='ts' setup>
// The DJ deck. State and audio live in ./player (see context.ts); this file lays out the parts and
// owns the two waveform canvases.
import SimilarTracksDialog from './SimilarTracksDialog.vue';
import PlayerTrackInfo from './player/PlayerTrackInfo.vue';
import PlayerDeckControls from './player/PlayerDeckControls.vue';
import { providePlayerDeck } from './player/context';

const {
    $1t, t, similarOpen, scrollWrap, scrollCanvas, overviewWrap, overviewCanvas, decoding, streamMode,
    onOverviewMouseDown, onScrollMouseDown, onScrollWheel,
} = providePlayerDeck();
</script>

<style scoped src='./PlayerBar.css'></style>
