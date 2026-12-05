<!-- Help dialog content for the repair screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Metadata Repair', 'Primeiros passos com o Reparo de Metadados')" :page='page' :pages='pages' />
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Scan audio files for malformed metadata and fix them in bulk,', ' Escaneie arquivos de áudio em busca de metadados corrompidos e corrija em massa,') }} <b>{{ tr('without re-encoding the audio', 'sem recodificar o áudio') }}</b>.
            </div>
            <HelpRow :title="tr('What it finds', 'O que encontra')">{{ tr(' Malformed ID3 timestamps, null bytes inside tag fields and broken tag headers: the kind of damage that makes DJ software, players or the app itself fail to read a track\'s tags or duration. ', ' Datas ID3 malformadas, bytes nulos dentro das tags e cabeçalhos de tag quebrados: o tipo de defeito que faz softwares de DJ, players ou o próprio app não conseguirem ler as tags ou a duração da faixa. ') }}</HelpRow>
            <HelpRow :title="tr('How to use', 'Como usar')">{{ tr(' Choose a folder with the built-in explorer, then', ' Escolha uma pasta pelo explorer do app e use') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Scan Metadata', 'Analisar Metadados') }}</span></q-badge> {{ tr('to only list the problems, or', 'para só listar os problemas, ou') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Scan & Fix All', 'Analisar e Corrigir Tudo') }}</span></q-badge> {{ tr('to scan and repair in one step. After a scan, fix everything with', 'para escanear e reparar de uma vez. Depois do scan, corrija tudo com') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Fix N Files', 'Corrigir N Arquivos') }}</span></q-badge> {{ tr('or one file at a time with', 'ou um por um com') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Fix', 'Corrigir') }}</span></q-badge>.
                </HelpRow>
            <HelpRow :title="tr('Results', 'Resultados')">{{ tr(' Switch between', ' Alterne entre') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Issues', 'Problemas') }}</span></q-badge> {{ tr('and', 'e') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('All', 'Todas') }}</span></q-badge>{{ tr('. Each file shows its details and status:', '. Cada arquivo mostra os detalhes e o status:') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('ISSUE', 'PROBLEMA') }}</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('FIXED', 'CORRIGIDO') }}</span></q-badge> {{ tr('or', 'ou') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('FAILED', 'FALHOU') }}</span></q-badge>.
                </HelpRow>
            <HelpRow :title="tr('From Tag', 'Pelo Tag')">{{ tr(' The', ' O menu') }} <b>{{ tr('Tools', 'Ferramentas') }}</b> {{ tr('menu in', 'no') }} <b>Tag</b> {{ tr('runs the same repair on the filtered or selected tracks. ', 'roda o mesmo reparo nas faixas filtradas ou selecionadas. ') }}</HelpRow>
            
        </div>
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
