<!-- Top bar button of the Background tasks panel (ADR 002, ADR 004): while a batch runs it is a pill
     with the tool, the percentage and a thin bar; otherwise an icon with a badge for jobs to look at.
     A click opens or closes the panel. -->
<template>
<button
    v-if='runningJob'
    type='button'
    class='tool-jobs-pill'
    data-test='tool-jobs-button'
    @click='togglePanel()'
>
    <WlIcon name='mdi-progress-clock' size='sm' tone='accent' />
    <span class='tool-jobs-pill__label ellipsis'>{{ t(`jobs.kind.${runningJob.kind}`) }}</span>
    <span class='tool-jobs-pill__pct wl-num'>{{ runningJob.total === 0 ? '…' : percentLabel(progressOf(runningJob)) }}</span>
    <WlProgress class='tool-jobs-pill__bar' :value='runningJob.total === 0 ? null : progressOf(runningJob)' />
    <q-tooltip>{{ t('jobs.title') }}</q-tooltip>
</button>
<q-btn
    v-else
    flat
    round
    dense
    data-test='tool-jobs-button'
    :color='attentionJobs.length > 0 ? "amber-5" : "wl-1"'
    @click='togglePanel()'
>
    <q-icon name='mdi-format-list-checks' />
    <q-badge
        v-if='attentionJobs.length > 0'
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
import { percentLabel } from '../../logic/uiDisplay';
import { attentionJobs, runningJob, togglePanel } from '../../stores/toolJobs';
import { WlIcon, WlProgress } from '../ui';

const { t } = useI18n();
</script>

<style scoped>
.tool-jobs-badge { font-size: var(--fs-2xs); }

/* A fixed width so the top bar does not move while the percentage changes */
.tool-jobs-pill {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    width: calc(5 * var(--space-7));
    height: var(--control-h);
    padding: 0 var(--space-3);
    overflow: hidden;
    color: var(--text-1);
    background: var(--bg-2);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
    font: inherit;
    font-size: var(--fs-sm);
    cursor: pointer;
    transition: background var(--t-fast) var(--ease);
}
.tool-jobs-pill:hover { background: var(--bg-3); }
.tool-jobs-pill:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.tool-jobs-pill__label { flex: 1 1 auto; min-width: 0; text-align: left; }
.tool-jobs-pill__pct { color: var(--text-2); }
.tool-jobs-pill__bar { position: absolute; left: 0; right: 0; bottom: 0; }
</style>
