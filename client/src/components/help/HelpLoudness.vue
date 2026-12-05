<!-- Help dialog content for the loudness screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com Loudness' : 'Getting started with Loudness' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>

        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Measure integrated loudness (<q-badge outline color='primary'><span class='text-uppercase text-grey-3'>EBU R128 / ITU-R BS.1770</span></q-badge>), true peak and dynamic range, write <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ReplayGain</span></q-badge> tags, or normalize audio volume directly.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Target Loudness</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Choose a standard target or enter any custom LUFS value:<br>
                    <q-badge color='grey-9'><span class='text-grey-2'>-18 LUFS</span></q-badge> ReplayGain 2.0 &nbsp;·&nbsp;
                    <q-badge color='grey-9'><span class='text-grey-2'>-23 LUFS</span></q-badge> EBU R128 &nbsp;·&nbsp;
                    <q-badge color='grey-9'><span class='text-grey-2'>-14 LUFS</span></q-badge> Streaming
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Gain Modes</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track</span></q-badge> calculates gain individually per track.<br>
                    <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album (folder)</span></q-badge> treats each folder as one album, preserving relative volume differences between tracks.<br>
                    <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track + Album</span></q-badge> calculates and writes both sets of tags.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Options</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <b>Prevent clipping (true peak):</b> caps positive gain so peaks never exceed 0 dBTP.<br>
                    <b>Skip already tagged:</b> skips files that already have ReplayGain tags.<br>
                    <b>Analyze only (dry run):</b> measures loudness and shows results without writing tags or modifying audio.
                </div>
            </div>
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>
                Writes <span class='monospace text-grey-3'>REPLAYGAIN_TRACK/ALBUM_GAIN/PEAK</span> tags (and <span class='monospace text-grey-3'>R128_*</span> header/tags for Opus).
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Meça o loudness integrado (<q-badge outline color='primary'><span class='text-uppercase text-grey-3'>EBU R128 / ITU-R BS.1770</span></q-badge>), true peak e faixa dinâmica, grave tags <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ReplayGain</span></q-badge> ou normalize o volume do áudio diretamente.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Loudness Alvo</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Escolha um padrão ou informe qualquer valor em LUFS:<br>
                    <q-badge color='grey-9'><span class='text-grey-2'>-18 LUFS</span></q-badge> ReplayGain 2.0 &nbsp;·&nbsp;
                    <q-badge color='grey-9'><span class='text-grey-2'>-23 LUFS</span></q-badge> EBU R128 &nbsp;·&nbsp;
                    <q-badge color='grey-9'><span class='text-grey-2'>-14 LUFS</span></q-badge> Streaming
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Modos de Ganho</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Faixa</span></q-badge> calcula o ganho individualmente para cada música.<br>
                    <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Álbum (pasta)</span></q-badge> trata cada pasta como um álbum, preservando as diferenças relativas de volume entre as faixas.<br>
                    <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Faixa + Álbum</span></q-badge> calcula e grava ambos os conjuntos de tags.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Opções</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <b>Evitar clipping (true peak):</b> limita o ganho positivo para que os picos não ultrapassem 0 dBTP.<br>
                    <b>Pular já tagueadas:</b> ignora arquivos que já possuem tags ReplayGain.<br>
                    <b>Apenas analisar:</b> mede o loudness e exibe os resultados sem gravar tags nem alterar o áudio.
                </div>
            </div>
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>
                Grava tags <span class='monospace text-grey-3'>REPLAYGAIN_TRACK/ALBUM_GAIN/PEAK</span> (e <span class='monospace text-grey-3'>R128_*</span> para Opus).
            </div>
            </template>
        </div>

        <!-- Page 2 -->
        <div v-if='page == 1'>
            <template v-if='locale !== "pt-BR"'>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Change Volume</div>
                <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Besides writing ReplayGain tags, you can apply the gain directly to the audio files so every player and DJ app plays them at the target loudness.<br>
                    <b>Formats:</b> MP3 is adjusted losslessly in 1.5 dB steps; WAV / AIFF / FLAC precisely; Opus via header gain; M4A and OGG Vorbis receive tags only.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Backup</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Keep <b>Backup originals first</b> enabled to copy original files into <span class='monospace text-grey-3'>_onetagger_backup</span> inside the selected folder before modifying audio. Without backup, audio changes cannot be undone.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Results Table</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <b>Loudness (LUFS):</b> integrated loudness &nbsp;·&nbsp;
                    <b>Range (LU):</b> loudness range &nbsp;·&nbsp;
                    <b>True peak (dBTP):</b> highlighted in red if above 0 dBTP &nbsp;·&nbsp;
                    <b>Track / Album gain (dB):</b> teal for cut, amber for boost.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Alterar Volume</div>
                <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Além de gravar tags ReplayGain, você pode aplicar o ganho diretamente aos arquivos de áudio para que qualquer player ou software de DJ reproduza no volume alvo.<br>
                    <b>Formatos:</b> MP3 é ajustado sem perdas em passos de 1,5 dB; WAV / AIFF / FLAC com precisão; Opus pelo ganho de cabeçalho; M4A e OGG Vorbis recebem apenas tags.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Backup</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Mantenha <b>Fazer backup dos originais antes</b> ativado para copiar os arquivos originais para <span class='monospace text-grey-3'>_onetagger_backup</span> dentro da pasta selecionada antes de alterar o áudio. Sem backup, a alteração não pode ser desfeita.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tabela de Resultados</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <b>Loudness (LUFS):</b> loudness integrado &nbsp;·&nbsp;
                    <b>Faixa (LU):</b> faixa dinâmica &nbsp;·&nbsp;
                    <b>True peak (dBTP):</b> destacado em vermelho se acima de 0 dBTP &nbsp;·&nbsp;
                    <b>Ganho faixa / álbum (dB):</b> verde para redução, âmbar para aumento.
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
