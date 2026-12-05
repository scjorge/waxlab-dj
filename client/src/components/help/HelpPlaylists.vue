<!-- Help dialog content for the playlists screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com Playlists' : 'Getting started with Playlists' }}</div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Organize your tracks in folders, playlists and smart playlists that update themselves.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Create</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>New Folder</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>New Playlist</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>New Smart Playlist</span></q-badge>. Use <b>Rename / Move</b> to reorganize, <b>Duplicate playlist</b> to copy, and <q-badge outline color='primary'><span class='text-grey-3'>Import M3U8</span></q-badge> / <q-badge outline color='primary'><span class='text-grey-3'>Export M3U8</span></q-badge> to exchange playlists with other DJ software.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Add Tracks</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Right-click tracks in <b>Library</b>, <b>Tag</b> or <b>Explorer</b> &rarr; <b>Add to Playlist</b>, or open the <b>Explorer</b> panel inside Playlists and drag tracks into the active playlist.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Order</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Sort by any column and click <b>Save order</b> to keep it. Reorder mode: <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↑</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↓</span></q-badge> (or <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>J</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge>) to move, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>C</span></q-badge> to confirm, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> to cancel.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Smart Playlists</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Build rules (genre, BPM, key, energy, mood...) with <q-badge outline color='primary'><span class='text-grey-3'>Match ALL (AND)</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Match ANY (OR)</span></q-badge>, plus sorting and an optional limit. The list refreshes automatically; <b>Save as static playlist</b> freezes the current result.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Organize suas faixas em pastas, playlists e playlists inteligentes que se atualizam sozinhas.
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Criar</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    <q-badge outline color='primary'><span class='text-grey-3'>Nova Pasta</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Nova Playlist</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Nova Playlist Inteligente</span></q-badge>. Use <b>Renomear / Mover</b> para reorganizar, <b>Duplicar playlist</b> para copiar e <q-badge outline color='primary'><span class='text-grey-3'>Importar M3U8</span></q-badge> / <q-badge outline color='primary'><span class='text-grey-3'>Exportar M3U8</span></q-badge> para trocar playlists com outros softwares de DJ.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Adicionar</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Clique com o botão direito nas faixas da <b>Biblioteca</b>, do <b>Tag</b> ou do <b>Explorer</b> &rarr; <b>Adicionar à Playlist</b>, ou abra o painel <b>Explorer</b> dentro de Playlists e arraste as faixas para a playlist ativa.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Ordem</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Ordene por qualquer coluna e clique em <b>Aplicar ordem</b> para manter. Modo de reordenar: <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↑</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↓</span></q-badge> (ou <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>J</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge>) para mover, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>C</span></q-badge> para confirmar, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> para cancelar.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Inteligentes</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Monte regras (gênero, BPM, tom, energia, mood...) com <q-badge outline color='primary'><span class='text-grey-3'>Todas as regras (E)</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Qualquer regra (OU)</span></q-badge>, além de ordenação e limite opcional. A lista se atualiza sozinha; <b>Salvar como playlist fixa</b> congela o resultado atual.
                </div>
            </div>
            </template>
        </div>
        <!-- Page 2 -->
        <div v-if='page == 1'>
            <template v-if='locale !== "pt-BR"'>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Auto-play</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Plays the next track of the playlist automatically when the current one ends.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Harmony</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Highlights tracks that mix well with the playing track: <q-badge outline color='primary'><span class='text-grey-3'>Compatible Key + BPM</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Compatible Key</span></q-badge> (Camelot wheel).
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Similarity</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Highlights tracks that sound like the playing track. Mode <q-badge outline color='primary'><span class='text-grey-3'>Sound</span></q-badge> uses pure audio similarity (great together with Harmony); <q-badge outline color='primary'><span class='text-grey-3'>DJ</span></q-badge> combines sound, BPM, key and energy. Set a minimum similarity or sort the playlist by it. Requires tracks analyzed in <b>Library</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Cleanup</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Badges warn about <b>duplicates</b> and <b>missing files</b> on disk; click them to remove those entries in one go.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Actions</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Right-click a track to <b>Send to Edit</b> (open a project first), <b>Open in Library</b>, <b>Reveal in Explorer</b>, move or duplicate it, or remove it from the playlist.
                </div>
            </div>
            </template>
            <template v-else>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Auto-play</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Toca automaticamente a próxima faixa da playlist quando a atual termina.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Harmonia</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Destaca as faixas que mixam bem com a que está tocando: <q-badge outline color='primary'><span class='text-grey-3'>Tom + BPM compatíveis</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Tom compatível</span></q-badge> (roda Camelot).
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Similaridade</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Destaca as faixas com som parecido com a que está tocando. O modo <q-badge outline color='primary'><span class='text-grey-3'>Som</span></q-badge> usa só a similaridade de áudio (ótimo junto com Harmonia); <q-badge outline color='primary'><span class='text-grey-3'>DJ</span></q-badge> combina som, BPM, tom e energia. Defina a similaridade mínima ou ordene a playlist por ela. Exige faixas analisadas na <b>Biblioteca</b>.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Limpeza</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Selos avisam sobre <b>duplicadas</b> e <b>arquivos ausentes</b> no disco; clique neles para remover essas entradas de uma vez.
                </div>
            </div>
            <div class='row' style='width: 92%; margin-left: 6%'>
                <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Ações</div>
                <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                    Clique com o botão direito numa faixa para <b>Enviar para Edit</b> (abra um projeto antes), <b>Abrir na Biblioteca</b>, <b>Revelar no Explorer</b>, mover ou duplicar, ou remover da playlist.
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
