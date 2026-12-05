<template>
<div class='text-center ln-root'>

    <!-- Sub-tabs: Perfis / Executar -->
    <q-tabs
        v-model='activeTab'
        dense
        active-color='primary'
        indicator-color='primary'
        align='center'
        class='bg-darker text-grey-5 ln-subtabs'
    >
        <q-tab name='profiles' icon='mdi-tune-variant' :label='t("at.tabProfiles")' />
        <q-tab name='run' icon='mdi-play-circle-outline' :label='t("at.tabRun")' />
    </q-tabs>

    <!-- TAB: PERFIS -->
    <div v-if='activeTab === "profiles"' class='ln-tab-panel'>
        <div class='ln-profiles-scroll'>
            <div style='max-width: 800px; margin: auto;'>
                <!-- Target -->
                <div class='text-subtitle2 text-bold text-primary'>{{ t('loudness.targetTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('loudness.targetDesc') }}</div>
                <div class='row justify-center items-center q-gutter-sm'>
                    <q-btn-toggle
                        v-model='config.target'
                        :options='TARGETS'
                        toggle-color='primary'
                        no-caps
                        unelevated
                        :disable='running'
                    ></q-btn-toggle>
                    <q-input
                        v-model.number='config.target'
                        type='number'
                        step='0.5'
                        filled
                        dense
                        suffix='LUFS'
                        style='width: 120px;'
                        :disable='running'
                    ></q-input>
                </div>

                <!-- Mode -->
                <div class='text-subtitle2 text-bold text-primary custom-margin'>{{ t('loudness.gainTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('loudness.gainDesc') }}</div>
                <q-btn-toggle
                    v-model='config.mode'
                    :options='MODES'
                    toggle-color='primary'
                    no-caps
                    unelevated
                    :disable='running'
                ></q-btn-toggle>

                <!-- Options -->
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 34px;"' inset color="dark"/>
                <div class='text-subtitle2 text-bold text-primary custom-margin' style='margin-bottom: var(--space-3);'>{{ t('renamer.options') }}</div>
                <div class='column flex-center'>
                    <q-toggle left-label class='justify-between' style='width: 300px;' :label='t("renamer.subfolders")' v-model='config.subfolders' :disable='running'></q-toggle>
                    <q-toggle left-label class='justify-between' style='width: 300px;' :label='t("loudness.preventClipping")' v-model='config.preventClipping' :disable='running'></q-toggle>
                    <q-toggle left-label class='justify-between' style='width: 300px;' :label='t("loudness.skipTagged")' v-model='config.skipTagged' :disable='running || config.dryRun'></q-toggle>
                    <q-toggle left-label class='justify-between' style='width: 300px;' :label='t("loudness.dryRun")' v-model='config.dryRun' :disable='running'></q-toggle>
                </div>
                <div class='text-caption text-grey-6 q-mt-sm'>
                    {{ t('loudness.tagsHint') }}
                </div>

                <!-- Change the audio itself -->
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 34px;"' inset color="dark"/>
                <div class='text-subtitle2 text-bold text-primary custom-margin'>{{ t('loudness.changeVolTitle') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('loudness.changeVolDesc') }}</div>
                <q-btn-toggle
                    v-model='config.apply'
                    :options='APPLY'
                    :toggle-color='config.apply == "none" ? "primary" : "amber-8"'
                    no-caps
                    unelevated
                    :disable='running || config.dryRun'
                ></q-btn-toggle>
                <div v-if='config.apply != "none" && !config.dryRun' class='q-mt-md'>
                    <q-toggle left-label class='justify-between' style='width: 300px;' :label='t("loudness.backup")' v-model='config.backup' :disable='running'></q-toggle>
                    <div class='text-caption text-amber-5 q-mt-xs' style='max-width: 560px; margin: auto;'>
                        <q-icon name='mdi-alert' class='q-mr-xs'></q-icon>
                        <span v-if='config.apply == "track"'>{{ t('loudness.applyTrackHint') }}</span>
                        <span v-else>{{ t('loudness.applyAlbumHint') }}</span>
                        {{ ' ' + t('loudness.formatsHint') + ' ' }}
                        <span v-if='config.backup'>{{ t('loudness.backupHint') }}</span>
                        <span v-else class='text-red text-bold'>{{ t('loudness.noBackupWarn') }}</span>
                    </div>
                </div>
            </div>
        </div>

        <!-- Bottom profile bar -->
        <div class='ln-profile-bar row items-center no-wrap q-px-md'>
            <div class='col row items-center no-wrap' style='min-width: 0;'>
                <ToolProfileBar
                    :model-value='$1t.settings.value.loudnessProfile'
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
    <div v-if='activeTab === "run"' class='ln-run-container'>
        <div style='max-width: 800px; margin: auto;'>
            <!-- Input folder -->
            <div class='text-subtitle2 text-bold text-primary'>{{ t('loudness.selectFolder') }}</div>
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
                        v-model='$1t.settings.value.loudnessProfile'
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
                        <span class='text-grey-6'>{{ t('qt.modal.target') }}:</span>
                        <span class='text-white monospace q-ml-xs'>{{ config.target }} LUFS</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('loudness.gainTitle') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.mode }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('loudness.dryRun') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.dryRun ? 'ON' : 'OFF' }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('loudness.changeVolTitle') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.apply }}</span>
                    </div>
                </div>
            </div>

            <!-- Start -->
            <div class='row justify-center q-mt-lg'>
                <q-btn
                    unelevated
                    color='primary'
                    text-color='black'
                    icon='mdi-play'
                    class='q-px-lg text-weight-bold'
                    :label='t("common.start")'
                    :disable='!config.path || running'
                    @click='confirmStart'
                />
            </div>
            <div class='text-caption text-grey-6 q-mt-sm q-pb-md'>
                <span v-if='!config.path'>{{ t('loudness.selectFirst') }}</span>
                <span v-else-if='config.dryRun'>{{ t('loudness.actionDryRun') }}</span>
                <span v-else-if='changesAudio'>{{ t('loudness.actionChange') }}</span>
                <span v-else>{{ t('loudness.actionTags') }}</span>
            </div>
        </div>

    <!-- Results -->
    <div v-if='activeTab === "run" && started' class='q-px-lg q-pb-xl'>
        <!-- Progress, sticky while scrolling the results -->
        <div class='ln-progress bg-darker q-pa-md q-mb-md' ref='progressPanel'>
            <div class='row items-center no-wrap'>
                <q-icon :name='status.icon' :color='status.color' size='sm' class='q-mr-sm' :class='{"ln-spin": running}'></q-icon>
                <div class='text-subtitle1 text-bold text-left' :class='`text-${status.color}`'>{{status.label}}</div>
                <div class='col text-right text-subtitle2 text-grey-5 monospace'>
                    {{processed}} / {{total}} {{ t('loudness.files') }} · {{Math.round(progress * 100)}}%
                </div>
                <q-btn v-if='running' unelevated color='red' icon='mdi-stop' :label='t("common.stop")' class='q-ml-md' :loading='stopping' @click='stop'></q-btn>
            </div>
            <q-linear-progress :value='progress' color='primary' size='10px' class='q-my-sm' rounded :stripe='running'></q-linear-progress>
            <div class='row justify-between text-caption text-grey-5'>
                <div>{{ t('loudness.elapsed') }} <span class='monospace text-grey-4'>{{fmtTime(elapsed)}}</span><span v-if='running && eta != null'> · {{ t('loudness.remaining') }} <span class='monospace text-grey-4'>~{{fmtTime(eta)}}</span></span></div>
                <div class='ellipsis q-mx-md' style='max-width: 50%;'><span v-if='lastFile'>{{fileName(lastFile)}}</span></div>
                <div>
                    {{ t('loudness.analyzed') }} <span class='monospace text-bold text-grey-4'>{{counts.analyzed}}</span>
                    <span v-if='!lastDryRun'> · {{ t('loudness.written') }} <span class='monospace text-bold text-primary'>{{counts.written}}</span></span>
                    · {{ t('loudness.skipped') }} <span class='monospace text-bold text-grey-4'>{{counts.skipped}}</span>
                    · {{ t('loudness.failed') }} <span class='monospace text-bold text-red'>{{counts.failed}}</span>
                </div>
            </div>
        </div>

        <!-- Virtual list: folder header, column header and track rows flattened (100k files stay smooth) -->
        <q-virtual-scroll
            v-if='rows.length'
            :items='rows'
            :virtual-scroll-item-size='32'
            class='ln-folder ln-list'
            v-slot='{ item }'
        >
            <div v-if='item.kind === "folder"' :key='"f:" + item.path' class='row items-center no-wrap q-px-md q-py-sm bg-darker text-left ln-folder-head'>
                <q-icon name='mdi-folder-music' color='primary' size='sm' class='q-mr-sm'></q-icon>
                <div class='col text-subtitle2 text-grey-4 ellipsis'>{{item.path}}</div>
                <div v-if='item.albumLoudness != null' class='text-caption text-grey-5 q-ml-md text-no-wrap'>
                    {{ t('loudness.colAlbum') }} <span class='monospace text-bold'>{{fmt(item.albumLoudness)}} LUFS</span>
                    <span class='q-ml-md'>{{ t('loudness.colGain') }}</span> <span class='monospace text-bold' :class='gainColor(item.albumGain)'>{{fmtGain(item.albumGain)}} dB</span>
                </div>
            </div>
            <div v-else-if='item.kind === "cols"' :key='"c:" + item.path' class='row no-wrap items-center text-caption text-weight-medium text-grey-6 text-uppercase q-px-md ln-row'>
                <div class='col text-left'>{{ t('loudness.colFile') }}</div>
                <div class='ln-cell'>{{ t('loudness.colLoudness') }}</div>
                <div class='ln-cell'>{{ t('loudness.colRange') }}</div>
                <div class='ln-cell'>{{ t('loudness.colTruePeak') }}</div>
                <div class='ln-cell'>{{ t('loudness.colTrackGain') }}</div>
                <div class='ln-cell'>{{ t('loudness.colAlbumGain') }}</div>
                <div v-if='lastApply' class='ln-cell'>{{ t('loudness.colApplied') }}</div>
                <div class='ln-state'></div>
            </div>
            <div v-else :key='item.track.path' class='row no-wrap items-center q-px-md ln-row ln-track' :class='{ "ln-odd": item.odd }'>
                <div class='col text-left ellipsis text-grey-4'>
                    {{fileName(item.track.path)}}
                    <div v-if='item.track.error' class='text-caption text-red ellipsis'>{{item.track.error}}</div>
                </div>
                <div class='ln-cell monospace'>{{fmt(item.track.loudness)}}<span v-if='item.track.loudness != null' class='text-grey-6'> LUFS</span></div>
                <div class='ln-cell monospace text-grey-5'>{{fmt(item.track.range, 1)}}<span v-if='item.track.range != null' class='text-grey-6'> LU</span></div>
                <div class='ln-cell monospace' :class='{"text-red": (item.track.truePeak ?? -100) > 0}'>{{fmt(item.track.truePeak)}}<span v-if='item.track.truePeak != null' class='text-grey-6'> dBTP</span></div>
                <div class='ln-cell monospace' :class='gainColor(item.track.trackGain)'>{{fmtGain(item.track.trackGain)}}<span v-if='item.track.trackGain != null' class='text-grey-6'> dB</span></div>
                <div class='ln-cell monospace' :class='gainColor(item.track.albumGain)'>{{fmtGain(item.track.albumGain)}}<span v-if='item.track.albumGain != null' class='text-grey-6'> dB</span></div>
                <div v-if='lastApply' class='ln-cell monospace text-bold' :class='gainColor(item.track.appliedGain)'>{{fmtGain(item.track.appliedGain)}}<span v-if='item.track.appliedGain != null' class='text-grey-6'> dB</span></div>
                <div class='ln-state'>
                    <q-icon :name='STATE_ICONS[item.track.state as TrackState].icon' :color='STATE_ICONS[item.track.state as TrackState].color' size='xs'>
                        <q-tooltip>{{STATE_ICONS[item.track.state as TrackState].label}}</q-tooltip>
                    </q-icon>
                </div>
            </div>
        </q-virtual-scroll>
    </div>


    </div>

</div>
</template>

<script lang='ts' setup>
import type { TrackLoudness as GeneratedTrackLoudness, TrackState as GeneratedTrackState } from '../generated/protocol';
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, shallowRef } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useServerEvent, useServerEvents } from '../scripts/events';
import type { EventOf, EventsWithPrefix } from '../scripts/protocol';
import { useI18n } from '../scripts/i18n';
import ToolProfileBar from '../components/ToolProfileBar.vue';
import ToolInputExplorer from '../components/ToolInputExplorer.vue';

type TrackState = GeneratedTrackState;
type TrackLoudness = GeneratedTrackLoudness;

const TARGETS = [
    { label: 'ReplayGain 2.0', value: -18 },
    { label: 'EBU R128', value: -23 },
    { label: 'Streaming', value: -14 },
];
const MODES = computed(() => [
    { label: t('loudness.modeBoth'), value: 'both' },
    { label: t('loudness.modeTrack'), value: 'track' },
    { label: t('loudness.modeAlbum'), value: 'album' },
]);
const APPLY = computed(() => [
    { label: t('loudness.applyNone'), value: 'none' },
    { label: t('loudness.applyTrack'), value: 'track' },
    { label: t('loudness.applyAlbum'), value: 'album' },
]);
const STATE_ICONS = computed<Record<TrackState, { icon: string, color: string, label: string }>>(() => ({
    analyzed: { icon: 'mdi-waveform', color: 'grey-5', label: t('loudness.stateAnalyzed') },
    written: { icon: 'mdi-check', color: 'primary', label: t('loudness.stateWritten') },
    skipped: { icon: 'mdi-debug-step-over', color: 'grey-6', label: t('loudness.stateSkipped') },
    failed: { icon: 'mdi-alert-circle', color: 'red', label: t('loudness.stateFailed') },
}));

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();
const activeTab = ref<'profiles' | 'run'>('profiles');
const config = ref(Object.assign({}, $1t.settings.value.loudness));

const profileNames = computed(() =>
    $1t.settings.value.loudnessProfiles.map(p => p.name)
);

function loadProfile(name: string) {
    const p = $1t.settings.value.loudnessProfiles.find(x => x.name === name);
    if (!p) return;
    const prevPath = config.value.path;
    config.value = Object.assign({}, config.value, p.config, { path: prevPath });
    $1t.settings.value.loudnessProfile = name;
    $1t.saveSettings(false);
}

function saveProfile() {
    $1t.settings.value.saveLoudnessProfile($1t.settings.value.loudnessProfile, config.value);
    $1t.saveSettings();
}

function saveProfileAs(name: string) {
    $1t.settings.value.saveLoudnessProfile(name, config.value);
    $1t.settings.value.loudnessProfile = name;
    $1t.saveSettings();
}

function newProfile(name: string) {
    $1t.settings.value.saveLoudnessProfile(name, {
        subfolders: true,
        target: -18,
        mode: 'both',
        preventClipping: true,
        skipTagged: false,
        dryRun: false,
        apply: 'none',
        backup: true,
    });
    loadProfile(name);
    $1t.saveSettings();
}

function removeProfile() {
    const idx = $1t.settings.value.loudnessProfiles.findIndex(p => p.name === $1t.settings.value.loudnessProfile);
    if (idx === -1 || $1t.settings.value.loudnessProfiles.length <= 1) return;
    $1t.settings.value.loudnessProfiles.splice(idx, 1);
    loadProfile($1t.settings.value.loudnessProfiles[0].name);
    $1t.saveSettings();
}
// Plain (non reactive) store + counters updated per event; the flattened view is rebuilt at most
// a few times per second, so huge runs don't re-group/sort everything on every event.
let tracks = new Map<string, TrackLoudness>();
const counts = reactive({ analyzed: 0, written: 0, skipped: 0, failed: 0 });
const processed = ref(0);
type Row = { kind: 'folder', path: string, albumLoudness?: number, albumGain?: number }
    | { kind: 'cols', path: string }
    | { kind: 'track', track: TrackLoudness, odd: boolean };
const rows = shallowRef<Row[]>([]);
let rebuildTimer: ReturnType<typeof setTimeout> | undefined;
const total = ref(0);
const progress = ref(0);
const running = ref(false);
const started = ref(false);
const stopping = ref(false);
const wasStopped = ref(false);
const lastDryRun = ref(false);
const lastApply = ref(false);
const lastFile = ref<string | undefined>();
const startTime = ref(0);
const now = ref(Date.now());
const progressPanel = ref<HTMLElement | undefined>();
let timer: ReturnType<typeof setInterval> | undefined;

const changesAudio = computed(() => config.value.apply != 'none' && !config.value.dryRun);

/// Changing the audio is destructive, ask first
function confirmStart() {
    if (!changesAudio.value) return start();
    $q.dialog({
        title: t('loudness.confirmTitle'),
        message: t('loudness.confirmMsg', {
            path: config.value.path || '',
            target: config.value.target,
            mode: config.value.apply == 'album' ? t('loudness.confirmModeAlbum') : t('loudness.confirmModeTrack'),
            backup: config.value.backup ? t('loudness.confirmBackupYes') : t('loudness.confirmBackupNo'),
        }),
        cancel: { flat: true, color: 'grey-5', label: t('common.cancel') },
        ok: { label: t('loudness.confirmTitle'), color: config.value.backup ? 'primary' : 'red' },
        persistent: true,
    }).onOk(() => start());
}

/// Start analysis
function start() {
    $1t.settings.value.loudness = JSON.parse(JSON.stringify(config.value));
    $1t.saveSettings(true);
    resetTracks();
    progress.value = 0;
    total.value = 0;
    lastFile.value = undefined;
    stopping.value = false;
    wasStopped.value = false;
    started.value = true;
    lastDryRun.value = config.value.dryRun;
    lastApply.value = changesAudio.value;
    $1t.send('loudnessStart', { config: {
        ...config.value,
        skipTagged: config.value.skipTagged && !config.value.dryRun,
        apply: changesAudio.value ? config.value.apply : 'none',
        threads: 0
    } });
}

/// Stop the analysis
function stop() {
    // Stays "running" (shown as stopping) until the backend confirms: files in flight finish first
    stopping.value = true;
    wasStopped.value = true;
    $1t.lock.value.locked = false;
    $1t.stopLoudness();
}

const elapsed = computed(() => (now.value - startTime.value) / 1000);
/// Remaining seconds, estimated from progress so far
const eta = computed(() => {
    if (progress.value < 0.02 || elapsed.value < 2) return undefined;
    return elapsed.value / progress.value * (1 - progress.value);
});
function isFinal(t: TrackLoudness) {
    return t.state != 'analyzed' || lastDryRun.value;
}

function resetTracks() {
    tracks = new Map();
    counts.analyzed = 0; counts.written = 0; counts.skipped = 0; counts.failed = 0;
    processed.value = 0;
    clearTimeout(rebuildTimer);
    rebuildTimer = undefined;
    rows.value = [];
}

function countTrack(t: TrackLoudness, sign: 1 | -1) {
    counts[t.state] += sign;
    if (t.state == 'written') counts.analyzed += sign;
    if (isFinal(t)) processed.value += sign;
}

/// Same track is sent after analysis and again after writing
function updateTrack(t: TrackLoudness) {
    const old = tracks.get(t.path);
    if (old) countTrack(old, -1);
    tracks.set(t.path, t);
    countTrack(t, 1);
    scheduleRebuild();
}

function scheduleRebuild(now = false) {
    if (now) {
        clearTimeout(rebuildTimer);
        rebuildTimer = undefined;
        rebuildRows();
        return;
    }
    if (rebuildTimer) return;
    // Rebuilding is O(n log n): space it out more as the list grows
    const delay = tracks.size > 20000 ? 1500 : tracks.size > 2000 ? 500 : 120;
    rebuildTimer = setTimeout(() => { rebuildTimer = undefined; rebuildRows(); }, delay);
}

/// Tracks grouped by folder (album), flattened for the virtual list
function rebuildRows() {
    const byFolder = new Map<string, TrackLoudness[]>();
    for (const t of tracks.values()) {
        let list = byFolder.get(t.folder);
        if (!list) { list = []; byFolder.set(t.folder, list); }
        list.push(t);
    }
    const out: Row[] = [];
    for (const folder of [...byFolder.keys()].sort((a, b) => a.localeCompare(b))) {
        const list = byFolder.get(folder)!.sort((a, b) => a.path.localeCompare(b.path));
        const album = list.find(t => t.albumLoudness != null);
        out.push({ kind: 'folder', path: folder, albumLoudness: album?.albumLoudness ?? undefined, albumGain: album?.albumGain ?? undefined });
        out.push({ kind: 'cols', path: folder });
        list.forEach((track, i) => out.push({ kind: 'track', track, odd: i % 2 == 0 }));
    }
    rows.value = out;
}

const status = computed(() => {
    if (running.value && stopping.value) return { label: t('loudness.statusStopping'), icon: 'mdi-loading', color: 'grey-5' };
    if (running.value) {
        if (!lastDryRun.value && counts.written > 0) return { label: lastApply.value ? t('loudness.statusChanging') : t('loudness.statusWriting'), icon: 'mdi-loading', color: 'primary' };
        return { label: t('loudness.statusAnalyzing'), icon: 'mdi-loading', color: 'primary' };
    }
    if (wasStopped.value) return { label: t('loudness.statusStopped'), icon: 'mdi-stop-circle', color: 'grey-5' };
    if (counts.failed > 0) return { label: t('loudness.statusDoneErrors'), icon: 'mdi-alert-circle', color: 'amber-5' };
    return { label: t('qt.lnModal.done'), icon: 'mdi-check-circle', color: 'primary' };
});

function fmtTime(seconds: number) {
    const s = Math.max(0, Math.round(seconds));
    return `${Math.floor(s / 60)}:${(s % 60).toString().padStart(2, '0')}`;
}

function fileName(path: string) {
    return path.split(/[\\/]/).pop();
}

function fmt(v?: number, digits = 2) {
    if (v === undefined || v === null) return '-';
    return v.toFixed(digits);
}

function fmtGain(v?: number) {
    if (v === undefined || v === null) return '-';
    return (v > 0 ? '+' : '') + v.toFixed(2);
}

/// Boost = amber, cut = teal
function gainColor(v?: number) {
    if (v === undefined || v === null) return 'text-grey-6';
    return v > 0 ? 'text-amber-5' : 'text-primary';
}

onMounted(() => {
    const onLoudnessEvent = (json: EventsWithPrefix<'loudness'> | EventOf<'browse'>) => {
        switch (json.action) {
            case 'browse':
                config.value.path = json.path;
                break;
            case 'loudnessStart':
                $1t.lock.value.locked = true;
                running.value = true;
                total.value = json.files;
                startTime.value = Date.now();
                now.value = Date.now();
                timer = setInterval(() => now.value = Date.now(), 500);
                nextTick(() => progressPanel.value?.scrollIntoView({ behavior: 'smooth', block: 'start' }));
                break;
            case 'loudnessProgress':
                updateTrack(json.status.track);
                progress.value = json.status.progress;
                lastFile.value = json.status.track.path;
                break;
            case 'loudnessDone':
                $1t.lock.value.locked = false;
                running.value = false;
                wasStopped.value = stopping.value;
                stopping.value = false;
                if (!wasStopped.value) progress.value = 1.0;
                now.value = Date.now();
                clearInterval(timer);
                scheduleRebuild(true);
                break;
        }
    };
    useServerEvents('loudness', onLoudnessEvent);
    useServerEvent('browse', (e) => { if (e.context === 'ln') onLoudnessEvent(e); });
});

onUnmounted(() => {
    clearInterval(timer);
    clearTimeout(rebuildTimer);
});
</script>

<style lang='scss'>
.ln-progress {
    position: sticky;
    top: 0;
    z-index: 5;
    max-width: 1100px;
    margin-left: auto;
    margin-right: auto;
    border-radius: var(--radius-md);
    box-shadow: 0 4px 12px #00000080;
}

.ln-spin {
    animation: ln-spin 1s linear infinite;
}

@keyframes ln-spin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
}

.ln-folder {
    max-width: 1100px;
    margin-left: auto;
    margin-right: auto;
    border-radius: var(--radius-sm);
    overflow: hidden;
}

.ln-root {
    height: calc(100vh - 96px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}

.ln-subtabs {
    flex-shrink: 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.ln-tab-panel {
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
}

.ln-profiles-scroll {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 16px 32px;
}

.ln-run-container {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 28px 24px 48px;
}

.ln-profile-bar {
    flex-shrink: 0;
    width: 100%;
    height: 64px;
    background-color: var(--q-accent);
}

.ln-row {
    min-height: 32px;
}

.ln-list {
    max-height: 70vh;
}

.ln-folder-head {
    margin-top: 12px;
}

.ln-track.ln-odd {
    background: #99999908;
}

.ln-track:hover {
    background: #1A1A1A;
}

.ln-cell {
    width: 110px;
    text-align: right;
    font-size: var(--fs-sm);
}

.ln-state {
    width: 40px;
    text-align: right;
}
</style>
