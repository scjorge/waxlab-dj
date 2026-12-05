<!-- Help dialog content for the analyzer screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Analisar (BPM & Key)' : 'Getting started with Analyzer (BPM & Key)' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>1 / 1</span>
            </q-badge>
        </div>

        <template v-if='locale !== "pt-BR"'>
        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
            Detect <b>BPM</b> and musical <b>Key</b> 100% offline using embedded <b>S-KEY AI (ONNX)</b> and multi-band onset analysis.
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Key Detection</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Samples harmonic sections across the track (skipping drum-only intros) and outputs in <b>Camelot</b> (<q-badge color='grey-9'><span class='text-grey-2'>8A / 8B</span></q-badge>), <b>Open Key</b> (<q-badge color='grey-9'><span class='text-grey-2'>1m / 1d</span></q-badge>), or <b>Standard</b> (<q-badge color='grey-9'><span class='text-grey-2'>Am / C</span></q-badge>) notation.
            </div>
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Options</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Toggle <b>Analyze BPM</b>, <b>Analyze Key</b>, <b>Round BPM</b>, <b>Overwrite existing tags</b>, or <b>Analyze only (dry run)</b>.<br>
                Also integrated into <b>Tag</b> (Tools menu) and <b>Edit</b> (automatic clip Key &amp; pitch transpose).
            </div>
        </div>
        </template>
        <template v-else>
        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
            Detecte <b>BPM</b> e <b>Tonalidade (Key)</b> 100% offline usando a rede neural embutida <b>S-KEY AI (ONNX)</b> e análise multi-banda.
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Detecção de Tom</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Analisa múltiplos trechos harmônicos da faixa (pulando intros só de bateria) e grava em notação <b>Camelot</b> (<q-badge color='grey-9'><span class='text-grey-2'>8A / 8B</span></q-badge>), <b>Open Key</b> (<q-badge color='grey-9'><span class='text-grey-2'>1m / 1d</span></q-badge>) ou <b>Padrão</b> (<q-badge color='grey-9'><span class='text-grey-2'>Am / C</span></q-badge>).
            </div>
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Opções</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Escolha entre <b>Analisar BPM</b>, <b>Analisar Tom</b>, <b>Arredondar BPM</b>, <b>Sobrescrever tags existentes</b> ou <b>Apenas analisar</b>.<br>
                Também integrado ao <b>Tag</b> (menu Ferramentas) e ao <b>Edit</b> (detecção automática de Key e transposição de pitch).
            </div>
        </div>
        </template>
    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const { locale } = useI18n();
</script>
