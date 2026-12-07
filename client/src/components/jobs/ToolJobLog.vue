<!-- The log of one job: its counts, Stop while it runs, a filter by state, a search by file name,
     and the rows in a virtual list that asks for the next page near its end (a log can have
     millions of rows; only the pages seen are loaded). -->
<template>
<div class='column no-wrap tj-view' data-test='tool-job-log'>
    <div class='q-px-sm q-pt-xs wl-stack-xs'>
        <div class='row items-center no-wrap justify-between'>
            <span class='text-caption' :class='isRunning(job) ? "text-primary" : "wl-text-1"'>
                {{ t(`jobs.status.${job.status}`) }}
                <template v-if='isRunning(job)'>· {{ formatEta(etaSec(job, nowSec)) }}</template>
            </span>
            <q-btn
                v-if='isRunning(job)'
                flat dense no-caps size='sm' icon='mdi-stop' color='red-4'
                :label='t("jobs.stop")'
                @click='stopJob(job.jobId)'
            />
            <q-btn
                v-else-if='canResume(job.status) && !job.parentId'
                flat dense no-caps size='sm' icon='mdi-play' color='primary'
                :label='t("jobs.resume")'
                data-test='tool-job-log-resume'
                @click='resumeJob(job.jobId)'
            >
                <q-tooltip>{{ t('jobs.resumeHint') }}</q-tooltip>
            </q-btn>
        </div>
        <q-linear-progress
            v-if='isRunning(job)'
            :indeterminate='job.total === 0'
            :value='jobProgress(job)'
            color='primary'
            track-color='raised'
            size='3px'
            rounded
        />
        <ToolJobCounts :job='job' />
        <template v-if='hasPhases(job)'>
            <StandardizePhases :phases='phasesOfJob(job)' />
            <div class='text-caption wl-text-1'>{{ t(listsFiles(job) ? 'jobs.listing' : 'jobs.openPhase') }}</div>
        </template>
        <template v-if='listsFiles(job)'>
            <WlSegmented v-model='filter' dense :options='filterOptions' data-test='tool-job-filter' />
            <q-input
                v-model='search'
                dense
                outlined
                clearable
                :debounce='300'
                :placeholder='t("jobs.search")'
                data-test='tool-job-search'
            >
                <template #prepend><q-icon name='mdi-magnify' size='18px' /></template>
            </q-input>
        </template>
    </div>
    <template v-if='listsFiles(job)'>
        <div
            v-if='toolJobsState.items.length === 0 && !toolJobsState.loading'
            class='wl-text-2 text-caption text-center q-pa-lg'
        >
            {{ t('jobs.noRows') }}
        </div>
        <q-virtual-scroll
            v-else
            v-slot='{ item }'
            class='col tj-rows q-mt-xs'
            :items='toolJobsState.items'
            :virtual-scroll-item-size='40'
            @virtual-scroll='onScroll'
        >
            <div :key='item.seq' class='tj-row row items-center no-wrap wl-gap-x-xs q-px-sm' data-test='tool-job-row'>
                <q-icon :name='STATE_ICON[item.state as ItemState]' :color='stateColor(item.state)' size='16px' />
                <div class='col tj-shrink-x'>
                    <div class='text-caption wl-text-1 ellipsis'>{{ splitPath(item.path).name }}</div>
                    <div class='wl-text-2 ellipsis tj-small'>{{ messageOf(item.message) || splitPath(item.path).folder }}</div>
                </div>
                <q-tooltip anchor='top middle' self='bottom middle' class='tj-tip'>
                    <div>{{ item.path }}</div>
                    <div v-if='item.output'>→ {{ item.output }}</div>
                    <div v-if='item.message'>{{ messageOf(item.message) }}</div>
                </q-tooltip>
            </div>
        </q-virtual-scroll>
    </template>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import type { ItemState, ToolJobSummary } from '../../generated/protocol';
import { backendError, useI18n } from '../../scripts/i18n';
import { jobMessage } from '../../logic/jobMessage';
import { formatEta } from '../../scripts/transfers';
import { canResume, etaSec, hasPhases, isRunning, listsFiles, LOG_FILTERS, splitPath, stateColor } from '../../logic/toolJobs';
import {
    jobProgress, loadMore, phasesOfJob, resumeJob, setLogFilter, setLogSearch, stopJob, toolJobsState,
} from '../../stores/toolJobs';
import WlSegmented from '../ui/WlSegmented.vue';
import StandardizePhases from './StandardizePhases.vue';
import ToolJobCounts from './ToolJobCounts.vue';

defineProps<{ job: ToolJobSummary; nowSec: number }>();
const { t } = useI18n();
/** A row's message in the user's language (a sync's rows are notes: logic/jobMessage.ts) */
const messageOf = (message: string | null) => jobMessage(message, t, backendError);

const STATE_ICON: Record<ItemState, string> = {
    done: 'mdi-check',
    skipped: 'mdi-debug-step-over',
    failed: 'mdi-close-circle',
    missing: 'mdi-file-question-outline',
};

// The segmented toggle needs a value for "every state"
const ALL = 'all';
const filterOptions = computed(() => LOG_FILTERS.map(f => ({
    value: f ?? ALL,
    label: f ? t(`jobs.state.${f}`) : t('jobs.filterAll'),
})));
const filter = computed({
    get: () => toolJobsState.value.filter ?? ALL,
    set: (v: string) => setLogFilter(v === ALL ? null : v as ItemState),
});
const search = computed({
    get: () => toolJobsState.value.search,
    set: (v: string | null) => setLogSearch((v ?? '').trim().toLowerCase()),
});

/** The next page once the list shows its last 50 rows */
function onScroll(e: { to: number }) {
    if (e.to >= toolJobsState.value.items.length - 50) loadMore();
}
</script>

<style scoped>
/* A set height: the panel only has a max-height, and the virtual list needs a bounded box to
   scroll in (otherwise it would render every loaded row) */
.tj-view { height: min(60vh, 560px); }
.tj-shrink-x { min-width: 0; }
.tj-rows { min-height: 0; }
.tj-row { height: 40px; border-bottom: 1px solid rgba(255, 255, 255, 0.04); }
.tj-small { font-size: var(--fs-xs); }
.tj-tip { max-width: 420px; word-break: break-all; }
</style>
