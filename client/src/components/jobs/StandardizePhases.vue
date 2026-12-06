<!-- The phases of a standardize run in the Background tasks panel: each tool in its order, its
     state and counts; a click opens that phase's log (the panel's back button returns here) -->
<template>
<div class='wl-stack-xs' data-test='std-phases'>
    <div
        v-for='p in phases'
        :key='p.phase'
        class='std-phase q-px-xs q-py-xs rounded-borders'
        :class='{ clickable: p.job }'
        :data-test='`std-phase-${p.kind}`'
        @click='p.job && openJobLog(p.job.jobId)'
    >
        <div class='row items-center no-wrap wl-gap-x-xs'>
            <q-icon :name='icon(p)[0]' :color='icon(p)[1]' size='16px' />
            <span class='text-caption text-weight-bold text-grey-2 ellipsis std-phase__name'>
                {{ p.phase }}. {{ t(`jobs.kind.${p.kind}`) }}
            </span>
            <span class='text-caption text-grey-5 ellipsis'>
                {{ p.job ? t(`jobs.status.${p.job.status}`) : t('jobs.phaseWaiting') }}
            </span>
            <q-icon v-if='p.job' name='mdi-chevron-right' size='16px' color='grey-6' />
        </div>
        <q-linear-progress
            v-if='p.job && isRunning(p.job)'
            :indeterminate='p.job.total === 0'
            :value='progressOf(p.job)'
            color='primary' track-color='grey-9' size='3px' rounded class='q-my-xs'
        />
        <ToolJobCounts v-if='p.job' :job='p.job' />
    </div>
</div>
</template>

<script lang='ts' setup>
import type { PhaseView } from '../../logic/standardize';
import { isRunning, progressOf } from '../../logic/toolJobs';
import { useI18n } from '../../scripts/i18n';
import { openJobLog } from '../../stores/toolJobs';
import ToolJobCounts from './ToolJobCounts.vue';

defineProps<{ phases: PhaseView[] }>();
const { t } = useI18n();

const ICONS: Record<PhaseView['state'], [string, string]> = {
    waiting: ['mdi-circle-outline', 'grey-7'],
    running: ['mdi-progress-clock', 'primary'],
    completed: ['mdi-check-circle', 'positive'],
    completedWithErrors: ['mdi-alert-circle', 'amber-6'],
    stopped: ['mdi-stop-circle-outline', 'grey-5'],
    interrupted: ['mdi-alert-octagon', 'amber-6'],
};
const icon = (p: PhaseView) => ICONS[p.state];
</script>

<style scoped>
.std-phase { background: rgba(255, 255, 255, 0.03); }
.std-phase.clickable:hover { background: rgba(255, 255, 255, 0.06); }
/* The tool name keeps its width; the state shrinks first */
.std-phase__name { flex-shrink: 0; }
</style>
