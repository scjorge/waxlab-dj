<!-- How many files of a job ended in each state, as a line of coloured counts -->
<template>
<div class='row items-center no-wrap wl-gap-x-sm monospace tj-counts'>
    <span class='text-grey-4'>{{ t('jobs.progress', { n: processed(job), total: job.total }) }}</span>
    <template v-for='s in STATES' :key='s'>
        <span v-if='job[s] > 0' :class='`text-${stateColor(s)}`'>{{ t(`jobs.state.${s}`) }} {{ job[s] }}</span>
    </template>
</div>
</template>

<script lang='ts' setup>
import type { ItemState, ToolJobSummary } from '../../generated/protocol';
import { useI18n } from '../../scripts/i18n';
import { processed, stateColor } from '../../logic/toolJobs';

defineProps<{ job: ToolJobSummary }>();
const { t } = useI18n();
const STATES: ItemState[] = ['done', 'skipped', 'failed', 'missing'];
</script>

<style scoped>
.tj-counts { font-size: var(--fs-xs); overflow: hidden; }
</style>
