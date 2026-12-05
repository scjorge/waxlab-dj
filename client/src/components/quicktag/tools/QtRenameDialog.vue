<!-- Auto Rename with a renamer profile: preview, progress and per-file errors (Tag screen) -->
<template>
<q-dialog v-model='autoRenameDialog' :persistent='renaming'>
    <q-card style='min-width: 440px; max-width: 90vw;'>
        <q-card-section class='q-pb-sm'>
            <div class='text-subtitle2 text-bold text-primary'>AUTO RENAME</div>
            <div class='text-caption text-grey-5'>
                {{ autoRenameCustomPaths?.length === 1 ? autoRenameCustomPaths[0].split(/[\\/]/).pop() : t('qt.rnModal.desc', { count: autoRenameCustomPaths ? autoRenameCustomPaths.length : tracks.length }) }}
            </div>
        </q-card-section>
        <q-card-section class='q-gutter-sm'>
            <q-select
                filled
                dense
                v-model='selectedRenamerProfile'
                :options='renamerProfileNames'
                :label="t('qt.atModal.profile')"
                :disable='renaming'
                popup-content-class='no-shadow'
                @update:model-value='onSelectRenamerProfile'
            />
            <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                <div class='text-grey-4 ellipsis'>
                    <span class='text-grey-6'>Template:</span>
                    <span class='text-white monospace q-ml-xs'>{{ renameConfig.template }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs ellipsis' v-if='renameConfig.outDir'>
                    <span class='text-grey-6'>{{ t('renamer.outputFolder') }}:</span>
                    <span class='text-white q-ml-xs'>{{ renameConfig.outDir }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs'>
                    <span class='text-grey-6'>{{ t('renamer.copyFiles') }}:</span>
                    <span class='text-white q-ml-xs'>{{ renameConfig.copy ? 'ON' : 'OFF' }}</span>
                    <span class='text-grey-6 q-ml-md'>{{ t('renamer.overwrite') }}:</span>
                    <span class='text-white q-ml-xs'>{{ renameConfig.overwrite ? 'ON' : 'OFF' }}</span>
                </div>
            </div>
            <div v-if='renamePreview.length > 0' class='q-pa-sm bg-darker rounded-borders'>
                <div class='text-caption text-primary text-bold q-mb-xs'>{{ t('renamer.preview') }}</div>
                <div v-for='(f, idx) in renamePreview' :key='"rp"+idx' class='text-caption monospace text-grey-4 ellipsis'>
                    {{ f[1] }}
                </div>
            </div>
            <div v-if='renaming || renameDone' class='q-pa-sm bg-darker rounded-borders'>
                <div class='row items-center justify-between text-caption q-mb-xs'>
                    <span class='text-grey-4'>{{ renaming ? t('renamer.renaming') : t('renamer.done') }}</span>
                    <span class='monospace text-primary'>{{ renameTotal > 0 ? `${renameDoneCount} / ${renameTotal}` : '...' }}</span>
                </div>
                <q-linear-progress :indeterminate='renaming && renameTotal == 0' :value='renameDone ? 1 : (renameTotal > 0 ? renameDoneCount / renameTotal : 0)' color='primary' />
                <div v-if='renameDone && renameSkipped > 0' class='text-caption text-grey-5 q-mt-xs'>{{ t('qt.tool.skippedCount', { count: renameSkipped }) }}</div>
            </div>
            <div v-if='toolLog.length' class='qt-tool-log q-pa-sm bg-darker rounded-borders'>
                <div class='text-caption text-warning text-bold q-mb-xs'>{{ t('qt.toolLog.failed', { count: toolLog.length }) }}</div>
                <div v-for='(e, i) in toolLog.slice(0, 300)' :key='"tl" + i' class='text-caption ellipsis' :title='`${e.path}\n${e.error}`'>
                    <span class='text-grey-3'>{{ e.path.split(/[\\/]/).pop() }}</span>
                    <span class='text-red-4 q-ml-xs'>{{ e.error }}</span>
                </div>
            </div>
        </q-card-section>
        <q-card-actions align='right'>
            <q-btn v-if='renaming' flat color='red' :label="t('common.stop')" @click='stopAutoRename' />
            <q-btn v-else flat color='grey-5' :label="renameDone ? t('common.close') : t('common.cancel')" v-close-popup />
            <q-btn
                v-if='!renaming'
                flat
                color='primary'
                icon='mdi-play'
                :label="t('common.start')"
                :disable='!renameConfig.template || !renameConfig.template.trim()'
                @click='startAutoRenameFiltered'
            />
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../../../scripts/onetagger';
import { events } from '../../../scripts/events';
import { useI18n } from '../../../scripts/i18n';
import type { RenameOutcome } from '../../../generated/protocol';
import { useQtToolHost } from '../context';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const { tracks, toolLog, logToolError, stoppedSuffix, listen, reloadQuickTagKeepingSelection } = useQtToolHost();

const autoRenameDialog = ref(false);
const autoRenameCustomPaths = ref<string[] | undefined>(undefined);
const renaming = ref(false);
const renameDone = ref(false);
const renameTotal = ref(0);
const renameDoneCount = ref(0);
const renameSkipped = ref(0);

function stopAutoRename() {
    $1t.send('renamerStop');
}
const renamePreview = ref<[string, string][]>([]);
const selectedRenamerProfile = ref($1t.settings.value.renamerProfile || 'Default');
const renamerProfileNames = computed(() =>
    $1t.settings.value.renamerProfiles.map(p => p.name)
);
const renameConfig = ref({
    path: '',
    outDir: '' as string | undefined,
    template: '%artist% - %title%',
    copy: false,
    subfolders: true,
    overwrite: false,
    separator: ', ',
    keepSubfolders: false,
});

function applyRenamerProfileToModal(name: string) {
    const p = $1t.settings.value.renamerProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.renamer;
    renameConfig.value = {
        path: $1t.settings.value.path || '',
        outDir: saved.outDir || '',
        template: saved.template || '%artist% - %title%',
        copy: !!saved.copy,
        subfolders: saved.subfolders !== false,
        overwrite: !!saved.overwrite,
        separator: saved.separator || ', ',
        keepSubfolders: !!saved.keepSubfolders,
    };
}

function onSelectRenamerProfile(name: string) {
    $1t.settings.value.renamerProfile = name;
    applyRenamerProfileToModal(name);
    $1t.saveSettings(false);
    updateRenamePreview();
}

function open(target?: string | string[]) {
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    autoRenameCustomPaths.value = custom;
    selectedRenamerProfile.value = $1t.settings.value.renamerProfile || renamerProfileNames.value[0] || 'Default';
    applyRenamerProfileToModal(selectedRenamerProfile.value);
    renaming.value = false;
    renameDone.value = false;
    autoRenameDialog.value = true;
    updateRenamePreview();
}

function updateRenamePreview() {
    const previewFiles = autoRenameCustomPaths.value
        ? autoRenameCustomPaths.value.slice(0, 3)
        : tracks.value.slice(0, 3).map(t => t.path);
    if (!autoRenameDialog.value || !renameConfig.value.template?.trim() || previewFiles.length === 0) {
        renamePreview.value = [];
        return;
    }
    listen('renamer', events.onPrefix('renamer', (json) => {
        if (json.action === 'renamerPreview') {
            renamePreview.value = json.files ?? [];
        }
    }));
    $1t.send('renamerPreview', {
        config: {
            ...renameConfig.value,
            outDir: renameConfig.value.outDir?.trim() ? renameConfig.value.outDir.trim() : null,
        },
        files: previewFiles,
    });
}

function startAutoRenameFiltered() {
    const targetFiles = autoRenameCustomPaths.value
        ? [...autoRenameCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || !renameConfig.value.template?.trim() || renaming.value) return;
    renaming.value = true;
    renameDone.value = false;
    renameTotal.value = 0;
    renameDoneCount.value = 0;
    renameSkipped.value = 0;
    toolLog.value = [];

    if (!renameConfig.value.copy && $1t.player.value.path && targetFiles.includes($1t.player.value.path)) {
        $1t.player.value.stop();
    }

    // Persist renamer preferences
    $1t.settings.value.renamer.template = renameConfig.value.template;
    $1t.settings.value.renamer.outDir = renameConfig.value.outDir;
    $1t.settings.value.renamer.copy = renameConfig.value.copy;
    $1t.settings.value.renamer.overwrite = renameConfig.value.overwrite;
    $1t.saveSettings(false);

    listen('renamer', events.onPrefix('renamer', (json) => {
        if (json.action === 'renamerStart') {
            renameTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'renamerProgress') {
            renameDoneCount.value = json.done ?? renameDoneCount.value;
            if (json.outcome?.state === 'failed') logToolError(json.outcome.from, json.outcome.error);
        } else if (json.action === 'renamerDone') {
            renaming.value = false;
            renameDone.value = true;
            const results: RenameOutcome[] = json.results ?? [];
            renameDoneCount.value = results.length;
            renameSkipped.value = results.filter(r => r.state === 'skipped').length;
            // Progress events are throttled: rebuild the failure log from the full result
            toolLog.value = results.filter(r => r.state === 'failed').map(r => ({ path: r.from, error: r.error ?? '' }));
            if (json.error) logToolError(targetFiles[0], json.error);
            const failed = toolLog.value.length;
            $q.notify({
                message: t('renamer.done') + stoppedSuffix(!!json.stopped, failed),
                color: json.stopped || failed > 0 || json.error ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            // Files got new paths: reload the list pointing the selection to the renamed files
            const moved = new Map(results.filter(r => r.state === 'done').map(r => [r.from, r.to]));
            if (moved.size > 0) {
                reloadQuickTagKeepingSelection(targetFiles.map(p => moved.get(p) ?? p));
            }
        }
    }));

    $1t.send('renamerStart', {
        config: {
            ...renameConfig.value,
            outDir: renameConfig.value.outDir?.trim() ? renameConfig.value.outDir.trim() : null,
        },
        files: targetFiles,
    });
}

defineExpose({ open });
</script>
