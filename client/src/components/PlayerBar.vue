<template>
<div class='dj-deck row items-stretch no-wrap q-px-md q-pt-xs q-pb-xs' style='gap: var(--space-4);'>
    <!-- Left Track Info & Actions Block (beside Controls + Waveforms, resizable) -->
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
                <div class='text-caption text-weight-bold text-white ellipsis' style='font-size: var(--fs-sm); line-height: 1.25;'>
                    {{ $1t.player.value.title || ($1t.player.value.path ? $1t.player.value.path.split(/[\\/]/).pop() : t('player.noTrack')) }}
                </div>
                <div class='text-caption text-grey-5 ellipsis' style='font-size: var(--fs-xs); line-height: 1.25;'>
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
                    :color='cuePointSec !== null ? "amber-8" : "grey-9"'
                    :text-color='cuePointSec !== null ? "black" : "grey-4"'
                    class='text-weight-bold q-px-xs'
                    style='height: 24px; font-size: var(--fs-xs); letter-spacing: 0.5px;'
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
                <span class='dj-time-elapsed text-white text-weight-medium'>{{ fmtTime(currentSec, showHours) }}</span>
                <span class='text-grey-6'>/</span>
                <span class='dj-time-remaining text-grey-5'>-{{ fmtTime(Math.max(0, durationSec - currentSec), showHours) }}</span>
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
                    :color='$1t.isTrackSaved($1t.player.value.path) ? "primary" : "grey-5"'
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
                    color='grey-4'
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
                    color='grey-4'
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
                    color='grey-4'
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
                    :color='$1t.player.value.history.length > 0 ? "grey-3" : "grey-6"'
                    :disable='$1t.player.value.history.length === 0'
                >
                    <q-tooltip>{{ t('player.historyTitle') }}</q-tooltip>
                    <q-menu dark anchor='top left' self='bottom left'>
                        <div class='bg-darker text-grey-2' style='width: 320px; max-height: 360px; border: 1px solid rgba(255,255,255,0.1);'>
                            <div class='row items-center justify-between q-px-sm q-py-xs' style='border-bottom: 1px solid rgba(255,255,255,0.08);'>
                                <span class='text-caption text-weight-bold text-primary'>{{ t('player.historyTitle') }} ({{ $1t.player.value.history.length }})</span>
                                <q-btn
                                    v-if='$1t.player.value.history.length > 1'
                                    flat dense no-caps size='xs' color='grey-5'
                                    :label='t("player.clearHistory")'
                                    @click='$1t.player.value.clearHistory()'
                                />
                            </div>
                            <q-list dense style='max-height: 310px; overflow-y: auto;'>
                                <q-item
                                    v-for='(item, idx) in [...$1t.player.value.history].reverse()'
                                    :key='item.path + "-" + idx'
                                    clickable
                                    v-close-popup
                                    :active='($1t.player.value.history.length - 1 - idx) === $1t.player.value.historyIndex'
                                    active-class='text-primary bg-dark'
                                    @click='$1t.player.value.jumpToHistory($1t.player.value.history.length - 1 - idx)'
                                >
                                    <q-item-section avatar style='min-width: 22px; padding-right: var(--space-3);'>
                                        <q-icon
                                            :name='($1t.player.value.history.length - 1 - idx) === $1t.player.value.historyIndex ? "mdi-volume-high" : "mdi-music-note"'
                                            size='15px'
                                            :color='($1t.player.value.history.length - 1 - idx) === $1t.player.value.historyIndex ? "primary" : "grey-5"'
                                        />
                                    </q-item-section>
                                    <q-item-section>
                                        <q-item-label class='text-caption ellipsis'>{{ item.title || item.path.split(/[\\/]/).pop() }}</q-item-label>
                                        <q-item-label v-if='item.artists?.length' caption class='ellipsis text-grey-5' style='font-size: var(--fs-2xs);'>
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
                <q-btn dense flat round size='xs' icon='mdi-palette' color='grey-4'>
                    <q-tooltip>{{ t('player.waveColor') }}</q-tooltip>
                    <q-menu dark anchor='top middle' self='bottom middle'>
                        <q-list dense style='min-width: 140px; background: #181a1f;'>
                            <q-item
                                v-for='t in WAVE_THEMES'
                                :key='t.id'
                                clickable
                                v-close-popup
                                :active='waveTheme === t.id'
                                active-class='text-primary'
                                @click='setWaveTheme(t.id)'
                            >
                                <q-item-section avatar style='min-width: 22px; padding-right: var(--space-3);'>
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
                    color='grey-4'
                >
                    <q-tooltip>{{ t('player.volumeTip', { v: Math.round(($1t.player.value.volume || 0) * 100) }) }}</q-tooltip>
                    <q-menu dark anchor='top middle' self='bottom middle' style='background: #181a1f; border: 1px solid rgba(255,255,255,0.12); min-width: 0; overflow: hidden;'>
                        <div class='column items-center' style='padding: var(--space-4) var(--space-3); overflow: hidden;'>
                            <q-slider
                                v-model='$1t.player.value.volume'
                                vertical
                                reverse
                                :min='0.0'
                                :max='1.0'
                                :step='0.01'
                                dense
                                color='grey-4'
                                style='height: 64px; min-height: 0;'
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

    <!-- Right Column: Deck Controls + Dual Waveforms -->
    <div class='col column no-wrap' style='min-width: 0;'>
        <!-- Top Deck Controls Row -->
        <div class='row items-center justify-start no-wrap' style='gap: var(--space-4);'>

        <!-- 8 Hot Cue Pads -->
        <div class='row items-center no-wrap' style='gap: var(--space-2);'>
            <button
                v-for='(padColor, idx) in HOT_CUE_COLORS'
                :key='idx'
                type='button'
                class='dj-pad monospace'
                :class='{ "dj-pad-set": hotCues[idx] !== null }'
                :style='{
                    borderColor: hotCues[idx] !== null ? (hotCueColors[idx] || padColor) : "rgba(255,255,255,0.16)",
                    background: hotCues[idx] !== null ? (hotCueColors[idx] || padColor) : "rgba(255,255,255,0.04)",
                    color: hotCues[idx] !== null ? "#000" : "#9ca3af",
                }'
                :disabled='!hasTrack'
                @click='onHotCueClick(idx, $event)'
                @contextmenu.prevent='clearHotCue(idx)'
                :title='hotCues[idx] !== null ? `Hot Cue ${idx + 1}${hotCueNames[idx] ? ` (${hotCueNames[idx]})` : ""}: ${fmtTime(hotCues[idx]!)} (Right-click / Shift+Click to clear)` : `Set Hot Cue ${idx + 1}`'
            >
                {{ idx + 1 }}
            </button>
        </div>

        <!-- Auto-Loop & Manual Loop -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1);'>
            <q-btn dense flat round size='xs' icon='mdi-chevron-left' color='grey-4' :disable='!hasTrack' @click='stepLoopBars(-1)' />
            <q-btn
                dense
                unelevated
                no-caps
                size='xs'
                :color='loopActive ? "primary" : "grey-9"'
                :text-color='loopActive ? "black" : "grey-3"'
                class='text-weight-bold monospace q-px-xs'
                :label='`${loopBarsLabel}`'
                :disable='!hasTrack'
                @click='toggleAutoLoop'
            >
                <q-tooltip>{{ t('player.autoLoop', { n: loopBarsLabel }) }}</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='xs' icon='mdi-chevron-right' color='grey-4' :disable='!hasTrack' @click='stepLoopBars(1)' />
            <q-btn dense flat no-caps size='xs' color='grey-4' label='IN' :disable='!hasTrack' @click='setLoopIn' />
            <q-btn dense flat no-caps size='xs' color='grey-4' label='OUT' :disable='!hasTrack' @click='setLoopOut' />
        </div>

        <!-- Tempo / BPM & Beatgrid Cluster -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-3); padding: var(--space-1) var(--space-3);'>
            <div class='column items-end no-wrap monospace' style='min-width: 50px; line-height: 1.1;'>
                <span class='text-weight-bold text-grey-2' style='font-size: var(--fs-sm);'>
                    {{ effectiveBpm > 0 ? effectiveBpm.toFixed(1) : '--.-' }}
                </span>
                <span class='text-grey-5' style='font-size: var(--fs-2xs);'>BPM</span>
            </div>

            <div class='column no-wrap' style='width: 88px;'>
                <div class='row items-center justify-between' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span class='text-grey-5 cursor-pointer' @click='pitchRange = pitchRange === 8 ? 16 : 8'>±{{ pitchRange }}%</span>
                    <span class='monospace text-grey-3 cursor-pointer' @click='setPitch(0)' :title='t("player.resetPitch")'>
                        {{ pitchPct >= 0 ? '+' : '' }}{{ pitchPct.toFixed(1) }}%
                    </span>
                </div>
                <q-slider
                    :model-value='pitchPct'
                    :min='-pitchRange'
                    :max='pitchRange'
                    :step='0.1'
                    dense
                    color='grey-4'
                    :disable='!hasTrack'
                    @update:model-value='(v: any) => setPitch(Number(v))'
                />
            </div>

            <q-btn
                dense
                flat
                round
                size='xs'
                :icon='keepPitch ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"'
                :color='keepPitch ? "primary" : "grey-5"'
                @click='toggleKeepPitch'
            >
                <q-tooltip>{{ t('edit.keepPitch') }} ({{ keepPitch ? 'ON' : 'OFF' }})</q-tooltip>
            </q-btn>

            <div class='row items-center no-wrap' style='gap: var(--space-1);'>
                <q-btn dense flat round size='xs' icon='mdi-chevron-left' color='grey-4' :disable='!hasTrack' @click='nudgeGrid(-0.01)'>
                    <q-tooltip>{{ t('player.gridBack') }}</q-tooltip>
                </q-btn>
                <q-btn dense flat no-caps size='xs' color='grey-3' label='GRID' :disable='!hasTrack' @click='setGridDownbeat'>
                    <q-tooltip>{{ t('player.setDownbeat') }}</q-tooltip>
                </q-btn>
                <q-btn dense flat round size='xs' icon='mdi-chevron-right' color='grey-4' :disable='!hasTrack' @click='nudgeGrid(0.01)'>
                    <q-tooltip>{{ t('player.gridFwd') }}</q-tooltip>
                </q-btn>
                <q-btn dense flat no-caps size='xs' color='grey-5' label='÷2' :disable='!hasTrack || baseBpm <= 0' @click='scaleBpm(0.5)' />
                <q-btn dense flat no-caps size='xs' color='grey-5' label='×2' :disable='!hasTrack || baseBpm <= 0' @click='scaleBpm(2)' />
                <q-btn dense flat no-caps size='xs' color='grey-3' label='TAP' :disable='!hasTrack' @click='tapBpm' />
                <q-btn
                    dense
                    flat
                    round
                    size='xs'
                    icon='mdi-restore'
                    color='grey-4'
                    :disable='!hasTrack || (customBpm === undefined && Math.abs(pitchPct) < 0.05)'
                    @click='resetBpmAndPitch'
                >
                    <q-tooltip>{{ t('player.resetBpm') }}</q-tooltip>
                </q-btn>
            </div>
        </div>

        <!-- Key Transpose & Camelot Wheel Selector (Fixed Width) -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
            <div class='column items-center cursor-pointer' style='width: 92px;' :title='t("player.changeKey")'>
                <div class='text-grey-6 text-uppercase' style='font-size: var(--fs-2xs); line-height: 10px;'>{{ fieldLabel('key') }}</div>
                <div class='text-caption text-bold monospace ellipsis' style='line-height: 15px; max-width: 92px; white-space: nowrap;' :style='displayedKey ? keyColor(displayedKey) : { color: "#e5e7eb" }'>
                    {{ displayedKeyLabel || '--' }}
                </div>
                <CamelotWheelMenu
                    v-if='hasTrack'
                    :current-key='displayedKey'
                    :can-reset='customKey !== undefined || pitchSemitones !== 0'
                    @select='selectCamelotKey'
                    @reset='resetKey'
                />
            </div>
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-minus'
                color='grey-4'
                :disable='!hasTrack || streamMode || pitchSemitones <= -12'
                @click='shiftKeySemitones(-1)'
            />
            <span class='text-caption monospace text-grey-4' style='width: 30px; text-align: center; font-size: var(--fs-xs); font-variant-numeric: tabular-nums;'>
                {{ pitchSemitones > 0 ? `+${pitchSemitones}` : pitchSemitones }}st
            </span>
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-plus'
                color='grey-4'
                :disable='!hasTrack || streamMode || pitchSemitones >= 12'
                @click='shiftKeySemitones(1)'
            />
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-restore'
                color='grey-4'
                :disable='!hasTrack || (customKey === undefined && pitchSemitones === 0)'
                @click='resetKey'
            >
                <q-tooltip>{{ t('player.resetKey') }}</q-tooltip>
            </q-btn>
        </div>

        <q-space />
    </div>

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
import { playbackOpt } from '../scripts/playbackOptions';
import { computed, onDeactivated, onMounted, onUnmounted, ref, watch } from 'vue';
import { Notify } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useServerEvents } from '../scripts/events';
import { httpUrl } from '../scripts/utils';
import { ensureHealthyAudioContext, watchAudioClock, markAudioStart, markAudioStop, registerAudioResetHandler, decodeAudioDataSafe } from '../scripts/audioRecovery';
import { useI18n, fieldLabel } from '../scripts/i18n';
import { PLACEHOLDER_IMG, keyColor } from '../scripts/quicktag';
import { formatCamelotWithNote, parseCamelot, semitonesBetweenCamelot, transposeCamelot } from '../scripts/camelot';
import { detectBpmFromBuffer } from '../scripts/bpm';
import CamelotWheelMenu from './CamelotWheelMenu.vue';
import PlaylistAddMenu from './PlaylistAddMenu.vue';
import SimilarTracksDialog from './SimilarTracksDialog.vue';

const similarOpen = ref(false);
const infoWidth = ref<number>(loadInfoWidth());

function loadInfoWidth() {
    try {
        const raw = Number(localStorage.getItem('waxlab_player_info_width'));
        if (raw) return Math.max(280, Math.min(480, raw));
    } catch (_) {}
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
        try { localStorage.setItem('waxlab_player_info_width', String(infoWidth.value)); } catch (_) {}
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const HOT_CUE_COLORS = [
    '#ef4444', // 1 Red
    '#f97316', // 2 Orange
    '#eab308', // 3 Yellow
    '#22c55e', // 4 Green
    '#06b6d4', // 5 Cyan
    '#3b82f6', // 6 Blue
    '#a855f7', // 7 Purple
    '#ec4899', // 8 Pink
];
const LOOP_BAR_STEPS = [1 / 16, 1 / 8, 1 / 4, 0.5, 1, 2, 4, 8, 16, 32];
const STORAGE_KEY = 'waxlab_dj_deck_meta_v1';
const WAVE_THEME_KEY = 'waxlab_dj_wave_theme_v1';
const KEEP_PITCH_KEY = 'waxlab_dj_keep_pitch_v1';

const WAVE_THEMES = [
    { id: 'rgb', label: 'RGB (3-Band)', swatch: 'linear-gradient(135deg, #ff4d2e, #22d3ee)' },
    { id: 'blue', label: 'Pioneer Blue', swatch: 'linear-gradient(135deg, #1d4ed8, #38bdf8)' },
    { id: 'amber', label: 'Amber Gold', swatch: 'linear-gradient(135deg, #ea580c, #fde047)' },
    { id: 'emerald', label: 'Emerald', swatch: 'linear-gradient(135deg, #059669, #5eead4)' },
    { id: 'purple', label: 'Ultraviolet', swatch: 'linear-gradient(135deg, #7c3aed, #f472b6)' },
    { id: 'mono', label: 'Mono White', swatch: 'linear-gradient(135deg, #9ca3af, #ffffff)' },
] as const;
type WaveThemeId = typeof WAVE_THEMES[number]['id'];

interface RgbWaveData {
    low: Float32Array;
    mid: Float32Array;
    high: Float32Array;
    bucketsPerSec: number;
}

interface DeckMeta {
    cuePoint?: number | null;
    hotCues: (number | null)[];
    hotCueColors?: (string | null)[];
    hotCueNames?: (string | null)[];
    gridOffsetSec: number;
    customBpm?: number;
    customKey?: string;
}

const $1t = get1t();
const { t } = useI18n();
const playButton = ref<any>();
const scrollWrap = ref<HTMLDivElement | null>(null);
const scrollCanvas = ref<HTMLCanvasElement | null>(null);
const overviewWrap = ref<HTMLDivElement | null>(null);
const overviewCanvas = ref<HTMLCanvasElement | null>(null);

const decoding = ref(false);
const durationSec = ref(0);
const currentSec = ref(0);
const zoomSec = ref(10); // visible window width in seconds
const pitchRange = ref<8 | 16>(8);
const pitchPct = ref(0);
const loopBarsIdx = ref(6); // 4 bars default
const loopActive = ref(false);
const loopStartSec = ref<number | null>(null);
const loopEndSec = ref<number | null>(null);
const cuePointSec = ref<number | null>(null);
const hotCues = ref<(number | null)[]>(Array(8).fill(null));
const hotCueColors = ref<(string | null)[]>(Array(8).fill(null));
const hotCueNames = ref<(string | null)[]>(Array(8).fill(null));
const gridOffsetSec = ref(0);
const detectedBpm = ref(0);
const customBpm = ref<number | undefined>(undefined);
const customKey = ref<string | undefined>(undefined);
const pitchSemitones = ref(0);
const keepPitch = ref(localStorage.getItem(KEEP_PITCH_KEY) !== 'false');
const waveTheme = ref<WaveThemeId>((localStorage.getItem(WAVE_THEME_KEY) as WaveThemeId) || 'rgb');

function toggleKeepPitch() {
    keepPitch.value = !keepPitch.value;
    try { localStorage.setItem(KEEP_PITCH_KEY, String(keepPitch.value)); } catch {}
    if (streamMode.value) {
        if (mediaEl) setMediaPreservesPitch(mediaEl, keepPitch.value);
        return;
    }
    if (!keepPitch.value) {
        ++stretchSeq;
        if (stretchTimer) { clearTimeout(stretchTimer); stretchTimer = undefined; }
        const wasStretched = stretchedBuffer !== null;
        stretchedBuffer = null;
        stretchedRate = 1;
        if (wasStretched && $1t.player.value.playing) {
            startSourceAt(getLivePositionSec());
        }
    } else if (Math.abs(pitchPct.value) >= 0.05) {
        scheduleKeepPitchStretch();
    }
}

function setWaveTheme(id: WaveThemeId) {
    waveTheme.value = id;
    try { localStorage.setItem(WAVE_THEME_KEY, id); } catch {}
    drawAll();
}

function getWaveColor(l: number, m: number, hi: number): string {
    const energy = Math.min(1, Math.max(l, m, hi));
    const bright = Math.min(1, 0.35 + energy * 0.65);
    switch (waveTheme.value) {
        case 'blue': {
            const r = Math.round((20 + 170 * hi) * bright);
            const g = Math.round((110 + 135 * (m * 0.6 + hi * 0.4)) * bright);
            const b = Math.round((220 + 35 * l) * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'amber': {
            const r = Math.round(255 * bright);
            const g = Math.round((95 + 145 * (m * 0.5 + hi * 0.5)) * bright);
            const b = Math.round((15 + 90 * hi) * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'emerald': {
            const r = Math.round((16 + 110 * hi) * bright);
            const g = Math.round((210 + 45 * l) * bright);
            const b = Math.round((110 + 130 * (m * 0.4 + hi * 0.6)) * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'purple': {
            const r = Math.round((145 + 110 * (l * 0.5 + hi * 0.5)) * bright);
            const g = Math.round((45 + 145 * hi) * bright);
            const b = Math.round(255 * bright);
            return `rgb(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)})`;
        }
        case 'mono': {
            const v = Math.min(255, Math.round(150 + 105 * energy));
            return `rgb(${v},${v},${v})`;
        }
        default: {
            // Serato / Rekordbox style 3-band RGB: normalize band ratios for vivid Red (Bass), Green (Mid), Cyan-Blue (High)
            const lW = l * 1.15;
            const mW = m * 1.15;
            const hW = hi * 2.2;
            const sum = lW + mW + hW + 1e-6;
            const rl = lW / sum;
            const rm = mW / sum;
            const rh = hW / sum;
            const boost = 0.45 + 0.55 * energy;
            const r = Math.min(255, Math.round((255 * rl + 55 * rm + 35 * rh) * boost * 1.35));
            const g = Math.min(255, Math.round((55 * rl + 235 * rm + 185 * rh) * boost * 1.35));
            const b = Math.min(255, Math.round((30 * rl + 75 * rm + 255 * rh) * boost * 1.35));
            return `rgb(${r},${g},${b})`;
        }
    }
}

let audioCtx: AudioContext | null = null;
let audioCtxEpoch = 0;
let playStartSeq = 0;
let cancelClockWatch: (() => void) | null = null;
let gainNode: GainNode | null = null;
let sourceNode: AudioBufferSourceNode | null = null;
let activeBuffer: AudioBuffer | null = null;
let activeWave: RgbWaveData | null = null;
let stretchedBuffer: AudioBuffer | null = null;
let stretchedRate = 1;
let stretchedForPath = '';
let stretchTimer: number | undefined;
let stretchSeq = 0;
let loadedPath = '';
let loadSeq = 0;
let startCtxTime = 0;
let startOffsetSec = 0;
let isScrubbing = false;
let hasSavedGridOffset = false;
let rafId: number | undefined;
let tapTimes: number[] = [];

// ---- Streaming mode -------------------------------------------------------------------------
// Long tracks (or every track, with Settings > Player > "always stream") play the original file
// through an <audio> element instead of being decoded whole into memory (~21 MB per minute).
// Scratch audio and semitone key shifting need the decoded buffer, so they are off in this mode.
const STREAM_AUTO_MIN_SEC = 20 * 60;
const streamMode = ref(false);
let mediaEl: HTMLAudioElement | null = null;
let streamWaveDuration = false;

function getMediaEl(): HTMLAudioElement {
    if (!mediaEl) {
        mediaEl = new Audio();
        mediaEl.preload = 'auto';
        mediaEl.addEventListener('ended', () => {
            if (streamMode.value && $1t.player.value.playing) handleTrackEnded();
        });
    }
    return mediaEl;
}

function releaseMedia() {
    if (!mediaEl) return;
    mediaEl.onerror = null;
    mediaEl.onloadedmetadata = null;
    try { mediaEl.pause(); } catch {}
    if (mediaEl.getAttribute('src')) {
        mediaEl.removeAttribute('src');
        try { mediaEl.load(); } catch {}
    }
}

function setMediaPreservesPitch(el: HTMLAudioElement, on: boolean) {
    el.preservesPitch = on;
    (el as any).webkitPreservesPitch = on;
}

/// Shared end-of-track handling (buffer source and <audio>)
function handleTrackEnded() {
    cancelClockWatch?.();
    cancelClockWatch = null;
    sourceNode = null;
    $1t.player.value.playing = false;
    currentSec.value = 0;
    $1t.player.value.position = 0;
    if ($1t.onPlayerTrackEnded && $1t.onPlayerTrackEnded()) {
        return;
    }
    if (playbackOpt($1t.settings.value, 'autoPlayNext')) {
        $1t.player.value.wasPlaying = true;
        $1t.onQuickTagEvent('changeTrack', { offset: 1 });
    }
}

async function shouldStream(path: string): Promise<{ stream: boolean; durationSec: number }> {
    if (!isLocalTrackPath(path)) return { stream: false, durationSec: 0 };
    try {
        const resp = await fetch(`${httpUrl()}/audio_info?path=${encodeURIComponent(path)}`);
        if (!resp.ok) return { stream: false, durationSec: 0 };
        const info = await resp.json();
        const dur = typeof info?.durationMs === 'number' ? info.durationMs / 1000 : 0;
        if (!info?.mime || getMediaEl().canPlayType(info.mime) === '') return { stream: false, durationSec: dur };
        const always = !!$1t.settings.value.alwaysStream;
        return { stream: always || dur > STREAM_AUTO_MIN_SEC, durationSec: dur };
    } catch {
        return { stream: false, durationSec: 0 };
    }
}

function parseServerWave(arr: ArrayBuffer): RgbWaveData | null {
    if (arr.byteLength < 8) return null;
    const view = new DataView(arr);
    const bucketsPerSec = view.getFloat32(0, true);
    const count = view.getUint32(4, true);
    if (!(bucketsPerSec > 0) || arr.byteLength < 8 + count * 3) return null;
    const bytes = new Uint8Array(arr, 8, count * 3);
    const low = new Float32Array(count);
    const mid = new Float32Array(count);
    const high = new Float32Array(count);
    for (let i = 0, j = 0; i < count; i++, j += 3) {
        low[i] = bytes[j] / 255;
        mid[i] = bytes[j + 1] / 255;
        high[i] = bytes[j + 2] / 255;
    }
    return { low, mid, high, bucketsPerSec };
}

function setTrackDuration(sec: number) {
    durationSec.value = sec;
    $1t.player.value.duration = Math.round(sec * 1000);
}

async function loadStreamed(path: string, seq: number, headerDurationSec: number) {
    streamMode.value = true;
    streamWaveDuration = false;
    const el = getMediaEl();
    setMediaPreservesPitch(el, keepPitch.value);
    el.playbackRate = 1 + pitchPct.value / 100;
    el.volume = Math.max(0, Math.min(1, $1t.player.value.volume ?? 0.5));
    el.onerror = () => {
        // Format the webview cannot play after all: fall back to the decoded path
        if (seq !== loadSeq || !streamMode.value) return;
        streamMode.value = false;
        releaseMedia();
        loadBuffered(path, seq);
    };
    el.onloadedmetadata = () => {
        if (seq !== loadSeq || streamWaveDuration) return;
        if (Number.isFinite(el.duration) && el.duration > 0) setTrackDuration(el.duration);
    };
    el.src = `${httpUrl()}/audio_file?path=${encodeURIComponent(path)}`;
    el.load();
    detectedBpm.value = 0;
    setTrackDuration(headerDurationSec);
    drawAll();
    if (pendingAutoPlay) enginePlay();

    // Waveform is computed by the backend while the track already plays
    try {
        const resp = await fetch(`${httpUrl()}/waveform?path=${encodeURIComponent(path)}`);
        if (resp.status !== 200 || seq !== loadSeq) return;
        const wave = parseServerWave(await resp.arrayBuffer());
        if (!wave || seq !== loadSeq) return;
        activeWave = wave;
        // Decoded length beats header duration (broken VBR headers report hours for 30 min files)
        const realDur = wave.low.length / wave.bucketsPerSec;
        if (realDur > 1) {
            streamWaveDuration = true;
            setTrackDuration(realDur);
        }
        if (!hasSavedGridOffset && baseBpm.value > 0) {
            gridOffsetSec.value = estimateGridPhase(wave, baseBpm.value);
        }
        drawAll();
    } catch {
        // Playback keeps working without a waveform
    } finally {
        if (seq === loadSeq) decoding.value = false;
    }
}

function startStreamAt(offsetSec: number) {
    const el = mediaEl;
    if (!el) return;
    let clamped = Math.max(0, Math.min(Math.max(0, durationSec.value - 0.05), offsetSec));
    const hasValidLoop = loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null && loopEndSec.value > loopStartSec.value + 0.02;
    if (hasValidLoop && (clamped < loopStartSec.value! || clamped >= loopEndSec.value!)) {
        clamped = loopStartSec.value!;
    }
    try { el.currentTime = clamped; } catch {}
    currentSec.value = clamped;
    $1t.player.value.position = Math.round(clamped * 1000);
    $1t.player.value.playing = true;
    const myPath = loadedPath;
    el.play().then(() => markAudioStart()).catch(() => {
        if (loadedPath === myPath && streamMode.value) $1t.player.value.playing = false;
    });
}

// No decoded-track cache: only the loaded track (and its time-stretched copy) stays in memory.

function teardownIdleAudioCtx() {
    if ($1t.player.value.playing || isScrubbing) return;
    stopSource();
    stopScratchAudio(true);
    activeReverseBuffer = null;
    reverseBufferFor = null;
    if (gainNode) {
        try { gainNode.disconnect(); } catch {}
        gainNode = null;
    }
    if (audioCtx) {
        const old = audioCtx;
        audioCtx = null;
        if (old.state !== 'closed') {
            try { old.close().catch(() => {}); } catch {}
        }
    }
}

const unregisterAudioReset = registerAudioResetHandler(teardownIdleAudioCtx);

onUnmounted(() => {
    unregisterAudioReset();
    cancelClockWatch?.();
    cancelClockWatch = null;
});

const hasTrack = computed(() => !!$1t.player.value.path && durationSec.value > 0);
const art = computed(() => `${httpUrl()}/thumb?path=${encodeURIComponent($1t.player.value.path ?? '')}`);

const activeQtTrack = computed(() => {
    const p = $1t.player.value.path;
    if (!p) return undefined;
    return $1t.quickTag.value.tracks.find(t => t.path === p)
        || $1t.quickTag.value.track.tracks.find(t => t.path === p);
});

const baseBpm = computed(() => {
    if (customBpm.value && customBpm.value > 0) return customBpm.value;
    const rawTag = activeQtTrack.value?.bpm;
    const tagBpm = rawTag !== undefined && rawTag !== null
        ? parseFloat(String(rawTag).replace(',', '.')) || 0
        : 0;
    if (tagBpm > 0) return tagBpm;
    return detectedBpm.value;
});

watch(() => activeQtTrack.value?.bpm, (newBpm) => {
    const val = newBpm !== undefined && newBpm !== null
        ? parseFloat(String(newBpm).replace(',', '.')) || 0
        : 0;
    if (val > 0 && !customBpm.value && activeWave && !hasSavedGridOffset) {
        gridOffsetSec.value = estimateGridPhase(activeWave, val);
        drawAll();
    } else if (val > 0) {
        drawAll();
    }
});

const effectiveBpm = computed(() => baseBpm.value * (1 + pitchPct.value / 100));
const trackKey = computed(() => customKey.value ?? activeQtTrack.value?.key ?? '');

const displayedKey = computed(() => {
    if (!trackKey.value) return '';
    return transposeCamelot(trackKey.value, pitchSemitones.value);
});

const displayedKeyLabel = computed(() => formatCamelotWithNote(displayedKey.value).label);

function shiftKeySemitones(delta: number) {
    if (streamMode.value) return;
    pitchSemitones.value = Math.max(-12, Math.min(12, pitchSemitones.value + delta));
    if (sourceNode && audioCtx && $1t.player.value.playing) {
        sourceNode.detune.setValueAtTime(pitchSemitones.value * 100, audioCtx.currentTime);
    }
}

function resetBpmAndPitch() {
    customBpm.value = undefined;
    setPitch(0);
    saveDeckMeta();
    drawAll();
}

function resetKey() {
    pitchSemitones.value = 0;
    customKey.value = undefined;
    if (sourceNode && audioCtx && $1t.player.value.playing) {
        sourceNode.detune.setValueAtTime(0, audioCtx.currentTime);
    }
    saveDeckMeta();
}

function selectCamelotKey(k: string) {
    if (streamMode.value) {
        // No transposition while streaming: only relabel the key
        customKey.value = k;
        pitchSemitones.value = 0;
        saveDeckMeta();
        return;
    }
    const target = parseCamelot(k);
    const origRaw = activeQtTrack.value?.key ?? '';
    const orig = origRaw ? parseCamelot(origRaw) : null;
    if (target && orig) {
        const st = semitonesBetweenCamelot(origRaw, k);
        pitchSemitones.value = st;
        if (sourceNode && audioCtx && $1t.player.value.playing) {
            sourceNode.detune.setValueAtTime(st * 100, audioCtx.currentTime);
        }
        customKey.value = target.letter === orig.letter ? undefined : transposeCamelot(k, -st);
    } else {
        customKey.value = k;
        pitchSemitones.value = 0;
        if (sourceNode && audioCtx && $1t.player.value.playing) {
            sourceNode.detune.setValueAtTime(0, audioCtx.currentTime);
        }
    }
    saveDeckMeta();
}
const loopBarsLabel = computed(() => {
    const b = LOOP_BAR_STEPS[loopBarsIdx.value];
    return b < 1 ? `1/${Math.round(1 / b)}` : String(b);
});

const showHours = computed(() => durationSec.value >= 3600 || currentSec.value >= 3600);

function fmtTime(sec: number, forceHours = false) {
    if (!Number.isFinite(sec) || sec < 0) sec = 0;
    const totalSec = Math.floor(sec);
    const h = Math.floor(totalSec / 3600);
    const m = Math.floor((totalSec % 3600) / 60);
    const s = totalSec % 60;
    const d = Math.floor((sec % 1) * 10);
    if (forceHours || h > 0) {
        return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${d}`;
    }
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}.${d}`;
}

function loadDeckMeta(path: string) {
    hasSavedGridOffset = false;
    pitchSemitones.value = 0;
    try {
        const raw = localStorage.getItem(STORAGE_KEY);
        const map = raw ? JSON.parse(raw) : {};
        const m: DeckMeta | undefined = map[path];
        if (m) {
            cuePointSec.value = typeof m.cuePoint === 'number' ? m.cuePoint : null;
            hotCues.value = Array.isArray(m.hotCues) && m.hotCues.length === 8 ? m.hotCues : Array(8).fill(null);
            hotCueColors.value = Array.isArray(m.hotCueColors) && m.hotCueColors.length === 8 ? m.hotCueColors : Array(8).fill(null);
            hotCueNames.value = Array.isArray(m.hotCueNames) && m.hotCueNames.length === 8 ? m.hotCueNames : Array(8).fill(null);
            hasSavedGridOffset = typeof m.gridOffsetSec === 'number';
            gridOffsetSec.value = hasSavedGridOffset ? m.gridOffsetSec : 0;
            customBpm.value = typeof m.customBpm === 'number' ? m.customBpm : undefined;
            customKey.value = typeof m.customKey === 'string' ? m.customKey : undefined;
            return;
        }
    } catch {}
    cuePointSec.value = null;
    hotCues.value = Array(8).fill(null);
    hotCueColors.value = Array(8).fill(null);
    hotCueNames.value = Array(8).fill(null);
    gridOffsetSec.value = 0;
    customBpm.value = undefined;
    customKey.value = undefined;
}

function saveDeckMeta() {
    if (!loadedPath) return;
    try {
        const raw = localStorage.getItem(STORAGE_KEY);
        const map = raw ? JSON.parse(raw) : {};
        map[loadedPath] = {
            cuePoint: cuePointSec.value,
            hotCues: hotCues.value,
            hotCueColors: hotCueColors.value,
            hotCueNames: hotCueNames.value,
            gridOffsetSec: gridOffsetSec.value,
            customBpm: customBpm.value,
            customKey: customKey.value,
        } as DeckMeta;
        localStorage.setItem(STORAGE_KEY, JSON.stringify(map));
    } catch {}
}

let cuePreviewing = false;
let beatGridDirty = false;
let pendingCueSaveTimer: number | undefined;
let pendingCueSavePayload: {
    path: string;
    mainCueMs: number | null;
    hotCues: { index: number; positionMs: number; color: string; name: string }[];
    beatgrid?: { nonTerminal: { positionSec: number; beatsTillNext: number }[]; terminal: { positionSec: number; bpm: number } };
} | null = null;

function isLocalTrackPath(path: string): boolean {
    return !!path && !path.startsWith('http://') && !path.startsWith('https://');
}

function buildCueSavePayload() {
    const pts: { index: number; positionMs: number; color: string; name: string }[] = [];
    for (let i = 0; i < 8; i++) {
        const sec = hotCues.value[i];
        if (typeof sec === 'number' && Number.isFinite(sec) && sec >= 0) {
            pts.push({
                index: i,
                positionMs: Math.max(0, Math.round(sec * 1000)),
                color: hotCueColors.value[i] || HOT_CUE_COLORS[i],
                name: hotCueNames.value[i] || '',
            });
        }
    }
    const payload: {
        path: string;
        mainCueMs: number | null;
        hotCues: { index: number; positionMs: number; color: string; name: string }[];
        beatgrid?: { nonTerminal: { positionSec: number; beatsTillNext: number }[]; terminal: { positionSec: number; bpm: number } };
    } = {
        path: loadedPath,
        mainCueMs: typeof cuePointSec.value === 'number' && Number.isFinite(cuePointSec.value)
            ? Math.max(0, Math.round(cuePointSec.value * 1000))
            : null,
        hotCues: pts,
    };
    if (beatGridDirty && baseBpm.value > 0) {
        payload.beatgrid = {
            nonTerminal: [],
            terminal: {
                positionSec: Math.max(0, gridOffsetSec.value),
                bpm: Math.round(baseBpm.value * 100) / 100,
            },
        };
    }
    return payload;
}

function flushPendingCueSave() {
    if (pendingCueSaveTimer !== undefined) {
        clearTimeout(pendingCueSaveTimer);
        pendingCueSaveTimer = undefined;
    }
    if (pendingCueSavePayload && isLocalTrackPath(pendingCueSavePayload.path)) {
        $1t.send('trackCuesSave', pendingCueSavePayload);
    }
    pendingCueSavePayload = null;
    beatGridDirty = false;
}

function scheduleSaveCuesToFile() {
    if (!isLocalTrackPath(loadedPath)) return;
    pendingCueSavePayload = buildCueSavePayload();
    if (pendingCueSaveTimer !== undefined) {
        clearTimeout(pendingCueSaveTimer);
    }
    pendingCueSaveTimer = window.setTimeout(() => {
        flushPendingCueSave();
    }, 250);
}

function computeRgbWave(buf: AudioBuffer): RgbWaveData {
    const sr = buf.sampleRate;
    const ch0 = buf.getChannelData(0);
    const ch1 = buf.numberOfChannels > 1 ? buf.getChannelData(1) : ch0;
    const bucketsPerSec = 240;
    const step = Math.max(1, Math.floor(sr / bucketsPerSec));
    const count = Math.max(1, Math.ceil(buf.length / step));
    const low = new Float32Array(count);
    const mid = new Float32Array(count);
    const high = new Float32Array(count);

    const stride = Math.max(1, Math.floor(sr / 22050));
    const effSr = sr / stride;
    const aLow = (2 * Math.PI * 220) / (effSr + 2 * Math.PI * 220);
    const aHigh = (2 * Math.PI * 2200) / (effSr + 2 * Math.PI * 2200);
    let lp1 = 0;
    let lp2 = 0;
    let maxVal = 0.001;

    for (let b = 0; b < count; b++) {
        const i0 = b * step;
        const i1 = Math.min(buf.length, i0 + step);
        let sL = 0;
        let sM = 0;
        let sH = 0;
        let n = 0;
        for (let i = i0; i < i1; i += stride) {
            const x = 0.5 * (ch0[i] + ch1[i]);
            lp1 += aLow * (x - lp1);
            lp2 += aHigh * (x - lp2);
            const l = lp1;
            const m = lp2 - lp1;
            const h = x - lp2;
            sL += l * l;
            sM += m * m;
            sH += h * h;
            n++;
        }
        const inv = 1 / Math.max(1, n);
        const vL = Math.sqrt(sL * inv);
        const vM = Math.sqrt(sM * inv);
        const vH = Math.sqrt(sH * inv);
        low[b] = vL;
        mid[b] = vM;
        high[b] = vH;
        const tot = vL + vM + vH;
        if (tot > maxVal) maxVal = tot;
    }

    const scale = 1 / maxVal;
    for (let b = 0; b < count; b++) {
        low[b] = Math.min(1, low[b] * scale * 1.45);
        mid[b] = Math.min(1, mid[b] * scale * 1.45);
        high[b] = Math.min(1, high[b] * scale * 1.65);
    }
    // Real bucket rate: step is floored, so at 44.1 kHz it is 44100/183 = 240.98/s, not 240.
    // Using the nominal 240 made the scrolling waveform drift ~0.4% behind the audio.
    return { low, mid, high, bucketsPerSec: sr / step };
}

function estimateBpm(buf: AudioBuffer): number {
    return detectBpmFromBuffer(buf);
}

function estimateGridPhase(wave: RgbWaveData, bpmVal: number): number {
    if (bpmVal <= 0 || wave.low.length < 100) return 0;
    const { low, bucketsPerSec } = wave;
    const n = low.length;
    const beatSec = 60 / bpmVal;
    const steps = 160;
    const dur = n / bucketsPerSec;

    // Sample from the main body of the track (skipping very start/end if long)
    const winStart = dur > 30 ? dur * 0.1 : 0;
    const winEnd = Math.min(dur - 0.1, winStart + 75);

    let bestPhi = 0;
    let bestScore = -1;
    for (let s = 0; s < steps; s++) {
        const phi = (s / steps) * beatSec;
        let score = 0;
        const firstK = Math.ceil((winStart - phi) / beatSec);
        for (let k = firstK; ; k++) {
            const t = phi + k * beatSec;
            if (t >= winEnd) break;
            const idx = Math.floor(t * bucketsPerSec);
            if (idx >= 3 && idx < n - 1) {
                const onset = Math.max(0, low[idx] - low[Math.max(0, idx - 4)] * 0.75);
                score += low[idx] * 0.5 + onset * 1.5;
            }
        }
        if (score > bestScore) {
            bestScore = score;
            bestPhi = phi;
        }
    }

    // Pick which of the 4 beats in a bar has strongest downbeat kick energy
    let bestBar = 0;
    let bestBarScore = -1;
    for (let bar = 0; bar < 4; bar++) {
        let s = 0;
        for (let k = Math.ceil((winStart - bestPhi) / (beatSec * 4)); ; k++) {
            const t = bestPhi + (k * 4 + bar) * beatSec;
            if (t >= winEnd) break;
            const idx = Math.floor(t * bucketsPerSec);
            if (idx >= 3 && idx < n - 1) {
                s += low[idx];
            }
        }
        if (s > bestBarScore) {
            bestBarScore = s;
            bestBar = bar;
        }
    }
    return bestPhi + bestBar * beatSec;
}

async function ensureCtx(forceRecreate = false) {
    const res = await ensureHealthyAudioContext({
        ctx: audioCtx,
        lastEpoch: audioCtxEpoch,
        isPlaying: $1t.player.value.playing,
        forceRecreate,
    });
    audioCtx = res.ctx;
    audioCtxEpoch = res.epoch;

    if (res.recreated || !gainNode) {
        stopSource();
        stopScratchAudio(true);
        activeReverseBuffer = null;
        reverseBufferFor = null;
        gainNode = audioCtx.createGain();
        gainNode.gain.value = $1t.player.value.volume ?? 0.5;
        gainNode.connect(audioCtx.destination);
    }
}

function scheduleKeepPitchStretch() {
    if (stretchTimer) {
        clearTimeout(stretchTimer);
        stretchTimer = undefined;
    }
    const seq = ++stretchSeq;
    const path = loadedPath;
    const rate = 1 + pitchPct.value / 100;
    if (!keepPitch.value || Math.abs(pitchPct.value) < 0.05 || !path) {
        const wasStretched = stretchedBuffer !== null;
        stretchedBuffer = null;
        stretchedRate = 1;
        if (wasStretched && $1t.player.value.playing) {
            startSourceAt(getLivePositionSec());
        }
        return;
    }

    stretchTimer = window.setTimeout(async () => {
        if (seq !== stretchSeq || path !== loadedPath || !keepPitch.value) return;
        try {
            const resp = await fetch(`${httpUrl()}/audio_stretch?path=${encodeURIComponent(path)}&ratio=${rate.toFixed(5)}&semitones=0`);
            if (!resp.ok || seq !== stretchSeq || path !== loadedPath) return;
            const arr = await resp.arrayBuffer();
            if (seq !== stretchSeq || path !== loadedPath) return;
            const buf = await decodeAudioDataSafe(arr, async () => {
                await ensureCtx();
                return audioCtx!;
            });
            if (seq !== stretchSeq || path !== loadedPath || !keepPitch.value) return;
            stretchedBuffer = buf;
            stretchedRate = rate;
            stretchedForPath = path;
            if ($1t.player.value.playing) {
                startSourceAt(getLivePositionSec());
            }
        } catch {
            // Keep playing activeBuffer smoothly if stretch fails
        }
    }, 180);
}

function stopSource() {
    if (mediaEl && !mediaEl.paused) {
        try { mediaEl.pause(); } catch {}
    }
    markAudioStop();
    cancelClockWatch?.();
    cancelClockWatch = null;
    if (sourceNode) {
        sourceNode.onended = null;
        try { sourceNode.stop(); } catch {}
        try { sourceNode.disconnect(); } catch {}
        sourceNode = null;
    }
}

function getLivePositionSec(): number {
    if (streamMode.value) {
        if (!mediaEl || !$1t.player.value.playing) return currentSec.value;
        return Math.max(0, Math.min(durationSec.value, mediaEl.currentTime));
    }
    if (!sourceNode || !$1t.player.value.playing || !audioCtx) return currentSec.value;
    const rate = 1 + pitchPct.value / 100;
    // currentTime is when samples enter the graph; what is heard lags by the output latency.
    const latency = (audioCtx.outputLatency || 0) + (audioCtx.baseLatency || 0);
    const elapsed = Math.max(0, audioCtx.currentTime - startCtxTime - latency) * rate;
    let pos = startOffsetSec + elapsed;
    if (loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null && loopEndSec.value > loopStartSec.value) {
        const len = loopEndSec.value - loopStartSec.value;
        if (pos >= loopEndSec.value) {
            pos = loopStartSec.value + ((pos - loopStartSec.value) % len);
        }
    }
    return Math.max(0, Math.min(durationSec.value, pos));
}

async function startSourceAt(offsetSec: number, forceRecreate = false, stallRetries = 2) {
    if (streamMode.value) {
        ++playStartSeq;
        startStreamAt(offsetSec);
        return;
    }
    if (!activeBuffer) return;
    const myStartSeq = ++playStartSeq;
    cancelClockWatch?.();
    cancelClockWatch = null;
    await ensureCtx(forceRecreate);
    if (myStartSeq !== playStartSeq || !activeBuffer || !audioCtx || !gainNode) return;
    stopSource();

    let clamped = Math.max(0, Math.min(durationSec.value - 0.01, offsetSec));
    const hasValidLoop = loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null && loopEndSec.value > loopStartSec.value + 0.02;
    if (hasValidLoop && (clamped < loopStartSec.value! || clamped >= loopEndSec.value!)) {
        clamped = loopStartSec.value!;
    }

    const rate = 1 + pitchPct.value / 100;
    const useStretched = keepPitch.value && Math.abs(pitchPct.value) >= 0.05 && stretchedBuffer !== null && stretchedForPath === loadedPath;
    const buf = useStretched ? stretchedBuffer! : activeBuffer;
    const bufRate = useStretched ? stretchedRate : 1;

    const ctx = audioCtx;
    const makeSource = (b: AudioBuffer, dest: AudioNode) => {
        const s = ctx.createBufferSource();
        s.buffer = b;
        s.playbackRate.setValueAtTime(rate / bufRate, ctx.currentTime);
        s.detune.setValueAtTime(pitchSemitones.value * 100, ctx.currentTime);
        if (hasValidLoop) {
            s.loop = true;
            s.loopStart = loopStartSec.value! / bufRate;
            s.loopEnd = loopEndSec.value! / bufRate;
        }
        s.connect(dest);
        return s;
    };

    const src = makeSource(buf, gainNode);

    src.onended = () => {
        if (sourceNode !== src) return;
        handleTrackEnded();
    };

    const now = ctx.currentTime;
    startCtxTime = now;
    startOffsetSec = clamped;
    currentSec.value = clamped;
    $1t.player.value.position = Math.round(clamped * 1000);
    src.start(0, clamped / bufRate);
    markAudioStart();
    sourceNode = src;
    $1t.player.value.playing = true;

    if (stallRetries > 0) {
        cancelClockWatch = watchAudioClock(
            ctx,
            () => myStartSeq === playStartSeq && sourceNode === src && $1t.player.value.playing,
            () => {
                startSourceAt(getLivePositionSec(), true, stallRetries - 1);
            },
        );
    }
}

function enginePlay() {
    $1t.onLocalAudioPlay();
    if (streamMode.value) {
        pendingAutoPlay = false;
        const pos = currentSec.value >= durationSec.value - 0.05 ? 0 : currentSec.value;
        startSourceAt(pos);
        return;
    }
    if (!activeBuffer) {
        if (decoding.value) pendingAutoPlay = true;
        return;
    }
    pendingAutoPlay = false;
    const pos = currentSec.value >= durationSec.value - 0.05 ? 0 : currentSec.value;
    startSourceAt(pos);
}

function enginePause() {
    cuePreviewing = false;
    pendingAutoPlay = false;
    if ($1t.player.value.playing) {
        currentSec.value = getLivePositionSec();
        $1t.player.value.position = Math.round(currentSec.value * 1000);
    }
    stopSource();
    $1t.player.value.playing = false;
}

function engineSeek(posMs: number, allowPlayOnSeek = true) {
    const sec = Math.max(0, Math.min(durationSec.value, posMs / 1000));
    currentSec.value = sec;
    $1t.player.value.position = Math.round(sec * 1000);
    if ($1t.player.value.playing || (allowPlayOnSeek && playbackOpt($1t.settings.value, 'playOnSeek'))) {
        startSourceAt(sec);
    }
    drawAll();
}

function engineSetVolume(vol: number) {
    if (mediaEl) mediaEl.volume = Math.max(0, Math.min(1, vol));
    if (gainNode && audioCtx) {
        gainNode.gain.setValueAtTime(Math.max(0, Math.min(1, vol)), audioCtx.currentTime);
    }
}

function engineStop() {
    flushPendingCueSave();
    beatGridDirty = false;
    cuePreviewing = false;
    pendingAutoPlay = false;
    stopSource();
    $1t.player.value.playing = false;
    $1t.player.value.wasPlaying = false;
    activeBuffer = null;
    activeWave = null;
    stretchedBuffer = null;
    stretchedRate = 1;
    ++stretchSeq;
    activeReverseBuffer = null;
    reverseBufferFor = null;
    releaseMedia();
    streamMode.value = false;
    loadedPath = '';
    durationSec.value = 0;
    currentSec.value = 0;
    cuePointSec.value = null;
    loopActive.value = false;
    loopStartSec.value = null;
    loopEndSec.value = null;
    drawAll();
}

let pendingAutoPlay = false;

async function engineLoadTrack(path: string) {
    flushPendingCueSave();
    beatGridDirty = false;
    cuePreviewing = false;
    const seq = ++loadSeq;
    const shouldAutoPlay = playbackOpt($1t.settings.value, 'continuePlayback') && (pendingAutoPlay || $1t.player.value.wasPlaying || $1t.player.value.playing);
    pendingAutoPlay = shouldAutoPlay;
    stopSource();
    stopScratchAudio(true);
    // The reversed copy (scratch) belongs to the previous track; don't keep it alive
    activeReverseBuffer = null;
    reverseBufferFor = null;
    $1t.player.value.playing = false;
    $1t.player.value.wasPlaying = false;
    loadedPath = path;
    currentSec.value = 0;
    $1t.player.value.position = 0;
    loopActive.value = false;
    loopStartSec.value = null;
    loopEndSec.value = null;
    pitchPct.value = 0;
    loadDeckMeta(path);
    if (isLocalTrackPath(path)) {
        $1t.send('trackCuesLoad', { path });
    }

    // Populate metadata from QuickTag track immediately
    const qt = $1t.quickTag.value.tracks.find(t => t.path === path);
    if (qt) {
        $1t.player.value.title = qt.title || path.split(/[\\/]/).pop();
        $1t.player.value.artists = qt.artists || [];
    } else {
        $1t.player.value.title = path.split(/[\\/]/).pop();
        $1t.player.value.artists = [];
    }
    $1t.player.value.updateCurrentHistoryMeta($1t.player.value.title, $1t.player.value.artists);

    stretchedBuffer = null;
    stretchedRate = 1;
    ++stretchSeq;
    if (stretchTimer) { clearTimeout(stretchTimer); stretchTimer = undefined; }

    releaseMedia();
    streamMode.value = false;
    decoding.value = true;
    activeBuffer = null;
    activeWave = null;
    drawAll();

    const mode = await shouldStream(path);
    if (seq !== loadSeq) return;
    if (mode.stream) {
        await loadStreamed(path, seq, mode.durationSec);
        return;
    }
    await loadBuffered(path, seq);
}

async function loadBuffered(path: string, seq: number) {
    decoding.value = true;
    try {
        const resp = await fetch(`${httpUrl()}/audio?path=${encodeURIComponent(path)}`);
        if (!resp.ok || seq !== loadSeq) return;
        const arr = await resp.arrayBuffer();
        if (seq !== loadSeq) return;
        const buf = await decodeAudioDataSafe(arr, async () => {
            await ensureCtx();
            return audioCtx!;
        });
        if (seq !== loadSeq) return;
        const wave = computeRgbWave(buf);
        const autoBpm = estimateBpm(buf);
        activeBuffer = buf;
        activeWave = wave;
        detectedBpm.value = autoBpm;
        durationSec.value = buf.duration;
        $1t.player.value.duration = Math.round(buf.duration * 1000);
        if (!hasSavedGridOffset) {
            const bpmForGrid = baseBpm.value > 0 ? baseBpm.value : autoBpm;
            gridOffsetSec.value = estimateGridPhase(wave, bpmForGrid);
        }
        drawAll();
        if (pendingAutoPlay) enginePlay();
    } catch {
        // Ignore decode errors for unsupported/missing files
    } finally {
        if (seq === loadSeq) decoding.value = false;
    }
}

function togglePlay() {
    if (cuePreviewing) {
        cuePreviewing = false;
        return;
    }
    if ($1t.player.value.playing) $1t.player.value.pause();
    else $1t.player.value.play();
}

function onCueMouseDown(e: MouseEvent) {
    if (!hasTrack.value) return;
    if (e.shiftKey) {
        clearMainCue();
        return;
    }
    if ($1t.player.value.playing && !cuePreviewing) {
        $1t.player.value.pause();
        const target = cuePointSec.value ?? 0;
        engineSeek(target * 1000, false);
        return;
    }
    if (cuePointSec.value !== null && Math.abs(currentSec.value - cuePointSec.value) <= 0.05) {
        cuePreviewing = true;
        $1t.onLocalAudioPlay();
        startSourceAt(cuePointSec.value);
        return;
    }
    cuePointSec.value = getLivePositionSec();
    saveDeckMeta();
    scheduleSaveCuesToFile();
    drawAll();
}

function onCueMouseUp() {
    if (!cuePreviewing) return;
    cuePreviewing = false;
    stopSource();
    $1t.player.value.playing = false;
    const back = cuePointSec.value ?? 0;
    currentSec.value = back;
    $1t.player.value.position = Math.round(back * 1000);
    drawAll();
}

function clearMainCue() {
    if (!hasTrack.value || cuePointSec.value === null) return;
    cuePreviewing = false;
    cuePointSec.value = null;
    saveDeckMeta();
    scheduleSaveCuesToFile();
    drawAll();
}

function onHotCueClick(idx: number, e: MouseEvent) {
    if (!hasTrack.value) return;
    if (e.shiftKey) {
        clearHotCue(idx);
        return;
    }
    const existing = hotCues.value[idx];
    if (existing === null) {
        hotCues.value[idx] = getLivePositionSec();
        if (!hotCueColors.value[idx]) hotCueColors.value[idx] = HOT_CUE_COLORS[idx];
        saveDeckMeta();
        scheduleSaveCuesToFile();
        drawAll();
    } else {
        cuePreviewing = false;
        engineSeek(existing * 1000);
        if (!$1t.player.value.playing) enginePlay();
    }
}

function clearHotCue(idx: number) {
    hotCues.value[idx] = null;
    hotCueColors.value[idx] = null;
    hotCueNames.value[idx] = null;
    saveDeckMeta();
    scheduleSaveCuesToFile();
    drawAll();
}

function applyLoopToSource(restartPos?: number) {
    if (!$1t.player.value.playing) return;
    const pos = restartPos !== undefined ? restartPos : getLivePositionSec();
    startSourceAt(pos);
}

function toggleAutoLoop() {
    if (!hasTrack.value) return;
    if (loopActive.value) {
        const cur = getLivePositionSec();
        loopActive.value = false;
        applyLoopToSource(cur);
        drawAll();
        return;
    }
    const bpmVal = baseBpm.value > 0 ? baseBpm.value : 120;
    const barSec = (60 / bpmVal) * 4;
    const len = barSec * LOOP_BAR_STEPS[loopBarsIdx.value];
    const start = getLivePositionSec();
    loopStartSec.value = start;
    loopEndSec.value = Math.min(durationSec.value, start + len);
    loopActive.value = true;
    applyLoopToSource(start);
    drawAll();
}

function stepLoopBars(delta: number) {
    loopBarsIdx.value = Math.max(0, Math.min(LOOP_BAR_STEPS.length - 1, loopBarsIdx.value + delta));
    if (loopActive.value && loopStartSec.value !== null) {
        const bpmVal = baseBpm.value > 0 ? baseBpm.value : 120;
        const barSec = (60 / bpmVal) * 4;
        loopEndSec.value = Math.min(durationSec.value, loopStartSec.value + barSec * LOOP_BAR_STEPS[loopBarsIdx.value]);
        applyLoopToSource();
        drawAll();
    }
}

function setLoopIn() {
    if (!hasTrack.value) return;
    loopStartSec.value = getLivePositionSec();
    if (loopEndSec.value !== null && loopEndSec.value <= loopStartSec.value) {
        loopEndSec.value = null;
        loopActive.value = false;
        applyLoopToSource();
    } else if (loopActive.value) {
        applyLoopToSource(loopStartSec.value);
    }
    drawAll();
}

function setLoopOut() {
    if (!hasTrack.value) return;
    const out = getLivePositionSec();
    if (loopStartSec.value === null) loopStartSec.value = 0;
    if (out > loopStartSec.value + 0.05) {
        loopEndSec.value = out;
        loopActive.value = true;
        applyLoopToSource(loopStartSec.value);
    }
    drawAll();
}

function nudgeGrid(deltaSec: number) {
    gridOffsetSec.value = Math.max(0, gridOffsetSec.value + deltaSec);
    hasSavedGridOffset = true;
    beatGridDirty = true;
    saveDeckMeta();
    scheduleSaveCuesToFile();
    drawAll();
}

function setGridDownbeat() {
    gridOffsetSec.value = getLivePositionSec();
    hasSavedGridOffset = true;
    beatGridDirty = true;
    saveDeckMeta();
    scheduleSaveCuesToFile();
    drawAll();
}

function scaleBpm(mult: number) {
    const next = baseBpm.value * mult;
    if (next >= 40 && next <= 260) {
        customBpm.value = Math.round(next * 10) / 10;
        beatGridDirty = true;
        saveDeckMeta();
        scheduleSaveCuesToFile();
        drawAll();
    }
}

function tapBpm() {
    const now = performance.now();
    if (tapTimes.length > 0 && now - tapTimes[tapTimes.length - 1] > 2000) {
        tapTimes = [];
    }
    tapTimes.push(now);
    if (tapTimes.length > 6) tapTimes.shift();
    if (tapTimes.length >= 2) {
        let sum = 0;
        for (let i = 1; i < tapTimes.length; i++) sum += tapTimes[i] - tapTimes[i - 1];
        const avgMs = sum / (tapTimes.length - 1);
        const bpm = 60000 / avgMs;
        if (bpm >= 50 && bpm <= 220) {
            customBpm.value = Math.round(bpm * 10) / 10;
            beatGridDirty = true;
            saveDeckMeta();
            scheduleSaveCuesToFile();
            drawAll();
        }
    }
}

function setPitch(pct: number) {
    const clamped = Math.max(-pitchRange.value, Math.min(pitchRange.value, Math.round(pct * 10) / 10));
    pitchPct.value = clamped;
    if (streamMode.value) {
        if (mediaEl) mediaEl.playbackRate = 1 + clamped / 100;
        return;
    }
    if (sourceNode && audioCtx && $1t.player.value.playing) {
        const cur = getLivePositionSec();
        startOffsetSec = cur;
        startCtxTime = audioCtx.currentTime;
        const bufRate = (keepPitch.value && stretchedBuffer && stretchedForPath === loadedPath) ? stretchedRate : 1;
        sourceNode.playbackRate.setValueAtTime((1 + clamped / 100) / bufRate, audioCtx.currentTime);
    }
    if (keepPitch.value) {
        scheduleKeepPitchStretch();
    }
}

function onScrollWheel(e: WheelEvent) {
    const factor = e.deltaY > 0 ? 1.18 : 0.85;
    zoomSec.value = Math.max(3, Math.min(36, zoomSec.value * factor));
    drawAll();
}

let activeReverseBuffer: AudioBuffer | null = null;
let reverseBufferFor: AudioBuffer | null = null;
let scratchSrc: AudioBufferSourceNode | null = null;
let scratchNodeGain: GainNode | null = null;
let scratchDir: 1 | -1 | 0 = 0;
let scratchStartPos = 0;
let scratchStartCtx = 0;
let scratchRate = 1;
let scratchSmoothVel = 0;
let scratchLastMoveMs = 0;

function getReverseBuffer(buf: AudioBuffer): AudioBuffer | null {
    if (!audioCtx) return null;
    if (reverseBufferFor === buf && activeReverseBuffer) return activeReverseBuffer;
    const rev = audioCtx.createBuffer(buf.numberOfChannels, buf.length, buf.sampleRate);
    for (let ch = 0; ch < buf.numberOfChannels; ch++) {
        const src = buf.getChannelData(ch);
        const dst = rev.getChannelData(ch);
        const len = src.length;
        for (let i = 0; i < len; i++) {
            dst[i] = src[len - 1 - i];
        }
    }
    activeReverseBuffer = rev;
    reverseBufferFor = buf;
    return rev;
}

function stopScratchAudio(immediate = false) {
    const src = scratchSrc;
    const g = scratchNodeGain;
    scratchSrc = null;
    scratchNodeGain = null;
    scratchDir = 0;
    if (!src) return;
    if (immediate || !audioCtx || !g) {
        try { src.stop(); } catch {}
        try { src.disconnect(); } catch {}
        try { g?.disconnect(); } catch {}
        return;
    }
    const now = audioCtx.currentTime;
    try {
        g.gain.cancelScheduledValues(now);
        g.gain.setValueAtTime(g.gain.value, now);
        g.gain.linearRampToValueAtTime(0.0001, now + 0.01);
        src.stop(now + 0.012);
    } catch {
        try { src.stop(); } catch {}
    }
}

function updateScratchAudio() {
    if (!isScrubbing || !audioCtx || !gainNode || !activeBuffer) return;
    const now = audioCtx.currentTime;
    const idleMs = performance.now() - scratchLastMoveMs;
    if (idleMs > 28) {
        scratchSmoothVel *= 0.45;
        if (Math.abs(scratchSmoothVel) < 0.06) scratchSmoothVel = 0;
    }
    if (Math.abs(scratchSmoothVel) < 0.06) {
        if (scratchNodeGain && scratchSrc) {
            scratchNodeGain.gain.setTargetAtTime(0, now, 0.008);
        }
        return;
    }

    const dir: 1 | -1 = scratchSmoothVel > 0 ? 1 : -1;
    const rate = Math.min(4.0, Math.max(0.08, Math.abs(scratchSmoothVel)));
    const estPos = scratchDir === 1
        ? scratchStartPos + (now - scratchStartCtx) * scratchRate
        : scratchStartPos - (now - scratchStartCtx) * scratchRate;

    if (!scratchSrc || scratchDir !== dir || Math.abs(estPos - currentSec.value) > 0.06) {
        stopScratchAudio(false);
        const buf = dir === 1 ? activeBuffer : getReverseBuffer(activeBuffer);
        if (!buf) return;
        const offset = dir === 1
            ? Math.max(0, Math.min(durationSec.value - 0.02, currentSec.value))
            : Math.max(0, Math.min(durationSec.value - 0.02, durationSec.value - currentSec.value));

        const src = audioCtx.createBufferSource();
        const g = audioCtx.createGain();
        src.buffer = buf;
        src.playbackRate.setValueAtTime(rate, now);
        g.gain.setValueAtTime(0.001, now);
        g.gain.linearRampToValueAtTime(1.0, now + 0.008);
        src.connect(g);
        g.connect(gainNode);
        src.start(now, offset);

        scratchSrc = src;
        scratchNodeGain = g;
        scratchDir = dir;
        scratchStartPos = currentSec.value;
        scratchStartCtx = now;
        scratchRate = rate;
    } else if (scratchNodeGain) {
        scratchStartPos = estPos;
        scratchStartCtx = now;
        scratchRate = rate;
        scratchSrc.playbackRate.setTargetAtTime(rate, now, 0.012);
        scratchNodeGain.gain.setTargetAtTime(1.0, now, 0.008);
    }
}

function onScrollMouseDown(e: MouseEvent) {
    if (!hasTrack.value || !scrollCanvas.value) return;
    const rect = scrollCanvas.value.getBoundingClientRect();
    const startX = e.clientX;
    const wasPlaying = $1t.player.value.playing;
    const baseSec = getLivePositionSec();
    const secPerPx = zoomSec.value / Math.max(1, rect.width);
    isScrubbing = true;
    scratchSmoothVel = 0;
    scratchLastMoveMs = performance.now();
    let lastTarget = baseSec;
    let lastTime = performance.now();
    if (wasPlaying) {
        enginePause();
    }
    if (!streamMode.value) {
        ensureCtx().then(() => {
            if (activeBuffer) getReverseBuffer(activeBuffer);
        });
    }

    const onMove = (ev: MouseEvent) => {
        const dx = ev.clientX - startX;
        const target = Math.max(0, Math.min(durationSec.value, baseSec - dx * secPerPx));
        const now = performance.now();
        const dt = Math.max(0.006, (now - lastTime) / 1000);
        const instVel = (target - lastTarget) / dt;
        scratchSmoothVel = scratchSmoothVel * 0.45 + instVel * 0.55;
        scratchLastMoveMs = now;
        lastTarget = target;
        lastTime = now;
        currentSec.value = target;
        $1t.player.value.position = Math.round(target * 1000);
    };
    const onUp = (ev: MouseEvent) => {
        isScrubbing = false;
        scratchSmoothVel = 0;
        stopScratchAudio(false);
        const isClick = Math.abs(ev.clientX - startX) < 3;
        const target = isClick
            ? Math.max(0, Math.min(durationSec.value, baseSec + (ev.clientX - rect.left - rect.width * 0.5) * secPerPx))
            : currentSec.value;
        currentSec.value = target;
        $1t.player.value.position = Math.round(target * 1000);
        if (wasPlaying || (isClick && playbackOpt($1t.settings.value, 'playOnSeek'))) {
            startSourceAt(target);
        } else {
            drawAll();
        }
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

function onOverviewMouseDown(e: MouseEvent) {
    if (!hasTrack.value || !overviewCanvas.value) return;
    const rect = overviewCanvas.value.getBoundingClientRect();
    isScrubbing = true;
    const previewAt = (clientX: number) => {
        const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / Math.max(1, rect.width)));
        const target = ratio * durationSec.value;
        currentSec.value = target;
        $1t.player.value.position = Math.round(target * 1000);
    };
    previewAt(e.clientX);
    const onMove = (ev: MouseEvent) => previewAt(ev.clientX);
    const onUp = () => {
        isScrubbing = false;
        engineSeek(currentSec.value * 1000);
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

function drawScrollingWaveform() {
    const canvas = scrollCanvas.value;
    const wrap = scrollWrap.value;
    if (!canvas || !wrap) return;
    const w = wrap.clientWidth;
    const h = wrap.clientHeight;
    if (w <= 0 || h <= 0) return;
    const dpr = window.devicePixelRatio || 1;
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
        canvas.width = Math.floor(w * dpr);
        canvas.height = Math.floor(h * dpr);
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    ctx.fillStyle = '#121316';
    ctx.fillRect(0, 0, w, h);

    const centerSec = currentSec.value;
    const halfWin = zoomSec.value * 0.5;
    const viewStart = centerSec - halfWin;
    const viewEnd = centerSec + halfWin;
    const pxPerSec = w / zoomSec.value;
    const midY = h * 0.5;

    // Loop region highlight
    if (loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null) {
        const lx0 = (loopStartSec.value - viewStart) * pxPerSec;
        const lx1 = (loopEndSec.value - viewStart) * pxPerSec;
        ctx.fillStyle = 'rgba(0, 210, 191, 0.18)';
        ctx.fillRect(lx0, 0, lx1 - lx0, h);
    }

    // Center hairline
    ctx.strokeStyle = 'rgba(255,255,255,0.07)';
    ctx.beginPath();
    ctx.moveTo(0, midY);
    ctx.lineTo(w, midY);
    ctx.stroke();

    // RGB Waveform (peak-max per pixel column to prevent aliasing / moire when zoomed out)
    if (activeWave) {
        const { low, mid, high, bucketsPerSec } = activeWave;
        const n = low.length;
        for (let x = 0; x < w; x++) {
            const t0 = viewStart + x / pxPerSec;
            const t1 = viewStart + (x + 1) / pxPerSec;
            if (t1 < 0 || t0 >= durationSec.value) continue;
            const i0 = Math.max(0, Math.floor(t0 * bucketsPerSec));
            const i1 = Math.min(n - 1, Math.max(i0, Math.floor(t1 * bucketsPerSec)));
            let l = 0;
            let m = 0;
            let hi = 0;
            for (let i = i0; i <= i1; i++) {
                if (low[i] > l) l = low[i];
                if (mid[i] > m) m = mid[i];
                if (high[i] > hi) hi = high[i];
            }
            const amp = Math.min(1, Math.max(l, m, hi)) * (h * 0.44);
            if (amp < 0.5) continue;

            ctx.fillStyle = getWaveColor(l, m, hi);
            ctx.fillRect(x, midY - amp, 1, amp * 2);
        }
    }

    // Beatgrid
    const bpmVal = baseBpm.value;
    if (bpmVal > 0 && durationSec.value > 0) {
        const beatSec = 60 / bpmVal;
        const firstBeat = Math.floor((viewStart - gridOffsetSec.value) / beatSec);
        const lastBeat = Math.ceil((viewEnd - gridOffsetSec.value) / beatSec);
        ctx.font = 'bold 9px monospace';
        for (let b = firstBeat; b <= lastBeat; b++) {
            const bt = gridOffsetSec.value + b * beatSec;
            if (bt < 0 || bt > durationSec.value) continue;
            const x = (bt - viewStart) * pxPerSec;
            const isDownbeat = ((b % 4) + 4) % 4 === 0;
            ctx.strokeStyle = isDownbeat ? 'rgba(255,255,255,0.45)' : 'rgba(255,255,255,0.14)';
            ctx.beginPath();
            ctx.moveTo(x, 0);
            ctx.lineTo(x, h);
            ctx.stroke();
            if (isDownbeat && b >= 0) {
                const barNum = Math.floor(b / 4) + 1;
                ctx.fillStyle = 'rgba(255,255,255,0.65)';
                ctx.fillText(String(barNum), x + 3, 10);
            }
        }
    }

    // Hot Cue flags
    for (let i = 0; i < 8; i++) {
        const hc = hotCues.value[i];
        if (hc === null || hc < viewStart || hc > viewEnd) continue;
        const hx = (hc - viewStart) * pxPerSec;
        const col = hotCueColors.value[i] || HOT_CUE_COLORS[i];
        ctx.strokeStyle = col;
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.moveTo(hx, 0);
        ctx.lineTo(hx, h);
        ctx.stroke();
        ctx.fillStyle = col;
        ctx.fillRect(hx, 0, 14, 13);
        ctx.fillStyle = '#000';
        ctx.font = 'bold 9px monospace';
        ctx.fillText(String(i + 1), hx + 4, 10);
    }

    // Main CUE marker (bottom badge)
    if (cuePointSec.value !== null && cuePointSec.value >= viewStart && cuePointSec.value <= viewEnd) {
        const cx = (cuePointSec.value - viewStart) * pxPerSec;
        ctx.strokeStyle = '#f59e0b';
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        ctx.moveTo(cx, 0);
        ctx.lineTo(cx, h);
        ctx.stroke();
        ctx.fillStyle = '#f59e0b';
        ctx.fillRect(cx, h - 13, 24, 13);
        ctx.fillStyle = '#000';
        ctx.font = 'bold 9px monospace';
        ctx.fillText('CUE', cx + 3, h - 3);
    }

    // Center Playhead
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(w * 0.5, 0);
    ctx.lineTo(w * 0.5, h);
    ctx.stroke();
    ctx.lineWidth = 1;
}

function drawOverviewWaveform() {
    const canvas = overviewCanvas.value;
    const wrap = overviewWrap.value;
    if (!canvas || !wrap) return;
    const w = wrap.clientWidth;
    const h = wrap.clientHeight;
    if (w <= 0 || h <= 0) return;
    const dpr = window.devicePixelRatio || 1;
    if (canvas.width !== Math.floor(w * dpr) || canvas.height !== Math.floor(h * dpr)) {
        canvas.width = Math.floor(w * dpr);
        canvas.height = Math.floor(h * dpr);
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    ctx.fillStyle = '#0e0f12';
    ctx.fillRect(0, 0, w, h);

    if (activeWave && durationSec.value > 0) {
        const { low, mid, high } = activeWave;
        const n = low.length;
        for (let x = 0; x < w; x++) {
            const i0 = Math.max(0, Math.floor((x / w) * n));
            const i1 = Math.min(n - 1, Math.max(i0, Math.floor(((x + 1) / w) * n)));
            let l = 0;
            let m = 0;
            let hi = 0;
            for (let i = i0; i <= i1; i++) {
                if (low[i] > l) l = low[i];
                if (mid[i] > m) m = mid[i];
                if (high[i] > hi) hi = high[i];
            }
            const amp = Math.min(1, Math.max(l, m, hi)) * (h - 2);
            ctx.fillStyle = getWaveColor(l, m, hi);
            ctx.fillRect(x, h - amp, 1, amp);
        }

        // Loop region
        if (loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null) {
            const lx0 = (loopStartSec.value / durationSec.value) * w;
            const lx1 = (loopEndSec.value / durationSec.value) * w;
            ctx.fillStyle = 'rgba(0, 210, 191, 0.28)';
            ctx.fillRect(lx0, 0, lx1 - lx0, h);
        }

        // Hot cues
        for (let i = 0; i < 8; i++) {
            const hc = hotCues.value[i];
            if (hc === null) continue;
            const hx = (hc / durationSec.value) * w;
            ctx.fillStyle = hotCueColors.value[i] || HOT_CUE_COLORS[i];
            ctx.fillRect(hx - 1, 0, 2, h);
        }

        // Main CUE marker
        if (cuePointSec.value !== null) {
            const cx = (cuePointSec.value / durationSec.value) * w;
            ctx.fillStyle = '#f59e0b';
            ctx.fillRect(cx - 1, 0, 2, h);
        }

        // Playhead
        const px = (currentSec.value / durationSec.value) * w;
        ctx.fillStyle = '#ffffff';
        ctx.fillRect(px - 1, 0, 2, h);
    }
}

function drawAll() {
    drawScrollingWaveform();
    drawOverviewWaveform();
}

function startRenderLoop() {
    const loop = () => {
        if (isScrubbing) {
            updateScratchAudio();
        } else if ($1t.player.value.playing) {
            let pos = getLivePositionSec();
            if (streamMode.value && mediaEl && loopActive.value && loopStartSec.value !== null && loopEndSec.value !== null
                && loopEndSec.value > loopStartSec.value + 0.02 && pos >= loopEndSec.value) {
                try { mediaEl.currentTime = loopStartSec.value; } catch {}
                pos = loopStartSec.value;
            }
            currentSec.value = pos;
            $1t.player.value.position = Math.round(pos * 1000);
        }
        drawAll();
        rafId = requestAnimationFrame(loop);
    };
    rafId = requestAnimationFrame(loop);
}

onMounted(() => {
    $1t.quickTagUnfocus = () => {
        playButton.value?.$el?.focus();
        playButton.value?.$el?.blur();
    };
    useServerEvents('trackCues', (json) => {
        if (json.action === 'trackCuesLoaded') {
            if (!json.ok || json.path !== loadedPath || !json.data) return;
            if (!json.data.hasEmbedded) return;
            if (json.data.hasCueTags) {
                const nextCues: (number | null)[] = Array(8).fill(null);
                const nextColors: (string | null)[] = Array(8).fill(null);
                const nextNames: (string | null)[] = Array(8).fill(null);
                for (const hc of (json.data.hotCues || [])) {
                    if (typeof hc.index === 'number' && hc.index >= 0 && hc.index < 8 && typeof hc.positionMs === 'number') {
                        nextCues[hc.index] = hc.positionMs / 1000;
                        nextColors[hc.index] = typeof hc.color === 'string' && hc.color ? hc.color : HOT_CUE_COLORS[hc.index];
                        nextNames[hc.index] = typeof hc.name === 'string' && hc.name ? hc.name : null;
                    }
                }
                hotCues.value = nextCues;
                hotCueColors.value = nextColors;
                hotCueNames.value = nextNames;
                cuePointSec.value = typeof json.data.mainCueMs === 'number' ? json.data.mainCueMs / 1000 : null;
            }
            const bg = json.data.beatgrid?.terminal;
            if (bg && typeof bg.positionSec === 'number' && Number.isFinite(bg.positionSec)) {
                gridOffsetSec.value = Math.max(0, bg.positionSec);
                hasSavedGridOffset = true;
                if (typeof bg.bpm === 'number' && Number.isFinite(bg.bpm) && bg.bpm >= 40 && bg.bpm <= 260) {
                    customBpm.value = Math.round(bg.bpm * 100) / 100;
                }
            } else if (!customBpm.value && !activeQtTrack.value?.bpm && typeof json.data.autotags?.bpm === 'number' && json.data.autotags.bpm >= 40 && json.data.autotags.bpm <= 260) {
                customBpm.value = Math.round(json.data.autotags.bpm * 100) / 100;
            }
            saveDeckMeta();
            drawAll();
            return;
        }
        if (json.action === 'trackCuesSaved' && !json.ok) {
            Notify.create({
                message: `${t('player.cueSaveError')}: ${json.error || ''}`,
                color: 'warning',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
        }
    });
    $1t.player.value._djEngine = {
        loadTrack: engineLoadTrack,
        play: enginePlay,
        pause: enginePause,
        seek: engineSeek,
        setVolume: engineSetVolume,
        stop: engineStop,
    };
    if ($1t.player.value.path) {
        engineLoadTrack($1t.player.value.path);
    }
    startRenderLoop();
});

onDeactivated(() => {
    $1t.quickTagUnfocus = () => {};
});

onUnmounted(() => {
    flushPendingCueSave();
    if (rafId) cancelAnimationFrame(rafId);
    stopScratchAudio(true);
    stopSource();
    releaseMedia();
    mediaEl = null;
    if ($1t.player.value._djEngine) {
        $1t.player.value._djEngine = undefined;
    }
});
</script>

<style scoped>
.dj-stream-badge {
    position: absolute;
    top: 3px;
    right: 6px;
    font-size: var(--fs-2xs);
    font-weight: 700;
    letter-spacing: 0.5px;
    color: #00d2bf;
    border: 1px solid rgba(0, 210, 191, 0.45);
    border-radius: var(--radius-sm);
    padding: 0 4px;
    background: rgba(0, 0, 0, 0.45);
    cursor: default;
}
.dj-deck {
    background: #141518;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    user-select: none;
}
.dj-pad {
    width: 24px;
    height: 24px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: var(--radius-sm);
    font-size: var(--fs-xs);
    font-weight: 700;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: transform 0.06s ease, filter 0.1s ease;
}
.dj-pad:hover:not(:disabled) {
    filter: brightness(1.15);
}
.dj-pad:active:not(:disabled) {
    transform: scale(0.94);
}
.dj-pad:disabled {
    opacity: 0.35;
    cursor: default;
}
.dj-info-block {
    position: relative;
    min-width: 280px;
    flex-shrink: 0;
    padding-right: 12px;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
}
.dj-time-display {
    gap: var(--space-2);
    font-size: var(--fs-lg);
    line-height: 1.1;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    flex-shrink: 0;
}
.dj-time-display.dj-time-hours {
    font-size: var(--fs-md);
}
.dj-time-elapsed {
    display: inline-block;
    width: 7ch;
    text-align: left;
    flex-shrink: 0;
}
.dj-time-remaining {
    display: inline-block;
    width: 8ch;
    text-align: left;
    flex-shrink: 0;
}
.dj-time-display.dj-time-hours .dj-time-elapsed {
    width: 10ch;
}
.dj-time-display.dj-time-hours .dj-time-remaining {
    width: 11ch;
}
.dj-info-resizer {
    position: absolute;
    top: 2px;
    bottom: 2px;
    right: -3px;
    width: 6px;
    cursor: col-resize;
    z-index: 4;
}
.dj-info-resizer:hover {
    border-right: 2px solid var(--q-primary);
}
.dj-pill-group {
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-sm);
    padding: 1px 3px;
}
.dj-wave-wrap {
    position: relative;
    height: 70px;
    width: 100%;
    border-radius: var(--radius-sm);
    overflow: hidden;
    border: 1px solid rgba(255, 255, 255, 0.08);
    cursor: ew-resize;
}
.dj-overview-wrap {
    position: relative;
    height: 22px;
    width: 100%;
    border-radius: var(--radius-sm);
    overflow: hidden;
    border: 1px solid rgba(255, 255, 255, 0.06);
    cursor: pointer;
}
.dj-wave-canvas {
    width: 100%;
    height: 100%;
    display: block;
}
.dj-wave-loading {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(18, 19, 22, 0.65);
    pointer-events: none;
}
.dj-color-dot {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    display: inline-block;
    border: 1px solid rgba(255, 255, 255, 0.25);
}
.dj-key-badge {
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: var(--radius-sm);
    padding: 0 5px;
    font-size: var(--fs-2xs);
    font-weight: 700;
    line-height: 16px;
    cursor: pointer;
    flex-shrink: 0;
}
.dj-key-badge:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.12);
}
.dj-key-badge:disabled {
    opacity: 0.35;
    cursor: default;
}
.dj-camelot-svg {
    display: block;
    user-select: none;
}
.dj-wheel-wedge {
    cursor: pointer;
    transition: fill-opacity 0.12s ease;
}
.dj-wheel-wedge:hover {
    fill-opacity: 0.88;
}
.dj-wheel-text {
    fill: #ffffff;
    font-size: var(--fs-2xs);
    font-weight: 700;
    font-family: var(--font-mono);
    text-anchor: middle;
    pointer-events: none;
}
.dj-wheel-sub {
    fill: rgba(255, 255, 255, 0.82);
    font-size: 7.5px;
    font-family: var(--font-mono);
    text-anchor: middle;
    pointer-events: none;
}
</style>
