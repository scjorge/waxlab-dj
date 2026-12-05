<!-- Help dialog content for the discovery screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Discovery' : 'Getting started with Discovery' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Find the right tracks inside your own library using audio analysis. Only tracks analyzed in <b>Library</b> appear here.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Seed &amp; Grow</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Add tracks you want more of (<q-badge outline color='primary'><span class='text-grey-3'>Add (+)</span></q-badge>) and tracks to avoid (<q-badge outline color='primary'><span class='text-grey-3'>Avoid (-)</span></q-badge>) from search, the playing track or a playlist. Tune the <b>Match Weights</b> (Similarity, BPM, Camelot Key, Energy) or pick a preset (<q-badge outline color='primary'><span class='text-grey-3'>Similarity</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>DJ Mix</span></q-badge>).<br>Filter by BPM range (optionally ½× / 2×), genre, Camelot keys or <b>Forgotten gems</b> (tracks in no playlist), then click <b>Discover Tracks</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Set Journey</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Pick a <b>Start Track (A)</b> and an optional <b>Destination (B)</b>, the number of tracks, the max BPM step and an <b>Energy Arc</b> (<q-badge outline color='primary'><span class='text-grey-3'>Build Up</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Steady</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Cooldown</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Wave</span></q-badge>). <b>Build Journey</b> creates the path; lock the slots you like and open <b>Alternatives</b> for the others. <b>Test Mix</b> previews the transitions.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Results</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Select tracks (or <b>Top 20</b>) and <b>Save as Playlist</b>, or use <b>Find Online (Stream)</b> to look for similar tracks on streaming platforms.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Encontre as faixas certas dentro da sua própria biblioteca usando análise de áudio. Só aparecem aqui as faixas analisadas na <b>Biblioteca</b>.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Sementes &amp; Vibe</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Adicione faixas das quais você quer mais (<q-badge outline color='primary'><span class='text-grey-3'>Semente (+)</span></q-badge>) e faixas a evitar (<q-badge outline color='primary'><span class='text-grey-3'>Evitar (-)</span></q-badge>) pela busca, pela faixa tocando ou por uma playlist. Ajuste os <b>Pesos do Match</b> (Similaridade, BPM, Camelot Key, Energia) ou escolha um preset (<q-badge outline color='primary'><span class='text-grey-3'>Similaridade</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Modo DJ</span></q-badge>).<br>Filtre por faixa de BPM (opcionalmente ½× / 2×), gênero, tons Camelot ou <b>Joias esquecidas</b> (faixas fora de playlists) e clique em <b>Descobrir Músicas</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Jornada do Set</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Escolha a <b>Faixa Inicial (A)</b> e uma <b>Faixa Destino (B)</b> opcional, a quantidade de faixas, o salto máximo de BPM e uma <b>Curva de Energia</b> (<q-badge outline color='primary'><span class='text-grey-3'>Subida (Build)</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Constante</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Descida</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Onda</span></q-badge>). <b>Gerar Jornada</b> cria o caminho; trave os slots que gostou e abra <b>Alternativas</b> para os outros. <b>Testar Mix</b> pré-escuta as transições.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Resultados</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Selecione faixas (ou <b>Top 20</b>) e use <b>Salvar como Playlist</b>, ou <b>Garimpar Online (Stream)</b> para procurar faixas parecidas nas plataformas de streaming.
                </div>
            </div>
            </template>
        </div>
        <!-- Page 2 -->
        <div v-if='page == 1'>
            <template v-if='locale !== "pt-BR"'>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>2D Galaxy</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    A map of your library where similar tracks sit close together. Color by <q-badge outline color='primary'><span class='text-grey-3'>Genre</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Camelot Key</span></q-badge>. Drag to draw a lasso around a cluster and <b>Create Playlist from Selection</b>; <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> + scroll / drag zooms and pans. Right-click a dot to use it as the similarity reference.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Clusters</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <b>Sound Islands</b> automatically groups the analyzed library into cohesive vibes, no seeds needed. Leave the count at <q-badge outline color='primary'><span class='text-grey-3'>0 = Auto</span></q-badge> or choose how many, then <b>Save Cluster as Playlist</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>From other screens</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Right-click any track in Library, Tag or Playlists &rarr; <b>Send to Discovery (+)</b>, <b>Journey Start (A)</b> or <b>Journey End (B)</b>. In the result lists, right-click &rarr; <b>More like this</b> / <b>Less like this</b> to refine the seeds.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Galáxia 2D</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Um mapa da biblioteca em que faixas parecidas ficam próximas. Colora por <q-badge outline color='primary'><span class='text-grey-3'>Gênero</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Camelot Key</span></q-badge>. Arraste para desenhar um laço em volta de um grupo e <b>Criar Playlist da Seleção</b>; <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> + rolagem / arrastar faz zoom e move o mapa. Clique com o botão direito num ponto para usá-lo como referência de similaridade.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Clusters</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    As <b>Ilhas Sonoras</b> agrupam automaticamente a biblioteca analisada em vibes coerentes, sem precisar de seeds. Deixe a quantidade em <q-badge outline color='primary'><span class='text-grey-3'>0 = Auto</span></q-badge> ou escolha quantas, depois use <b>Salvar Cluster como Playlist</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>De outras telas</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Clique com o botão direito numa faixa da Biblioteca, do Tag ou de Playlists &rarr; <b>Enviar para Discovery (+)</b>, <b>Início da Jornada (A)</b> ou <b>Destino da Jornada (B)</b>. Nas listas de resultado, botão direito &rarr; <b>Mais parecido</b> / <b>Menos parecido</b> para refinar as seeds.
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
