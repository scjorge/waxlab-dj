<!-- Help dialog content for the playlists screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Playlists', 'Primeiros passos com Playlists')" :page='page' :pages='pages' />
        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Organize your tracks in folders, playlists and smart playlists that update themselves. ', ' Organize suas faixas em pastas, playlists e playlists inteligentes que se atualizam sozinhas. ') }}</div>
            <HelpRow :title="tr('Create', 'Criar')">
                    <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('New Folder', 'Nova Pasta') }}</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('New Playlist', 'Nova Playlist') }}</span></q-badge> {{ tr('or', 'ou') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('New Smart Playlist', 'Nova Playlist Inteligente') }}</span></q-badge>. Use <b>{{ tr('Rename / Move', 'Renomear / Mover') }}</b> {{ tr('to reorganize,', 'para reorganizar,') }} <b>{{ tr('Duplicate playlist', 'Duplicar playlist') }}</b> {{ tr('to copy, and', 'para copiar e') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Import M3U8', 'Importar M3U8') }}</span></q-badge> / <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Export M3U8', 'Exportar M3U8') }}</span></q-badge> {{ tr('to exchange playlists with other DJ software. ', 'para trocar playlists com outros softwares de DJ. ') }}</HelpRow>
            <HelpRow :title="tr('Add Tracks', 'Adicionar')">{{ tr(' Right-click tracks in', ' Clique com o botão direito nas faixas da') }} <b>{{ tr('Library', 'Biblioteca') }}</b>{{ tr(',', ', do') }} <b>Tag</b> {{ tr('or', 'ou do') }} <b>Explorer</b> &rarr; <b>{{ tr('Add to Playlist', 'Adicionar à Playlist') }}</b>{{ tr(', or open the', ', ou abra o painel') }} <b>Explorer</b> {{ tr('panel inside Playlists and drag tracks into the active playlist. ', 'dentro de Playlists e arraste as faixas para a playlist ativa. ') }}</HelpRow>
            <HelpRow :title="tr('Order', 'Ordem')">{{ tr(' Sort by any column and click', ' Ordene por qualquer coluna e clique em') }} <b>{{ tr('Save order', 'Aplicar ordem') }}</b> {{ tr('to keep it. Reorder mode:', 'para manter. Modo de reordenar:') }} <HelpKey>↑</HelpKey> <HelpKey>↓</HelpKey> {{ tr('(or', '(ou') }} <HelpKey>J</HelpKey> <HelpKey>K</HelpKey>{{ tr(') to move,', ') para mover,') }} <HelpKey>C</HelpKey> {{ tr('to confirm,', 'para confirmar,') }} <HelpKey>Esc</HelpKey> {{ tr('to cancel. ', 'para cancelar. ') }}</HelpRow>
            <HelpRow :title="tr('Smart Playlists', 'Inteligentes')">{{ tr(' Build rules (genre, BPM, key, energy, mood...) with', ' Monte regras (gênero, BPM, tom, energia, mood...) com') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Match ALL (AND)', 'Todas as regras (E)') }}</span></q-badge> {{ tr('or', 'ou') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Match ANY (OR)', 'Qualquer regra (OU)') }}</span></q-badge>{{ tr(', plus sorting and an optional limit. The list refreshes automatically;', ', além de ordenação e limite opcional. A lista se atualiza sozinha;') }} <b>{{ tr('Save as static playlist', 'Salvar como playlist fixa') }}</b> {{ tr('freezes the current result. ', 'congela o resultado atual. ') }}</HelpRow>
            
        </div>
        <!-- Page 2 -->
        <div v-if='page == 1'>
            <HelpRow title='Auto-play'>{{ tr(' Plays the next track of the playlist automatically when the current one ends. ', ' Toca automaticamente a próxima faixa da playlist quando a atual termina. ') }}</HelpRow>
            <HelpRow :title="tr('Harmony', 'Harmonia')">{{ tr(' Highlights tracks that mix well with the playing track:', ' Destaca as faixas que mixam bem com a que está tocando:') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Compatible Key + BPM', 'Tom + BPM compatíveis') }}</span></q-badge> {{ tr('or', 'ou') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Compatible Key', 'Tom compatível') }}</span></q-badge> {{ tr('(Camelot wheel). ', '(roda Camelot). ') }}</HelpRow>
            <HelpRow :title="tr('Similarity', 'Similaridade')">{{ tr(' Highlights tracks that sound like the playing track. Mode', ' Destaca as faixas com som parecido com a que está tocando. O modo') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Sound', 'Som') }}</span></q-badge> {{ tr('uses pure audio similarity (great together with Harmony);', 'usa só a similaridade de áudio (ótimo junto com Harmonia);') }} <q-badge outline color='primary'><span class='text-grey-3'>DJ</span></q-badge> {{ tr('combines sound, BPM, key and energy. Set a minimum similarity or sort the playlist by it. Requires tracks analyzed in', 'combina som, BPM, tom e energia. Defina a similaridade mínima ou ordene a playlist por ela. Exige faixas analisadas na') }} <b>{{ tr('Library', 'Biblioteca') }}</b>.
                </HelpRow>
            <HelpRow :title="tr('Cleanup', 'Limpeza')">{{ tr(' Badges warn about', ' Selos avisam sobre') }} <b>{{ tr('duplicates', 'duplicadas') }}</b> {{ tr('and', 'e') }} <b>{{ tr('missing files', 'arquivos ausentes') }}</b> {{ tr('on disk; click them to remove those entries in one go. ', 'no disco; clique neles para remover essas entradas de uma vez. ') }}</HelpRow>
            <HelpRow :title="tr('Actions', 'Ações')">{{ tr(' Right-click a track to', ' Clique com o botão direito numa faixa para') }} <b>{{ tr('Send to Edit', 'Enviar para Edit') }}</b> {{ tr('(open a project first),', '(abra um projeto antes),') }} <b>{{ tr('Open in Library', 'Abrir na Biblioteca') }}</b>, <b>{{ tr('Reveal in Explorer', 'Revelar no Explorer') }}</b>{{ tr(', move or duplicate it, or remove it from the playlist. ', ', mover ou duplicar, ou remover da playlist. ') }}</HelpRow>
            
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
