<!-- Help dialog content for the loudness screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Loudness', 'Primeiros passos com Loudness')" :page='page' :pages='pages' />

        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Measure integrated loudness (', ' Meça o loudness integrado (') }}<HelpOpt>EBU R128 / ITU-R BS.1770</HelpOpt>{{ tr('), true peak and dynamic range, write', '), true peak e faixa dinâmica, grave tags') }} <HelpOpt>ReplayGain</HelpOpt> {{ tr('tags, or normalize audio volume directly. ', 'ou normalize o volume do áudio diretamente. ') }}</div>
            <HelpRow :title="tr('Target Loudness', 'Loudness Alvo')">{{ tr(' Choose a standard target or enter any custom LUFS value:', ' Escolha um padrão ou informe qualquer valor em LUFS:') }}<br>
                    <q-badge color='grey-9'><span class='text-grey-2'>-18 LUFS</span></q-badge> ReplayGain 2.0 &nbsp;·&nbsp;
                    <q-badge color='grey-9'><span class='text-grey-2'>-23 LUFS</span></q-badge> EBU R128 &nbsp;·&nbsp;
                    <q-badge color='grey-9'><span class='text-grey-2'>-14 LUFS</span></q-badge> Streaming
                </HelpRow>
            <HelpRow :title="tr('Gain Modes', 'Modos de Ganho')">
                    <HelpOpt>{{ tr('Track', 'Faixa') }}</HelpOpt> {{ tr('calculates gain individually per track.', 'calcula o ganho individualmente para cada música.') }}<br>
                    <HelpOpt>{{ tr('Album (folder)', 'Álbum (pasta)') }}</HelpOpt> {{ tr('treats each folder as one album, preserving relative volume differences between tracks.', 'trata cada pasta como um álbum, preservando as diferenças relativas de volume entre as faixas.') }}<br>
                    <HelpOpt>{{ tr('Track + Album', 'Faixa + Álbum') }}</HelpOpt> {{ tr('calculates and writes both sets of tags. ', 'calcula e grava ambos os conjuntos de tags. ') }}</HelpRow>
            <HelpRow :title="tr('Options', 'Opções')">
                    <b>{{ tr('Prevent clipping (true peak):', 'Evitar clipping (true peak):') }}</b> {{ tr('caps positive gain so peaks never exceed 0 dBTP.', 'limita o ganho positivo para que os picos não ultrapassem 0 dBTP.') }}<br>
                    <b>{{ tr('Skip already tagged:', 'Pular já tagueadas:') }}</b> {{ tr('skips files that already have ReplayGain tags.', 'ignora arquivos que já possuem tags ReplayGain.') }}<br>
                    <b>{{ tr('Analyze only (dry run):', 'Apenas analisar:') }}</b> {{ tr('measures loudness and shows results without writing tags or modifying audio. ', 'mede o loudness e exibe os resultados sem gravar tags nem alterar o áudio. ') }}</HelpRow>
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>{{ tr(' Writes', ' Grava tags') }} <span class='monospace text-grey-3'>REPLAYGAIN_TRACK/ALBUM_GAIN/PEAK</span> {{ tr('tags (and', '(e') }} <span class='monospace text-grey-3'>R128_*</span> {{ tr('header/tags for Opus). ', 'para Opus). ') }}</div>
            
        </div>

        <!-- Page 2 -->
        <div v-if='page == 1'>
            <HelpRow :title="tr('Change Volume', 'Alterar Volume')" first>{{ tr(' Besides writing ReplayGain tags, you can apply the gain directly to the audio files so every player and DJ app plays them at the target loudness.', ' Além de gravar tags ReplayGain, você pode aplicar o ganho diretamente aos arquivos de áudio para que qualquer player ou software de DJ reproduza no volume alvo.') }}<br>
                    <b>{{ tr('Formats:', 'Formatos:') }}</b> {{ tr('MP3 is adjusted losslessly in 1.5 dB steps; WAV / AIFF / FLAC precisely; Opus via header gain; M4A and OGG Vorbis receive tags only. ', 'MP3 é ajustado sem perdas em passos de 1,5 dB; WAV / AIFF / FLAC com precisão; Opus pelo ganho de cabeçalho; M4A e OGG Vorbis recebem apenas tags. ') }}</HelpRow>
            <HelpRow title='Backup'>{{ tr(' Keep', ' Mantenha') }} <b>{{ tr('Backup originals first', 'Fazer backup dos originais antes') }}</b> {{ tr('enabled to copy original files into', 'ativado para copiar os arquivos originais para') }} <span class='monospace text-grey-3'>_onetagger_backup</span> {{ tr('inside the selected folder before modifying audio. Without backup, audio changes cannot be undone. ', 'dentro da pasta selecionada antes de alterar o áudio. Sem backup, a alteração não pode ser desfeita. ') }}</HelpRow>
            <HelpRow :title="tr('Results Table', 'Tabela de Resultados')">
                    <b>Loudness (LUFS):</b> {{ tr('integrated loudness \u00a0·\u00a0', 'loudness integrado \u00a0·\u00a0') }}
                    <b>{{ tr('Range (LU):', 'Faixa (LU):') }}</b> {{ tr('loudness range \u00a0·\u00a0', 'faixa dinâmica \u00a0·\u00a0') }}
                    <b>True peak (dBTP):</b> {{ tr('highlighted in red if above 0 dBTP \u00a0·\u00a0', 'destacado em vermelho se acima de 0 dBTP \u00a0·\u00a0') }}
                    <b>{{ tr('Track / Album gain (dB):', 'Ganho faixa / álbum (dB):') }}</b> {{ tr('teal for cut, amber for boost. ', 'verde para redução, âmbar para aumento. ') }}</HelpRow>
            
        </div>
    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import HelpHeader from './HelpHeader.vue';
import HelpOpt from './HelpOpt.vue';
import HelpRow from './HelpRow.vue';
import { useHelpText } from './helpText';

defineProps<{ page: number; pages: number }>();

const tr = useHelpText();
</script>
