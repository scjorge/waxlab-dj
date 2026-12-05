<!-- Help dialog content for the stream screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Stream', 'Primeiros passos com o Stream')" :page='page' :pages='pages' />

        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Browse your streaming libraries, search tracks or paste URLs across', ' Navegue pelas suas bibliotecas de streaming, pesquise faixas ou cole links do') }} <b>Spotify</b>, <b>TIDAL</b>, <b>SoundCloud</b>, <b>Bandcamp</b> {{ tr('and', 'e') }} <b>YouTube</b>{{ tr(', and cross-check tracks between platforms. ', ', e compare faixas entre plataformas. ') }}</div>
            <HelpRow :title="tr('Connections', 'Conexões')">
                    <b>{{ tr('Spotify & TIDAL:', 'Spotify e TIDAL:') }}</b> {{ tr('follow the on-screen step-by-step guide to connect your account.', 'siga o guia passo a passo exibido na tela para conectar sua conta.') }}<br>
                    <b>{{ tr('SoundCloud & Bandcamp:', 'SoundCloud e Bandcamp:') }}</b> {{ tr('work immediately with no login or credentials required.', 'funcionam imediatamente sem necessidade de login ou credenciais.') }}<br>
                    <b>YouTube:</b> {{ tr('works out of the box, or optionally add a YouTube Data API v3 key for official API search. ', 'já funciona sem chave, ou opcionalmente informe uma chave da YouTube Data API v3. ') }}</HelpRow>
            <HelpRow :title="tr('Search & URLs', 'Busca e Links')">{{ tr(' Type a track, artist, or album in the left search bar, or paste a direct platform URL (track, album, playlist, artist, or private SoundCloud share link) and press', ' Digite uma música, artista ou álbum na barra lateral esquerda, ou cole uma URL direta da plataforma (faixa, álbum, playlist, artista ou link privado do SoundCloud) e pressione') }} <HelpKey>Enter</HelpKey>.
                </HelpRow>
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-lg q-py-md text-center' style='line-height: 24px'>{{ tr(' All credentials and tokens are stored locally on your computer in', ' Todas as credenciais e tokens ficam salvos apenas localmente no seu computador em') }} <span class='monospace text-grey-3'>stream.json</span>.
            </div>
            
        </div>

        <!-- Page 2 -->
        <div v-if='page == 1'>
            <HelpRow :title="tr('Cross-Matching', 'Comparação Cruzada')" first>{{ tr(' Click', ' Clique em') }} <q-icon name='mdi-magnify-scan' class='text-primary'></q-icon> {{ tr('on any track — or select target platforms at the top right and click', 'em qualquer faixa — ou selecione as plataformas no topo direito e clique em') }} <b>{{ tr('Check all', 'Verificar tudo') }}</b> {{ tr('— to find matching tracks across other connected platforms.', '— para localizar a faixa nas outras plataformas conectadas.') }}<br>{{ tr('', ' Correspondências por ') }}<q-badge color='primary' text-color='black'>ISRC</q-badge> {{ tr('matches are exact recording matches;', 'são exatas;') }} <q-badge color='amber-4' text-color='black'>{{ tr('Name · %', 'Nome · %') }}</q-badge> {{ tr('matches compare title, artist and duration. ', 'compara título, artista e duração. ') }}</HelpRow>
            <HelpRow :title="tr('Playback & Quality', 'Reprodução e Qualidade')">{{ tr(' Double-click a track or click its cover art to play it in the built-in player dock. For', ' Dê duplo clique em uma faixa ou clique na capa para reproduzir no player integrado. No') }} <b>TIDAL</b>{{ tr(', switch between', ', alterne entre') }} <b>LOSSLESS (FLAC)</b> {{ tr('and', 'e') }} <b>HIGH (320 kbps AAC)</b> {{ tr('in the gear menu', 'no menu de engrenagem') }} <q-icon name='mdi-cog-outline'></q-icon>.
                </HelpRow>
            <HelpRow title='Downloads'>{{ tr(' Click the download', ' Clique no ícone de download') }} <q-icon name='mdi-download'></q-icon> {{ tr('icon on a track to save the audio into your configured WaxLab DJ Downloads folder (accessible under the', 'em uma faixa para salvar o áudio na pasta de Downloads do WaxLab DJ (acessível na seção') }} <b>WaxLab DJ</b> {{ tr('section in Library\'s file browser). ', 'do explorador de arquivos da Biblioteca). ') }}</HelpRow>
            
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
