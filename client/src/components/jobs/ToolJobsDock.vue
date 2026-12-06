<!-- Background tasks (ADR 002): the pill while a batch tool runs, and the panel with the jobs and
     the log of one job. Shares the floating dock look of the transfers (wl-dock-* in app.scss);
     only one of the two panels is open at a time. -->
<template>
<div>
    <div
        v-if='runningJob && !toolJobsState.panelOpen'
        class='wl-dock-pill clickable q-pa-sm'
        :class='{ "wl-dock-pill-raised": showFloatingPill }'
        data-test='tool-jobs-pill'
        @click='openJobLog(runningJob.jobId)'
    >
        <div class='row items-center no-wrap wl-gap-x-sm'>
            <q-circular-progress
                :indeterminate='runningJob.total === 0'
                :value='Math.round(jobProgress(runningJob) * 100)'
                size='26px'
                :thickness='0.22'
                color='primary'
                track-color='grey-9'
            />
            <div class='col tj-shrink'>
                <div class='row items-center no-wrap justify-between'>
                    <span class='text-caption text-weight-bold text-grey-2 ellipsis'>
                        {{ t('jobs.running', { tool: t(`jobs.kind.${runningJob.kind}`) }) }}
                        <template v-if='runningPhase'>
                            · {{ t('jobs.phase', { n: runningPhase.phase, total: runningJob.plan.length }) }}
                            · {{ t(`jobs.kind.${runningPhase.kind}`) }} {{ Math.round(progressOf(pillJob) * 100) }}%
                        </template>
                    </span>
                    <span class='text-caption monospace text-primary q-ml-sm'>
                        {{ Math.round(jobProgress(runningJob) * 100) }}%
                    </span>
                </div>
                <div class='row items-center no-wrap justify-between text-grey-5 monospace tj-small'>
                    <span class='ellipsis'>{{ currentName }}</span>
                    <span class='q-ml-sm tj-fixed'>
                        {{ t('jobs.progress', { n: processed(pillJob), total: pillJob.total }) }}
                        · {{ formatEta(etaSec(pillJob, nowSec)) }}
                    </span>
                </div>
                <q-linear-progress
                    :indeterminate='runningJob.total === 0'
                    :value='progressOf(pillJob)'
                    color='primary'
                    track-color='grey-9'
                    size='3px'
                    rounded
                    class='q-mt-xs'
                />
            </div>
            <q-icon name='mdi-chevron-up' size='18px' color='grey-5' />
        </div>
    </div>

    <div v-if='toolJobsState.panelOpen' class='wl-dock-panel column no-wrap' data-test='tool-jobs-panel'>
        <div class='wl-dock-header row items-center justify-between no-wrap q-px-sm q-py-xs'>
            <div class='row items-center no-wrap wl-gap-x-xs tj-shrink'>
                <q-btn
                    v-if='openJob'
                    flat dense round size='xs' icon='mdi-arrow-left' color='grey-4'
                    data-test='tool-jobs-back'
                    @click='openJobLog(openJob.parentId)'
                >
                    <q-tooltip>{{ t('jobs.back') }}</q-tooltip>
                </q-btn>
                <q-icon v-else name='mdi-format-list-checks' size='18px' color='primary' />
                <span class='text-subtitle2 text-weight-bold text-grey-2 ellipsis'>
                    {{ title }}
                </span>
            </div>
            <div class='row items-center no-wrap wl-gap-x-xs'>
                <q-btn
                    v-if='!openJob && finished.length > 0'
                    flat dense no-caps size='xs' color='grey-4' icon='mdi-broom'
                    :label='t("jobs.clearFinished")'
                    @click='clearFinishedJobs()'
                />
                <q-btn flat dense round size='xs' icon='mdi-close' color='grey-4' @click='togglePanel(false)'>
                    <q-tooltip>{{ t('jobs.close') }}</q-tooltip>
                </q-btn>
            </div>
        </div>

        <ToolJobLog v-if='openJob' :job='openJob' :now-sec='nowSec' />
        <div v-else class='col tj-scroll'>
            <div v-if='topJobs.length === 0' class='text-grey-6 text-caption text-center q-pa-lg'>
                {{ t('jobs.empty') }}
            </div>
            <ToolJobCard
                v-for='job in topJobs'
                :key='job.jobId'
                :job='job'
                :now-sec='nowSec'
                @open='openJobLog(job.jobId)'
            />
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import { useI18n } from '../../scripts/i18n';
import { formatEta, showFloatingPill, transferState } from '../../scripts/transfers';
import { canClear, etaSec, processed, progressOf, splitPath } from '../../logic/toolJobs';
import {
    clearFinishedJobs, jobProgress, openJob, openJobLog, phaseOfJob, progressJob, runningJob, togglePanel, toolJobsState,
    topJobs,
} from '../../stores/toolJobs';
import ToolJobCard from './ToolJobCard.vue';
import ToolJobLog from './ToolJobLog.vue';

const { t } = useI18n();

const finished = computed(() => topJobs.value.filter(j => canClear(j.status)));
/** A run of phases shows the phase it is on; its line of progress is that phase's */
const runningPhase = computed(() => phaseOfJob(runningJob.value));
const pillJob = computed(() => (runningJob.value ? progressJob(runningJob.value) : null)!);
const title = computed(() => {
    const job = openJob.value;
    if (!job) return t('jobs.title');
    const kind = t(`jobs.kind.${job.kind}`);
    const parent = job.parentId ? toolJobsState.value.jobs.find(j => j.jobId === job.parentId) : null;
    return parent ? `${t(`jobs.kind.${parent.kind}`)} · ${kind}` : kind;
});
const currentName = computed(() => {
    const job = runningJob.value ? progressJob(runningJob.value) : null;
    const path = job ? toolJobsState.value.current[job.jobId] : null;
    return path ? splitPath(path).name : '';
});

// The time left is recomputed every second from the pace so far
const nowSec = ref(Math.floor(Date.now() / 1000));
const timer = setInterval(() => { nowSec.value = Math.floor(Date.now() / 1000); }, 1000);
onBeforeUnmount(() => clearInterval(timer));

// The transfers panel and this one sit in the same place: opening one closes the other
watch(() => toolJobsState.value.panelOpen, (open) => {
    if (open) transferState.value.drawerOpen = false;
});
watch(() => transferState.value.drawerOpen, (open) => {
    if (open) togglePanel(false);
});
</script>

<style scoped>
/* Lets the long file names inside shrink to an ellipsis instead of widening the dock */
.tj-shrink { min-width: 0; }
.tj-fixed { flex-shrink: 0; }
.tj-small { font-size: var(--fs-xs); }
.tj-scroll { overflow-y: auto; min-height: 0; }
</style>
