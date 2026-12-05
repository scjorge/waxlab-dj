<!-- Help dialog content for the converter screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Converter', 'Primeiros passos com o Conversor')" :page='page' :pages='pages' />

        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Batch convert audio files between formats using', ' Converta arquivos de áudio em lote entre formatos usando') }} <b>FFmpeg</b>{{ tr(' while preserving tags and album artwork. ', ', preservando todas as tags e a capa do álbum. ') }}</div>
        <HelpRow :title="tr('Formats', 'Formatos')">{{ tr(' Supports', ' Suporta') }} <q-badge outline color='primary'><span class='text-grey-3'>MP3 (320 / 256 / 192 / V0)</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>FLAC</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>WAV / AIFF (16 & 24-bit)</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>M4A AAC</span></q-badge>,
                <q-badge outline color='primary'><span class='text-grey-3'>OGG</span></q-badge> {{ tr('and', 'e') }}
                <q-badge outline color='primary'><span class='text-grey-3'>Opus</span></q-badge>.
            </HelpRow>
        <HelpRow :title="tr('Profiles & Options', 'Perfis e Opções')">
                Configure <b>{{ tr('Sample Rate', 'Taxa de amostragem') }}</b> (44.1 / 48 / 96 kHz), <b>{{ tr('Channels', 'Canais') }}</b> {{ tr('(Stereo / Mono), optional', '(Estéreo / Mono),') }} <b>{{ tr('Output Folder', 'Pasta de saída') }}</b>{{ tr(',', ' opcional,') }} <b>{{ tr('Skip same format', 'Ignorar mesmo formato') }}</b>{{ tr(', and what to do with', ' e o destino dos') }} <b>{{ tr('Original files', 'Arquivos originais') }}</b> {{ tr('(Keep, Trash, or Delete).', '(Manter, Lixeira ou Excluir).') }}<br>
                {{ tr('Use saved profiles directly from the', 'Use os perfis salvos diretamente pelo menu') }} <b>{{ tr('Tools', 'Ferramentas') }}</b> {{ tr('menu in', 'do') }} <b>Tag</b>.
            </HelpRow>
        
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
