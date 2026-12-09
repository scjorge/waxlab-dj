<!-- Help dialog content for the edit screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Edit', 'Primeiros passos com o Edit')" :page='page' :pages='pages' />
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 wl-text-1 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Multitrack editor for DJ edits, mashups and mixes: arrange clips from your library on a timeline and export a mixdown. ', ' Editor multipista para edits, mashups e mixes de DJ: organize clips da sua biblioteca numa linha do tempo e exporte um mixdown. ') }}</div>
            <HelpRow :title="tr('Projects', 'Projetos')">{{ tr(' Edit opens on the project list: create, rename, delete and organize projects into folders (grid or list view). Optionally', ' O Edit abre na lista de projetos: crie, renomeie, exclua e organize projetos em pastas (grade ou lista). Opcionalmente') }} <b>{{ tr('copy imported audio into the project folder', 'copie o áudio importado para a pasta do projeto') }}</b>{{ tr(' so it keeps working if the originals move. Projects save automatically; the', ', assim ele continua funcionando se os originais mudarem de lugar. Os projetos salvam sozinhos; o botão') }} <b>{{ tr('Projects', 'Projetos') }}</b> {{ tr('button returns to the list and frees the memory used by the project. ', 'volta para a lista e libera a memória usada pelo projeto. ') }}</HelpRow>
            <HelpRow :title="tr('Tracks & Clips', 'Faixas e Clips')">
                    <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Add Track', 'Nova Faixa') }}</span></q-badge> {{ tr('creates a track,', 'cria uma faixa,') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Add Clip', 'Adicionar Clip') }}</span></q-badge> {{ tr('opens the file picker, or drag tracks from the Library panel onto the timeline (double-click adds to the active track).', 'abre o seletor de arquivos, ou arraste faixas do painel da Biblioteca para a linha do tempo (duplo clique adiciona na faixa ativa).') }} <b>{{ tr('Open in Edit', 'Abrir no Edit') }}</b> {{ tr('from Studio and', 'pelo Studio e') }} <b>{{ tr('Send to Edit', 'Enviar para Edit') }}</b> {{ tr('from Playlists also work.', 'pelas Playlists também funcionam.') }}<br>{{ tr('Each track has volume, pan,', 'Cada faixa tem volume, pan,') }} <b>{{ tr('Mute', 'Mudo') }}</b> {{ tr('and', 'e') }} <b>Solo</b>{{ tr('. Move clips, trim their edges, drag the fade handles, split, duplicate, copy and paste. ', '. Mova clips, corte as bordas, arraste as alças de fade, divida, duplique, copie e cole. ') }}</HelpRow>
            <HelpRow :title="tr('Timeline', 'Linha do tempo')">{{ tr(' Set the project', ' Defina o') }} <q-badge outline color='primary'><span class='wl-text-1'>BPM</span></q-badge> {{ tr('(type it or tap', 'do projeto (digitando ou batendo em') }} <q-badge outline color='primary'><span class='wl-text-1'>TAP</span></q-badge>{{ tr('), the grid division and', '), a divisão do grid e o') }} <q-badge outline color='primary'><span class='wl-text-1'>Snap</span></q-badge>{{ tr('. Toggle the metronome, select a range on the ruler and loop it. Zoom with', '. Ligue o metrônomo, selecione um trecho na régua e faça loop. Zoom com') }} <HelpKey>+</HelpKey> <HelpKey>-</HelpKey> / <HelpKey>W</HelpKey> {{ tr('(fit) and scroll the tracks vertically with', '(ajustar) e role as faixas na vertical com') }} <HelpKey>Alt</HelpKey> / <HelpKey>Cmd</HelpKey> {{ tr('+ scroll. ', '+ rolagem. ') }}</HelpRow>
            
        </div>
        <!-- Page 2 -->
        <div v-if='page == 1'>
            <HelpRow :title="tr('Tempo & Pitch', 'Tempo e Pitch')">{{ tr(' Change a clip\'s', ' Altere o') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Clip BPM', 'BPM Clip') }}</span></q-badge> {{ tr('to time-stretch it to the project tempo (or let the app detect the BPM).', 'para esticar o clip até o andamento do projeto (ou deixe o app detectar o BPM).') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Keep Pitch', 'Manter Tom') }}</span></q-badge> {{ tr('preserves the original pitch. Click the clip\'s key to transpose it in semitones. ', 'preserva o tom original. Clique no tom do clip para transpor em semitons. ') }}</HelpRow>
            <HelpRow :title="tr('Clip FX', 'FX do Clip')">{{ tr(' Per clip:', ' Por clip:') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Gain', 'Ganho') }}</span></q-badge>, <q-badge outline color='primary'><span class='wl-text-1'>Loudness (-14 LUFS)</span></q-badge>{{ tr(', 3-band EQ, high-pass / low-pass filters,', ', EQ de 3 bandas, filtros passa-altas / passa-baixas,') }} <q-badge outline color='primary'><span class='wl-text-1'>Comp</span></q-badge>, <q-badge outline color='primary'><span class='wl-text-1'>Delay</span></q-badge> {{ tr('and', 'e') }} <q-badge outline color='primary'><span class='wl-text-1'>Reverb</span></q-badge>{{ tr('. Double-click a slider to reset it. ', '. Duplo clique num controle volta ao padrão. ') }}</HelpRow>
            <HelpRow title='Stems'>{{ tr(' Separate a clip into', ' Separe um clip em') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Vocals', 'Vocais') }}</span></q-badge>, <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Drums', 'Bateria') }}</span></q-badge>, <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Bass', 'Baixo') }}</span></q-badge> {{ tr('and', 'e') }} <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Other', 'Outros') }}</span></q-badge>{{ tr(': each stem lands on its own track and the original track is muted. ', ': cada stem vai para uma faixa própria e a faixa original fica muda. ') }}</HelpRow>
            <HelpRow :title="tr('Export', 'Exportar')">
                    <q-badge outline color='primary'><span class='wl-text-1'>{{ tr('Export Mixdown', 'Exportar Mixdown') }}</span></q-badge> (<HelpKey>Cmd</HelpKey> + <HelpKey>Shift</HelpKey> + <HelpKey>R</HelpKey>{{ tr(') renders every audible track (respecting Mute / Solo) to the chosen format, file name and folder, with optional', ') renderiza todas as faixas audíveis (respeitando Mudo / Solo) no formato, nome e pasta escolhidos, com') }} <b>{{ tr('Normalize Master (-14 LUFS)', 'Normalizar Master (-14 LUFS)') }}</b>{{ tr('. ', ' opcional. ') }}</HelpRow>
            <HelpRow :title="tr('Memory', 'Memória')">{{ tr(' Audio is loaded on demand around the playhead and waveforms come from lightweight peaks, so big projects stay light. The first jump to a region that was not loaded yet may take a moment. ', ' O áudio é carregado sob demanda perto do cursor de reprodução e as waveforms usam picos leves, então projetos grandes continuam leves. O primeiro salto para um trecho ainda não carregado pode levar um instante. ') }}</HelpRow>
            
        </div>
        <!-- Page 3 -->
        <div v-if='page == 2'>
            <div class='row q-mt-lg text-subtitle2 wl-text-1' style='width: 94%; margin-left: 4%; line-height: 26px'>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>{{ tr('Transport & View', 'Transporte e Zoom') }}</div>
                    <div class='q-mb-xs'><HelpKey>{{ tr('Space', 'Espaço') }}</HelpKey> {{ tr('— Play / Pause', '— Tocar / Pausar') }}</div>
                    <div class='q-mb-xs'><HelpKey>0 / Home</HelpKey> {{ tr('— Stop & go to start', '— Parar e voltar ao início') }}</div>
                    <div class='q-mb-xs'><HelpKey>L</HelpKey> — Loop</div>
                    <div class='q-mb-xs'><HelpKey>K</HelpKey> {{ tr('— Metronome', '— Metrônomo') }}</div>
                    <div class='q-mb-xs'><HelpKey>+ / -</HelpKey> {{ tr('— Zoom in / out', '— Zoom +/-') }}</div>
                    <div class='q-mb-xs'><HelpKey>W</HelpKey> {{ tr('— Fit project', '— Ajustar projeto') }}</div>
                    <div class='q-mb-xs'><HelpKey>{{ tr('Alt/Cmd + scroll', 'Alt/Cmd + rolagem') }}</HelpKey> {{ tr('— Scroll tracks', '— Rolar faixas') }}</div>
                </div>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>{{ tr('Editing', 'Edição') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + A</HelpKey> {{ tr('— Select all', '— Selecionar tudo') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + C / X / V</HelpKey> {{ tr('— Copy / Cut / Paste', '— Copiar / Recortar / Colar') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + E</HelpKey> {{ tr('— Split', '— Dividir') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + J</HelpKey> {{ tr('— Join the selected clips of each track (gaps stay silent)', '— Unir os clipes selecionados de cada faixa (os espaços viram silêncio)') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + D</HelpKey> {{ tr('— Duplicate', '— Duplicar') }}</div>
                    <div class='q-mb-xs'><HelpKey>Del</HelpKey> {{ tr('— Delete selection', '— Apagar seleção') }}</div>
                    <div class='q-mb-xs'><HelpKey>Esc</HelpKey> {{ tr('— Clear selection', '— Limpar seleção') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + Z</HelpKey> {{ tr('— Undo', '— Desfazer') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + Shift + Z</HelpKey> {{ tr('— Redo', '— Refazer') }}</div>
                </div>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>{{ tr('Tracks & Project', 'Faixas e Projeto') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + T</HelpKey> {{ tr('— Add track', '— Nova faixa') }}</div>
                    <div class='q-mb-xs'><HelpKey>M / S</HelpKey> {{ tr('— Mute / Solo active track', '— Mudo / Solo da faixa ativa') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + 1 / 2</HelpKey> {{ tr('— Finer / coarser grid', '— Grid mais fino / mais largo') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + 4</HelpKey> {{ tr('— Snap to grid', '— Alinhar ao grid') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + S</HelpKey> {{ tr('— Save project', '— Salvar projeto') }}</div>
                    <div class='q-mb-xs'><HelpKey>Cmd/Ctrl + Shift + R</HelpKey> {{ tr('— Export mixdown', '— Exportar mixdown') }}</div>
                </div>
            </div>
            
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
