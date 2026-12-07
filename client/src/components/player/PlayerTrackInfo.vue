<template>
<!-- Track info, transport, history, waveform colour and volume (left of the deck, resizable) -->
<div class='dj-info-block column justify-between no-wrap q-py-xs' :style='{ width: infoWidth + "px" }'>
    <div class='row items-center no-wrap' style='gap: var(--space-4); min-width: 0;'>
        <q-img
            :src='art'
            width='48px'
            height='48px'
            class='rounded-borders'
            style='flex-shrink: 0;'
            :placeholder-src='PLACEHOLDER_IMG'
        >
            <template v-slot:error>
                <q-img :src='PLACEHOLDER_IMG' width='48px' height='48px' class='rounded-borders'></q-img>
            </template>
        </q-img>
        <div class='column no-wrap' style='min-width: 0; flex: 1;'>
            <div class='text-caption text-weight-bold wl-text-1 ellipsis' style='font-size: var(--fs-md); line-height: 1.25;'>
                {{ $1t.player.value.title || ($1t.player.value.path ? $1t.player.value.path.split(/[\\/]/).pop() : t('player.noTrack')) }}
            </div>
            <div class='text-caption wl-text-2 ellipsis' style='font-size: var(--fs-xs); line-height: 1.25;'>
                {{ $1t.player.value.artists?.length ? $1t.player.value.artists.join(', ') : '—' }}
            </div>
        </div>
    </div>

    <!-- Transport: PLAY / Time -->
    <div class='row items-center justify-start no-wrap q-mt-xs' style='gap: var(--space-4);'>
        <div class='row items-center no-wrap' style='gap: var(--space-3);'>
            <q-btn
                round
                unelevated
                size='xs'
                :color='$1t.player.value.playing ? "primary" : "white"'
                text-color='black'
                :icon='$1t.player.value.playing ? "mdi-pause" : "mdi-play"'
                :disable='!hasTrack'
                @click='togglePlay'
                ref='playButton'
                data-testid='player-play'
            />
            <q-btn
                dense
                unelevated
                no-caps
                size='xs'
                :color='cuePointSec !== null ? "amber-8" : "raised"'
                :text-color='cuePointSec !== null ? "black" : "wl-1"'
                class='text-weight-bold q-px-xs'
                style='height: var(--control-h-sm); font-size: var(--fs-xs); letter-spacing: 0.5px;'
                label='CUE'
                :disable='!hasTrack'
                @mousedown.left='onCueMouseDown($event)'
                @mouseup.left='onCueMouseUp'
                @mouseleave='onCueMouseUp'
                @contextmenu.prevent='clearMainCue'
            >
                <q-tooltip>{{ cuePointSec !== null ? t('player.cueSetTip', { time: fmtTime(cuePointSec) }) : t('player.cueEmptyTip') }}</q-tooltip>
            </q-btn>
        </div>
        <div class='dj-time-display row items-center no-wrap monospace' :class='{ "dj-time-hours": showHours }'>
            <span class='dj-time-elapsed wl-text-1 text-weight-semibold'>{{ fmtTime(currentSec, showHours) }}</span>
            <span class='wl-text-2'>/</span>
            <span class='dj-time-remaining wl-text-2'>-{{ fmtTime(Math.max(0, durationSec - currentSec), showHours) }}</span>
        </div>
    </div>

    <div class='row items-center justify-between no-wrap q-mt-xs' style='gap: var(--space-2);'>
        <div class='row items-center no-wrap' style='gap: var(--space-1);'>
            <q-btn
                dense
                flat
                round
                size='sm'
                :icon='$1t.isTrackSaved($1t.player.value.path) ? "mdi-bookmark" : "mdi-bookmark-outline"'
                :color='$1t.isTrackSaved($1t.player.value.path) ? "primary" : "wl-2"'
                :disable='!hasTrack'
                @click='$1t.toggleSavedTrack($1t.player.value.path)'
            >
                <q-tooltip>{{ $1t.isTrackSaved($1t.player.value.path) ? t('player.unsaveTrack') : t('player.saveTrack') }}</q-tooltip>
            </q-btn>
            <q-btn
                dense
                flat
                round
                size='sm'
                icon='mdi-playlist-plus'
                color='wl-1'
                :disable='!hasTrack'
            >
                <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                <PlaylistAddMenu
                    anchor='top left'
                    self='bottom left'
                    :close-depth='1'
                    @select='(pid) => $1t.player.value.path && $1t.playlists.addTracks(pid, [$1t.player.value.path])'
                />
            </q-btn>
            <q-btn
                dense
                flat
                round
                size='sm'
                icon='mdi-creation'
                color='primary'
                :disable='!hasTrack'
                @click='similarOpen = true'
            >
                <q-tooltip>{{ t('qt.ctx.showSimilar') }}</q-tooltip>
            </q-btn>
            <q-btn
                dense
                flat
                round
                size='sm'
                icon='mdi-chevron-left'
                color='wl-1'
                :disable='$1t.player.value.historyIndex <= 0'
                @click='$1t.player.value.goBack()'
            >
                <q-tooltip>{{ t('player.historyBack') }}</q-tooltip>
            </q-btn>
            <q-btn
                dense
                flat
                round
                size='sm'
                icon='mdi-chevron-right'
                color='wl-1'
                :disable='$1t.player.value.historyIndex >= $1t.player.value.history.length - 1'
                @click='$1t.player.value.goForward()'
            >
                <q-tooltip>{{ t('player.historyForward') }}</q-tooltip>
            </q-btn>
            <q-btn
                dense
                flat
                round
                size='sm'
                icon='mdi-history'
                :color='$1t.player.value.history.length > 0 ? "wl-1" : "wl-2"'
                :disable='$1t.player.value.history.length === 0'
            >
                <q-tooltip>{{ t('player.historyTitle') }}</q-tooltip>
                <q-menu dark anchor='top left' self='bottom left'>
                    <div class='wl-bg-1 wl-text-1 pti-pop'>
                        <div class='row items-center justify-between q-px-sm q-py-xs' style='border-bottom: 1px solid rgba(255,255,255,0.08);'>
                            <span class='text-caption text-weight-bold text-primary'>{{ t('player.historyTitle') }} ({{ $1t.player.value.history.length }})</span>
                            <q-btn
                                v-if='$1t.player.value.history.length > 1'
                                flat dense no-caps size='xs' color='wl-2'
                                :label='t("player.clearHistory")'
                                @click='$1t.player.value.clearHistory()'
                            />
                        </div>
                        <q-list class='pti-list' dense style='overflow-y: auto;'>
                            <q-item
                                v-for='(item, idx) in [...$1t.player.value.history].reverse()'
                                :key='item.path + "-" + idx'
                                clickable
                                v-close-popup
                                :active='($1t.player.value.history.length - 1 - idx) === $1t.player.value.historyIndex'
                                active-class='text-primary bg-dark'
                                @click='$1t.player.value.jumpToHistory($1t.player.value.history.length - 1 - idx)'
                            >
                                <q-item-section class='wl-icon-slot' avatar style='padding-right: var(--space-3);'>
                                    <q-icon
                                        :name='($1t.player.value.history.length - 1 - idx) === $1t.player.value.historyIndex ? "mdi-volume-high" : "mdi-music-note"'
                                        size='15px'
                                        :color='($1t.player.value.history.length - 1 - idx) === $1t.player.value.historyIndex ? "primary" : "wl-2"'
                                    />
                                </q-item-section>
                                <q-item-section>
                                    <q-item-label class='text-caption ellipsis'>{{ item.title || item.path.split(/[\\/]/).pop() }}</q-item-label>
                                    <q-item-label v-if='item.artists?.length' caption class='ellipsis wl-text-2' style='font-size: var(--fs-2xs);'>
                                        {{ item.artists.join(', ') }}
                                    </q-item-label>
                                </q-item-section>
                            </q-item>
                        </q-list>
                    </div>
                </q-menu>
            </q-btn>
        </div>

        <!-- Waveform Color + Volume (Right) -->
        <div class='row items-center no-wrap' style='gap: var(--space-3);'>
            <q-btn dense flat round size='xs' icon='mdi-palette' color='wl-1'>
                <q-tooltip>{{ t('player.waveColor') }}</q-tooltip>
                <q-menu dark anchor='top middle' self='bottom middle'>
                    <q-list class='pti-menu' dense>
                        <q-item
                            v-for='t in WAVE_THEMES'
                            :key='t.id'
                            clickable
                            v-close-popup
                            :active='waveTheme === t.id'
                            active-class='text-primary'
                            @click='setWaveTheme(t.id)'
                        >
                            <q-item-section class='wl-icon-slot' avatar style='padding-right: var(--space-3);'>
                                <span class='dj-color-dot' :style='{ background: t.swatch }'></span>
                            </q-item-section>
                            <q-item-section class='text-caption'>{{ t.label }}</q-item-section>
                        </q-item>
                    </q-list>
                </q-menu>
            </q-btn>

            <q-btn
                dense
                flat
                round
                size='xs'
                :icon='$1t.player.value.volume === 0 ? "mdi-volume-off" : $1t.player.value.volume < 0.5 ? "mdi-volume-medium" : "mdi-volume-high"'
                color='wl-1'
            >
                <q-tooltip>{{ t('player.volumeTip', { v: Math.round(($1t.player.value.volume || 0) * 100) }) }}</q-tooltip>
                <q-menu dark anchor='top middle' self='bottom middle' class='pti-menu'>
                    <div class='column items-center' style='padding: var(--space-4) var(--space-3); overflow: hidden;'>
                        <q-slider class='pti-art'
                            v-model='$1t.player.value.volume'
                            vertical
                            reverse
                            :min='0.0'
                            :max='1.0'
                            :step='0.01'
                            dense
                            color='wl-1'
                            @update:model-value='(v: any) => $1t.player.value.setVolume(v)'
                            @change='$1t.saveSettings(false)'
                        />
                    </div>
                </q-menu>
            </q-btn>
        </div>
    </div>

    <div class='dj-info-resizer' @mousedown.stop.prevent='startInfoResize'></div>
</div>
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import { PLACEHOLDER_IMG } from '../../scripts/quicktag';
import { fmtTime, WAVE_THEMES } from '../../logic/playerDeck';
import PlaylistAddMenu from '../PlaylistAddMenu.vue';
import { usePlayerDeck } from './context';

const {
    $1t, t, art, hasTrack, playButton, cuePointSec, currentSec, durationSec, showHours, similarOpen,
    waveTheme, setWaveTheme, togglePlay, onCueMouseDown, onCueMouseUp, clearMainCue,
} = usePlayerDeck();

const infoWidth = ref<number>(loadInfoWidth());

function loadInfoWidth() {
    try {
        const raw = Number(localStorage.getItem('waxlab_player_info_width'));
        if (raw) return Math.max(280, Math.min(480, raw));
    } catch { /* storage unavailable */ }
    return 290;
}

function startInfoResize(e: MouseEvent) {
    const startX = e.clientX;
    const startW = infoWidth.value;
    const onMove = (ev: MouseEvent) => {
        infoWidth.value = Math.max(280, Math.min(480, startW + (ev.clientX - startX)));
        window.dispatchEvent(new Event('resize'));
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        try { localStorage.setItem('waxlab_player_info_width', String(infoWidth.value)); } catch { /* storage unavailable */ }
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}
</script>

<style scoped src='./PlayerTrackInfo.css'></style>

<style scoped>
.pti-menu {
    background: var(--bg-2);
    border: 1px solid var(--line-strong);
    min-width: 0;
    overflow: hidden;
}
/* The track details popup and its scrolling list */
.pti-pop { width: 320px; max-height: 360px; border: 1px solid rgba(255, 255, 255, 0.1); }
.pti-list { max-height: 310px; }
/* The deck menu: the dark of the player */
.pti-menu { min-width: 140px; background: var(--bg-2); }
/* The cover in the deck: the height of the deck row */
.pti-art { height: 64px; min-height: 0; }
</style>
