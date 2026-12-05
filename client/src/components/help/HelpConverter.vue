<!-- Help dialog content for the converter screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Conversor' : 'Getting started with Converter' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>1 / 1</span>
            </q-badge>
        </div>

        <template v-if='locale !== "pt-BR"'>
        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
            Batch convert audio files between formats using <b>FFmpeg</b> while preserving tags and album artwork.
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Formats</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Supports <q-badge outline color='primary'><span class='text-grey-3'>MP3 (320 / 256 / 192 / V0)</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>FLAC</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>WAV / AIFF (16 & 24-bit)</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>M4A AAC</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>OGG</span></q-badge> and
                <q-badge outline color='primary'><span class='text-grey-3'>Opus</span></q-badge>.
            </div>
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Profiles & Options</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Configure <b>Sample Rate</b> (44.1 / 48 / 96 kHz), <b>Channels</b> (Stereo / Mono), optional <b>Output Folder</b>, <b>Skip same format</b>, and what to do with <b>Original files</b> (Keep, Trash, or Delete).<br>
                Use saved profiles directly from the <b>Tools</b> menu in <b>Tag</b>.
            </div>
        </div>
        </template>
        <template v-else>
        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
            Converta arquivos de áudio em lote entre formatos usando <b>FFmpeg</b>, preservando todas as tags e a capa do álbum.
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Formatos</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Suporta <q-badge outline color='primary'><span class='text-grey-3'>MP3 (320 / 256 / 192 / V0)</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>FLAC</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>WAV / AIFF (16 & 24-bit)</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>M4A AAC</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>OGG</span></q-badge> e
                <q-badge outline color='primary'><span class='text-grey-3'>Opus</span></q-badge>.
            </div>
        </div>
        <div class='row' style='width: 92%; margin-left: 6%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Perfis e Opções</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Configure <b>Taxa de amostragem</b> (44.1 / 48 / 96 kHz), <b>Canais</b> (Estéreo / Mono), <b>Pasta de saída</b> opcional, <b>Ignorar mesmo formato</b> e o destino dos <b>Arquivos originais</b> (Manter, Lixeira ou Excluir).<br>
                Use os perfis salvos diretamente pelo menu <b>Ferramentas</b> do <b>Tag</b>.
            </div>
        </div>
        </template>
    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const { locale } = useI18n();
</script>
