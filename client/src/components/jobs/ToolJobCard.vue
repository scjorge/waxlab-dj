<!-- One job of the Background tasks list: tool, status, counts, progress; Stop while it runs,
     Resume when interrupted or stopped, Clear once it ended; a click opens its log. -->
<template>
<div class='tj-card clickable q-px-sm q-py-xs' data-test='tool-job-card' @click='emit("open")'>
    <div class='row items-center no-wrap justify-between wl-gap-x-xs'>
        <div class='row items-center no-wrap wl-gap-x-xs tj-shrink'>
            <q-icon :name='statusIcon' :color='statusColor' size='18px' />
            <span class='text-caption text-weight-bold text-grey-2 ellipsis'>{{ t(`jobs.kind.${job.kind}`) }}</span>
            <span class='text-caption ellipsis' :class='`text-${statusColor}`'>{{ t(`jobs.status.${job.status}`) }}</span>
        </div>
        <div class='row items-center no-wrap'>
            <span class='text-grey-6 monospace tj-small q-mr-xs'>{{ when }}</span>
            <q-btn
                v-if='isRunning(job)'
                flat dense round size='xs' icon='mdi-stop' color='red-4'
                @click.stop='stopJob(job.jobId)'
            >
                <q-tooltip>{{ t('jobs.stop') }}</q-tooltip>
            </q-btn>
            <q-btn
                v-if='canResume(job.status)'
                flat dense round size='xs' icon='mdi-play' color='primary'
                data-test='tool-job-resume'
                @click.stop='resumeJob(job.jobId)'
            >
                <q-tooltip>{{ t('jobs.resumeHint') }}</q-tooltip>
            </q-btn>
            <q-btn
                v-if='!isRunning(job)'
                flat dense round size='xs' icon='mdi-close' color='grey-5'
                @click.stop='clearJob(job.jobId)'
            >
                <q-tooltip>{{ t('jobs.clear') }}</q-tooltip>
            </q-btn>
        </div>
    </div>
    <q-linear-progress
        v-if='isRunning(job)'
        :indeterminate='job.total === 0'
        :value='jobProgress(job)'
        color='primary'
        track-color='grey-9'
        size='3px'
        rounded
        class='q-my-xs'
    />
    <div v-if='phase' class='text-grey-4 tj-small ellipsis' data-test='tool-job-phase'>
        {{ t('jobs.phase', { n: phase.phase, total: job.plan.length }) }} · {{ t(`jobs.kind.${phase.kind}`) }}
        <template v-if='phase.job'>· {{ t(`jobs.status.${phase.job.status}`) }}</template>
    </div>
    <ToolJobCounts :job='job' />
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import type { ToolJobSummary } from '../../generated/protocol';
import { useI18n } from '../../scripts/i18n';
import { canResume, isRunning } from '../../logic/toolJobs';
import { clearJob, jobProgress, phaseOfJob, resumeJob, stopJob } from '../../stores/toolJobs';
import ToolJobCounts from './ToolJobCounts.vue';

const props = defineProps<{ job: ToolJobSummary; nowSec: number }>();
const emit = defineEmits<{ open: [] }>();
const { t } = useI18n();

const STATUS: Record<ToolJobSummary['status'], [string, string]> = {
    running: ['mdi-progress-clock', 'primary'],
    completed: ['mdi-check-circle', 'positive'],
    completedWithErrors: ['mdi-alert-circle', 'amber-6'],
    stopped: ['mdi-stop-circle-outline', 'grey-5'],
    interrupted: ['mdi-alert-octagon', 'amber-6'],
};
const phase = computed(() => phaseOfJob(props.job));
const statusIcon = computed(() => STATUS[props.job.status][0]);
const statusColor = computed(() => STATUS[props.job.status][1]);
const when = computed(() => new Date(props.job.createdAt * 1000).toLocaleString(undefined, {
    day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit',
}));
</script>

<style scoped>
.tj-card { border-bottom: 1px solid rgba(255, 255, 255, 0.06); }
.tj-card:hover { background: rgba(255, 255, 255, 0.04); }
/* Long names shrink to an ellipsis instead of widening the dock */
.tj-shrink { min-width: 0; }
.tj-small { font-size: var(--fs-xs); }
</style>
