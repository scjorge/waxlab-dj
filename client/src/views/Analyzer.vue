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
                    push
                    :disable='running || !config.analyzeKey'
                />

                <!-- Options -->
                <q-separator class='q-mx-auto' style='max-width: 513px; margin-top: 30px;' inset color='dark' />
                <div class='text-subtitle2 text-bold text-primary custom-margin' style='margin-bottom: 8px;'>{{ t('renamer.options') }}</div>
                <div class='column flex-center'>
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("renamer.subfolders")' v-model='config.subfolders' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.roundBpm")' v-model='config.roundBpm' :disable='running || !config.analyzeBpm' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.overwriteBpm")' v-model='config.overwriteBpm' :disable='running || !config.analyzeBpm || config.dryRun' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.overwriteKey")' v-model='config.overwriteKey' :disable='running || !config.analyzeKey || config.dryRun' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("analyzer.dryRun")' v-model='config.dryRun' :disable='running' />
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
                <q-btn dense push color='primary' icon='mdi-play-circle-outline' class='rounded-borders q-px-md text-black text-weight-medium' @click='activeTab = "run"'>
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
            <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('renamer.ioHint') }}</div>

            <div class='row justify-center input' style='max-width: 640px; margin: auto;'>
                <q-input filled class='col-10' :label='t("loudness.musicFolder")' v-model='config.path' :disable='running'>
                    <template v-slot:append>
                        <q-btn round dense flat icon='mdi-open-in-app' class='text-grey-4' @click='$1t.browse("an", config.path)' :disable='running' />
                    </template>
                </q-input>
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
                        <span class='text-grey-6 q-ml-md'>Key:</span>
                        <span class='text-white q-ml-xs'>{{ config.analyzeKey ? `${config.keyFormat.toUpperCase()}${config.overwriteKey ? ' (Overwrite)' : ''}` : 'OFF' }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('analyzer.dryRun') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.dryRun ? 'ON' : 'OFF' }}</span>
                    </div>
                </div>
            </div>

            <!-- Start / Stop -->
            <div class='q-mt-lg q-pb-md'>
                <q-btn
                    v-if='!running'
                    push
                    size='lg'
                    color='primary'
                    text-color='black'
                    class='text-weight-bold q-px-xl'
                    icon='mdi-sine-wave'
                    :label='t("common.start")'
                    :disable='!config.path || (!config.analyzeBpm && !config.analyzeKey)'
                    @click='start'
                />
                <q-btn
                    v-else
                    push
                    size='lg'
                    color='red'
                    class='text-weight-bold q-px-xl'
                    icon='mdi-stop'
                    :label='t("common.stop")'
                    @click='stop'
                />
            </div>

            <!-- Results -->
            <div v-if='started' class='q-mt-md text-left'>
                <div class='bg-darker q-pa-md q-mb-md rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-subtitle2 text-bold text-primary'>{{ running ? t('analyzer.analyzing') : t('analyzer.done') }}</span>
                        <span class='monospace text-grey-4'>{{ processed }} / {{ total }} · {{ Math.round(progress * 100) }}%</span>
                    </div>
                    <q-linear-progress :value='progress' color='primary' size='10px' rounded :stripe='running' class='q-my-sm' />
                    <div class='text-caption text-grey-5'>
                        {{ t('loudness.analyzed') }}: <span class='monospace text-bold text-primary'>{{ counts.ok }}</span>
                        · {{ t('loudness.failed') }}: <span class='monospace text-bold text-red'>{{ counts.failed }}</span>
                    </div>
                </div>

                <div v-if='results.length > 0' class='row no-wrap text-caption text-weight-medium text-grey-6 text-uppercase q-px-md q-pb-xs'>
                    <div class='col'>{{ t('loudness.colFile') }}</div>
                    <div class='an-cell'>BPM</div>
                    <div class='an-cell'>KEY</div>
                    <div class='an-cell'>{{ t('analyzer.confidence') }}</div>
                    <div class='an-state'></div>
                </div>
                <div v-for='item in results' :key='item.path' class='row items-center no-wrap q-px-md q-py-xs an-row'>
                    <div class='col ellipsis text-caption text-grey-4'>
                        {{ fileName(item.path) }}
                        <div v-if='item.error' class='text-caption text-red ellipsis'>{{ item.error }}</div>
                    </div>
                    <div class='an-cell monospace text-amber-4'>{{ item.bpm != null ? item.bpm : '-' }}</div>
                    <div class='an-cell monospace text-primary text-bold'>{{ item.key || '-' }}</div>
                    <div class='an-cell monospace text-grey-5'>{{ item.confidence != null ? `${item.confidence}%` : '-' }}</div>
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
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import ToolProfileBar from '../components/ToolProfileBar.vue';

const KEY_FORMATS = [
    { label: 'Camelot (8A / 8B)', value: 'camelot' },
    { label: 'Open Key (1m / 1d)', value: 'openkey' },
    { label: 'Standard (Am / C)', value: 'standard' },
];

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();

const activeTab = ref<'profiles' | 'run'>('profiles');
const config = ref(Object.assign({}, $1t.settings.value.analyzer));

const profileNames = computed(() =>
    $1t.settings.value.analyzerProfiles.map(p => p.name)
);

function loadProfile(name: string) {
    const p = $1t.settings.value.analyzerProfiles.find(x => x.name === name);
    if (!p) return;
    const prevPath = config.value.path;
    config.value = Object.assign({}, config.value, p.config, { path: prevPath });
    $1t.settings.value.analyzerProfile = name;
    $1t.saveSettings(false);
}

function saveProfile() {
    $1t.settings.value.saveAnalyzerProfile($1t.settings.value.analyzerProfile, config.value);
    $1t.saveSettings();
}

function saveProfileAs(name: string) {
    $1t.settings.value.saveAnalyzerProfile(name, config.value);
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

interface AnalyzerResult {
    path: string;
    state: string;
    bpm?: number;
    key?: string;
    confidence?: number;
    error?: string;
}

const running = ref(false);
const started = ref(false);
const total = ref(0);
const results = ref<AnalyzerResult[]>([]);

const processed = computed(() => results.value.length);
const progress = computed(() => total.value > 0 ? processed.value / total.value : 0);
const counts = computed(() => {
    let ok = 0;
    let failed = 0;
    for (const r of results.value) {
        if (r.state === 'failed') failed++;
        else ok++;
    }
    return { ok, failed };
});

function fileName(p: string) {
    return p.split(/[\\/]/).pop() || p;
}

function start() {
    if (!config.value.path || running.value) return;
    $1t.settings.value.analyzer = JSON.parse(JSON.stringify(config.value));
    $1t.saveSettings(false);
    results.value = [];
    total.value = 0;
    started.value = true;
    running.value = true;
    $1t.send('analyzerStart', { config: { ...config.value } });
}

function stop() {
    $1t.send('analyzerStop');
}

onMounted(() => {
    $1t.onAnalyzerEvent = (json: any) => {
        if (json.action === 'browse') {
            config.value.path = json.path;
        } else if (json.action === 'analyzerStart') {
            running.value = true;
            started.value = true;
            total.value = json.files ?? 0;
        } else if (json.action === 'analyzerProgress' && json.status) {
            results.value.push(json.status);
        } else if (json.action === 'analyzerDone') {
            running.value = false;
            $q.notify({
                message: t('analyzer.done'),
                color: 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
        }
    };
});

onUnmounted(() => {
    $1t.onAnalyzerEvent = () => {};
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
    font-size: 12px;
}
.an-state {
    width: 30px;
    text-align: right;
}
.custom-margin {
    margin-top: 28px !important;
}
</style>
