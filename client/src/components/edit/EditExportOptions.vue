<!-- Export options of the Edit screen (spec docs/specs/edit-export-options.md): format and its
     encoding, sample rate, channels, dither, normalization and tags. Shared by every export. -->
<template>
<div class='exp-stack'>
    <div class='exp-grid'>
        <q-select
            :model-value='o.format'
            dense filled emit-value map-options
            :label='t("edit.outputFormat")'
            :options='EXPORT_FORMATS'
            data-test='export-format'
            @update:model-value='(f: ExportFormat) => (model = withFormat(o, f))'
        />
        <q-select
            v-if='depths.length'
            :model-value='o.bitDepth'
            dense filled emit-value map-options
            :label='t("edit.exp.bitDepth")'
            :options='depths.map(d => ({ value: d, label: d === "f32" ? t("edit.exp.float") : `${d}-bit` }))'
            @update:model-value='(d: string) => set({ bitDepth: d, dither: canDither({ format: o.format, bitDepth: d }) })'
        />
        <q-select
            v-else-if='bitrates && !vbr'
            :model-value='o.bitrateKbps'
            dense filled emit-value map-options
            :label='t("edit.exp.bitrate")'
            :options='bitrates.map(b => ({ value: b, label: `${b} kbps` }))'
            @update:model-value='(b: number) => set({ bitrateKbps: b })'
        />
    </div>

    <q-toggle
        v-if='o.format === "mp3"'
        :model-value='vbr'
        dense color='primary'
        :label='t("edit.exp.vbr")'
        @update:model-value='(on: boolean) => set({ vbrQuality: on ? 0 : null, bitrateKbps: on ? null : 320 })'
    />
    <div v-for='s in sliders' :key='s.label' class='exp-slider'>
        <div class='text-caption text-grey-5'>{{ s.label }}</div>
        <q-slider
            :model-value='s.value'
            :min='s.min' :max='s.max' :step='1'
            markers label color='primary' dense
            @update:model-value='(v: number | null) => s.set(v ?? s.min)'
        />
        <div class='monospace text-caption exp-value'>{{ s.value }}</div>
    </div>

    <div class='exp-grid exp-align-top'>
        <q-select
            :model-value='o.sampleRate'
            dense filled emit-value map-options
            :label='t("edit.exp.sampleRate")'
            :options='rateOptions'
            :hint='rateHint'
            @update:model-value='(r: number | null) => set({ sampleRate: r })'
        />
        <q-btn-toggle
            class='exp-toggle'
            :model-value='o.mono'
            no-caps unelevated dense
            toggle-color='primary' toggle-text-color='black' color='grey-9'
            :options='[{ value: false, label: t("edit.exp.stereo") }, { value: true, label: t("edit.exp.mono") }]'
            @update:model-value='(m: boolean) => set({ mono: m })'
        />
    </div>
    <q-toggle
        v-if='canDither(o)'
        :model-value='o.dither'
        dense color='primary'
        :label='t("edit.exp.dither")'
        @update:model-value='(d: boolean) => set({ dither: d })'
    />

    <div class='text-caption text-grey-5 exp-section'>{{ t('edit.exp.normalize') }}</div>
    <q-btn-toggle
        class='exp-toggle'
        :model-value='o.normalize.mode'
        no-caps unelevated dense
        toggle-color='primary' toggle-text-color='black' color='grey-9'
        :options='normalizeModes'
        data-test='export-normalize'
        @update:model-value='setMode'
    />
    <template v-if='o.normalize.mode === "loudness"'>
        <div class='exp-chips'>
            <q-chip
                v-for='p in LOUDNESS_PRESETS'
                :key='p.key'
                clickable dense square
                :color='o.normalize.lufs === p.lufs ? "primary" : "grey-9"'
                :text-color='o.normalize.lufs === p.lufs ? "black" : "white"'
                :label='`${t("edit.exp." + p.key)} ${p.lufs}`'
                @click='set({ normalize: { ...o.normalize, lufs: p.lufs } })'
            />
        </div>
        <div class='exp-grid'>
            <q-input
                :model-value='o.normalize.lufs'
                type='number' dense filled suffix='LUFS' :min='-40' :max='0' :step='0.5'
                :label='t("edit.exp.target")'
                @update:model-value='(v: string | number | null) => set({ normalize: { ...loud, lufs: num(v, -40, 0, -14) } })'
            />
            <q-input
                :model-value='o.normalize.ceiling'
                type='number' dense filled suffix='dBTP' :min='-2' :max='0' :step='0.1'
                :label='t("edit.exp.ceiling")'
                @update:model-value='(v: string | number | null) => set({ normalize: { ...loud, ceiling: num(v, -2, 0, -1) } })'
            />
        </div>
    </template>
    <q-input
        v-if='o.normalize.mode === "peak"'
        :model-value='o.normalize.db'
        type='number' dense filled suffix='dBFS' :min='-20' :max='0' :step='0.1'
        :label='t("edit.exp.peakLevel")'
        @update:model-value='(v: string | number | null) => set({ normalize: { mode: "peak", db: num(v, -20, 0, -1) } })'
    />

    <q-expansion-item dense dense-toggle :label='t("edit.exp.tags")' header-class='text-caption text-grey-5 q-px-none'>
        <div class='exp-grid exp-tags'>
            <q-input
                v-for='f in TAG_FIELDS'
                :key='f'
                :class='{ "exp-wide": f === "title" }'
                :model-value='o.tags[f] ?? ""'
                dense filled
                :label='t("edit.exp.tag." + f)'
                @update:model-value='(v: string | number | null) => set({ tags: { ...o.tags, [f]: String(v ?? "") || null } })'
            />
        </div>
    </q-expansion-item>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import type { ExportOptions, ExportTags, Normalize } from '../../generated/protocol';
import {
    BITRATES, EXPORT_FORMATS, LOUDNESS_PRESETS, SAMPLE_RATES, bitDepths, canDither, effectiveRate, formatRate,
    withFormat, type ExportFormat,
} from '../../logic/exportOptions';
import { t } from '../../scripts/i18n';

const model = defineModel<ExportOptions>({ required: true });
const o = computed(() => model.value);

const TAG_FIELDS: (keyof ExportTags)[] = ['title', 'artist', 'album', 'genre', 'bpm', 'key'];

function set(patch: Partial<ExportOptions>) {
    model.value = { ...model.value, ...patch };
}

const num = (v: string | number | null, lo: number, hi: number, fallback: number) => {
    const n = Number(v);
    return Number.isFinite(n) && v !== '' && v !== null ? Math.min(hi, Math.max(lo, n)) : fallback;
};

const depths = computed(() => bitDepths(o.value.format));
const bitrates = computed(() => BITRATES[o.value.format as ExportFormat]);
const vbr = computed(() => o.value.format === 'mp3' && o.value.vbrQuality !== null && o.value.vbrQuality !== undefined);

/** The 0–N settings of the format, as sliders */
const sliders = computed(() => {
    const out: { label: string; value: number; min: number; max: number; set: (v: number) => void }[] = [];
    if (vbr.value) out.push({ label: t('edit.exp.vbrLevel'), value: o.value.vbrQuality ?? 0, min: 0, max: 9, set: v => set({ vbrQuality: v }) });
    if (o.value.format === 'flac') out.push({ label: t('edit.exp.compression'), value: o.value.compression ?? 5, min: 0, max: 8, set: v => set({ compression: v }) });
    if (o.value.format === 'ogg') out.push({ label: t('edit.exp.quality'), value: o.value.vorbisQuality ?? 8, min: 0, max: 10, set: v => set({ vorbisQuality: v }) });
    return out;
});

const rateOptions = computed(() => [
    { value: null, label: t('edit.exp.sourceRate') },
    ...SAMPLE_RATES.map(r => ({ value: r, label: formatRate(r) })),
]);

/** The rate really written, when the encoder can't take the one chosen */
const rateHint = computed(() => {
    const r = o.value.sampleRate;
    if (!r) return undefined;
    const real = effectiveRate(o.value.format, r);
    return real === r ? undefined : t('edit.exp.rateFitted', { rate: formatRate(real) });
});

const normalizeModes = computed(() => [
    { value: 'off', label: t('edit.exp.off') },
    { value: 'loudness', label: t('edit.exp.loudness') },
    { value: 'peak', label: t('edit.exp.peak') },
]);

const loud = computed(() => (o.value.normalize.mode === 'loudness' ? o.value.normalize : { mode: 'loudness' as const, lufs: -14, ceiling: -1 }));

function setMode(mode: Normalize['mode']) {
    const normalize: Normalize = mode === 'loudness' ? loud.value : mode === 'peak' ? { mode: 'peak', db: -1 } : { mode: 'off' };
    set({ normalize });
}
</script>

<style scoped src='./exportToggle.css'></style>
<style scoped>
.exp-stack { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
.exp-grid { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 8px; }
.exp-align-top { align-items: start; }
.exp-wide { grid-column: 1 / -1; }
.exp-tags { padding-top: 4px; }
.exp-section { margin-top: 4px; }
.exp-slider { display: grid; grid-template-columns: 110px minmax(0, 1fr) 22px; align-items: center; gap: 8px; }
.exp-value { text-align: right; }
.exp-chips { display: flex; flex-wrap: wrap; gap: 4px; }
.exp-chips .q-chip { margin: 0; }
</style>
