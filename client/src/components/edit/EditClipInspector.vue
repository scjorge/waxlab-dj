<!-- Selected clip inspector (identity, timing, gain, tempo, key) and its effects rack (Edit screen) -->
<template>
<!-- Bottom Pro-DJ Style Clip Inspector & Clip FX Rack (Fixed Height) -->
<div class='edit-inspector column no-wrap'>
    <div class='edit-clip-row row items-center no-wrap' :style='{ visibility: selectedClip && selectedClipIds.length <= 1 ? "visible" : "hidden" }'>
        <!-- Identity Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-3); padding: var(--space-2) var(--space-3);'>
            <div class='edit-panel-label text-grey-4' style='margin-right: var(--space-1);'>CLIP</div>
            <q-btn
                dense
                flat
                round
                size='xs'
                :disable='!selectedClip'
                @click.stop
            >
                <div class='edit-clip-color-dot' :style='{ background: selectedClip ? (selectedClip.color || tracks.find(t => t.id === selectedClip!.trackId)?.color || "#ff9d00") : "#666" }'></div>
                <q-menu class='bg-darker q-pa-xs' style='border: 1px solid rgba(255,255,255,0.12);'>
                    <div class='row wl-gap-xs items-center eci-name'>
                        <div
                            v-for='col in CLIP_COLORS'
                            :key='col'
                            class='edit-color-swatch cursor-pointer'
                            :style='{ background: col, outline: selectedClip?.color === col ? "2px solid #fff" : "none" }'
                            v-close-popup
                            @click='setSelectedClipColor(col)'
                        />
                        <q-btn
                            dense
                            flat
                            round
                            size='xs'
                            icon='mdi-restore'
                            color='grey-4'
                            v-close-popup
                            @click='setSelectedClipColor(undefined)'
                        >
                            <q-tooltip>{{ t('edit.trackColor') }}</q-tooltip>
                        </q-btn>
                    </div>
                </q-menu>
            </q-btn>
            <span
                class='text-caption text-weight-medium text-white ellipsis cursor-pointer wl-field-xs'
                @dblclick.stop='selectedClip && renameClip(selectedClip)'
            >
                {{ clipModel.name }}
                <q-tooltip v-if='selectedClip'>{{ clipModel.name }} — {{ t('edit.renameClip') }}</q-tooltip>
            </span>
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-pencil-outline'
                color='grey-5'
                :disable='!selectedClip'
                @click.stop='selectedClip && renameClip(selectedClip)'
            >
                <q-tooltip>{{ t('edit.renameClip') }}</q-tooltip>
            </q-btn>
        </div>

        <!-- Timing & Trim Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
            <q-input class='eci-num' v-model.number='clipModel.timelineStart' type='number' step='0.1' min='0' dense filled :label='t("edit.pos")' :disable='!selectedClip' @update:model-value='draw' />
            <q-input class='eci-num' v-model.number='clipModel.trimStart' type='number' step='0.05' min='0' dense filled :label='t("edit.in")' :disable='!selectedClip' @update:model-value='clampSelectedClip(); draw()' />
            <q-input class='eci-num' v-model.number='clipModel.trimEnd' type='number' step='0.05' min='0.05' dense filled :label='t("edit.out")' :disable='!selectedClip' @update:model-value='clampSelectedClip(); draw()' />
            <q-input class='eci-num' v-model.number='clipModel.fadeIn' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeIn")' :disable='!selectedClip' @update:model-value='clampSelectedClip(); draw()' />
            <q-input class='eci-num' v-model.number='clipModel.fadeOut' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeOut")' :disable='!selectedClip' @update:model-value='clampSelectedClip(); draw()' />
        </div>

        <!-- Gain Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='padding: var(--space-1) var(--space-3);'>
            <div class='column no-wrap eci-bpm'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>{{ t('edit.gain') }}</span>
                    <span class='monospace text-grey-2'>{{ clipModel.gainDb >= 0 ? '+' : '' }}{{ clipModel.gainDb.toFixed(1) }}dB</span>
                </div>
                <q-slider v-model='clipModel.gainDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @update:model-value='draw' @dblclick.stop='if (selectedClip) { clipModel.gainDb = 0; draw(); }' />
            </div>
        </div>

        <!-- Tempo / BPM & Keep Pitch Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
            <q-input class='eci-num'
                v-model.number='clipModel.clipBpm'
                type='number'
                step='0.5'
                min='30'
                max='300'
                dense
                filled
                :label='t("edit.clipBpm")'
                :disable='!selectedClip'
                @update:model-value='onClipBpmChange'
            />
            <q-btn
                dense
                flat
                round
                size='xs'
                :icon='clipModel.preservePitch ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"'
                :color='clipModel.preservePitch ? "primary" : "grey-5"'
                :disable='!selectedClip'
                @click='if (selectedClip) { clipModel.preservePitch = !clipModel.preservePitch; restartIfPlaying(); }'
            >
                <q-tooltip>{{ t('edit.keepPitch') }} — {{ t('edit.keepPitchTip') }}</q-tooltip>
            </q-btn>
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-restore'
                color='grey-4'
                :disable='!selectedClip || Math.abs(clipModel.clipBpm - clipModel.origBpm) < 0.05'
                @click='selectedClip && resetClipBpm(selectedClip)'
            >
                <q-tooltip>{{ t('edit.resetBpmTip', { bpm: clipModel.origBpm }) }}</q-tooltip>
            </q-btn>
        </div>

        <!-- Key Transpose & Camelot Wheel Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1); padding: var(--space-1) var(--space-3);'>
            <div class='column items-center cursor-pointer eci-key' :title='t("edit.clickToChangeKey")'>
                <div class='text-grey-6 text-uppercase' style='font-size: var(--fs-2xs); line-height: 10px;'>{{ fieldLabel('key') }}</div>
                <div class='text-caption text-bold monospace ellipsis eci-key-text' :style='clipCurrentCamelot(clipModel) ? keyColor(clipCurrentCamelot(clipModel)) : { color: "#ffffff" }'>
                    {{ transposedKeyLabel(clipModel) }}
                </div>
                <CamelotWheelMenu
                    v-if='selectedClip'
                    :current-key='clipCurrentCamelot(clipModel)'
                    :can-reset='(clipModel.pitchSemitones || 0) !== 0'
                    @select='k => selectedClip && selectClipCamelotKey(selectedClip, k)'
                    @reset='selectedClip && resetClipPitch(selectedClip)'
                />
            </div>
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-minus'
                color='grey-4'
                :disable='!selectedClip || (clipModel.pitchSemitones || 0) <= -12'
                @click='selectedClip && shiftClipPitch(selectedClip, -1)'
            />
            <span class='text-caption monospace text-grey-4 eci-semi'>
                {{ (clipModel.pitchSemitones || 0) > 0 ? `+${clipModel.pitchSemitones}` : (clipModel.pitchSemitones || 0) }}st
            </span>
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-plus'
                color='grey-4'
                :disable='!selectedClip || (clipModel.pitchSemitones || 0) >= 12'
                @click='selectedClip && shiftClipPitch(selectedClip, 1)'
            />
            <q-btn
                dense
                flat
                round
                size='xs'
                icon='mdi-restore'
                color='grey-4'
                :disable='!selectedClip || (clipModel.pitchSemitones || 0) === 0'
                @click='selectedClip && resetClipPitch(selectedClip)'
            />
        </div>
    </div>

    <!-- Always-visible Per-Clip Effects Rack (Pro-DJ Pill Layout) -->
    <div class='edit-fx-rack row items-center no-wrap' :style='{ visibility: selectedClip ? "visible" : "hidden" }'>
        <!-- Dynamics Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-3); padding: var(--space-2) var(--space-3);'>
            <div class='edit-panel-label text-grey-4' style='margin-right: 0;'>FX</div>
            <div class='row items-center no-wrap cursor-pointer' style='gap: var(--space-2);' @click='if (selectedClip) { clipModel.normalize = !clipModel.normalize; onFxUpdate("normalize"); }'>
                <q-icon :name='clipModel.normalize ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"' size='16px' :color='clipModel.normalize ? "primary" : "grey-5"' />
                <span class='text-caption text-grey-3' style='font-size: var(--fs-xs);'>Loudness</span>
            </div>
            <q-input class='eci-gain'
                :model-value='clipModel.loudnessLufs ?? -14'
                type='number'
                step='0.5'
                min='-30'
                max='-5'
                dense
                filled
                suffix='LUFS'
                :disable='!selectedClip'
                @update:model-value='v => { clipModel.loudnessLufs = Number(v); onFxUpdate("loudnessLufs"); }'
            />
            <div class='row items-center no-wrap cursor-pointer' style='gap: var(--space-2);' @click='if (selectedClip) { clipModel.comp = !clipModel.comp; onFxUpdate("comp"); }'>
                <q-icon :name='clipModel.comp ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"' size='16px' :color='clipModel.comp ? "primary" : "grey-5"' />
                <span class='text-caption text-grey-3' style='font-size: var(--fs-xs);'>Comp</span>
            </div>
        </div>

        <!-- Filter Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
            <EditFxKnob
                v-model='clipModel.hpfHz'
                label='HPF'
                :shown="clipModel.hpfHz <= 25 ? t('common.off') : `${Math.round(clipModel.hpfHz)}Hz`"
                :min='20' :max='1500' :step='10'
                :disable='!selectedClip'
                @change='onFxUpdate("hpfHz")'
                @reset='resetClipFxField("hpfHz", 20)'
            />

            <EditFxKnob
                v-model='clipModel.lpfHz'
                label='LPF'
                :shown="clipModel.lpfHz >= 19500 ? t('common.off') : `${(clipModel.lpfHz / 1000).toFixed(1)}k`"
                :min='400' :max='20000' :step='100'
                :disable='!selectedClip'
                @change='onFxUpdate("lpfHz")'
                @reset='resetClipFxField("lpfHz", 20000)'
            />
        </div>

        <!-- 3-Band EQ Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
            <EditFxKnob
                v-model='clipModel.eqLowDb' small
                label='Low'
                :shown="`${clipModel.eqLowDb >= 0 ? '+' : ''}${clipModel.eqLowDb.toFixed(0)}dB`"
                :min='-12' :max='12' :step='0.5'
                :disable='!selectedClip'
                @change='onFxUpdate("eqLowDb")'
                @reset='resetClipFxField("eqLowDb", 0)'
            />

            <EditFxKnob
                v-model='clipModel.eqMidDb' small
                label='Mid'
                :shown="`${clipModel.eqMidDb >= 0 ? '+' : ''}${clipModel.eqMidDb.toFixed(0)}dB`"
                :min='-12' :max='12' :step='0.5'
                :disable='!selectedClip'
                @change='onFxUpdate("eqMidDb")'
                @reset='resetClipFxField("eqMidDb", 0)'
            />

            <EditFxKnob
                v-model='clipModel.eqHighDb' small
                label='High'
                :shown="`${clipModel.eqHighDb >= 0 ? '+' : ''}${clipModel.eqHighDb.toFixed(0)}dB`"
                :min='-12' :max='12' :step='0.5'
                :disable='!selectedClip'
                @change='onFxUpdate("eqHighDb")'
                @reset='resetClipFxField("eqHighDb", 0)'
            />
        </div>

        <!-- Delay & Reverb Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
            <EditFxKnob
                v-model='clipModel.delayMix' small
                label='Delay'
                :shown="`${Math.round(clipModel.delayMix * 100)}%`"
                :min='0' :max='0.8' :step='0.05'
                :disable='!selectedClip'
                @change='onFxUpdate("delayMix")'
                @reset='resetClipFxField("delayMix", 0)'
            />

            <EditFxKnob
                v-model='clipModel.delayMs' small
                :label="t('edit.fxTime')"
                :shown="`${Math.round(clipModel.delayMs)}ms`"
                :min='80' :max='750' :step='10'
                :disable='!selectedClip || clipModel.delayMix <= 0.02'
                @change='onFxUpdate("delayMs")'
                @reset='resetClipFxField("delayMs", 250)'
            />

            <EditFxKnob
                v-model='clipModel.reverbMix' small
                label='Reverb'
                :shown="`${Math.round(clipModel.reverbMix * 100)}%`"
                :min='0' :max='0.75' :step='0.05'
                :disable='!selectedClip'
                @change='onFxUpdate("reverbMix")'
                @reset='resetClipFxField("reverbMix", 0)'
            />

            <q-btn dense flat round size='xs' color='grey-4' icon='mdi-restore' :disable='!selectedClip' @click='selectedClip && resetSelectedClipsFx()'>
                <q-tooltip>{{ t('common.reset') }}</q-tooltip>
            </q-btn>
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
import EditFxKnob from './EditFxKnob.vue';
import CamelotWheelMenu from '../CamelotWheelMenu.vue';
import { fieldLabel } from '../../scripts/i18n';
import { keyColor } from '../../scripts/quicktag';
import { CLIP_COLORS } from '../../logic/editModel';
import { useEditor } from './context';

const {
    t, tracks, selectedClipIds, selectedClip, clipModel, restartIfPlaying,
    transposedKeyLabel, clipCurrentCamelot, selectClipCamelotKey, shiftClipPitch, resetClipPitch,
    clampSelectedClip, renameClip, setSelectedClipColor, resetClipFxField, onFxUpdate,
    resetSelectedClipsFx, onClipBpmChange, resetClipBpm, draw,
} = useEditor();
</script>

<style scoped src='../../views/Edit.css'></style>

<style scoped>
/* The clip name row: cut so the inspector keeps its width */
.eci-name { max-width: 170px; }
/* The BPM column: value and its nudge buttons */
.eci-bpm { width: 96px; }
/* The clip's number fields (position, in, out, fades): room for "000.00" */
.eci-num { width: 78px; }
/* The key readout: wide enough for "12A" and its arrows */
.eci-key { width: 72px; }
.eci-key-text { line-height: 16px; max-width: 72px; white-space: nowrap; }
/* The semitone count between its buttons: "+12" in tabular digits */
.eci-semi { width: 34px; text-align: center; font-variant-numeric: tabular-nums; }
/* The gain field: "-24.0 dB" */
.eci-gain { width: 112px; }
</style>
