<!-- Add or change an export destination: its name, what goes (the whole library, every playlist
     or a choice of folders and playlists) and the options of its type (an M3U folder, or the
     Apple Music folder playlist). Saving checks it again on the backend (the folder of another
     destination is refused). -->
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

        <WlSection :title='t("export.what")'>
            <WlSegmented v-model='selectionKind' :options='selectionOptions' data-test='export-selection' />
            <template v-if='draft.selection.kind === "playlists"'>
                <ExportPlaylistTree v-model='chosen' :nodes='nodes' />
            </template>
            <div class='text-caption text-grey-5'>{{ selectionHint }}</div>
        </WlSection>

        <WlSection v-if='draft.m3u' :title='t("export.m3u.title")'>
            <ToolInputExplorer v-model='draft.m3u.folder' :folders-only='true' :label='t("export.m3u.folder")' />
            <WlFormGrid :cols='2'>
                <div v-for='opt in m3uChoices' :key='opt.key' class='wl-stack-xs'>
                    <div class='text-caption text-grey-5'>{{ t(`export.m3u.${opt.key}`) }}</div>
                    <WlSegmented v-model='draft.m3u[opt.key]' :options='opt.options' :data-test='`export-m3u-${opt.key}`' />
                </div>
            </WlFormGrid>
            <div class='text-caption text-grey-5'>{{ t('export.m3u.ownership') }}</div>
        </WlSection>

        <WlSection v-if='draft.music' :title='t("export.music.title")'>
            <q-input v-model='draft.music.folderName' :label='t("export.music.folder")' dense outlined dark data-test='export-music-folder' />
            <q-toggle v-if='draft.selection.kind === "library"' v-model='draft.music.libraryPlaylist' dense :label='t("export.music.libraryPlaylist")' />
            <q-toggle v-model='draft.music.refresh' dense :label='t("export.music.refresh")' />
            <div class='ee-notice text-caption text-grey-3 row no-wrap wl-gap-sm' data-test='export-music-notice'>
                <q-icon name='mdi-information-outline' color='primary' size='18px' />
                <span>{{ t('export.music.notice', { folder: draft.music.folderName || MUSIC_FOLDER }) }}</span>
            </div>
        </WlSection>

        <div v-if='problems.length' class='wl-stack-xs' data-test='export-issues'>
            <div v-for='text in problems' :key='text' class='text-caption text-warning row no-wrap items-center wl-gap-xs'>
                <q-icon name='mdi-alert-outline' /> <span>{{ text }}</span>
            </div>
        </div>
    </template>

    <template #actions>
        <q-btn flat no-caps color='grey-4' :label='t("common.cancel")' :disable='editor.saving' v-close-popup />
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
import type { ExportConflict, ExportLayout, ExportSelection, M3uFormat, M3uPaths } from '../../generated/protocol';
import { chosenPlaylists, draftIssues, KIND_ICON, MUSIC_FOLDER } from '../../logic/export';
import { playlistState } from '../../scripts/playlists';
import { useI18n } from '../../scripts/i18n';
import { exportState, saveDraft } from '../../stores/export';
import ToolInputExplorer from '../ToolInputExplorer.vue';
import { WlDialog, WlFormGrid, WlSection, WlSegmented } from '../ui';
import ExportPlaylistTree from './ExportPlaylistTree.vue';

const { t } = useI18n();
const editor = computed(() => exportState.value.editor);
const draft = computed(() => exportState.value.editor.draft);
const nodes = computed(() => playlistState.value.nodes);

type SelectionKind = ExportSelection['kind'];
const selectionOptions = computed(() => (['allPlaylists', 'playlists', 'library'] as SelectionKind[])
    .map(value => ({ value, label: t(`export.selection.${value}`) })));

/** The playlists chosen so far are kept while the user looks at the other kinds */
let lastChosen: string[] = [];
const selectionKind = computed<SelectionKind>({
    get: () => draft.value?.selection.kind ?? 'allPlaylists',
    set: (kind) => {
        const d = draft.value;
        if (!d) return;
        if (d.selection.kind === 'playlists') lastChosen = d.selection.nodes;
        d.selection = kind === 'playlists' ? { kind, nodes: lastChosen } : { kind };
    },
});
const chosen = computed<string[]>({
    get: () => (draft.value?.selection.kind === 'playlists' ? draft.value.selection.nodes : []),
    set: (ids) => { if (draft.value) draft.value.selection = { kind: 'playlists', nodes: ids }; },
});

const selectionHint = computed(() => {
    const d = draft.value;
    if (!d) return '';
    if (d.selection.kind === 'library') return t('export.selectionHint.library');
    const lists = chosenPlaylists(d.selection, nodes.value);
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
