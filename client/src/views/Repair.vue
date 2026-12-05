<template>
<div class='text-center rp-root'>
    <div class='rp-scroll'>
        <div style='max-width: 860px; margin: auto;'>
            <div class='text-subtitle2 text-bold text-primary'>{{ t('repair.title') }}</div>
            <div class='text-caption text-grey-5 q-mb-md'>{{ t('repair.desc') }}</div>

            <div style='max-width: 760px; margin: auto;'>
                <ToolInputExplorer v-model='repairState.path' :disable='repairState.running' />
            </div>

            <div class='row items-center justify-center q-gutter-md q-mt-md'>
                <q-toggle
                    v-model='repairState.subfolders'
                    :label='t("renamer.subfolders")'
                    color='primary'
                    :disable='repairState.running'
                />
            </div>

            <!-- Actions -->
            <div class='row justify-center q-gutter-sm q-mt-md q-pb-md'>
                <template v-if='!repairState.running'>
                    <q-btn
                        unelevated
                        color='grey-8'
                        text-color='white'
                        class='q-px-lg text-weight-bold'
                        icon='mdi-magnify-scan'
                        :label='t("repair.scan")'
                        :disable='!repairState.path'
                        @click='startScan'
                    />
                    <q-btn
                        unelevated
                        color='primary'
                        text-color='black'
                        class='q-px-lg text-weight-bold'
                        icon='mdi-auto-fix'
                        :label='needsFixPaths.length > 0 ? t("repair.fixDetected", { count: needsFixPaths.length }) : t("repair.scanAndFix")'
                        :disable='!repairState.path'
                        @click='startFix'
                    />
                </template>
                <q-btn
                    v-else
                    unelevated
                    color='red'
                    class='q-px-lg text-weight-bold'
                    icon='mdi-stop'
                    :label='t("common.stop")'
                    :loading='repairState.stopping'
                    @click='stop'
                />
            </div>

            <!-- Results -->
            <div v-if='repairState.started' class='q-mt-sm text-left'>
                <div class='bg-darker q-pa-md q-mb-md rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-subtitle2 text-bold text-primary'>
                            <template v-if='repairState.running && repairState.scanningDirs'>
                                {{ t('repair.scanningDirs') }}<span v-if='repairState.scanCurrentDir' class='text-grey-4 text-weight-regular'> · {{ repairState.scanCurrentDir }}</span>
                            </template>
                            <template v-else>
                                {{ repairState.running ? (repairState.lastDryRun ? t('repair.scanning') : t('repair.fixing')) : t('repair.done') }}
                            </template>
                        </span>
                        <span v-if='repairState.running && repairState.scanningDirs' class='monospace text-grey-4'>
                            {{ repairState.scanFilesFound }} {{ t('repair.filesFound') }}
                        </span>
                        <span v-else class='monospace text-grey-4'>{{ processed }} / {{ repairState.total }} · {{ Math.round(progress * 100) }}%</span>
                    </div>
                    <q-linear-progress
                        :indeterminate='repairState.running && repairState.scanningDirs'
                        :value='progress'
                        color='primary'
                        size='10px'
                        rounded
                        :stripe='repairState.running'
                        class='q-my-sm'
                    />
                    <div class='row items-center justify-between wrap q-gutter-y-xs text-caption text-grey-5'>
                        <div class='row items-center q-gutter-x-md'>
                            <span>OK: <b class='monospace text-grey-3'>{{ repairState.okCount }}</b></span>
                            <span>{{ t('repair.issuesLabel') }}: <b class='monospace text-amber-4'>{{ repairState.needsFixCount }}</b></span>
                            <span>{{ t('repair.fixedLabel') }}: <b class='monospace text-positive'>{{ repairState.fixedCount }}</b></span>
                            <span>{{ t('loudness.failed') }}: <b class='monospace text-red'>{{ repairState.failedCount }}</b></span>
                        </div>
                        <q-btn-toggle
                            v-model='repairState.resultsFilter'
                            dense
                            no-caps
                            unelevated
                            size='sm'
                            toggle-color='primary'
                            toggle-text-color='black'
                            color='dark'
                            text-color='grey-4'
                            :options='filterOptions'
                        />
                    </div>
                </div>

                <div v-if='displayedResults.length > 0' class='row no-wrap text-caption text-weight-medium text-grey-6 text-uppercase q-px-md q-pb-xs'>
                    <div class='col'>{{ t('loudness.colFile') }}</div>
                    <div class='col-5'>{{ t('repair.colDetails') }}</div>
                    <div class='rp-state text-right'>{{ t('repair.colStatus') }}</div>
                </div>
                <q-virtual-scroll
                    v-if='displayedResults.length > 0'
                    style='max-height: 420px;'
                    :items='displayedResults'
                    :virtual-scroll-item-size='34'
                    v-slot='{ item }'
                >
                    <div :key='item.path' class='row items-center no-wrap q-px-md q-py-xs rp-row'>
                        <div class='col ellipsis text-caption text-grey-3 q-pr-sm'>
                            {{ fileName(item.path) }}
                            <q-tooltip>{{ item.path }}</q-tooltip>
                        </div>
                        <div class='col-5 text-caption q-pr-sm'>
                            <div v-if='item.error' class='text-red ellipsis'>{{ item.error }}<q-tooltip>{{ item.error }}</q-tooltip></div>
                            <div v-else-if='item.actions.length > 0' class='text-positive ellipsis'>{{ item.actions.join(' · ') }}<q-tooltip>{{ item.actions.join('\n') }}</q-tooltip></div>
                            <div v-else-if='item.issues.length > 0' class='text-amber-4 ellipsis'>{{ item.issues.join(' · ') }}<q-tooltip>{{ item.issues.join('\n') }}</q-tooltip></div>
                            <div v-else class='text-grey-6'>-</div>
                        </div>
                        <div class='rp-state row items-center justify-end no-wrap q-gutter-x-xs'>
                            <q-btn
                                v-if='item.state === "needs_fix" && !repairState.running'
                                flat
                                dense
                                no-caps
                                size='xs'
                                color='primary'
                                icon='mdi-wrench'
                                :label='t("repair.fixOne")'
                                @click='fixSingle(item.path)'
                            />
                            <q-badge
                                v-else
                                :color='badgeColor(item.state)'
                                :text-color='item.state === "needs_fix" ? "black" : "white"'
                                class='text-weight-bold'
                            >
                                {{ stateLabel(item.state) }}
                            </q-badge>
                        </div>
                    </div>
                </q-virtual-scroll>
                <div v-if='!repairState.running && repairState.results.length > 0 && displayedResults.length === 0' class='text-center text-grey-6 q-py-md text-caption'>
                    {{ t('repair.noItemsInFilter') }}
                </div>
            </div>
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed, onMounted, onUnmounted } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useServerEvent, useServerEvents } from '../scripts/events';
import type { EventOf, EventsWithPrefix } from '../scripts/protocol';
import { useI18n } from '../scripts/i18n';
import { RepairResult, repairState, resetRepairRun } from '../scripts/repair';
import ToolInputExplorer from '../components/ToolInputExplorer.vue';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();

if (!repairState.path && $1t.settings.value.path) {
    repairState.path = $1t.settings.value.path;
}

const processed = computed(() => repairState.okCount + repairState.needsFixCount + repairState.fixedCount + repairState.failedCount);
const progress = computed(() => (repairState.total > 0 ? Math.min(1, processed.value / repairState.total) : 0));

const needsFixPaths = computed(() => repairState.results.filter(r => r.state === 'needs_fix').map(r => r.path));

const filterOptions = computed(() => [
    { label: `${t('repair.filterIssues')} (${repairState.needsFixCount})`, value: 'issues' },
    { label: `${t('repair.fixedLabel')} (${repairState.fixedCount})`, value: 'fixed' },
    { label: `${t('loudness.failed')} (${repairState.failedCount})`, value: 'failed' },
    { label: t('repair.filterAll'), value: 'all' },
]);

const displayedResults = computed(() => {
    if (repairState.resultsFilter === 'issues') return repairState.results.filter(r => r.state === 'needs_fix');
    if (repairState.resultsFilter === 'fixed') return repairState.results.filter(r => r.state === 'fixed');
    if (repairState.resultsFilter === 'failed') return repairState.results.filter(r => r.state === 'failed');
    return repairState.results;
});

function fileName(p: string) {
    return p.split(/[\\/]/).pop() || p;
}

function badgeColor(state: RepairResult['state']) {
    if (state === 'fixed') return 'positive';
    if (state === 'needs_fix') return 'amber';
    if (state === 'failed') return 'negative';
    return 'grey-8';
}

function stateLabel(state: RepairResult['state']) {
    if (state === 'fixed') return t('repair.stateFixed');
    if (state === 'needs_fix') return t('repair.stateNeedsFix');
    if (state === 'failed') return t('repair.stateFailed');
    return 'OK';
}

function startScan() {
    if (!repairState.path || repairState.running) return;
    resetRepairRun(true);
    $1t.send('repairStart', {
        config: {
            path: repairState.path,
            subfolders: repairState.subfolders,
            dryRun: true,
        },
    });
}

function startFix() {
    if (!repairState.path || repairState.running) return;
    const targets = needsFixPaths.value.length > 0 ? [...needsFixPaths.value] : undefined;
    resetRepairRun(false);
    $1t.send('repairStart', {
        config: {
            path: repairState.path,
            subfolders: repairState.subfolders,
            dryRun: false,
        },
        files: targets,
    });
}

function fixSingle(filePath: string) {
    if (repairState.running) return;
    resetRepairRun(false);
    $1t.send('repairStart', {
        config: {
            path: repairState.path || filePath,
            subfolders: false,
            dryRun: false,
        },
        files: [filePath],
    });
}

function stop() {
    // Stays running until repairDone: a repair in flight is finished, never cut halfway
    repairState.stopping = true;
    $1t.send('repairStop');
}

onMounted(() => {
    const onRepairEvent = (json: EventsWithPrefix<'repair'>) => {
        if (json.action === 'repairDone') {
            $q.notify({
                message: json.stopped ? `${t('repair.done')} (Stopped)` : t('repair.done'),
                color: json.stopped || repairState.failedCount > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
        }
    };
    useServerEvents('repair', onRepairEvent);
});

onUnmounted(() => {
});
</script>

<style scoped>
.rp-root {
    height: calc(100vh - 90px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.rp-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 20px 16px 32px;
}
.rp-state {
    width: 110px;
    flex-shrink: 0;
}
.rp-row {
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}
</style>
