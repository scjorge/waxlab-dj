<!-- Help dialog content for the explorer screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('File Manager (Explorer)', 'Gerenciador de Arquivos (Explorer)')" :page='page' :pages='pages' />

        <!-- Page 1: Features & SQLite Sync -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Manage your music library across internal folders and external drives without leaving WaxLab DJ.', ' Gerencie suas músicas entre pastas locais e HDs externos sem sair do WaxLab DJ.') }}<br>
                    {{ tr('Every file operation automatically stays in sync with the SQLite database. ', 'Todas as alterações de arquivos são sincronizadas automaticamente com o banco SQLite. ') }}</div>
                <HelpRow wide :title="tr('Tabs & Dual Pane', 'Abas e Painel Duplo')">
                    {{ tr(' Open multiple folder tabs per pane, drag tabs sideways to reorder, and enable', ' Abra várias guias por painel, arraste as abas para os lados para reordenar e ative o') }} <b>{{ tr('Dual Pane', 'Painel Duplo') }}</b> {{ tr('in the sidebar to transfer tracks side-by-side between your Mac and external drives. ', 'na barra lateral para transferir faixas lado a lado entre o Mac e HDs externos. ') }}
                </HelpRow>
                <HelpRow wide title='Drag &amp; Drop'>
                    {{ tr(' Hold and drag files or folders onto any folder, tab, or opposite pane to', ' Segure e arraste arquivos ou pastas para qualquer pasta, guia ou painel oposto para') }} <b>{{ tr('Move', 'Mover') }}</b>.<br>
                        {{ tr('Hold', 'Segure') }} <q-badge outline color='primary'>Alt / Option</q-badge> {{ tr('while dropping to', 'ao soltar para') }} <b>{{ tr('Copy', 'Copiar') }}</b>{{ tr(' instead, or press', ', ou pressione') }} <q-badge outline color='primary'>Esc</q-badge> {{ tr('to cancel. ', 'para cancelar. ') }}
                </HelpRow>
                <HelpRow wide :title="tr('SQLite Sync', 'Sync com SQLite')">
                    {{ tr(' Moving, renaming, copying, duplicating, or deleting tracks automatically updates', ' Mover, renomear, copiar, duplicar ou apagar faixas atualiza automaticamente o') }} <b>library.db</b>{{ tr(',', ', o') }} <b>{{ tr('Library cache', 'cache da Biblioteca') }}</b>{{ tr(',', ', as') }} <b>{{ tr('Saved Tracks', 'Músicas Salvas') }}</b>{{ tr(', and', ' e os') }} <b>{{ tr('Similarity embeddings', 'embeddings de similaridade') }}</b> {{ tr('without needing to re-analyze. ', 'sem precisar reanalisar. ') }}
                </HelpRow>
                <HelpRow wide :title="tr('External Drives', 'HDs Externos')">
                    {{ tr(' Shows filesystem format (', ' Exibe formato (') }}<q-badge color='grey-8'>APFS</q-badge> / <q-badge color='grey-8'>EXFAT</q-badge> / <q-badge color='amber-9'>NTFS · RO</q-badge>{{ tr(') and free/total space. Read-only volumes are clearly flagged. ', ') e espaço livre/total. Volumes somente leitura são sinalizados automaticamente. ') }}
                </HelpRow>
            
        </div>

        <!-- Page 2: All Keyboard & Mouse Shortcuts -->
        <div v-if='page == 1'>
            <div class='text-subtitle2 text-primary text-bold text-center q-mt-md q-mb-sm'>
                {{ tr('Keyboard & Mouse Shortcuts', 'Atalhos de Teclado e Mouse') }}
            </div>
            <div class='he-keys q-mt-xs' style='width: 94%; margin-left: 3%'>
                <div class='text-subtitle2 text-grey-4' style='line-height: 28px'>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + A</q-badge> — {{ tr('Select all items', 'Selecionar todos os itens') }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + C</q-badge> — {{ tr('Copy selected', 'Copiar selecionados') }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + X</q-badge> — {{ tr('Cut selected', 'Recortar selecionados') }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + V</q-badge> — {{ tr('Paste into current folder', 'Colar na pasta atual') }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + D</q-badge> — {{ tr('Duplicate selected', 'Duplicar selecionados') }}</div>
                    <div><q-badge outline color='primary'>F2</q-badge> — {{ tr('Rename selected item', 'Renomear item selecionado') }}</div>
                    <div><q-badge outline color='primary'>Delete</q-badge> / <q-badge outline color='primary'>Cmd + Backspace</q-badge> — {{ tr('Move to Trash', 'Mover para a Lixeira') }}</div>
                    <div><q-badge outline color='primary'>Shift + Delete</q-badge> — {{ tr('Delete permanently', 'Apagar permanentemente') }}</div>
                </div>
                <div class='text-subtitle2 text-grey-4' style='line-height: 28px'>
                    <div><q-badge outline color='primary'>Enter</q-badge> — {{ tr('Open folder / play track', 'Abrir pasta / reproduzir música') }}</div>
                    <div><q-badge outline color='primary'>Backspace</q-badge> — {{ tr('Go back in history', 'Voltar no histórico') }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + T</q-badge> — {{ tr('Open new tab', 'Abrir nova guia') }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + W</q-badge> — {{ tr('Close current tab', 'Fechar guia atual') }}</div>
                    <div><q-badge outline color='primary'>Esc</q-badge> — {{ tr('Cancel copy/cut, drag, or selection', 'Cancelar cópia/recorte, arraste ou seleção') }}</div>
                    <div><q-badge outline color='primary'>Shift + Click</q-badge> / <q-badge outline color='primary'>Ctrl/Cmd + Click</q-badge> — {{ tr('Multi-select', 'Seleção múltipla') }}</div>
                    <div><q-badge outline color='primary'>Middle Click</q-badge> — {{ tr('Open folder in new tab / close tab', 'Abrir pasta em nova guia / fechar guia') }}</div>
                    <div><q-badge outline color='primary'>M</q-badge> — {{ tr('Save/remove playing track', 'Salvar/remover faixa do player') }}</div>
                </div>
            </div>
        </div>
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

<style scoped>
/* The shortcuts in two columns (was a Quasar row with column gutters) */
.he-keys { display: grid; grid-template-columns: 1fr 1fr; column-gap: var(--space-5); }
</style>
