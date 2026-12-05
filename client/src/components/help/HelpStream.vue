<!-- Help dialog content for the stream screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Stream' : 'Getting started with Stream' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>

        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Browse your streaming libraries, search tracks or paste URLs across <b>Spotify</b>, <b>TIDAL</b>, <b>SoundCloud</b>, <b>Bandcamp</b> and <b>YouTube</b>, and cross-check tracks between platforms.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Connections</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <b>Spotify & TIDAL:</b> follow the on-screen step-by-step guide to connect your account.<br>
                    <b>SoundCloud & Bandcamp:</b> work immediately with no login or credentials required.<br>
                    <b>YouTube:</b> works out of the box, or optionally add a YouTube Data API v3 key for official API search.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Search & URLs</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Type a track, artist, or album in the left search bar, or paste a direct platform URL (track, album, playlist, artist, or private SoundCloud share link) and press <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Enter</span></q-badge>.
                </div>
            </div>
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-lg q-py-md text-center' style='line-height: 24px'>
                All credentials and tokens are stored locally on your computer in <span class='monospace text-grey-3'>stream.json</span>.
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Navegue pelas suas bibliotecas de streaming, pesquise faixas ou cole links do <b>Spotify</b>, <b>TIDAL</b>, <b>SoundCloud</b>, <b>Bandcamp</b> e <b>YouTube</b>, e compare faixas entre plataformas.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Conexões</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <b>Spotify e TIDAL:</b> siga o guia passo a passo exibido na tela para conectar sua conta.<br>
                    <b>SoundCloud e Bandcamp:</b> funcionam imediatamente sem necessidade de login ou credenciais.<br>
                    <b>YouTube:</b> já funciona sem chave, ou opcionalmente informe uma chave da YouTube Data API v3.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Busca e Links</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Digite uma música, artista ou álbum na barra lateral esquerda, ou cole uma URL direta da plataforma (faixa, álbum, playlist, artista ou link privado do SoundCloud) e pressione <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Enter</span></q-badge>.
                </div>
            </div>
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-lg q-py-md text-center' style='line-height: 24px'>
                Todas as credenciais e tokens ficam salvos apenas localmente no seu computador em <span class='monospace text-grey-3'>stream.json</span>.
            </div>
            </template>
        </div>

        <!-- Page 2 -->
        <div v-if='page == 1'>
            <template v-if='locale !== "pt-BR"'>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Cross-Matching</div>
                <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Click <q-icon name='mdi-magnify-scan' class='text-primary'></q-icon> on any track — or select target platforms at the top right and click <b>Check all</b> — to find matching tracks across other connected platforms.<br>
                    <q-badge color='primary' text-color='black'>ISRC</q-badge> matches are exact recording matches; <q-badge color='amber-4' text-color='black'>Name · %</q-badge> matches compare title, artist and duration.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Playback & Quality</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Double-click a track or click its cover art to play it in the built-in player dock. For <b>TIDAL</b>, switch between <b>LOSSLESS (FLAC)</b> and <b>HIGH (320 kbps AAC)</b> in the gear menu <q-icon name='mdi-cog-outline'></q-icon>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Downloads</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Click the download <q-icon name='mdi-download'></q-icon> icon on a track to save the audio into your configured WaxLab DJ Downloads folder (accessible under the <b>WaxLab DJ</b> section in Library's file browser).
                </div>
            </div>
            </template>
            <template v-else>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Comparação Cruzada</div>
                <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Clique em <q-icon name='mdi-magnify-scan' class='text-primary'></q-icon> em qualquer faixa — ou selecione as plataformas no topo direito e clique em <b>Verificar tudo</b> — para localizar a faixa nas outras plataformas conectadas.<br>
                    Correspondências por <q-badge color='primary' text-color='black'>ISRC</q-badge> são exatas; <q-badge color='amber-4' text-color='black'>Nome · %</q-badge> compara título, artista e duração.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Reprodução e Qualidade</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Dê duplo clique em uma faixa ou clique na capa para reproduzir no player integrado. No <b>TIDAL</b>, alterne entre <b>LOSSLESS (FLAC)</b> e <b>HIGH (320 kbps AAC)</b> no menu de engrenagem <q-icon name='mdi-cog-outline'></q-icon>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Downloads</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Clique no ícone de download <q-icon name='mdi-download'></q-icon> em uma faixa para salvar o áudio na pasta de Downloads do WaxLab DJ (acessível na seção <b>WaxLab DJ</b> do explorador de arquivos da Biblioteca).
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
