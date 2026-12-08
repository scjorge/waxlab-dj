<!-- Help dialog content for the library screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Library', 'Primeiros passos com a Biblioteca')" :page='page' :pages='pages' />
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 wl-text-1 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Define the folders that make up your official music library.', ' Defina as pastas que formam a sua biblioteca oficial de músicas. O') }} <b>Discovery</b>{{ tr(',', ', as') }} <b>{{ tr('Smart Playlists', 'Playlists Inteligentes') }}</b> {{ tr('and the similarity tools only see tracks inside these folders. ', 'e as ferramentas de similaridade só enxergam faixas dentro dessas pastas. ') }}</div>
            <HelpRow :title="tr('Folders', 'Pastas')">
                    <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Add Folder', 'Adicionar Pasta') }}</span></q-badge> {{ tr('adds a library folder (internal or external drive).', 'inclui uma pasta na biblioteca (disco interno ou externo).') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Ignore Folder', 'Ignorar Pasta') }}</span></q-badge> {{ tr('excludes subfolders you don\'t want in the library, such as samples or downloads.', 'exclui subpastas que você não quer na biblioteca, como samples ou downloads.') }}<br>{{ tr('Each folder shows its track and analyzed counts, with shortcuts to', 'Cada pasta mostra o total de faixas e de analisadas, com atalhos para') }} <b>{{ tr('Analyze folder', 'Analisar pasta') }}</b>, <b>{{ tr('Open folder in Studio', 'Abrir pasta no Studio') }}</b> {{ tr('and', 'e') }} <b>{{ tr('Open in Explorer', 'Abrir no Explorer') }}</b>.
                </HelpRow>
            <HelpRow :title="tr('Sync / Scan', 'Sincronizar')">
                    <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Sync / Scan Library', 'Sincronizar / Escanear') }}</span></q-badge> {{ tr('reads the tags of new and changed files into the library database. Run it again after adding music outside the app; moves and renames done in', 'lê as tags dos arquivos novos e alterados para o banco da biblioteca. Rode de novo ao adicionar músicas por fora do app; mover e renomear pelo') }} <b>Explorer</b> {{ tr('are synced automatically. ', 'é sincronizado automaticamente. ') }}</HelpRow>
            <HelpRow :title="tr('Analysis', 'Análise')">{{ tr(' Tracks are marked', ' As faixas aparecem como') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Analyzed', 'Analisada') }}</span></q-badge> {{ tr('or', 'ou') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Pending', 'Pendente') }}</span></q-badge>{{ tr('. The audio analysis (sound similarity, BPM, key and energy) powers', '. A análise de áudio (similaridade sonora, BPM, tom e energia) alimenta o') }} <b>Discovery</b> {{ tr('and the', 'e os destaques de') }} <b>{{ tr('Harmony', 'Harmonia') }}</b> / <b>{{ tr('Similarity', 'Similaridade') }}</b> {{ tr('highlights in Playlists.', 'nas Playlists.') }}<br>Use <b>{{ tr('Unanalyzed only', 'Apenas não analisadas') }}</b> {{ tr('to find what is missing and', 'para achar o que falta e') }} <b>{{ tr('Analyze folder', 'Analisar pasta') }}</b> {{ tr('to process it. ', 'para processar. ') }}</HelpRow>
            <HelpRow :title="tr('Standardize', 'Padronizar')">
                    <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Standardize', 'Padronizar') }}</span></q-badge> {{ tr('runs the batch tools one after the other on the whole library or one folder of it, each with one of its profiles. They always run in this order:', 'roda as ferramentas em lote uma depois da outra na biblioteca inteira ou numa pasta dela, cada uma com um dos seus perfis. Sempre nesta ordem:') }} <b>{{ tr('Repair, Auto Tag, Analyzer, Renamer, Converter, Loudness', 'Reparar, Auto Tag, Analisar, Renomear, Converter, Loudness') }}</b>{{ tr('. Each step works on the files the step before handed on: a renamed or converted file goes on under its new name, and a file that failed leaves the run.', '. Cada etapa trabalha nos arquivos que a anterior entregou: um arquivo renomeado ou convertido segue com o nome novo, e um que falhou sai da execução.') }}<br>
                    <b>{{ tr('Simulate', 'Simular') }}</b> {{ tr('changes nothing and shows what each step would do. It runs in the background and is followed phase by phase in', 'não altera nada e mostra o que cada etapa faria. Roda em segundo plano e é acompanhada fase a fase em') }} <b>{{ tr('Background tasks', 'Tarefas em segundo plano') }}</b>{{ tr(', where it can be stopped and resumed. While it runs, no other batch tool starts.', ', onde pode ser parada e retomada. Enquanto roda, nenhuma outra ferramenta em lote começa.') }}
                </HelpRow>
            <HelpRow :title="tr('Search & Filters', 'Busca e Filtros')">{{ tr(' Search by title, artist, genre and more, combine conditions in the', ' Busque por título, artista, gênero e mais, combine condições no') }} <b>{{ tr('Advanced Filter', 'Filtro Avançado') }}</b>{{ tr(', choose visible columns and check the library overview dashboard (genres, analysis progress, totals). ', ', escolha as colunas visíveis e acompanhe o painel geral da biblioteca (gêneros, progresso da análise, totais). ') }}</HelpRow>
        </div>
        <!-- Page 2 -->
        <div v-if='page == 1' data-test='help-export'>
            <div class='text-subtitle2 wl-text-1 q-mt-md text-center'>{{ tr('Export & Sync keeps other places in step with your playlists or the whole library.', 'Exportar e sincronizar mantém outros lugares em dia com suas playlists ou a biblioteca inteira.') }}</div>
            <HelpRow :title="tr('Destinations', 'Destinos')">
                <b>{{ tr('M3U playlists', 'Playlists M3U') }}</b> {{ tr('writes one playlist file per playlist in a folder of your choice (a USB drive, another DJ app), in subfolders like your playlist folders.', 'escreve um arquivo por playlist numa pasta à sua escolha (um pendrive, outro app de DJ), em subpastas como as suas pastas de playlists.') }}
                <b>Apple Music</b> {{ tr('(macOS only) builds the same playlists inside one folder playlist in Music, adding tracks that are not there yet.', '(só no macOS) monta as mesmas playlists dentro de uma pasta de playlists no Música, adicionando as faixas que ainda não estão lá.') }}
            </HelpRow>
            <HelpRow :title="tr('What goes', 'O que vai')">
                <b>{{ tr('Whole library', 'Biblioteca inteira') }}</b> {{ tr('(in M3U one list, "Library"; in Music its tracks join Music\'s library, and a "Library" playlist is an option) and the playlists go together or alone. Playlists:', '(no M3U uma lista, "Library"; no Música as faixas entram na biblioteca dele, e uma playlist "Library" é opcional) e as playlists vão juntas ou sozinhas. Playlists:') }} <b>{{ tr('None', 'Nenhuma') }}</b>, <b>{{ tr('All', 'Todas') }}</b> {{ tr('or', 'ou') }} <b>{{ tr('Choose', 'Escolher') }}</b>{{ tr(': a checked folder takes everything in it, playlists added to it later too. Smart playlists go as plain lists of the tracks they match at sync time.', ': uma pasta marcada leva tudo o que tem dentro, inclusive playlists adicionadas depois. Playlists inteligentes vão como listas normais das faixas que batem no momento da sincronização.') }}
            </HelpRow>
            <HelpRow :title="tr('Sync', 'Sincronizar')">
                <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Sync now', 'Sincronizar agora') }}</span></q-badge> {{ tr('writes only what changed since the last sync and runs in', 'escreve só o que mudou desde a última sincronização e roda em') }} <b>{{ tr('Background tasks', 'Tarefas em segundo plano') }}</b>{{ tr(', where it can be stopped and resumed.', ', onde pode ser parada e retomada.') }}
                {{ tr('The destination shows the changes waiting, a preview of the next sync, the last sync with each problem, and the earlier ones.', 'O destino mostra as alterações pendentes, uma prévia da próxima sincronização, a última sincronização com cada problema, e as anteriores.') }}
                <b>{{ tr('Retry the failed', 'Tentar de novo as que falharam') }}</b> {{ tr('takes again only what failed.', 'refaz só o que falhou.') }}
                {{ tr('In Music, a sync sends only the difference: a playlist with tracks added at its end gets only those, and a large library syncs in about the time its changes take.', 'No Música, a sincronização manda só a diferença: uma playlist com faixas novas no fim recebe só elas, e uma biblioteca grande sincroniza no tempo das suas mudanças.') }}
                <b>{{ tr('Check every track', 'Verificar todas as faixas') }}</b> {{ tr('also checks that every track added before is still in Music (done once a week by itself).', 'também confere se cada faixa adicionada antes ainda está no Música (feito sozinho uma vez por semana).') }}
            </HelpRow>
            <HelpRow :title="tr('Backups', 'Backups')">
                <b>Backup</b> {{ tr('keeps one or more copy folders (USB drives, another disk) identical to a reference folder: new and changed files are copied, and files no longer in the reference are removed from the copies, to the trash by default or for good if you choose. The reference is only read. Right-click a folder in the Explorer and choose', 'mantém uma ou mais pastas de cópia (pendrives, outro disco) idênticas a uma pasta de referência: arquivos novos e alterados são copiados, e arquivos que saíram da referência são removidos das cópias, para a lixeira por padrão ou definitivamente se você escolher. A referência só é lida. Clique com o botão direito numa pasta no Explorer e escolha') }} <b>{{ tr('Back up to…', 'Fazer backup em…') }}</b>.
                {{ tr('Removals come last, and only in a copy where everything else worked. Nothing is removed while the reference is missing or empty; a first sync over a folder with other files, many removals, or another drive at the same place wait for', 'As remoções vêm por último, e só numa cópia em que todo o resto deu certo. Nada é removido enquanto a referência estiver ausente ou vazia; a primeira sincronização sobre uma pasta com outros arquivos, muitas remoções ou outro drive no mesmo lugar aguardam') }} <b>{{ tr('Confirm and sync', 'Confirmar e sincronizar') }}</b> {{ tr('after a preview.', 'depois de uma prévia.') }}
            </HelpRow>
            <HelpRow :title="tr('Your files are safe', 'Seus arquivos estão seguros')">
                {{ tr('Only playlist files a destination wrote are ever updated, and a playlist no longer chosen goes to the trash, never once you changed its file yourself. In Music, no track is ever deleted and your other playlists are left alone. Your audio files are never changed.', 'Só os arquivos de playlist que um destino escreveu são atualizados, e uma playlist que deixou de ser escolhida vai para a lixeira, nunca depois que você mesmo alterou o arquivo. No Música, nenhuma faixa é apagada e suas outras playlists ficam como estão. Seus arquivos de áudio nunca são alterados.') }}
            </HelpRow>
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
