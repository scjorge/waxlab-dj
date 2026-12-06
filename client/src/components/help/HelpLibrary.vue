<!-- Help dialog content for the library screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Library', 'Primeiros passos com a Biblioteca')" :page='page' :pages='pages' />
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Define the folders that make up your official music library.', ' Defina as pastas que formam a sua biblioteca oficial de músicas. O') }} <b>Discovery</b>{{ tr(',', ', as') }} <b>{{ tr('Smart Playlists', 'Playlists Inteligentes') }}</b> {{ tr('and the similarity tools only see tracks inside these folders. ', 'e as ferramentas de similaridade só enxergam faixas dentro dessas pastas. ') }}</div>
            <HelpRow :title="tr('Folders', 'Pastas')">
                    <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Add Folder', 'Adicionar Pasta') }}</span></q-badge> {{ tr('adds a library folder (internal or external drive).', 'inclui uma pasta na biblioteca (disco interno ou externo).') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Ignore Folder', 'Ignorar Pasta') }}</span></q-badge> {{ tr('excludes subfolders you don\'t want in the library, such as samples or downloads.', 'exclui subpastas que você não quer na biblioteca, como samples ou downloads.') }}<br>{{ tr('Each folder shows its track and analyzed counts, with shortcuts to', 'Cada pasta mostra o total de faixas e de analisadas, com atalhos para') }} <b>{{ tr('Analyze folder', 'Analisar pasta') }}</b>, <b>{{ tr('Open folder in Tag', 'Abrir pasta no Tag') }}</b> {{ tr('and', 'e') }} <b>{{ tr('Open in Explorer', 'Abrir no Explorer') }}</b>.
                </HelpRow>
            <HelpRow :title="tr('Sync / Scan', 'Sincronizar')">
                    <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Sync / Scan Library', 'Sincronizar / Escanear') }}</span></q-badge> {{ tr('reads the tags of new and changed files into the library database. Run it again after adding music outside the app; moves and renames done in', 'lê as tags dos arquivos novos e alterados para o banco da biblioteca. Rode de novo ao adicionar músicas por fora do app; mover e renomear pelo') }} <b>Explorer</b> {{ tr('are synced automatically. ', 'é sincronizado automaticamente. ') }}</HelpRow>
            <HelpRow :title="tr('Analysis', 'Análise')">{{ tr(' Tracks are marked', ' As faixas aparecem como') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Analyzed', 'Analisada') }}</span></q-badge> {{ tr('or', 'ou') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Pending', 'Pendente') }}</span></q-badge>{{ tr('. The audio analysis (sound similarity, BPM, key and energy) powers', '. A análise de áudio (similaridade sonora, BPM, tom e energia) alimenta o') }} <b>Discovery</b> {{ tr('and the', 'e os destaques de') }} <b>{{ tr('Harmony', 'Harmonia') }}</b> / <b>{{ tr('Similarity', 'Similaridade') }}</b> {{ tr('highlights in Playlists.', 'nas Playlists.') }}<br>Use <b>{{ tr('Unanalyzed only', 'Apenas não analisadas') }}</b> {{ tr('to find what is missing and', 'para achar o que falta e') }} <b>{{ tr('Analyze folder', 'Analisar pasta') }}</b> {{ tr('to process it. ', 'para processar. ') }}</HelpRow>
            <HelpRow :title="tr('Standardize', 'Padronizar')">
                    <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Standardize', 'Padronizar') }}</span></q-badge> {{ tr('runs the batch tools one after the other on the whole library or one folder of it, each with one of its profiles. They always run in this order:', 'roda as ferramentas em lote uma depois da outra na biblioteca inteira ou numa pasta dela, cada uma com um dos seus perfis. Sempre nesta ordem:') }} <b>{{ tr('Repair, Auto Tag, Analyzer, Renamer, Converter, Loudness', 'Reparar, Auto Tag, Analisar, Renomear, Converter, Loudness') }}</b>{{ tr('. Each step works on the files the step before handed on: a renamed or converted file goes on under its new name, and a file that failed leaves the run.', '. Cada etapa trabalha nos arquivos que a anterior entregou: um arquivo renomeado ou convertido segue com o nome novo, e um que falhou sai da execução.') }}<br>
                    <b>{{ tr('Simulate', 'Simular') }}</b> {{ tr('changes nothing and shows what each step would do. It runs in the background and is followed phase by phase in', 'não altera nada e mostra o que cada etapa faria. Roda em segundo plano e é acompanhada fase a fase em') }} <b>{{ tr('Background tasks', 'Tarefas em segundo plano') }}</b>{{ tr(', where it can be stopped and resumed. While it runs, no other batch tool starts.', ', onde pode ser parada e retomada. Enquanto roda, nenhuma outra ferramenta em lote começa.') }}
                </HelpRow>
            <HelpRow :title="tr('Search & Filters', 'Busca e Filtros')">{{ tr(' Search by title, artist, genre and more, combine conditions in the', ' Busque por título, artista, gênero e mais, combine condições no') }} <b>{{ tr('Advanced Filter', 'Filtro Avançado') }}</b>{{ tr(', choose visible columns and check the library overview dashboard (genres, analysis progress, totals). ', ', escolha as colunas visíveis e acompanhe o painel geral da biblioteca (gêneros, progresso da análise, totais). ') }}</HelpRow>
            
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
