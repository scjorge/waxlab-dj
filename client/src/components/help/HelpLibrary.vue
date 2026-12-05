<!-- Help dialog content for the library screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com a Biblioteca' : 'Getting started with Library' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Define the folders that make up your official music library. <b>Discovery</b>, <b>Smart Playlists</b> and the similarity tools only see tracks inside these folders.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Folders</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Add Folder</span></q-badge> adds a library folder (internal or external drive). <q-badge outline color='primary'><span class='text-grey-3'>Ignore Folder</span></q-badge> excludes subfolders you don't want in the library, such as samples or downloads.<br>Each folder shows its track and analyzed counts, with shortcuts to <b>Analyze folder</b>, <b>Open folder in Tag</b> and <b>Open in Explorer</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Sync / Scan</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Sync / Scan Library</span></q-badge> reads the tags of new and changed files into the library database. Run it again after adding music outside the app; moves and renames done in <b>Explorer</b> are synced automatically.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Analysis</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Tracks are marked <q-badge outline color='primary'><span class='text-grey-3'>Analyzed</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Pending</span></q-badge>. The audio analysis (sound similarity, BPM, key and energy) powers <b>Discovery</b> and the <b>Harmony</b> / <b>Similarity</b> highlights in Playlists.<br>Use <b>Unanalyzed only</b> to find what is missing and <b>Analyze folder</b> to process it.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Search &amp; Filters</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Search by title, artist, genre and more, combine conditions in the <b>Advanced Filter</b>, choose visible columns and check the library overview dashboard (genres, analysis progress, totals).
                </div>
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Defina as pastas que formam a sua biblioteca oficial de músicas. O <b>Discovery</b>, as <b>Playlists Inteligentes</b> e as ferramentas de similaridade só enxergam faixas dentro dessas pastas.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Pastas</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Adicionar Pasta</span></q-badge> inclui uma pasta na biblioteca (disco interno ou externo). <q-badge outline color='primary'><span class='text-grey-3'>Ignorar Pasta</span></q-badge> exclui subpastas que você não quer na biblioteca, como samples ou downloads.<br>Cada pasta mostra o total de faixas e de analisadas, com atalhos para <b>Analisar pasta</b>, <b>Abrir pasta no Tag</b> e <b>Abrir no Explorer</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Sincronizar</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Sincronizar / Escanear</span></q-badge> lê as tags dos arquivos novos e alterados para o banco da biblioteca. Rode de novo ao adicionar músicas por fora do app; mover e renomear pelo <b>Explorer</b> é sincronizado automaticamente.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Análise</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    As faixas aparecem como <q-badge outline color='primary'><span class='text-grey-3'>Analisada</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Pendente</span></q-badge>. A análise de áudio (similaridade sonora, BPM, tom e energia) alimenta o <b>Discovery</b> e os destaques de <b>Harmonia</b> / <b>Similaridade</b> nas Playlists.<br>Use <b>Apenas não analisadas</b> para achar o que falta e <b>Analisar pasta</b> para processar.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Busca e Filtros</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Busque por título, artista, gênero e mais, combine condições no <b>Filtro Avançado</b>, escolha as colunas visíveis e acompanhe o painel geral da biblioteca (gêneros, progresso da análise, totais).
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
