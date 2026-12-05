<!-- Loudness analysis / normalisation with a loudness profile (Tag screen) -->
<template>
<q-dialog v-model='loudnessDialog' :persistent='loudnessRunning'>
    <q-card style='min-width: 440px; max-width: 90vw;'>
        <q-card-section class='q-pb-sm'>
            <div class='text-subtitle2 text-bold text-primary'>LOUDNESS</div>
            <div class='text-caption text-grey-5'>
                {{ loudnessCustomPaths?.length === 1 ? loudnessCustomPaths[0].split(/[\\/]/).pop() : t('qt.lnModal.desc', { count: loudnessCustomPaths ? loudnessCustomPaths.length : tracks.length }) }}
            </div>
        </q-card-section>
        <q-card-section class='q-gutter-sm'>
            <q-select
                filled
                dense
                v-model='selectedLoudnessProfile'
                :options='loudnessProfileNames'
                :label="t('qt.atModal.profile')"
                :disable='loudnessRunning'
                popup-content-class='no-shadow'
                @update:model-value='onSelectLoudnessProfile'
            />
            <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                <div class='text-grey-4'>
                    <span class='text-grey-6'>{{ t('qt.modal.target') }}:</span>
                    <span class='text-white monospace q-ml-xs'>{{ loudnessConfig.target }} LUFS</span>
                    <span class='text-grey-6 q-ml-md'>{{ t('loudness.gainTitle') }}:</span>
                    <span class='text-white q-ml-xs'>{{ loudnessConfig.mode }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs'>
                    <span class='text-grey-6'>{{ t('loudness.dryRun') }}:</span>
                    <span class='text-white q-ml-xs'>{{ loudnessConfig.dryRun ? 'ON' : 'OFF' }}</span>
                    <span class='text-grey-6 q-ml-md'>{{ t('loudness.changeVolTitle') }}:</span>
                    <span class='text-white q-ml-xs'>{{ loudnessConfig.apply }}</span>
                </div>
            </div>
            <div v-if='loudnessRunning || loudnessDoneCount > 0' class='q-pa-sm bg-darker rounded-borders'>
                <div class='row items-center justify-between text-caption q-mb-xs'>
                    <span class='text-grey-4'>{{ loudnessRunning ? t('qt.lnModal.processing') : t('qt.lnModal.done') }}</span>
                    <span class='monospace text-primary'>{{ loudnessDoneCount }} / {{ loudnessTotal }}</span>
                </div>
                <q-linear-progress :value='loudnessTotal > 0 ? loudnessDoneCount / loudnessTotal : 0' color='primary' />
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
            <q-btn v-if='loudnessRunning' flat color='red' :loading='loudnessStopping' :label="t('common.stop')" @click='stopLoudnessFiltered' />
            <q-btn v-else flat color='grey-5' :label="t('common.close')" v-close-popup />
            <q-btn
                v-if='!loudnessRunning'
                flat
                color='primary'
                :icon='loudnessConfig.dryRun ? "mdi-waveform" : (loudnessConfig.apply != "none" ? "mdi-volume-high" : "mdi-play")'
                :label='loudnessConfig.dryRun ? t("loudness.analyze") : (loudnessConfig.apply != "none" ? t("loudness.startChange") : t("common.start"))'
                @click='startLoudnessFiltered'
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

const loudnessDialog = ref(false);
const loudnessCustomPaths = ref<string[] | undefined>(undefined);
const loudnessRunning = ref(false);
const loudnessStopping = ref(false);
const loudnessTotal = ref(0);
const loudnessDoneCount = ref(0);
const selectedLoudnessProfile = ref($1t.settings.value.loudnessProfile || 'Default');
const loudnessProfileNames = computed(() =>
    $1t.settings.value.loudnessProfiles.map(p => p.name)
);
const loudnessConfig = ref({
    path: '',
    subfolders: true,
    target: -18,
    mode: 'both' as 'track' | 'album' | 'both',
    preventClipping: true,
    skipTagged: false,
    dryRun: false,
    apply: 'none' as 'none' | 'track' | 'album',
    backup: true,
});

function applyLoudnessProfileToModal(name: string) {
    const p = $1t.settings.value.loudnessProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.loudness;
    loudnessConfig.value = {
        path: $1t.settings.value.path || '',
        subfolders: saved.subfolders !== false,
        target: saved.target ?? -18,
        mode: saved.mode ?? 'both',
        preventClipping: saved.preventClipping !== false,
        skipTagged: !!saved.skipTagged,
        dryRun: !!saved.dryRun,
        apply: saved.apply ?? 'none',
        backup: saved.backup !== false,
    };
}

function onSelectLoudnessProfile(name: string) {
    $1t.settings.value.loudnessProfile = name;
    applyLoudnessProfileToModal(name);
    $1t.saveSettings(false);
}

function open(target?: string | string[]) {
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    loudnessCustomPaths.value = custom;
    selectedLoudnessProfile.value = $1t.settings.value.loudnessProfile || loudnessProfileNames.value[0] || 'Default';
    applyLoudnessProfileToModal(selectedLoudnessProfile.value);
    loudnessRunning.value = false;
    loudnessTotal.value = 0;
    loudnessDoneCount.value = 0;
    loudnessDialog.value = true;
}

function stopLoudnessFiltered() {
    // Stays running until loudnessDone (files in flight finish first)
    loudnessStopping.value = true;
    $1t.stopLoudness();
}

function startLoudnessFiltered() {
    const targetFiles = loudnessCustomPaths.value
        ? [...loudnessCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || loudnessRunning.value) return;
    const changesAudio = loudnessConfig.value.apply !== 'none' && !loudnessConfig.value.dryRun;

    if (changesAudio && $1t.player.value.path && targetFiles.includes($1t.player.value.path)) {
        $1t.player.value.stop();
    }

    $1t.settings.value.loudness = JSON.parse(JSON.stringify(loudnessConfig.value));
    $1t.saveSettings(false);

    loudnessRunning.value = true;
    loudnessStopping.value = false;
    loudnessTotal.value = targetFiles.length;
    loudnessDoneCount.value = 0;
    toolLog.value = [];
    let loudnessFailed = 0;
    const seen = new Set<string>();

    listen('loudness', events.onPrefix('loudness', (json) => {
        if (json.action === 'loudnessStart') {
            loudnessTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'loudnessProgress') {
            // Status is { track: { path, state, error }, progress }
            const tr = json.status?.track ?? json.status;
            const p = tr?.path;
            const state = tr?.state;
            if (p && (state === 'written' || state === 'skipped' || state === 'failed' || (loudnessConfig.value.dryRun && state === 'analyzed'))) {
                if (state === 'failed' && !seen.has(p)) {
                    loudnessFailed += 1;
                    logToolError(p, tr?.error);
                }
                seen.add(p);
                loudnessDoneCount.value = seen.size;
            }
        } else if (json.action === 'loudnessDone') {
            const stopped = loudnessStopping.value;
            loudnessRunning.value = false;
            loudnessStopping.value = false;
            $q.notify({
                message: t('qt.lnModal.finished') + stoppedSuffix(stopped, loudnessFailed),
                color: loudnessFailed > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            // Tags (and maybe audio) changed: refresh so the list shows the new values
            if (!loudnessConfig.value.dryRun && loudnessDoneCount.value > loudnessFailed) {
                reloadQuickTagKeepingSelection(targetFiles);
            }
        }
    }));

    $1t.send('loudnessStart', {
        config: {
            ...loudnessConfig.value,
            skipTagged: loudnessConfig.value.skipTagged && !loudnessConfig.value.dryRun,
            apply: changesAudio ? loudnessConfig.value.apply : 'none',
            threads: 0,
        },
        files: targetFiles,
    });
}

defineExpose({ open });
</script>
