<!-- Help dialog content for the explorer screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-center text-primary text-bold text-uppercase'>
            {{ locale === 'pt-BR' ? 'Gerenciador de Arquivos (Explorer)' : 'File Manager (Explorer)' }}
        </div>
        <div class='q-mt-xs text-center'>
            <q-badge color='primary'>
                <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
            </q-badge>
        </div>

        <!-- Page 1: Features & SQLite Sync -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
                <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                    Manage your music library across internal folders and external drives without leaving WaxLab DJ.<br>
                    Every file operation automatically stays in sync with the SQLite database.
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Tabs &amp; Dual Pane</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Open multiple folder tabs per pane, drag tabs sideways to reorder, and enable <b>Dual Pane</b> in the sidebar to transfer tracks side-by-side between your Mac and external drives.
                    </div>
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Drag &amp; Drop</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Hold and drag files or folders onto any folder, tab, or opposite pane to <b>Move</b>.<br>
                        Hold <q-badge outline color='primary'>Alt / Option</q-badge> while dropping to <b>Copy</b> instead, or press <q-badge outline color='primary'>Esc</q-badge> to cancel.
                    </div>
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>SQLite Sync</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Moving, renaming, copying, duplicating, or deleting tracks automatically updates <b>library.db</b>, <b>Library cache</b>, <b>Saved Tracks</b>, and <b>Similarity embeddings</b> without needing to re-analyze.
                    </div>
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>External Drives</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Shows filesystem format (<q-badge color='grey-8'>APFS</q-badge> / <q-badge color='grey-8'>EXFAT</q-badge> / <q-badge color='amber-9'>NTFS · RO</q-badge>) and free/total space. Read-only volumes are clearly flagged.
                    </div>
                </div>
            </template>
            <template v-else>
                <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                    Gerencie suas músicas entre pastas locais e HDs externos sem sair do WaxLab DJ.<br>
                    Todas as alterações de arquivos são sincronizadas automaticamente com o banco SQLite.
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Abas e Painel Duplo</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Abra várias guias por painel, arraste as abas para os lados para reordenar e ative o <b>Painel Duplo</b> na barra lateral para transferir faixas lado a lado entre o Mac e HDs externos.
                    </div>
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Drag &amp; Drop</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Segure e arraste arquivos ou pastas para qualquer pasta, guia ou painel oposto para <b>Mover</b>.<br>
                        Segure <q-badge outline color='primary'>Alt / Option</q-badge> ao soltar para <b>Copiar</b>, ou pressione <q-badge outline color='primary'>Esc</q-badge> para cancelar.
                    </div>
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Sync com SQLite</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Mover, renomear, copiar, duplicar ou apagar faixas atualiza automaticamente o <b>library.db</b>, o <b>cache da Biblioteca</b>, as <b>Músicas Salvas</b> e os <b>embeddings de similaridade</b> sem precisar reanalisar.
                    </div>
                </div>
                <div class='row' style='width: 92%; margin-left: 6%'>
                    <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>HDs Externos</div>
                    <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                        Exibe formato (<q-badge color='grey-8'>APFS</q-badge> / <q-badge color='grey-8'>EXFAT</q-badge> / <q-badge color='amber-9'>NTFS · RO</q-badge>) e espaço livre/total. Volumes somente leitura são sinalizados automaticamente.
                    </div>
                </div>
            </template>
        </div>

        <!-- Page 2: All Keyboard & Mouse Shortcuts -->
        <div v-if='page == 1'>
            <div class='text-subtitle2 text-primary text-bold text-center q-mt-md q-mb-sm'>
                {{ locale === 'pt-BR' ? 'Atalhos de Teclado e Mouse' : 'Keyboard & Mouse Shortcuts' }}
            </div>
            <div class='row q-col-gutter-md q-mt-xs' style='width: 94%; margin-left: 3%'>
                <div class='col-6 text-subtitle2 text-grey-4' style='line-height: 28px'>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + A</q-badge> — {{ locale === 'pt-BR' ? 'Selecionar todos os itens' : 'Select all items' }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + C</q-badge> — {{ locale === 'pt-BR' ? 'Copiar selecionados' : 'Copy selected' }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + X</q-badge> — {{ locale === 'pt-BR' ? 'Recortar selecionados' : 'Cut selected' }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + V</q-badge> — {{ locale === 'pt-BR' ? 'Colar na pasta atual' : 'Paste into current folder' }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + D</q-badge> — {{ locale === 'pt-BR' ? 'Duplicar selecionados' : 'Duplicate selected' }}</div>
                    <div><q-badge outline color='primary'>F2</q-badge> — {{ locale === 'pt-BR' ? 'Renomear item selecionado' : 'Rename selected item' }}</div>
                    <div><q-badge outline color='primary'>Delete</q-badge> / <q-badge outline color='primary'>Cmd + Backspace</q-badge> — {{ locale === 'pt-BR' ? 'Mover para a Lixeira' : 'Move to Trash' }}</div>
                    <div><q-badge outline color='primary'>Shift + Delete</q-badge> — {{ locale === 'pt-BR' ? 'Apagar permanentemente' : 'Delete permanently' }}</div>
                </div>
                <div class='col-6 text-subtitle2 text-grey-4' style='line-height: 28px'>
                    <div><q-badge outline color='primary'>Enter</q-badge> — {{ locale === 'pt-BR' ? 'Abrir pasta / reproduzir música' : 'Open folder / play track' }}</div>
                    <div><q-badge outline color='primary'>Backspace</q-badge> — {{ locale === 'pt-BR' ? 'Voltar no histórico' : 'Go back in history' }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + T</q-badge> — {{ locale === 'pt-BR' ? 'Abrir nova guia' : 'Open new tab' }}</div>
                    <div><q-badge outline color='primary'>Ctrl / Cmd + W</q-badge> — {{ locale === 'pt-BR' ? 'Fechar guia atual' : 'Close current tab' }}</div>
                    <div><q-badge outline color='primary'>Esc</q-badge> — {{ locale === 'pt-BR' ? 'Cancelar cópia/recorte, arraste ou seleção' : 'Cancel copy/cut, drag, or selection' }}</div>
                    <div><q-badge outline color='primary'>Shift + Click</q-badge> / <q-badge outline color='primary'>Ctrl/Cmd + Click</q-badge> — {{ locale === 'pt-BR' ? 'Seleção múltipla' : 'Multi-select' }}</div>
                    <div><q-badge outline color='primary'>Middle Click</q-badge> — {{ locale === 'pt-BR' ? 'Abrir pasta em nova guia / fechar guia' : 'Open folder in new tab / close tab' }}</div>
                    <div><q-badge outline color='primary'>M</q-badge> — {{ locale === 'pt-BR' ? 'Salvar/remover faixa do player' : 'Save/remove playing track' }}</div>
                </div>
            </div>
        </div>
    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const { locale } = useI18n();
</script>
