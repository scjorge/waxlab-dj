<template>
<div class='text-center an-root'>

    <!-- Sub-tabs: Perfis / Executar -->
    <q-tabs
        v-model='activeTab'
        dense
        active-color='primary'
        indicator-color='primary'
        align='center'
        class='bg-darker text-grey-5 an-subtabs'
    >
        <q-tab name='profiles' icon='mdi-tune-variant' :label='t("at.tabProfiles")' />
        <q-tab name='run' icon='mdi-play-circle-outline' :label='t("at.tabRun")' />
    </q-tabs>

    <!-- TAB: PERFIS -->
    <div v-if='activeTab === "profiles"' class='an-tab-panel'>
        <div class='an-profiles-scroll'>
            <div style='max-width: 800px; margin: auto;'>
                <!-- What to analyze -->
                <div class='text-subtitle2 text-bold text-primary'>{{ t('analyzer.targetTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('analyzer.targetDesc') }}</div>
                <div class='column flex-center'>
                    <q-toggle left-label class='justify-between' style='width: 320px;' :label='t("analyzer.analyzeBpm")' v-model='config.analyzeBpm' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 320px;' :label='t("analyzer.analyzeKey")' v-model='config.analyzeKey' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 320px;' :label='t("analyzer.analyzeSimilarity")' v-model='config.analyzeSimilarity' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 320px;' :label='t("analyzer.useDiscogsEffnet")' v-model='config.useDiscogsEffnet' :disable='running || !config.analyzeSimilarity' />
                    <q-toggle left-label class='justify-between' style='width: 320px;' :label='t("analyzer.saveGenreFromModel")' v-model='config.saveGenreFromModel' :disable='running || !config.analyzeSimilarity || !config.useDiscogsEffnet || config.dryRun' />
                </div>

                <!-- Similarity index card -->
                <div v-if='similarityStats' class='q-mx-auto q-mt-md q-pa-sm rounded-borders bg-darker row items-center justify-between' style='max-width: 460px; border: 1px solid rgba(255,255,255,0.08);'>
                    <div class='text-left'>
                        <div class='text-caption text-primary text-weight-bold'>{{ t('analyzer.similarityIndexTitle') }}</div>
                        <div class='text-caption text-grey-5'>
                            {{ similarityStats.analyzedEmbeddings }} {{ t('analyzer.embeddingsReady') }} · {{ similarityStats.modelName }} v{{ similarityStats.modelVersion }}
                            <span v-if='similarityStats.missingFiles > 0' class='text-amber-5 q-ml-xs'>
                                · {{ similarityStats.missingFiles }} {{ t('analyzer.missingFiles') }}
                            </span>
                        </div>
                    </div>
                    <div class='row items-center q-gutter-x-xs'>
                        <q-btn flat dense no-caps size='sm' :color='similarityStats.missingFiles > 0 ? "amber-5" : "grey-5"' icon='mdi-broom' :label='t("analyzer.purgeMissing")' :loading='purgingMissing' @click='confirmPurgeMissing' :disable='running || rebuildingIndex || purgingMissing'>
                            <q-tooltip>{{ t('analyzer.purgeMissingHint') }}</q-tooltip>
                        </q-btn>
                        <q-btn flat dense no-caps size='sm' color='primary' icon='mdi-database-refresh-outline' :label='t("analyzer.rebuildIndex")' :loading='rebuildingIndex' @click='rebuildSimilarityIndex' :disable='running || rebuildingIndex || purgingMissing'>
                            <q-tooltip>{{ t('analyzer.rebuildIndexHint') }}</q-tooltip>
                        </q-btn>
                    </div>
                </div>

                <!-- Key format -->
                <q-separator class='q-mx-auto' style='max-width: 513px; margin-top: 30px;' inset color='dark' />
                <div class='text-subtitle2 text-bold text-primary custom-margin'>{{ t('analyzer.keyFormatTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('analyzer.keyFormatDesc') }}</div>
                <q-btn-toggle
                    v-model='config.keyFormat'
                    :options='KEY_FORMATS'
                    toggle-color='primary'
                    no-caps
                    unelevated
                    :disable='running || !config.analyzeKey'
                />

                <!-- Options -->
                <q-separator class='q-mx-auto' style='max-width: 513px; margin-top: 30px;' inset color='dark' />
                <div class='text-subtitle2 text-bold text-primary custom-margin' style='margin-bottom: var(--space-3);'>{{ t('renamer.options') }}</div>
                <div class='column flex-center'>
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("renamer.subfolders")' v-model='config.subfolders' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.roundBpm")' v-model='config.roundBpm' :disable='running || !config.analyzeBpm' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.overwriteBpm")' v-model='config.overwriteBpm' :disable='running || !config.analyzeBpm || config.dryRun' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.overwriteKey")' v-model='config.overwriteKey' :disable='running || !config.analyzeKey || config.dryRun' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.overwriteGenre")' v-model='config.overwriteGenre' :disable='running || !config.saveGenreFromModel || config.dryRun' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.dryRun")' v-model='config.dryRun' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.forceReanalyzeSimilarity")' v-model='config.forceReanalyzeSimilarity' :disable='running || !config.analyzeSimilarity' />
                </div>
            </div>
        </div>

        <!-- Bottom profile bar -->
        <div class='an-profile-bar row items-center no-wrap q-px-md'>
            <div class='col row items-center no-wrap' style='min-width: 0;'>
                <ToolProfileBar
                    :model-value='$1t.settings.value.analyzerProfile'
                    :profiles='profileNames'
                    @select='loadProfile'
                    @save='saveProfile'
                    @save-as='saveProfileAs'
                    @new-profile='newProfile'
                    @remove='removeProfile'
                />
            </div>
            <div class='col-auto row items-center justify-center q-px-md'>
                <q-btn dense unelevated color='primary' icon='mdi-play-circle-outline' class='rounded-borders q-px-md text-black text-weight-medium' @click='activeTab = "run"'>
                    {{ t('at.goToRun') }}
                </q-btn>
            </div>
            <div class='col'></div>
        </div>
    </div>

    <!-- TAB: EXECUTAR -->
    <div v-if='activeTab === "run"' class='an-run-container'>
        <div style='max-width: 860px; margin: auto;'>
            <div class='text-subtitle2 text-bold text-primary'>{{ t('at.selectInput') }}</div>
            <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('tools.inputExplorerHint') }}</div>

            <div style='max-width: 760px; margin: auto;'>
                <ToolInputExplorer v-model='config.path' :disable='running' />
            </div>

            <q-separator class='q-mx-auto q-my-lg' style='max-width: 513px;' color='dark' />

            <div style='max-width: 526px; margin: 0 auto;' class='text-left'>
                <div class='text-subtitle2 text-bold text-primary text-center q-mb-xs'>{{ t('at.profiles') }}</div>
                <div class='text-subtitle2 text-grey-6 text-center q-mb-md'>{{ t('qt.atModal.profile') }}</div>

                <div class='row items-center q-gutter-sm'>
                    <q-select
                        filled
                        dense
                        class='col'
                        v-model='$1t.settings.value.analyzerProfile'
                        :options='profileNames'
                        :label='t("qt.atModal.profile")'
                        :disable='running'
                        popup-content-class='no-shadow'
                        @update:model-value='loadProfile'
                    />
                    <q-btn
                        outline
                        dense
                        no-caps
                        color='primary'
                        icon='mdi-tune-variant'
                        class='q-px-sm'
                        :disable='running'
                        :label='t("at.editProfiles")'
                        @click='activeTab = "profiles"'
                    />
                </div>

                <div class='q-pa-sm bg-darker rounded-borders text-caption q-mt-sm' style='border: 1px solid rgba(255,255,255,0.08);'>
                    <div class='text-grey-4'>
                        <span class='text-grey-6'>BPM:</span>
                        <span class='text-white q-ml-xs'>{{ config.analyzeBpm ? (config.overwriteBpm ? 'ON (Overwrite)' : 'ON') : 'OFF' }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ fieldLabel('key') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.analyzeKey ? `${config.keyFormat.toUpperCase()}${config.overwriteKey ? ' (Overwrite)' : ''}` : 'OFF' }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('analyzer.dryRun') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.dryRun ? 'ON' : 'OFF' }}</span>
                    </div>
                </div>
            </div>

            <!-- Start / Stop -->
            <div class='row justify-center q-mt-lg q-pb-md'>
                <q-btn
                    v-if='!running'
                    unelevated
                    color='primary'
                    text-color='black'
                    class='q-px-lg text-weight-bold'
                    icon='mdi-play'
                    :label='t("common.start")'
                    :disable='!config.path || (!config.analyzeBpm && !config.analyzeKey)'
                    @click='start'
                />
                <q-btn
                    v-else
                    unelevated
                    color='red'
                    class='q-px-lg text-weight-bold'
                    icon='mdi-stop'
                    :loading='stopping'
                    :label='t("common.stop")'
                    @click='stop'
                />
            </div>

            <!-- Results -->
            <div v-if='started' class='q-mt-md text-left'>
                <div class='bg-darker q-pa-md q-mb-md rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-subtitle2 text-bold text-primary'>
                            <template v-if='running && scanningDirs'>
                                {{ t('repair.scanningDirs') }}<span v-if='scanCurrentDir' class='text-grey-4 text-weight-regular'> · {{ scanCurrentDir }}</span>
                            </template>
                            <template v-else>
                                {{ running ? t('analyzer.analyzing') : t('analyzer.done') }}
                            </template>
                        </span>
                        <span v-if='running && scanningDirs' class='monospace text-grey-4'>{{ scanFilesFound }} {{ t('repair.filesFound') }}</span>
                        <span v-else class='monospace text-grey-4'>{{ processed }} / {{ total }} · {{ Math.round(progress * 100) }}%</span>
                    </div>
                    <q-linear-progress :indeterminate='running && scanningDirs' :value='progress' color='primary' size='10px' rounded :stripe='running' class='q-my-sm' />
                    <div class='row items-center justify-between text-caption text-grey-5'>
                        <div>
                            {{ t('loudness.analyzed') }}: <span class='monospace text-bold text-primary'>{{ counts.ok }}</span>
                            · {{ t('loudness.failed') }}: <span class='monospace text-bold text-red'>{{ counts.failed }}</span>
                        </div>
                        <q-btn-toggle
                            v-if='failedResults.length > 0'
                            v-model='resultsFilter'
                            dense
                            no-caps
                            unelevated
                            size='sm'
                            toggle-color='primary'
                            toggle-text-color='black'
                            color='dark'
                            text-color='grey-4'
                            :options='[
                                { label: t("analyzer.recentCount", { count: results.length }), value: "recent" },
                                { label: t("analyzer.errorsCount", { count: counts.failed }), value: "failed" },
                            ]'
                        />
                    </div>
                </div>

                <div v-if='displayedResults.length > 0' class='row no-wrap text-caption text-weight-medium text-grey-6 text-uppercase q-px-md q-pb-xs'>
                    <div class='col'>{{ t('loudness.colFile') }}</div>
                    <div class='an-cell'>BPM</div>
                    <div class='an-cell'>{{ fieldLabel('key') }}</div>
                    <div class='an-cell'>{{ t('analyzer.confidence') }}</div>
                    <div class='an-cell'>{{ fieldLabel('genre') }}</div>
                    <div class='an-cell'>{{ t('analyzer.simShort') }}</div>
                    <div class='an-state'></div>
                </div>
                <div v-for='item in displayedResults' :key='item.path' class='row items-center no-wrap q-px-md q-py-xs an-row'>
                    <div class='col ellipsis text-caption text-grey-4'>
                        {{ fileName(item.path) }}
                        <div v-if='item.error' class='text-caption text-red ellipsis'>{{ item.error }}</div>
                    </div>
                    <div class='an-cell monospace text-amber-4'>{{ item.bpm != null ? formatBpm(item.bpm) : '-' }}</div>
                    <div class='an-cell monospace text-primary text-bold'>{{ item.key || '-' }}</div>
                    <div class='an-cell monospace text-grey-5'>{{ item.confidence != null ? `${item.confidence}%` : '-' }}</div>
                    <div class='an-cell ellipsis text-cyan-4' style='width: 110px;'>{{ item.detectedGenre || '-' }}</div>
                    <div class='an-cell monospace text-caption' :class='item.similarityStatus === "computed" ? "text-primary" : item.similarityStatus === "reused" ? "text-cyan-4" : item.similarityStatus?.startsWith("failed") ? "text-red" : "text-grey-6"'>
                        {{ item.similarityStatus === 'computed' ? 'NEW' : item.similarityStatus === 'reused' ? 'REUSED' : item.similarityStatus?.startsWith('failed') ? 'ERR' : '-' }}
                        <q-tooltip v-if='item.similarityStatus?.startsWith("failed")'>{{ item.similarityStatus }}</q-tooltip>
                    </div>
                    <div class='an-state'>
                        <q-icon
                            :name='item.state === "failed" ? "mdi-alert-circle" : "mdi-check"'
                            :color='item.state === "failed" ? "red" : "primary"'
                            size='xs'
                        />
                    </div>
                </div>
            </div>
        </div>
    </div>

</div>
</template>

<script lang='ts' setup>
import type { AnalyzerFileResult } from '../generated/protocol';
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useRoute } from 'vue-router';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useServerEvent, useServerEvents } from '../scripts/events';
import type { EventOf, EventsWithPrefix } from '../scripts/protocol';
import { translateError, useI18n, fieldLabel } from '../scripts/i18n';
import { formatBpm } from '../scripts/utils';
import ToolProfileBar from '../components/ToolProfileBar.vue';
import ToolInputExplorer from '../components/ToolInputExplorer.vue';

const KEY_FORMATS = computed(() => [
    { label: 'Camelot (8A / 8B)', value: 'camelot' },
    { label: 'Open Key (1m / 1d)', value: 'openkey' },
    { label: t('analyzer.keyStandard'), value: 'standard' },
]);

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();
const route = useRoute();

const activeTab = ref<'profiles' | 'run'>(route.query.tab === 'run' ? 'run' : 'profiles');
const config = ref(Object.assign({}, $1t.settings.value.analyzer));

const profileNames = computed(() =>
    $1t.settings.value.analyzerProfiles.map(p => p.name)
);

function loadProfile(name: string) {
    const p = $1t.settings.value.analyzerProfiles.find(x => x.name === name);
    if (!p) return;
    const prevPath = config.value.path;
    config.value = Object.assign({}, config.value, p.config, { path: prevPath });
    Object.assign($1t.settings.value.analyzer, config.value);
    $1t.settings.value.analyzerProfile = name;
    $1t.saveSettings(false);
}

function saveProfile() {
    $1t.settings.value.saveAnalyzerProfile($1t.settings.value.analyzerProfile, config.value);
    Object.assign($1t.settings.value.analyzer, config.value);
    $1t.saveSettings();
}

function saveProfileAs(name: string) {
    $1t.settings.value.saveAnalyzerProfile(name, config.value);
    Object.assign($1t.settings.value.analyzer, config.value);
    $1t.settings.value.analyzerProfile = name;
    $1t.saveSettings();
}

function newProfile(name: string) {
    $1t.settings.value.saveAnalyzerProfile(name, {
        subfolders: true,
        analyzeBpm: true,
        analyzeKey: true,
        keyFormat: 'camelot',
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
    loadProfile(name);
    $1t.saveSettings();
}

function removeProfile() {
    const idx = $1t.settings.value.analyzerProfiles.findIndex(p => p.name === $1t.settings.value.analyzerProfile);
    if (idx === -1 || $1t.settings.value.analyzerProfiles.length <= 1) return;
    $1t.settings.value.analyzerProfiles.splice(idx, 1);
    loadProfile($1t.settings.value.analyzerProfiles[0].name);
    $1t.saveSettings();
}

type AnalyzerResult = AnalyzerFileResult;

const similarityStats = ref<any>(null);
const rebuildingIndex = ref(false);
const purgingMissing = ref(false);

function fetchSimilarityStats() {
    $1t.send('similarityStats');
}

function rebuildSimilarityIndex() {
    if (rebuildingIndex.value) return;
    rebuildingIndex.value = true;
    $1t.send('similarityRebuildIndex');
}

function confirmPurgeMissing() {
    if (purgingMissing.value) return;
    if (!similarityStats.value?.missingFiles) {
        $q.notify({
            message: t('analyzer.purgeMissingNone'),
            color: 'info',
            textColor: 'black',
            position: 'top-right',
            timeout: 2500,
        });
        return;
    }
    $q.dialog({
        title: t('analyzer.purgeMissing'),
        message: t('analyzer.purgeMissingConfirm', { count: similarityStats.value.missingFiles }),
        cancel: true,
        ok: { color: 'amber-5', textColor: 'black' },
    }).onOk(() => {
        purgingMissing.value = true;
        $1t.send('similarityPurgeMissing');
    });
}

const MAX_VISIBLE_RESULTS = 200;
const running = ref(false);
const stopping = ref(false);
const scanningDirs = ref(false);
const scanFilesFound = ref(0);
const scanCurrentDir = ref('');
const started = ref(false);
const total = ref(0);
const okCount = ref(0);
const failedCount = ref(0);
const results = ref<AnalyzerResult[]>([]);
const failedResults = ref<AnalyzerResult[]>([]);
const resultsFilter = ref<'recent' | 'failed'>('recent');

const processed = computed(() => okCount.value + failedCount.value);
const progress = computed(() => total.value > 0 ? processed.value / total.value : 0);
const counts = computed(() => ({ ok: okCount.value, failed: failedCount.value }));
const displayedResults = computed(() =>
    resultsFilter.value === 'failed' ? failedResults.value : results.value
);

function fileName(p: string) {
    return p.split(/[\\/]/).pop() || p;
}

function start() {
    if (!config.value.path || running.value) return;
    $1t.settings.value.analyzer = JSON.parse(JSON.stringify(config.value));
    $1t.saveSettings(false);
    results.value = [];
    failedResults.value = [];
    resultsFilter.value = 'recent';
    okCount.value = 0;
    failedCount.value = 0;
    total.value = 0;
    scanningDirs.value = false;
    scanFilesFound.value = 0;
    scanCurrentDir.value = '';
    started.value = true;
    running.value = true;
    $1t.send('analyzerStart', { config: { ...config.value } });
}

function stop() {
    // Stays running (button shows a spinner) until the backend confirms: files in flight finish first
    stopping.value = true;
    $1t.send('analyzerStop');
}

onMounted(() => {
    const onAnalyzerEvent = (json: EventsWithPrefix<'analyzer'> | EventOf<'browse'>) => {
        if (json.action === 'browse') {
            config.value.path = json.path;
        } else if (json.action === 'analyzerScanning') {
            if (stopping.value) return;
            running.value = true;
            started.value = true;
            scanningDirs.value = true;
            scanFilesFound.value = json.filesFound ?? 0;
            scanCurrentDir.value = json.currentDir || '';
        } else if (json.action === 'analyzerStart') {
            running.value = true;
            stopping.value = false;
            scanningDirs.value = false;
            started.value = true;
            total.value = json.files ?? 0;
        } else if (json.action === 'analyzerProgress' && json.status) {
            // Results after Stop are files that were in flight and did finish
            const item: AnalyzerResult = json.status;
            const isFail = item.state === 'failed' || !!item.similarityStatus?.startsWith('failed');
            if (isFail) {
                failedCount.value += 1;
                failedResults.value.unshift(item);
                if (failedResults.value.length > MAX_VISIBLE_RESULTS) {
                    failedResults.value.pop();
                }
            } else {
                okCount.value += 1;
            }
            results.value.unshift(item);
            if (results.value.length > MAX_VISIBLE_RESULTS) {
                results.value.pop();
            }
        } else if (json.action === 'analyzerDone') {
            running.value = false;
            stopping.value = false;
            scanningDirs.value = false;
            fetchSimilarityStats();
            $q.notify({
                message: json.disconnected
                    ? t('analyzer.driveDisconnected')
                    : json.stopped
                        ? `${t('analyzer.done')} (Stopped)`
                        : t('analyzer.done'),
                color: json.disconnected || json.stopped ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: json.disconnected ? 5000 : 3000,
            });
        }
    };
    useServerEvents('analyzer', onAnalyzerEvent);
    useServerEvent('browse', (e) => { if (e.context === 'an') onAnalyzerEvent(e); });
    const onSimilarityEvent = (json: EventsWithPrefix<'similarity'>) => {
        if (json.action === 'similarityStats') {
            const wasRebuilding = rebuildingIndex.value;
            rebuildingIndex.value = false;
            if (json.ok) {
                similarityStats.value = json.stats;
                if (wasRebuilding) {
                    $q.notify({
                        message: t('analyzer.rebuildIndexDone', { count: json.stats?.analyzedEmbeddings ?? 0 }),
                        color: 'positive',
                        textColor: 'black',
                        position: 'top-right',
                        timeout: 3000,
                    });
                }
            } else if (wasRebuilding) {
                $q.notify({
                    message: json.error ? translateError(json.error) : t('analyzer.rebuildIndexError'),
                    color: 'negative',
                    position: 'top-right',
                    timeout: 4000,
                });
            }
        } else if (json.action === 'similarityPurged') {
            purgingMissing.value = false;
            if (json.ok) {
                similarityStats.value = json.stats;
                $q.notify({
                    message: t('analyzer.purgeMissingDone', { count: json.purged ?? 0 }),
                    color: 'positive',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 3000,
                });
            } else {
                $q.notify({
                    message: json.error ? translateError(json.error) : t('analyzer.purgeMissingError'),
                    color: 'negative',
                    position: 'top-right',
                    timeout: 4000,
                });
            }
        }
    };
    useServerEvents('similarity', onSimilarityEvent);
    const activeProf = $1t.settings.value.analyzerProfiles.find(
        p => p.name === $1t.settings.value.analyzerProfile,
    );
    if (activeProf) {
        const prevPath = config.value.path;
        config.value = Object.assign({}, config.value, activeProf.config, { path: prevPath });
    }
    fetchSimilarityStats();
});

onUnmounted(() => {
});
</script>

<style lang='scss' scoped>
.an-root {
    height: calc(100vh - 96px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.an-subtabs {
    flex-shrink: 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.an-tab-panel {
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.an-profiles-scroll {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 16px 32px;
}
.an-run-container {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 28px 24px 48px;
}
.an-profile-bar {
    flex-shrink: 0;
    width: 100%;
    height: 64px;
    background-color: var(--q-accent);
}
.an-row {
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}
.an-cell {
    width: 88px;
    text-align: right;
    font-size: var(--fs-sm);
}
.an-state {
    width: 30px;
    text-align: right;
}
.custom-margin {
    margin-top: 28px !important;
}
</style>
