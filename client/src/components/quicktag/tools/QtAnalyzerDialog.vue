<!-- BPM / key / similarity analysis with an analyzer profile (Tag screen) -->
<template>
<q-dialog v-model='analyzerDialog' :persistent='analyzing'>
    <q-card style='min-width: 440px; max-width: 90vw;'>
        <q-card-section class='q-pb-sm'>
            <div class='text-subtitle2 text-bold text-primary'>{{ t('nav.analyzer').toUpperCase() }}</div>
            <div class='text-caption text-grey-5'>
                {{ analyzerCustomPaths?.length === 1 ? analyzerCustomPaths[0].split(/[\\/]/).pop() : t('qt.anModal.desc', { count: analyzerCustomPaths ? analyzerCustomPaths.length : tracks.length }) }}
            </div>
        </q-card-section>
        <q-card-section class='q-gutter-sm'>
            <q-select
                filled
                dense
                v-model='selectedAnalyzerProfile'
                :options='analyzerProfileNames'
                :label="t('qt.atModal.profile')"
                :disable='analyzing'
                popup-content-class='no-shadow'
                @update:model-value='onSelectAnalyzerProfile'
            />
            <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                <div class='text-grey-4'>
                    <span class='text-grey-6'>BPM:</span>
                    <span class='text-white q-ml-xs'>{{ analyzerConfig.analyzeBpm ? (analyzerConfig.overwriteBpm ? t('qt.modal.overwrite') : t('common.on')) : t('common.off') }}</span>
                    <span class='text-grey-6 q-ml-md'>{{ t('field.key') }}:</span>
                    <span class='text-white q-ml-xs'>{{ analyzerConfig.analyzeKey ? `${analyzerConfig.keyFormat.toUpperCase()}${analyzerConfig.overwriteKey ? t('qt.modal.overwriteSuffix') : ''}` : t('common.off') }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs'>
                    <span class='text-grey-6'>{{ t('analyzer.dryRun') }}:</span>
                    <span class='text-white q-ml-xs'>{{ analyzerConfig.dryRun ? t('common.on') : t('common.off') }}</span>
                    <span class='text-grey-6 q-ml-md'>{{ t('analyzer.similarityShort') }}:</span>
                    <span class='text-primary q-ml-xs'>{{ analyzerConfig.analyzeSimilarity ? (analyzerConfig.useDiscogsEffnet ? 'Discogs-EffNet' : t('qt.modal.spectral')) : t('common.off') }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs'>
                    <span class='text-grey-6'>{{ t('field.genre') }}:</span>
                    <span class='text-cyan-4 q-ml-xs'>{{ analyzerConfig.saveGenreFromModel ? (analyzerConfig.overwriteGenre ? t('qt.modal.modelOverwrite') : t('qt.modal.model')) : t('common.off') }}</span>
                </div>
            </div>
            <div v-if='analyzing || analyzerDoneCount > 0' class='q-pa-sm bg-darker rounded-borders'>
                <div class='row items-center justify-between text-caption q-mb-xs'>
                    <span class='text-grey-4'>{{ analyzing ? t('analyzer.analyzing') : t('analyzer.done') }}</span>
                    <span class='monospace text-primary'>{{ analyzerDoneCount }} / {{ analyzerTotal }}</span>
                </div>
                <q-linear-progress :value='analyzerTotal > 0 ? analyzerDoneCount / analyzerTotal : 0' color='primary' />
            </div>
        </q-card-section>
        <q-card-actions align='right'>
            <q-btn v-if='analyzing' flat color='red' :loading='analyzerStopping' :label="t('common.stop')" @click='stopAnalyzerFiltered' />
            <q-btn v-else flat color='grey-5' :label="t('common.close')" v-close-popup />
            <q-btn
                v-if='!analyzing'
                flat
                color='primary'
                icon='mdi-sine-wave'
                :label="t('common.start')"
                :disable='!analyzerConfig.analyzeBpm && !analyzerConfig.analyzeKey && !analyzerConfig.analyzeSimilarity'
                @click='startAnalyzerFiltered'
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
const { tracks, stoppedSuffix, listen, reloadQuickTagKeepingSelection } = useQtToolHost();

const analyzerDialog = ref(false);
const analyzerCustomPaths = ref<string[] | undefined>(undefined);
const analyzing = ref(false);
const analyzerStopping = ref(false);
const analyzerTotal = ref(0);
const analyzerDoneCount = ref(0);
const selectedAnalyzerProfile = ref($1t.settings.value.analyzerProfile || 'Default');
const analyzerProfileNames = computed(() =>
    $1t.settings.value.analyzerProfiles.map(p => p.name)
);
const analyzerConfig = ref({
    subfolders: true,
    analyzeBpm: true,
    analyzeKey: true,
    keyFormat: 'camelot' as 'camelot' | 'openkey' | 'standard',
    overwriteBpm: false,
    overwriteKey: false,
    dryRun: false,
    roundBpm: true,
    analyzeSimilarity: true,
    forceReanalyzeSimilarity: false,
    useDiscogsEffnet: true,
    saveGenreFromModel: false,
    overwriteGenre: false,
});

function applyAnalyzerProfileToModal(name: string) {
    const p = $1t.settings.value.analyzerProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.analyzer;
    analyzerConfig.value = {
        subfolders: saved.subfolders !== false,
        analyzeBpm: saved.analyzeBpm !== false,
        analyzeKey: saved.analyzeKey !== false,
        keyFormat: saved.keyFormat || 'camelot',
        overwriteBpm: !!saved.overwriteBpm,
        overwriteKey: !!saved.overwriteKey,
        dryRun: !!saved.dryRun,
        roundBpm: saved.roundBpm !== false,
        analyzeSimilarity: saved.analyzeSimilarity !== false,
        forceReanalyzeSimilarity: !!saved.forceReanalyzeSimilarity,
        useDiscogsEffnet: saved.useDiscogsEffnet !== false,
        saveGenreFromModel: !!saved.saveGenreFromModel,
        overwriteGenre: !!saved.overwriteGenre,
    };
}

function onSelectAnalyzerProfile(name: string) {
    $1t.settings.value.analyzerProfile = name;
    applyAnalyzerProfileToModal(name);
    $1t.saveSettings(false);
}

function open(target?: string | string[]) {
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    analyzerCustomPaths.value = custom;
    selectedAnalyzerProfile.value = $1t.settings.value.analyzerProfile || analyzerProfileNames.value[0] || 'Default';
    applyAnalyzerProfileToModal(selectedAnalyzerProfile.value);
    analyzing.value = false;
    analyzerTotal.value = 0;
    analyzerDoneCount.value = 0;
    analyzerDialog.value = true;
}

function stopAnalyzerFiltered() {
    analyzerStopping.value = true;
    $1t.send('analyzerStop');
}

function startAnalyzerFiltered() {
    const targetFiles = analyzerCustomPaths.value
        ? [...analyzerCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || analyzing.value) return;
    $1t.settings.value.analyzer = Object.assign({}, $1t.settings.value.analyzer, analyzerConfig.value);
    $1t.saveSettings(false);

    analyzing.value = true;
    analyzerStopping.value = false;
    analyzerTotal.value = targetFiles.length;
    analyzerDoneCount.value = 0;
    let analyzerFailed = 0;
    let firstAnalyzerError = '';

    listen('analyzer', events.onPrefix('analyzer', (json) => {
        if (json.action === 'analyzerStart') {
            analyzerTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'analyzerProgress') {
            // Results arriving after Stop are files that were in flight: they did finish, count them
            analyzerDoneCount.value += 1;
            if (json.status?.state === 'failed' || json.status?.similarityStatus?.startsWith('failed')) {
                analyzerFailed += 1;
                if (!firstAnalyzerError) {
                    const name = String(json.status?.path || '').split(/[\\/]/).pop();
                    const err = json.status?.error || json.status?.similarityStatus || '';
                    firstAnalyzerError = err ? `${name}: ${err}` : String(name || '');
                }
            }
        } else if (json.action === 'analyzerDone') {
            analyzing.value = false;
            analyzerStopping.value = false;
            const stopped = !!json.stopped;
            $q.notify({
                message: t('analyzer.done') + stoppedSuffix(stopped, analyzerFailed),
                caption: analyzerFailed > 0 ? firstAnalyzerError : undefined,
                color: stopped || analyzerFailed > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: analyzerFailed > 0 ? 8000 : 3000,
            });
            if (!analyzerConfig.value.dryRun && analyzerDoneCount.value > 0) {
                reloadQuickTagKeepingSelection(targetFiles);
            }
        }
    }));

    $1t.send('analyzerStart', {
        config: { ...analyzerConfig.value },
        files: targetFiles,
    });
}

defineExpose({ open });
</script>
