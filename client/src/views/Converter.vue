<template>
<div class='text-center cv-root'>

    <!-- Sub-tabs: Perfis / Executar -->
    <q-tabs
        v-model='activeTab'
        dense
        active-color='primary'
        indicator-color='primary'
        align='center'
        class='bg-darker text-grey-5 cv-subtabs'
    >
        <q-tab name='profiles' icon='mdi-tune-variant' :label='t("at.tabProfiles")' />
        <q-tab name='run' icon='mdi-play-circle-outline' :label='t("at.tabRun")' />
    </q-tabs>

    <!-- TAB: PERFIS -->
    <div v-if='activeTab === "profiles"' class='cv-tab-panel'>
        <div class='cv-profiles-scroll'>
            <div style='max-width: 800px; margin: auto;'>
                <!-- Target Format -->
                <div class='text-subtitle2 text-bold text-primary'>{{ t('converter.formatTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('converter.formatDesc') }}</div>
                <div class='row justify-center'>
                    <q-select
                        v-model='config.format'
                        :options='FORMAT_OPTIONS'
                        emit-value
                        map-options
                        filled
                        dense
                        style='width: 340px;'
                        :disable='running'
                        popup-content-class='no-shadow'
                    />
                </div>

                <!-- Audio Parameters -->
                <q-separator class='q-mx-auto' style='max-width: 513px; margin-top: 30px;' inset color='dark' />
                <div class='text-subtitle2 text-bold text-primary custom-margin'>{{ t('converter.audioParamsTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('converter.audioParamsDesc') }}</div>
                <div class='row justify-center q-gutter-md'>
                    <q-select
                        v-model='config.sampleRate'
                        :options='SAMPLE_RATE_OPTIONS'
                        emit-value
                        map-options
                        filled
                        dense
                        :label='t("converter.sampleRate")'
                        style='width: 190px;'
                        :disable='running'
                        popup-content-class='no-shadow'
                    />
                    <q-select
                        v-model='config.channels'
                        :options='CHANNEL_OPTIONS'
                        emit-value
                        map-options
                        filled
                        dense
                        :label='t("converter.channels")'
                        style='width: 190px;'
                        :disable='running'
                        popup-content-class='no-shadow'
                    />
                </div>

                <!-- Output Folder -->
                <q-separator class='q-mx-auto' style='max-width: 513px; margin-top: 30px;' inset color='dark' />
                <div class='text-subtitle2 text-bold text-primary custom-margin'>{{ t('renamer.outputFolder') }}</div>
                <div class='column items-center q-mt-sm' style='max-width: 725px; margin: auto;'>
                    <q-toggle
                        left-label
                        class='justify-between'
                        style='width: 340px;'
                        :label='t("renamer.customOutputToggle")'
                        v-model='customOutDir'
                        :disable='running'
                        @update:model-value='onToggleCustomOutDir'
                    />
                    <div v-if='!customOutDir' class='text-caption text-grey-6 q-mt-xs'>
                        {{ t('renamer.outputSameAsInput') }}
                    </div>
                    <div v-else class='full-width q-mt-sm'>
                        <ToolInputExplorer
                            v-model='config.outDir'
                            folders-only
                            :disable='running'
                            :label='t("renamer.outputFolderLabel")'
                        />
                    </div>
                </div>

                <!-- Options -->
                <q-separator class='q-mx-auto' style='max-width: 513px; margin-top: 30px;' inset color='dark' />
                <div class='text-subtitle2 text-bold text-primary custom-margin' style='margin-bottom: var(--space-3);'>{{ t('renamer.options') }}</div>
                <div class='column flex-center'>
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("renamer.subfolders")' v-model='config.subfolders' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("renamer.keepSubfolders")' v-model='config.keepSubfolders' :disable='running || !config.outDir' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("converter.skipSame")' v-model='config.skipSameFormat' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("renamer.overwrite")' v-model='config.overwrite' :disable='running' />
                    <q-toggle left-label class='justify-between' style='width: 340px;' :label='t("converter.copyTags")' v-model='config.copyTags' :disable='running' />
                </div>

                <!-- Original Files -->
                <q-separator class='q-mx-auto' style='max-width: 513px; margin-top: 30px;' inset color='dark' />
                <div class='text-subtitle2 text-bold text-primary custom-margin'>{{ t('converter.originalActionTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('converter.originalActionDesc') }}</div>
                <q-btn-toggle
                    v-model='config.originalAction'
                    :options='ORIGINAL_ACTIONS'
                    :toggle-color='config.originalAction === "delete" ? "red" : (config.originalAction === "trash" ? "amber-8" : "primary")'
                    no-caps
                    unelevated
                    :disable='running'
                />
                <div v-if='config.originalAction === "delete"' class='text-caption text-red q-mt-sm'>
                    <q-icon name='mdi-alert' class='q-mr-xs' />
                    {{ t('converter.deleteWarn') }}
                </div>
            </div>
        </div>

        <!-- Bottom profile bar -->
        <div class='cv-profile-bar row items-center no-wrap q-px-md'>
            <div class='col row items-center no-wrap' style='min-width: 0;'>
                <ToolProfileBar
                    :model-value='$1t.settings.value.converterProfile'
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
    <div v-if='activeTab === "run"' class='cv-run-container'>
        <div style='max-width: 800px; margin: auto;'>
            <!-- Input folder -->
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
                        v-model='$1t.settings.value.converterProfile'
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
                        <span class='text-grey-6'>{{ t('qt.convert.format') }}:</span>
                        <span class='text-white text-bold q-ml-xs'>{{ formatLabel(config.format) }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('converter.sampleRate') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.sampleRate ? `${config.sampleRate} Hz` : t('converter.original') }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs ellipsis' v-if='config.outDir'>
                        <span class='text-grey-6'>{{ t('renamer.outputFolder') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.outDir }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('converter.copyTags') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.copyTags ? 'ON' : 'OFF' }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('converter.originalActionTitle') }}:</span>
                        <span class='text-white q-ml-xs'>{{ originalActionLabel(config.originalAction) }}</span>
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
                    :disable='!config.path'
                    @click='start'
                />
                <q-btn
                    v-else
                    unelevated
                    color='red'
                    class='q-px-lg text-weight-bold'
                    icon='mdi-stop'
                    :label='t("common.stop")'
                    @click='stop'
                />
            </div>

            <!-- Results -->
            <div v-if='started' class='q-mt-md text-left'>
                <div class='bg-darker q-pa-md q-mb-md rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-subtitle2 text-bold text-primary'>{{ running ? t('converter.converting') : t('converter.done') }}</span>
                        <span class='monospace text-grey-4'>{{ processed }} / {{ total }} · {{ Math.round(progress * 100) }}%</span>
                    </div>
                    <q-linear-progress :value='progress' color='primary' size='10px' rounded :stripe='running' class='q-my-sm' />
                    <div class='text-caption text-grey-5'>
                        {{ t('converter.converted') }}: <span class='monospace text-bold text-primary'>{{ counts.done }}</span>
                        · {{ t('loudness.skipped') }}: <span class='monospace text-bold text-grey-4'>{{ counts.skipped }}</span>
                        · {{ t('loudness.failed') }}: <span class='monospace text-bold text-red'>{{ counts.failed }}</span>
                    </div>
                </div>

                <q-virtual-scroll
                    :items='results'
                    :virtual-scroll-item-size='34'
                    class='cv-list'
                    v-slot='{ item }'
                >
                <div :key='item.path' class='row items-center no-wrap q-px-md q-py-xs cv-row'>
                    <div class='col ellipsis text-caption text-grey-4'>
                        {{ fileName(item.path) }}
                        <span v-if='item.outputPath && item.state === "done"' class='text-grey-6'> → {{ fileName(item.outputPath) }}</span>
                        <div v-if='item.error' class='text-caption text-red ellipsis'>{{ item.error }}</div>
                    </div>
                    <q-icon
                        :name='item.state === "done" ? "mdi-check" : (item.state === "skipped" ? "mdi-debug-step-over" : "mdi-alert-circle")'
                        :color='item.state === "done" ? "primary" : (item.state === "skipped" ? "grey-6" : "red")'
                        size='xs'
                    />
                </div>
                </q-virtual-scroll>
            </div>
        </div>
    </div>

</div>
</template>

<script lang='ts' setup>
import { computed, onMounted, onUnmounted, reactive, ref, shallowRef } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useServerEvent, useServerEvents } from '../scripts/events';
import type { EventOf, EventsWithPrefix } from '../scripts/protocol';
import { useI18n } from '../scripts/i18n';
import ToolProfileBar from '../components/ToolProfileBar.vue';
import ToolInputExplorer from '../components/ToolInputExplorer.vue';

const FORMAT_OPTIONS = [
    { label: 'MP3 (320 kbps CBR)', value: 'mp3_320' },
    { label: 'MP3 (256 kbps CBR)', value: 'mp3_256' },
    { label: 'MP3 (192 kbps CBR)', value: 'mp3_192' },
    { label: 'MP3 (VBR V0)', value: 'mp3_v0' },
    { label: 'FLAC (Lossless)', value: 'flac' },
    { label: 'WAV (16-bit PCM)', value: 'wav' },
    { label: 'WAV (24-bit PCM)', value: 'wav_24' },
    { label: 'AIFF (16-bit PCM)', value: 'aiff' },
    { label: 'AIFF (24-bit PCM)', value: 'aiff_24' },
    { label: 'M4A / AAC (256 kbps)', value: 'm4a_256' },
    { label: 'M4A / AAC (320 kbps)', value: 'm4a_320' },
    { label: 'OGG Vorbis (q8)', value: 'ogg' },
    { label: 'Opus (192 kbps)', value: 'opus' },
];

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();

const SAMPLE_RATE_OPTIONS = computed(() => [
    { label: t('converter.original'), value: null },
    { label: '44100 Hz', value: 44100 },
    { label: '48000 Hz', value: 48000 },
    { label: '96000 Hz', value: 96000 },
]);

const CHANNEL_OPTIONS = computed(() => [
    { label: t('converter.original'), value: null },
    { label: t('converter.stereo'), value: 2 },
    { label: t('converter.mono'), value: 1 },
]);

const ORIGINAL_ACTIONS = computed(() => [
    { label: t('converter.actionKeep'), value: 'keep' },
    { label: t('converter.actionTrash'), value: 'trash' },
    { label: t('converter.actionDelete'), value: 'delete' },
]);

const activeTab = ref<'profiles' | 'run'>('profiles');
const config = ref(Object.assign({}, $1t.settings.value.converter));
const customOutDir = ref(Boolean(config.value.outDir && config.value.outDir.trim()));

function onToggleCustomOutDir(enabled: boolean) {
    if (!enabled) {
        config.value.outDir = '';
    }
}

const profileNames = computed(() =>
    $1t.settings.value.converterProfiles.map(p => p.name)
);

function formatLabel(val: string) {
    return FORMAT_OPTIONS.find(f => f.value === val)?.label || val;
}

function originalActionLabel(val: string) {
    return ORIGINAL_ACTIONS.value.find(a => a.value === val)?.label || val;
}

function loadProfile(name: string) {
    const p = $1t.settings.value.converterProfiles.find(x => x.name === name);
    if (!p) return;
    const prevPath = config.value.path;
    config.value = Object.assign({}, config.value, p.config, { path: prevPath });
    customOutDir.value = Boolean(config.value.outDir && config.value.outDir.trim());
    $1t.settings.value.converterProfile = name;
    $1t.saveSettings(false);
}

function saveProfile() {
    $1t.settings.value.saveConverterProfile($1t.settings.value.converterProfile, config.value);
    $1t.saveSettings();
}

function saveProfileAs(name: string) {
    $1t.settings.value.saveConverterProfile(name, config.value);
    $1t.settings.value.converterProfile = name;
    $1t.saveSettings();
}

function newProfile(name: string) {
    $1t.settings.value.saveConverterProfile(name, {
        outDir: '',
        subfolders: true,
        keepSubfolders: false,
        format: 'mp3_320',
        sampleRate: null,
        channels: null,
        skipSameFormat: true,
        overwrite: false,
        copyTags: true,
        originalAction: 'keep',
    });
    loadProfile(name);
    $1t.saveSettings();
}

function removeProfile() {
    const idx = $1t.settings.value.converterProfiles.findIndex(p => p.name === $1t.settings.value.converterProfile);
    if (idx === -1 || $1t.settings.value.converterProfiles.length <= 1) return;
    $1t.settings.value.converterProfiles.splice(idx, 1);
    loadProfile($1t.settings.value.converterProfiles[0].name);
    $1t.saveSettings();
}

interface ConvertResult {
    path: string;
    outputPath?: string;
    state: 'done' | 'skipped' | 'failed';
    error?: string;
}

const running = ref(false);
const started = ref(false);
const total = ref(0);
// Plain buffer + batched publish: huge runs (100k files) must not deep-proxy the list or re-render
// per event. q-virtual-scroll only notices a new array reference, so each flush publishes a copy.
let buffer: ConvertResult[] = [];
const results = shallowRef<ConvertResult[]>([]);
const counts = reactive({ done: 0, skipped: 0, failed: 0 });
const processed = ref(0);
let flushQueued = false;
function flushResults() {
    flushQueued = false;
    results.value = buffer.slice();
}
function pushResult(r: ConvertResult) {
    buffer.push(r);
    counts[r.state] = (counts[r.state] ?? 0) + 1;
    processed.value++;
    if (!flushQueued) {
        flushQueued = true;
        // Copy cost grows with the list: publish less often on very large runs
        setTimeout(flushResults, buffer.length > 20000 ? 500 : 100);
    }
}
const progress = computed(() => total.value > 0 ? Math.min(1, processed.value / total.value) : 0);

function fileName(p: string) {
    return p.split(/[\\/]/).pop() || p;
}

function start() {
    if (!config.value.path || running.value) return;
    $1t.settings.value.converter = JSON.parse(JSON.stringify(config.value));
    $1t.saveSettings(false);
    buffer = [];
    results.value = [];
    counts.done = 0; counts.skipped = 0; counts.failed = 0;
    processed.value = 0;
    total.value = 0;
    started.value = true;
    running.value = true;
    $1t.send('converterStart', {
        config: {
            ...config.value,
            outDir: config.value.outDir?.trim() ? config.value.outDir.trim() : null,
        }
    });
}

function stop() {
    $1t.send('converterStop');
}

onMounted(() => {
    const onConverterEvent = (json: EventsWithPrefix<'converter'>) => {
        if (json.action === 'converterStart') {
            running.value = true;
            started.value = true;
            total.value = json.files ?? 0;
        } else if (json.action === 'converterProgress' && json.status) {
            pushResult(json.status);
        } else if (json.action === 'converterDone') {
            running.value = false;
            flushResults();
            $q.notify({
                message: json.stopped ? `${t('converter.done')} ${t('qt.tool.stopped')}` : t('converter.done'),
                color: 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
        }
    };
    useServerEvents('converter', onConverterEvent);
});

onUnmounted(() => {
});
</script>

<style lang='scss' scoped>
.cv-root {
    height: calc(100vh - 96px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.cv-subtabs {
    flex-shrink: 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.cv-tab-panel {
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.cv-profiles-scroll {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 16px 32px;
}
.cv-run-container {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 28px 24px 48px;
}
.cv-profile-bar {
    flex-shrink: 0;
    width: 100%;
    height: 64px;
    background-color: var(--q-accent);
}
.cv-list {
    max-height: 55vh;
}
.cv-row {
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}
.custom-margin {
    margin-top: 28px !important;
}
</style>
