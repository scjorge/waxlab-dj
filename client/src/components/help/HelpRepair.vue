<!-- Help dialog content for the repair screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Reparo de Metadados' : 'Getting started with Metadata Repair' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Scan audio files for malformed metadata and fix them in bulk, <b>without re-encoding the audio</b>.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>What it finds</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Malformed ID3 timestamps, null bytes inside tag fields and broken tag headers: the kind of damage that makes DJ software, players or the app itself fail to read a track's tags or duration.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>How to use</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Choose a folder with the built-in explorer, then <q-badge outline color='primary'><span class='text-grey-3'>Scan Metadata</span></q-badge> to only list the problems, or <q-badge outline color='primary'><span class='text-grey-3'>Scan &amp; Fix All</span></q-badge> to scan and repair in one step. After a scan, fix everything with <q-badge outline color='primary'><span class='text-grey-3'>Fix N Files</span></q-badge> or one file at a time with <q-badge outline color='primary'><span class='text-grey-3'>Fix</span></q-badge>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Results</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Switch between <q-badge outline color='primary'><span class='text-grey-3'>Issues</span></q-badge> and <q-badge outline color='primary'><span class='text-grey-3'>All</span></q-badge>. Each file shows its details and status: <q-badge outline color='primary'><span class='text-grey-3'>ISSUE</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>FIXED</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>FAILED</span></q-badge>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>From Tag</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    The <b>Tools</b> menu in <b>Tag</b> runs the same repair on the filtered or selected tracks.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Escaneie arquivos de áudio em busca de metadados corrompidos e corrija em massa, <b>sem recodificar o áudio</b>.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>O que encontra</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Datas ID3 malformadas, bytes nulos dentro das tags e cabeçalhos de tag quebrados: o tipo de defeito que faz softwares de DJ, players ou o próprio app não conseguirem ler as tags ou a duração da faixa.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Como usar</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Escolha uma pasta pelo explorer do app e use <q-badge outline color='primary'><span class='text-grey-3'>Analisar Metadados</span></q-badge> para só listar os problemas, ou <q-badge outline color='primary'><span class='text-grey-3'>Analisar e Corrigir Tudo</span></q-badge> para escanear e reparar de uma vez. Depois do scan, corrija tudo com <q-badge outline color='primary'><span class='text-grey-3'>Corrigir N Arquivos</span></q-badge> ou um por um com <q-badge outline color='primary'><span class='text-grey-3'>Corrigir</span></q-badge>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Resultados</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Alterne entre <q-badge outline color='primary'><span class='text-grey-3'>Problemas</span></q-badge> e <q-badge outline color='primary'><span class='text-grey-3'>Todas</span></q-badge>. Cada arquivo mostra os detalhes e o status: <q-badge outline color='primary'><span class='text-grey-3'>PROBLEMA</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>CORRIGIDO</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>FALHOU</span></q-badge>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Pelo Tag</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    O menu <b>Ferramentas</b> no <b>Tag</b> roda o mesmo reparo nas faixas filtradas ou selecionadas.
                </div>
            </div>
            </template>
        </div>
    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const { locale } = useI18n();
</script>
