<!-- Top bar button of the Background tasks panel (ADR 002): the running batch's progress, a badge
     for jobs to look at, and a click that opens or closes the panel. -->
<template>
<q-btn
    flat
    round
    dense
    data-test='tool-jobs-button'
    :color='runningJob ? "primary" : attentionJobs.length > 0 ? "amber-5" : "grey-4"'
    @click='togglePanel()'
>
    <q-circular-progress
        v-if='runningJob'
        :indeterminate='runningJob.total === 0'
        :value='Math.round(progressOf(runningJob) * 100)'
        size='22px'
        :thickness='0.22'
        color='primary'
        track-color='grey-8'
    />
    <q-icon v-else name='mdi-format-list-checks' />
    <q-badge
        v-if='!runningJob && attentionJobs.length > 0'
        floating
        color='amber-8'
        text-color='white'
        class='tool-jobs-badge'
    >
        {{ attentionJobs.length }}
    </q-badge>
    <q-tooltip>{{ t('jobs.title') }}</q-tooltip>
</q-btn>
</template>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';
import { progressOf } from '../../logic/toolJobs';
import { attentionJobs, runningJob, togglePanel } from '../../stores/toolJobs';

const { t } = useI18n();
</script>

<style scoped>
.tool-jobs-badge { font-size: var(--fs-2xs); }
</style>
