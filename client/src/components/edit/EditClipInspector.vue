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
                    <div class='row q-gutter-xs items-center' style='max-width: 170px;'>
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
                class='text-caption text-weight-medium text-white ellipsis cursor-pointer'
                style='width: 120px;'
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
            <q-input v-model.number='clipModel.timelineStart' type='number' step='0.1' min='0' dense filled :label='t("edit.pos")' :disable='!selectedClip' style='width: 78px;' @update:model-value='draw' />
            <q-input v-model.number='clipModel.trimStart' type='number' step='0.05' min='0' dense filled :label='t("edit.in")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
            <q-input v-model.number='clipModel.trimEnd' type='number' step='0.05' min='0.05' dense filled :label='t("edit.out")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
            <q-input v-model.number='clipModel.fadeIn' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeIn")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
            <q-input v-model.number='clipModel.fadeOut' type='number' step='0.1' min='0' dense filled :label='t("edit.fadeOut")' :disable='!selectedClip' style='width: 78px;' @update:model-value='clampSelectedClip(); draw()' />
        </div>

        <!-- Gain Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='padding: var(--space-1) var(--space-3);'>
            <div class='column no-wrap' style='width: 96px;'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>{{ t('edit.gain') }}</span>
                    <span class='monospace text-grey-2'>{{ clipModel.gainDb >= 0 ? '+' : '' }}{{ clipModel.gainDb.toFixed(1) }}dB</span>
                </div>
                <q-slider v-model='clipModel.gainDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @update:model-value='draw' @dblclick.stop='if (selectedClip) { clipModel.gainDb = 0; draw(); }' />
            </div>
        </div>

        <!-- Tempo / BPM & Keep Pitch Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-2); padding: var(--space-1) var(--space-3);'>
            <q-input
                v-model.number='clipModel.clipBpm'
                type='number'
                step='0.5'
                min='30'
                max='300'
                dense
                filled
                :label='t("edit.clipBpm")'
                :disable='!selectedClip'
                style='width: 78px;'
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
            <div class='column items-center cursor-pointer' style='width: 72px;' :title='t("edit.clickToChangeKey")'>
                <div class='text-grey-6 text-uppercase' style='font-size: var(--fs-2xs); line-height: 10px;'>{{ fieldLabel('key') }}</div>
                <div class='text-caption text-bold monospace ellipsis' style='line-height: 16px; max-width: 72px; white-space: nowrap;' :style='clipCurrentCamelot(clipModel) ? keyColor(clipCurrentCamelot(clipModel)) : { color: "#ffffff" }'>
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
            <span class='text-caption monospace text-grey-4' style='width: 34px; text-align: center; font-variant-numeric: tabular-nums;'>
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
            <q-input
                :model-value='clipModel.loudnessLufs ?? -14'
                type='number'
                step='0.5'
                min='-30'
                max='-5'
                dense
                filled
                suffix='LUFS'
                :disable='!selectedClip'
                style='width: 112px;'
                @update:model-value='v => { clipModel.loudnessLufs = Number(v); onFxUpdate("loudnessLufs"); }'
            />
            <div class='row items-center no-wrap cursor-pointer' style='gap: var(--space-2);' @click='if (selectedClip) { clipModel.comp = !clipModel.comp; onFxUpdate("comp"); }'>
                <q-icon :name='clipModel.comp ? "mdi-checkbox-marked" : "mdi-checkbox-blank-outline"' size='16px' :color='clipModel.comp ? "primary" : "grey-5"' />
                <span class='text-caption text-grey-3' style='font-size: var(--fs-xs);'>Comp</span>
            </div>
        </div>

        <!-- Filter Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
            <div class='edit-fx-knob'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>HPF</span>
                    <span class='monospace text-grey-2'>{{ clipModel.hpfHz <= 25 ? t('common.off') : `${Math.round(clipModel.hpfHz)}Hz` }}</span>
                </div>
                <q-slider v-model='clipModel.hpfHz' :min='20' :max='1500' :step='10' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("hpfHz")' @dblclick.stop='resetClipFxField("hpfHz", 20)' />
            </div>

            <div class='edit-fx-knob'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>LPF</span>
                    <span class='monospace text-grey-2'>{{ clipModel.lpfHz >= 19500 ? t('common.off') : `${(clipModel.lpfHz / 1000).toFixed(1)}k` }}</span>
                </div>
                <q-slider v-model='clipModel.lpfHz' :min='400' :max='20000' :step='100' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("lpfHz")' @dblclick.stop='resetClipFxField("lpfHz", 20000)' />
            </div>
        </div>

        <!-- 3-Band EQ Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
            <div class='edit-fx-knob-sm'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>Low</span>
                    <span class='monospace text-grey-2'>{{ clipModel.eqLowDb >= 0 ? '+' : '' }}{{ clipModel.eqLowDb.toFixed(0) }}dB</span>
                </div>
                <q-slider v-model='clipModel.eqLowDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqLowDb")' @dblclick.stop='resetClipFxField("eqLowDb", 0)' />
            </div>

            <div class='edit-fx-knob-sm'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>Mid</span>
                    <span class='monospace text-grey-2'>{{ clipModel.eqMidDb >= 0 ? '+' : '' }}{{ clipModel.eqMidDb.toFixed(0) }}dB</span>
                </div>
                <q-slider v-model='clipModel.eqMidDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqMidDb")' @dblclick.stop='resetClipFxField("eqMidDb", 0)' />
            </div>

            <div class='edit-fx-knob-sm'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>High</span>
                    <span class='monospace text-grey-2'>{{ clipModel.eqHighDb >= 0 ? '+' : '' }}{{ clipModel.eqHighDb.toFixed(0) }}dB</span>
                </div>
                <q-slider v-model='clipModel.eqHighDb' :min='-12' :max='12' :step='0.5' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("eqHighDb")' @dblclick.stop='resetClipFxField("eqHighDb", 0)' />
            </div>
        </div>

        <!-- Delay & Reverb Pill -->
        <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-4); padding: var(--space-1) var(--space-4);'>
            <div class='edit-fx-knob-sm'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>Delay</span>
                    <span class='monospace text-grey-2'>{{ Math.round(clipModel.delayMix * 100) }}%</span>
                </div>
                <q-slider v-model='clipModel.delayMix' :min='0' :max='0.8' :step='0.05' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("delayMix")' @dblclick.stop='resetClipFxField("delayMix", 0)' />
            </div>

            <div class='edit-fx-knob-sm'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>{{ t('edit.fxTime') }}</span>
                    <span class='monospace text-grey-2'>{{ Math.round(clipModel.delayMs) }}ms</span>
                </div>
                <q-slider v-model='clipModel.delayMs' :min='80' :max='750' :step='10' dense color='grey-4' :disable='!selectedClip || clipModel.delayMix <= 0.02' @change='onFxUpdate("delayMs")' @dblclick.stop='resetClipFxField("delayMs", 250)' />
            </div>

            <div class='edit-fx-knob-sm'>
                <div class='row justify-between text-grey-5' style='font-size: var(--fs-2xs); line-height: 11px;'>
                    <span>Reverb</span>
                    <span class='monospace text-grey-2'>{{ Math.round(clipModel.reverbMix * 100) }}%</span>
                </div>
                <q-slider v-model='clipModel.reverbMix' :min='0' :max='0.75' :step='0.05' dense color='grey-4' :disable='!selectedClip' @change='onFxUpdate("reverbMix")' @dblclick.stop='resetClipFxField("reverbMix", 0)' />
            </div>

            <q-btn dense flat round size='xs' color='grey-4' icon='mdi-restore' :disable='!selectedClip' @click='selectedClip && resetSelectedClipsFx()'>
                <q-tooltip>{{ t('common.reset') }}</q-tooltip>
            </q-btn>
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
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
