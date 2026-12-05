<!-- Batch conversion with a converter profile (Tag screen) -->
<template>
<q-dialog v-model='batchConvertDialog' :persistent='batchConverting'>
    <q-card style='min-width: 440px; max-width: 90vw;'>
        <q-card-section class='q-pb-sm'>
            <div class='text-subtitle2 text-bold text-primary'>{{ t('nav.converter').toUpperCase() }}</div>
            <div class='text-caption text-grey-5'>
                {{ t('qt.cvModal.desc', { count: batchConvertCustomPaths ? batchConvertCustomPaths.length : tracks.length }) }}
            </div>
        </q-card-section>
        <q-card-section class='q-gutter-sm'>
            <q-select
                filled
                dense
                v-model='selectedConverterProfile'
                :options='converterProfileNames'
                :label="t('qt.atModal.profile')"
                :disable='batchConverting'
                popup-content-class='no-shadow'
                @update:model-value='onSelectConverterProfile'
            />
            <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                <div class='text-grey-4'>
                    <span class='text-grey-6'>{{ t('qt.convert.format') }}:</span>
                    <span class='text-white text-bold q-ml-xs'>{{ batchConvertConfig.format }}</span>
                    <span class='text-grey-6 q-ml-md'>{{ t('converter.sampleRate') }}:</span>
                    <span class='text-white q-ml-xs'>{{ batchConvertConfig.sampleRate ? `${batchConvertConfig.sampleRate} Hz` : t('converter.original') }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs ellipsis' v-if='batchConvertConfig.outDir'>
                    <span class='text-grey-6'>{{ t('renamer.outputFolder') }}:</span>
                    <span class='text-white q-ml-xs'>{{ batchConvertConfig.outDir }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs'>
                    <span class='text-grey-6'>{{ t('converter.copyTags') }}:</span>
                    <span class='text-white q-ml-xs'>{{ batchConvertConfig.copyTags ? 'ON' : 'OFF' }}</span>
                    <span class='text-grey-6 q-ml-md'>{{ t('converter.originalActionTitle') }}:</span>
                    <span class='text-white q-ml-xs'>{{ batchConvertConfig.originalAction }}</span>
                </div>
            </div>
            <div v-if='batchConverting || batchConvertDoneCount > 0' class='q-pa-sm bg-darker rounded-borders'>
                <div class='row items-center justify-between text-caption q-mb-xs'>
                    <span class='text-grey-4'>{{ batchConverting ? t('converter.converting') : t('converter.done') }}</span>
                    <span class='monospace text-primary'>{{ batchConvertDoneCount }} / {{ batchConvertTotal }}</span>
                </div>
                <q-linear-progress :value='batchConvertTotal > 0 ? batchConvertDoneCount / batchConvertTotal : 0' color='primary' />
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
            <q-btn v-if='batchConverting' flat color='red' :label="t('common.stop')" @click='stopBatchConvert' />
            <q-btn v-else flat color='grey-5' :label="t('common.close')" v-close-popup />
            <q-btn
                v-if='!batchConverting'
                flat
                color='primary'
                icon='mdi-swap-horizontal'
                :label="t('qt.convert.convert')"
                @click='startBatchConvert'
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
import { useQtToolHost } from '../context';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const { tracks, toolLog, logToolError, stoppedSuffix, listen, reloadQuickTagKeepingSelection } = useQtToolHost();

const batchConvertDialog = ref(false);
const batchConvertCustomPaths = ref<string[] | undefined>(undefined);
const batchConverting = ref(false);
const batchConvertTotal = ref(0);
const batchConvertDoneCount = ref(0);
const selectedConverterProfile = ref($1t.settings.value.converterProfile || 'Default');
const converterProfileNames = computed(() =>
    $1t.settings.value.converterProfiles.map(p => p.name)
);
const batchConvertConfig = ref({
    outDir: '' as string | undefined,
    subfolders: true,
    keepSubfolders: false,
    format: 'mp3_320',
    sampleRate: null as number | null,
    channels: null as number | null,
    skipSameFormat: true,
    overwrite: false,
    copyTags: true,
    originalAction: 'keep' as 'keep' | 'trash' | 'delete',
});

function applyConverterProfileToModal(name: string) {
    const p = $1t.settings.value.converterProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.converter;
    batchConvertConfig.value = {
        outDir: saved.outDir || '',
        subfolders: saved.subfolders !== false,
        keepSubfolders: !!saved.keepSubfolders,
        format: saved.format || 'mp3_320',
        sampleRate: saved.sampleRate ?? null,
        channels: saved.channels ?? null,
        skipSameFormat: saved.skipSameFormat !== false,
        overwrite: !!saved.overwrite,
        copyTags: saved.copyTags !== false,
        originalAction: saved.originalAction || 'keep',
    };
}

function onSelectConverterProfile(name: string) {
    $1t.settings.value.converterProfile = name;
    applyConverterProfileToModal(name);
    $1t.saveSettings(false);
}

function open(customPaths?: string[]) {
    const targetCount = customPaths ? customPaths.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    batchConvertCustomPaths.value = customPaths ? [...customPaths] : undefined;
    selectedConverterProfile.value = $1t.settings.value.converterProfile || converterProfileNames.value[0] || 'Default';
    applyConverterProfileToModal(selectedConverterProfile.value);
    batchConverting.value = false;
    batchConvertTotal.value = 0;
    batchConvertDoneCount.value = 0;
    batchConvertDialog.value = true;
}

function stopBatchConvert() {
    $1t.send('converterStop');
}

function startBatchConvert() {
    const targetFiles = batchConvertCustomPaths.value
        ? [...batchConvertCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || batchConverting.value) return;
    if (batchConvertConfig.value.originalAction !== 'keep' && $1t.player.value.path && targetFiles.includes($1t.player.value.path)) {
        $1t.player.value.stop();
    }

    $1t.settings.value.converter = Object.assign({}, $1t.settings.value.converter, batchConvertConfig.value);
    $1t.saveSettings(false);

    batchConverting.value = true;
    batchConvertTotal.value = targetFiles.length;
    batchConvertDoneCount.value = 0;
    toolLog.value = [];
    let convertFailed = 0;
    const convertedTo = new Map<string, string>();

    listen('converter', events.onPrefix('converter', (json) => {
        if (json.action === 'converterStart') {
            batchConvertTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'converterProgress') {
            batchConvertDoneCount.value += 1;
            if (json.status?.state === 'failed') {
                convertFailed += 1;
                logToolError(json.status.path, json.status.error);
            } else if (json.status?.state === 'done' && json.status.outputPath) {
                convertedTo.set(json.status.path, json.status.outputPath);
            }
        } else if (json.action === 'converterDone') {
            batchConverting.value = false;
            const stopped = !!json.stopped;
            $q.notify({
                message: t('converter.done') + stoppedSuffix(stopped, convertFailed),
                color: stopped || convertFailed > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            if (convertedTo.size > 0) {
                // Original may have been replaced/removed: select the converted files
                const keepOriginal = batchConvertConfig.value.originalAction === 'keep';
                reloadQuickTagKeepingSelection(keepOriginal ? targetFiles : targetFiles.map(p => convertedTo.get(p) ?? p));
            }
        }
    }));

    $1t.send('converterStart', {
        config: {
            ...batchConvertConfig.value,
            outDir: batchConvertConfig.value.outDir?.trim() ? batchConvertConfig.value.outDir.trim() : null,
        },
        files: targetFiles,
    });
}

defineExpose({ open });
</script>
