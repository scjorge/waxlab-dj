<!-- Help dialog content for the discovery screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Discovery', 'Primeiros passos com o Discovery')" :page='page' :pages='pages' />
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Find the right tracks inside your own library using audio analysis. Only tracks analyzed in', ' Encontre as faixas certas dentro da sua própria biblioteca usando análise de áudio. Só aparecem aqui as faixas analisadas na') }} <b>{{ tr('Library', 'Biblioteca') }}</b>{{ tr(' appear here. ', '. ') }}</div>
            <HelpRow :title="tr('Seed & Grow', 'Sementes & Vibe')">{{ tr(' Add tracks you want more of (', ' Adicione faixas das quais você quer mais (') }}<q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Add (+)', 'Semente (+)') }}</span></q-badge>{{ tr(') and tracks to avoid (', ') e faixas a evitar (') }}<q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Avoid (-)', 'Evitar (-)') }}</span></q-badge>{{ tr(') from search, the playing track or a playlist. Tune the', ') pela busca, pela faixa tocando ou por uma playlist. Ajuste os') }} <b>{{ tr('Match Weights', 'Pesos do Match') }}</b> {{ tr('(Similarity, BPM, Camelot Key, Energy) or pick a preset (', '(Similaridade, BPM, Camelot Key, Energia) ou escolha um preset (') }}<q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Similarity', 'Similaridade') }}</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('DJ Mix', 'Modo DJ') }}</span></q-badge>).<br>{{ tr('Filter by BPM range (optionally ½× / 2×), genre, Camelot keys or', 'Filtre por faixa de BPM (opcionalmente ½× / 2×), gênero, tons Camelot ou') }} <b>{{ tr('Forgotten gems', 'Joias esquecidas') }}</b> {{ tr('(tracks in no playlist), then click', '(faixas fora de playlists) e clique em') }} <b>{{ tr('Discover Tracks', 'Descobrir Músicas') }}</b>.
                </HelpRow>
            <HelpRow :title="tr('Set Journey', 'Jornada do Set')">{{ tr(' Pick a', ' Escolha a') }} <b>{{ tr('Start Track (A)', 'Faixa Inicial (A)') }}</b> {{ tr('and an optional', 'e uma') }} <b>{{ tr('Destination (B)', 'Faixa Destino (B)') }}</b>{{ tr(', the number of tracks, the max BPM step and an', ' opcional, a quantidade de faixas, o salto máximo de BPM e uma') }} <b>{{ tr('Energy Arc', 'Curva de Energia') }}</b> (<q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Build Up', 'Subida (Build)') }}</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Steady', 'Constante') }}</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Cooldown', 'Descida') }}</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Wave', 'Onda') }}</span></q-badge>). <b>{{ tr('Build Journey', 'Gerar Jornada') }}</b> {{ tr('creates the path; lock the slots you like and open', 'cria o caminho; trave os slots que gostou e abra') }} <b>{{ tr('Alternatives', 'Alternativas') }}</b> {{ tr('for the others.', 'para os outros.') }} <b>{{ tr('Test Mix', 'Testar Mix') }}</b> {{ tr('previews the transitions. ', 'pré-escuta as transições. ') }}</HelpRow>
            <HelpRow :title="tr('Results', 'Resultados')">{{ tr(' Select tracks (or', ' Selecione faixas (ou') }} <b>Top 20</b>{{ tr(') and', ') e use') }} <b>{{ tr('Save as Playlist', 'Salvar como Playlist') }}</b>{{ tr(', or use', ', ou') }} <b>{{ tr('Find Online (Stream)', 'Garimpar Online (Stream)') }}</b> {{ tr('to look for similar tracks on streaming platforms. ', 'para procurar faixas parecidas nas plataformas de streaming. ') }}</HelpRow>
            
        </div>
        <!-- Page 2 -->
        <div v-if='page == 1'>
            <HelpRow :title="tr('2D Galaxy', 'Galáxia 2D')">{{ tr(' A map of your library where similar tracks sit close together. Color by', ' Um mapa da biblioteca em que faixas parecidas ficam próximas. Colora por') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Genre', 'Gênero') }}</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> {{ tr('or', 'ou') }} <q-badge outline color='primary'><span class='text-grey-3'>Camelot Key</span></q-badge>{{ tr('. Drag to draw a lasso around a cluster and', '. Arraste para desenhar um laço em volta de um grupo e') }} <b>{{ tr('Create Playlist from Selection', 'Criar Playlist da Seleção') }}</b>; <HelpKey>Alt</HelpKey> {{ tr('+ scroll / drag zooms and pans. Right-click a dot to use it as the similarity reference. ', '+ rolagem / arrastar faz zoom e move o mapa. Clique com o botão direito num ponto para usá-lo como referência de similaridade. ') }}</HelpRow>
            <HelpRow title='Clusters'>{{ tr('', ' As ') }}<b>{{ tr('Sound Islands', 'Ilhas Sonoras') }}</b> {{ tr('automatically groups the analyzed library into cohesive vibes, no seeds needed. Leave the count at', 'agrupam automaticamente a biblioteca analisada em vibes coerentes, sem precisar de seeds. Deixe a quantidade em') }} <q-badge outline color='primary'><span class='text-grey-3'>0 = Auto</span></q-badge> {{ tr('or choose how many, then', 'ou escolha quantas, depois use') }} <b>{{ tr('Save Cluster as Playlist', 'Salvar Cluster como Playlist') }}</b>.
                </HelpRow>
            <HelpRow :title="tr('From other screens', 'De outras telas')">{{ tr(' Right-click any track in Library, Tag or Playlists →', ' Clique com o botão direito numa faixa da Biblioteca, do Tag ou de Playlists →') }} <b>{{ tr('Send to Discovery (+)', 'Enviar para Discovery (+)') }}</b>, <b>{{ tr('Journey Start (A)', 'Início da Jornada (A)') }}</b> {{ tr('or', 'ou') }} <b>{{ tr('Journey End (B)', 'Destino da Jornada (B)') }}</b>{{ tr('. In the result lists, right-click →', '. Nas listas de resultado, botão direito →') }} <b>{{ tr('More like this', 'Mais parecido') }}</b> / <b>{{ tr('Less like this', 'Menos parecido') }}</b> {{ tr('to refine the seeds. ', 'para refinar as seeds. ') }}</HelpRow>
            
        </div>
    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import HelpHeader from './HelpHeader.vue';
import HelpKey from './HelpKey.vue';
import HelpRow from './HelpRow.vue';
import { useHelpText } from './helpText';

defineProps<{ page: number; pages: number }>();

const tr = useHelpText();
</script>
