<!-- Help dialog content for the edit screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Edit' : 'Getting started with Edit' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Multitrack editor for DJ edits, mashups and mixes: arrange clips from your library on a timeline and export a mixdown.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Projects</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Edit opens on the project list: create, rename, delete and organize projects into folders (grid or list view). Optionally <b>copy imported audio into the project folder</b> so it keeps working if the originals move. Projects save automatically; the <b>Projects</b> button returns to the list and frees the memory used by the project.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tracks &amp; Clips</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Add Track</span></q-badge> creates a track, <q-badge outline color='primary'><span class='text-grey-3'>Add Clip</span></q-badge> opens the file picker, or drag tracks from the Library panel onto the timeline (double-click adds to the active track). <b>Open in Edit</b> from Tag and <b>Send to Edit</b> from Playlists also work.<br>Each track has volume, pan, <b>Mute</b> and <b>Solo</b>. Move clips, trim their edges, drag the fade handles, split, duplicate, copy and paste.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Timeline</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Set the project <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> (type it or tap <q-badge outline color='primary'><span class='text-grey-3'>TAP</span></q-badge>), the grid division and <q-badge outline color='primary'><span class='text-grey-3'>Snap</span></q-badge>. Toggle the metronome, select a range on the ruler and loop it. Zoom with <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>-</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> (fit) and scroll the tracks vertically with <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + scroll.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Editor multipista para edits, mashups e mixes de DJ: organize clips da sua biblioteca numa linha do tempo e exporte um mixdown.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Projetos</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    O Edit abre na lista de projetos: crie, renomeie, exclua e organize projetos em pastas (grade ou lista). Opcionalmente <b>copie o áudio importado para a pasta do projeto</b>, assim ele continua funcionando se os originais mudarem de lugar. Os projetos salvam sozinhos; o botão <b>Projetos</b> volta para a lista e libera a memória usada pelo projeto.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Faixas e Clips</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Nova Faixa</span></q-badge> cria uma faixa, <q-badge outline color='primary'><span class='text-grey-3'>Adicionar Clip</span></q-badge> abre o seletor de arquivos, ou arraste faixas do painel da Biblioteca para a linha do tempo (duplo clique adiciona na faixa ativa). <b>Abrir no Edit</b> pelo Tag e <b>Enviar para Edit</b> pelas Playlists também funcionam.<br>Cada faixa tem volume, pan, <b>Mudo</b> e <b>Solo</b>. Mova clips, corte as bordas, arraste as alças de fade, divida, duplique, copie e cole.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Linha do tempo</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Defina o <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> do projeto (digitando ou batendo em <q-badge outline color='primary'><span class='text-grey-3'>TAP</span></q-badge>), a divisão do grid e o <q-badge outline color='primary'><span class='text-grey-3'>Snap</span></q-badge>. Ligue o metrônomo, selecione um trecho na régua e faça loop. Zoom com <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>-</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> (ajustar) e role as faixas na vertical com <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + rolagem.
                </div>
            </div>
            </template>
        </div>
        <!-- Page 2 -->
        <div v-if='page == 1'>
            <template v-if='locale !== "pt-BR"'>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tempo &amp; Pitch</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Change a clip's <q-badge outline color='primary'><span class='text-grey-3'>Clip BPM</span></q-badge> to time-stretch it to the project tempo (or let the app detect the BPM). <q-badge outline color='primary'><span class='text-grey-3'>Keep Pitch</span></q-badge> preserves the original pitch. Click the clip's key to transpose it in semitones.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Clip FX</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Per clip: <q-badge outline color='primary'><span class='text-grey-3'>Gain</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Loudness (-14 LUFS)</span></q-badge>, 3-band EQ, high-pass / low-pass filters, <q-badge outline color='primary'><span class='text-grey-3'>Comp</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Delay</span></q-badge> and <q-badge outline color='primary'><span class='text-grey-3'>Reverb</span></q-badge>. Double-click a slider to reset it.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Stems</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Separate a clip into <q-badge outline color='primary'><span class='text-grey-3'>Vocals</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Drums</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Bass</span></q-badge> and <q-badge outline color='primary'><span class='text-grey-3'>Other</span></q-badge>: each stem lands on its own track and the original track is muted.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Export</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Export Mixdown</span></q-badge> (<q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Shift</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>R</span></q-badge>) renders every audible track (respecting Mute / Solo) to the chosen format, file name and folder, with optional <b>Normalize Master (-14 LUFS)</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Memory</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Audio is loaded on demand around the playhead and waveforms come from lightweight peaks, so big projects stay light. The first jump to a region that was not loaded yet may take a moment.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tempo e Pitch</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Altere o <q-badge outline color='primary'><span class='text-grey-3'>BPM Clip</span></q-badge> para esticar o clip até o andamento do projeto (ou deixe o app detectar o BPM). <q-badge outline color='primary'><span class='text-grey-3'>Manter Tom</span></q-badge> preserva o tom original. Clique no tom do clip para transpor em semitons.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>FX do Clip</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Por clip: <q-badge outline color='primary'><span class='text-grey-3'>Ganho</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Loudness (-14 LUFS)</span></q-badge>, EQ de 3 bandas, filtros passa-altas / passa-baixas, <q-badge outline color='primary'><span class='text-grey-3'>Comp</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Delay</span></q-badge> e <q-badge outline color='primary'><span class='text-grey-3'>Reverb</span></q-badge>. Duplo clique num controle volta ao padrão.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Stems</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Separe um clip em <q-badge outline color='primary'><span class='text-grey-3'>Vocais</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Bateria</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Baixo</span></q-badge> e <q-badge outline color='primary'><span class='text-grey-3'>Outros</span></q-badge>: cada stem vai para uma faixa própria e a faixa original fica muda.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Exportar</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Exportar Mixdown</span></q-badge> (<q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Shift</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>R</span></q-badge>) renderiza todas as faixas audíveis (respeitando Mudo / Solo) no formato, nome e pasta escolhidos, com <b>Normalizar Master (-14 LUFS)</b> opcional.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Memória</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    O áudio é carregado sob demanda perto do cursor de reprodução e as waveforms usam picos leves, então projetos grandes continuam leves. O primeiro salto para um trecho ainda não carregado pode levar um instante.
                </div>
            </div>
            </template>
        </div>
        <!-- Page 3 -->
        <div v-if='page == 2'>
            <template v-if='locale !== "pt-BR"'>
            <div class='row q-mt-lg text-subtitle2 text-grey-4' style='width: 94%; margin-left: 4%; line-height: 26px'>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Transport &amp; View</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Space</span></q-badge> — Play / Pause</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>0 / Home</span></q-badge> — Stop &amp; go to start</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>L</span></q-badge> — Loop</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge> — Metronome</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+ / -</span></q-badge> — Zoom in / out</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> — Fit project</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt/Cmd + scroll</span></q-badge> — Scroll tracks</div>
                </div>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Editing</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + A</span></q-badge> — Select all</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + C / X / V</span></q-badge> — Copy / Cut / Paste</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + E</span></q-badge> — Split</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + D</span></q-badge> — Duplicate</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Del</span></q-badge> — Delete selection</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> — Clear selection</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Z</span></q-badge> — Undo</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + Z</span></q-badge> — Redo</div>
                </div>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Tracks &amp; Project</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + T</span></q-badge> — Add track</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>M / S</span></q-badge> — Mute / Solo active track</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 1 / 2</span></q-badge> — Finer / coarser grid</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 4</span></q-badge> — Snap to grid</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + S</span></q-badge> — Save project</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + R</span></q-badge> — Export mixdown</div>
                </div>
            </div>
            </template>
            <template v-else>
            <div class='row q-mt-lg text-subtitle2 text-grey-4' style='width: 94%; margin-left: 4%; line-height: 26px'>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Transporte e Zoom</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Espaço</span></q-badge> — Tocar / Pausar</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>0 / Home</span></q-badge> — Parar e voltar ao início</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>L</span></q-badge> — Loop</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge> — Metrônomo</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+ / -</span></q-badge> — Zoom +/-</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> — Ajustar projeto</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt/Cmd + rolagem</span></q-badge> — Rolar faixas</div>
                </div>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Edição</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + A</span></q-badge> — Selecionar tudo</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + C / X / V</span></q-badge> — Copiar / Recortar / Colar</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + E</span></q-badge> — Dividir</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + D</span></q-badge> — Duplicar</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Del</span></q-badge> — Apagar seleção</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> — Limpar seleção</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Z</span></q-badge> — Desfazer</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + Z</span></q-badge> — Refazer</div>
                </div>
                <div class='col-4 q-px-sm'>
                    <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Faixas e Projeto</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + T</span></q-badge> — Nova faixa</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>M / S</span></q-badge> — Mudo / Solo da faixa ativa</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 1 / 2</span></q-badge> — Grid mais fino / mais largo</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 4</span></q-badge> — Alinhar ao grid</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + S</span></q-badge> — Salvar projeto</div>
                    <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + R</span></q-badge> — Exportar mixdown</div>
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
