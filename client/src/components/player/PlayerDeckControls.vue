<template>
<!-- Hot cue pads, loop, tempo / beat grid and key controls (above the waveforms) -->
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
        <div class='column items-end no-wrap monospace pdc-time'>
            <span class='text-weight-bold text-grey-2' style='font-size: var(--fs-sm);'>
                {{ effectiveBpm > 0 ? effectiveBpm.toFixed(1) : '--.-' }}
            </span>
            <span class='text-grey-5' style='font-size: var(--fs-2xs);'>BPM</span>
        </div>

        <div class='column no-wrap pdc-bpm'>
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
        <div class='column items-center cursor-pointer pdc-key' :title='t("player.changeKey")'>
            <div class='text-grey-6 text-uppercase' style='font-size: var(--fs-2xs); line-height: 10px;'>{{ fieldLabel('key') }}</div>
            <div class='text-caption text-bold monospace ellipsis pdc-key-text' :style='displayedKey ? keyColor(displayedKey) : { color: "#e5e7eb" }'>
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
        <span class='text-caption monospace text-grey-4 pdc-semi'>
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
</template>

<script lang='ts' setup>
import { fieldLabel } from '../../scripts/i18n';
import { keyColor } from '../../scripts/quicktag';
import { fmtTime, HOT_CUE_COLORS } from '../../logic/playerDeck';
import CamelotWheelMenu from '../CamelotWheelMenu.vue';
import { usePlayerDeck } from './context';

const {
    t, hasTrack, hotCues, hotCueColors, hotCueNames, loopActive, loopBarsLabel, effectiveBpm, baseBpm,
    pitchRange, pitchPct, keepPitch, customBpm, customKey, pitchSemitones, displayedKey, displayedKeyLabel,
    streamMode, onHotCueClick, clearHotCue, stepLoopBars, toggleAutoLoop, setLoopIn, setLoopOut, setPitch,
    toggleKeepPitch, nudgeGrid, setGridDownbeat, scaleBpm, tapBpm, resetBpmAndPitch, selectCamelotKey,
    resetKey, shiftKeySemitones,
} = usePlayerDeck();
</script>

<style scoped src='./PlayerDeckControls.css'></style>

<style scoped>
/* The time readout: "00:00" over its total */
.pdc-time { min-width: 50px; line-height: 1.1; }
/* The BPM column: value and its nudge buttons */
.pdc-bpm { width: 88px; }
/* The key readout: wide enough for "12A" and its arrows */
.pdc-key { width: 92px; }
.pdc-key-text { line-height: 15px; max-width: 92px; white-space: nowrap; }
/* The semitone count between its buttons: "+12" in tabular digits */
.pdc-semi { width: 30px; text-align: center; font-size: var(--fs-xs); font-variant-numeric: tabular-nums; }
</style>
