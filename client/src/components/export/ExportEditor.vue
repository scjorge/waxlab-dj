<!-- Add or change an export destination: its name, what goes (the whole library, every playlist
     or a choice of folders and playlists) and the options of its type (an M3U folder, the Apple
     Music folder playlist, or a backup's folders). Saving checks it again on the backend (the
     folder of another destination is refused). -->
<template>
<WlDialog
    v-model='editor.open'
    size='lg'
    :icon='draft ? KIND_ICON[draft.kind] : undefined'
    :title='draft?.id ? t("export.editTitle") : t("export.addTitle", { kind: draft ? t(`export.kind.${draft.kind}`) : "" })'
    :persistent='editor.saving'
    data-test='export-editor'
>
    <template v-if='draft'>
        <q-input v-model='draft.name' :label='t("export.name")' dense outlined dark data-test='export-name' />

        <WlSection v-if='!draft.backup' :title='t("export.what")'>
            <div class='column'>
                <!-- In Music the library's tracks go into Music's own library; the playlist with
                     all of them is the toggle in the Apple Music section -->
                <q-toggle v-model='draft.selection.library' dense :label='t(draft.music ? "export.music.library" : "export.library")' data-test='export-library' />
                <div class='text-caption wl-text-2'>{{ t(draft.music ? 'export.music.libraryHint' : 'export.libraryHint') }}</div>
            </div>
            <div class='text-caption wl-text-2'>{{ t('export.playlists') }}</div>
            <WlSegmented v-model='choiceKind' :options='choiceOptions' data-test='export-playlists' />
            <ExportPlaylistTree v-if='draft.selection.playlists.kind === "chosen"' v-model='chosen' :nodes='nodes' />
            <div v-if='draft.selection.playlists.kind !== "none"' class='text-caption wl-text-2'>{{ playlistsHint }}</div>
        </WlSection>

        <WlSection v-if='draft.m3u' :title='t("export.m3u.title")'>
            <FolderPathField v-model='draft.m3u.folder' :label='t("export.m3u.folder")' />
            <WlFormGrid :cols='2'>
                <div v-for='opt in m3uChoices' :key='opt.key' class='wl-stack-xs'>
                    <div class='text-caption wl-text-2'>{{ t(`export.m3u.${opt.key}`) }}</div>
                    <WlSegmented v-model='draft.m3u[opt.key]' :options='opt.options' :data-test='`export-m3u-${opt.key}`' />
                </div>
            </WlFormGrid>
            <div v-if='folderMoved' class='text-caption text-warning' data-test='export-m3u-moved'>{{ t('export.m3u.moved') }}</div>
            <div class='text-caption wl-text-2'>{{ t('export.m3u.ownership') }}</div>
        </WlSection>

        <WlSection v-if='draft.music' :title='t("export.music.title")'>
            <q-input v-model='draft.music.folderName' :label='t("export.music.folder")' dense outlined dark data-test='export-music-folder' />
            <q-toggle v-if='draft.selection.library' v-model='draft.music.libraryPlaylist' dense :label='t("export.music.libraryPlaylist")' />
            <q-toggle v-model='draft.music.refresh' dense :label='t("export.music.refresh")' />
            <div class='ee-notice text-caption wl-text-1 row no-wrap wl-gap-sm' data-test='export-music-notice'>
                <q-icon name='mdi-information-outline' color='primary' size='18px' />
                <span>{{ t('export.music.notice', { folder: draft.music.folderName || MUSIC_FOLDER }) }}</span>
            </div>
        </WlSection>

        <ExportBackupOptions v-if='draft.backup' v-model='draft.backup' />

        <div v-if='problems.length' class='wl-stack-xs' data-test='export-issues'>
            <div v-for='text in problems' :key='text' class='text-caption text-warning row no-wrap items-center wl-gap-xs'>
                <q-icon name='mdi-alert-outline' /> <span>{{ text }}</span>
            </div>
        </div>
    </template>

    <template #actions>
        <q-btn flat no-caps color='wl-1' :label='t("common.cancel")' :disable='editor.saving' v-close-popup />
        <q-btn
            unelevated no-caps color='primary' text-color='black'
            :label='t("export.save")'
            :loading='editor.saving'
            :disable='issues.length > 0'
            data-test='export-save'
            @click='saveDraft'
        />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import type { ExportConflict, ExportLayout, ExportPlaylistChoice, M3uFormat, M3uPaths } from '../../generated/protocol';
import { chosenPlaylists, draftIssues, KIND_ICON, MUSIC_FOLDER } from '../../logic/export';
import { playlistState } from '../../scripts/playlists';
import { useI18n } from '../../scripts/i18n';
import { exportState, saveDraft, setPlaylistChoice } from '../../stores/export';
import FolderPathField from '../FolderPathField.vue';
import { WlDialog, WlFormGrid, WlSection, WlSegmented } from '../ui';
import ExportBackupOptions from './ExportBackupOptions.vue';
import ExportPlaylistTree from './ExportPlaylistTree.vue';

const { t } = useI18n();
const editor = computed(() => exportState.value.editor);
const draft = computed(() => exportState.value.editor.draft);
const nodes = computed(() => playlistState.value.nodes);

type ChoiceKind = ExportPlaylistChoice['kind'];
const choiceOptions = computed(() => (['none', 'all', 'chosen'] as ChoiceKind[])
    .map(value => ({ value, label: t(`export.choice.${value}`) })));

const choiceKind = computed<ChoiceKind>({
    get: () => draft.value?.selection.playlists.kind ?? 'all',
    set: setPlaylistChoice,
});
const chosen = computed<string[]>({
    get: () => {
        const p = draft.value?.selection.playlists;
        return p?.kind === 'chosen' ? p.nodes : [];
    },
    set: (ids) => { if (draft.value) draft.value.selection.playlists = { kind: 'chosen', nodes: ids }; },
});

const playlistsHint = computed(() => {
    const d = draft.value;
    if (!d) return '';
    const lists = chosenPlaylists(d.selection.playlists, nodes.value);
    const smart = lists.filter(n => n.kind === 'smart').length;
    const count = t('export.selectionHint.count', { n: lists.length });
    return smart ? `${count} ${t('export.selectionHint.smart', { n: smart })}` : count;
});

const m3uChoices = computed(() => [
    { key: 'format' as const, options: (['m3u8', 'm3u'] as M3uFormat[]).map(v => ({ value: v, label: `.${v}` })) },
    { key: 'paths' as const, options: (['absolute', 'relative'] as M3uPaths[]).map(v => ({ value: v, label: t(`export.m3u.paths_${v}`) })) },
    { key: 'layout' as const, options: (['subfolders', 'flat'] as ExportLayout[]).map(v => ({ value: v, label: t(`export.m3u.layout_${v}`) })) },
    { key: 'conflict' as const, options: (['skip', 'keepBoth', 'replace'] as ExportConflict[]).map(v => ({ value: v, label: t(`export.m3u.conflict_${v}`) })) },
]);

/** A saved M3U destination given another folder */
const folderMoved = computed(() => {
    const d = draft.value;
    if (!d?.id || !d.m3u) return false;
    const saved = exportState.value.destinations.find(v => v.destination.id === d.id)?.destination.m3u?.folder;
    return !!saved && !!d.m3u.folder.trim() && saved !== d.m3u.folder;
});

const issues = computed(() => (draft.value ? draftIssues(draft.value) : []));
const problems = computed(() => {
    const out = issues.value.filter(i => i !== 'noName').map(i => t(`export.issue.${i}`));
    if (editor.value.refused) out.push(t(`export.refused.${editor.value.refused}`));
    return out;
});
</script>

<style scoped>
/* The first-sync notice stands apart from the options above it */
.ee-notice { background: rgba(255, 255, 255, 0.04); border-radius: var(--radius-sm); padding: var(--space-3); }
</style>
