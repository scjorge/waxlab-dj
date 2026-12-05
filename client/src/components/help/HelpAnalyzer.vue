<!-- Help dialog content for the analyzer screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Analyzer (BPM & Key)', 'Primeiros passos com o Analisar (BPM & Key)')" :page='page' :pages='pages' />

        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Detect', ' Detecte') }} <b>BPM</b> {{ tr('and musical', 'e') }} <b>{{ tr('Key', 'Tonalidade (Key)') }}</b> {{ tr('100% offline using embedded', '100% offline usando a rede neural embutida') }} <b>S-KEY AI (ONNX)</b> {{ tr('and multi-band onset analysis. ', 'e análise multi-banda. ') }}</div>
        <HelpRow :title="tr('Key Detection', 'Detecção de Tom')">{{ tr(' Samples harmonic sections across the track (skipping drum-only intros) and outputs in', ' Analisa múltiplos trechos harmônicos da faixa (pulando intros só de bateria) e grava em notação') }} <b>Camelot</b> (<q-badge color='grey-9'><span class='text-grey-2'>8A / 8B</span></q-badge>), <b>Open Key</b> (<q-badge color='grey-9'><span class='text-grey-2'>1m / 1d</span></q-badge>{{ tr('), or', ') ou') }} <b>{{ tr('Standard', 'Padrão') }}</b> (<q-badge color='grey-9'><span class='text-grey-2'>Am / C</span></q-badge>{{ tr(') notation. ', '). ') }}</HelpRow>
        <HelpRow :title="tr('Options', 'Opções')">{{ tr(' Toggle', ' Escolha entre') }} <b>{{ tr('Analyze BPM', 'Analisar BPM') }}</b>, <b>{{ tr('Analyze Key', 'Analisar Tom') }}</b>, <b>{{ tr('Round BPM', 'Arredondar BPM') }}</b>, <b>{{ tr('Overwrite existing tags', 'Sobrescrever tags existentes') }}</b>{{ tr(', or', ' ou') }} <b>{{ tr('Analyze only (dry run)', 'Apenas analisar') }}</b>.<br>
                {{ tr('Also integrated into', 'Também integrado ao') }} <b>Tag</b> {{ tr('(Tools menu) and', '(menu Ferramentas) e ao') }} <b>Edit</b> {{ tr('(automatic clip Key & pitch transpose). ', '(detecção automática de Key e transposição de pitch). ') }}</HelpRow>
        
    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import HelpHeader from './HelpHeader.vue';
import HelpRow from './HelpRow.vue';
import { useHelpText } from './helpText';

defineProps<{ page: number; pages: number }>();

const tr = useHelpText();
</script>
