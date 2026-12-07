<!-- One sync of a destination: its result, when, how long, the counts and each problem by cause
     with an example (the last sync, in the detail's Last sync card). -->
<template>
<div class='ess column wl-gap-y-xs' data-test='export-summary'>
    <div class='row no-wrap items-center wl-gap-sm'>
        <WlIcon :name='RESULT_ICON[summary.result]' size='md' :tone='RESULT_TONE[summary.result]' />
        <span class='ess__result' :class='toneClass(RESULT_TONE[summary.result])'>
            {{ t(`export.result.${summary.result}`) }}
        </span>
        <WlChip v-if='summary.retry' :label='t("export.retryBadge")' />
        <span class='ess__when wl-num ellipsis'>{{ when }} · {{ duration }}</span>
    </div>
    <div class='row wl-gap-xs'>
        <WlChip
            v-for='c in counts' :key='c.key' :label='t(`export.count.${c.key}`, { n: c.n })'
            :icon='c.key === "failed" ? "mdi-alert-circle-outline" : undefined' tone='err'
        />
        <span v-if='counts.length === 0' class='ess__faint'>{{ t('export.count.nothing') }}</span>
    </div>
    <div v-for='p in summary.problems' :key='p.cause' class='ess__problem text-caption row no-wrap wl-gap-xs' data-test='export-problem'>
        <WlIcon name='mdi-alert-outline' size='sm' tone='warn' />
        <div class='ess__text column'>
            <span>{{ t(`export.cause.${p.cause}`, { n: p.count }) }}</span>
            <span v-if='p.example' class='ess__faint ellipsis'>{{ p.example }}</span>
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import type { ExportSyncResult, ExportSyncSummary } from '../../generated/protocol';
import { RESULT_TONE, summaryCounts, syncWhen, took } from '../../logic/export';
import { useI18n } from '../../scripts/i18n';
import { WlChip, WlIcon } from '../ui';
import { toneClass } from '../ui/tone';

const props = defineProps<{ summary: ExportSyncSummary }>();
const { t, locale } = useI18n();

const RESULT_ICON: Record<ExportSyncResult, string> = {
    completed: 'mdi-check-circle',
    warnings: 'mdi-alert',
    failed: 'mdi-alert-circle',
    stopped: 'mdi-pause-circle',
};

const counts = computed(() => summaryCounts(props.summary));
const when = computed(() => syncWhen(props.summary, locale.value));
const duration = computed(() => {
    const s = took(props.summary);
    return s < 60 ? t('export.seconds', { n: s }) : t('export.minutes', { m: Math.floor(s / 60), s: s % 60 });
});
</script>

<style scoped>
.ess { min-width: 0; }
.ess__text { min-width: 0; }
.ess__problem { padding-left: var(--space-1); font-size: var(--fs-sm); }
.ess__result { font-size: var(--fs-base); font-weight: 600; color: var(--tone); }
.ess__when { font-size: var(--fs-sm); color: var(--text-3); }
.ess__faint { font-size: var(--fs-sm); color: var(--text-3); }
</style>
