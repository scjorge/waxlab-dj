<!-- One sync of a destination: its result, when, how long, the counts and each problem by cause
     with an example (the last sync in full; a history row compact). -->
<template>
<div class='ess column wl-gap-y-xs' data-test='export-summary'>
    <div class='row no-wrap items-center wl-gap-sm'>
        <q-icon :name='RESULT_ICON[summary.result].icon' :color='RESULT_ICON[summary.result].color' size='18px' />
        <span class='text-body2 text-weight-medium' :class='`text-${RESULT_ICON[summary.result].color}`'>
            {{ t(`export.result.${summary.result}`) }}
        </span>
        <q-badge v-if='summary.retry' color='grey-8' text-color='grey-2'>{{ t('export.retryBadge') }}</q-badge>
        <span class='text-caption text-grey-5 ellipsis'>{{ when }} · {{ duration }}</span>
    </div>
    <div class='row wl-gap-xs'>
        <q-chip v-for='c in counts' :key='c.key' dense square color='grey-9' :text-color='c.key === "failed" ? "red-3" : "grey-3"'>
            {{ t(`export.count.${c.key}`, { n: c.n }) }}
        </q-chip>
        <span v-if='counts.length === 0' class='text-caption text-grey-5'>{{ t('export.count.nothing') }}</span>
    </div>
    <template v-if='!compact'>
        <div v-for='p in summary.problems' :key='p.cause' class='ess__problem text-caption row no-wrap wl-gap-xs' data-test='export-problem'>
            <q-icon name='mdi-alert-outline' color='warning' />
            <div class='ess__text column'>
                <span class='text-grey-2'>{{ t(`export.cause.${p.cause}`, { n: p.count }) }}</span>
                <span v-if='p.example' class='text-grey-6 ellipsis'>{{ p.example }}</span>
            </div>
        </div>
    </template>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import type { ExportSyncResult, ExportSyncSummary } from '../../generated/protocol';
import { summaryCounts, took } from '../../logic/export';
import { useI18n } from '../../scripts/i18n';

const props = withDefaults(defineProps<{ summary: ExportSyncSummary; compact?: boolean }>(), { compact: false });
const { t } = useI18n();

const RESULT_ICON: Record<ExportSyncResult, { icon: string; color: string }> = {
    completed: { icon: 'mdi-check-circle', color: 'positive' },
    warnings: { icon: 'mdi-alert', color: 'amber-5' },
    failed: { icon: 'mdi-alert-circle', color: 'negative' },
    stopped: { icon: 'mdi-pause-circle', color: 'grey-4' },
};

const counts = computed(() => summaryCounts(props.summary));
const when = computed(() => new Date(props.summary.finishedAt * 1000).toLocaleString(undefined, {
    day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit',
}));
const duration = computed(() => {
    const s = took(props.summary);
    return s < 60 ? t('export.seconds', { n: s }) : t('export.minutes', { m: Math.floor(s / 60), s: s % 60 });
});
</script>

<style scoped>
.ess { min-width: 0; }
.ess__text { min-width: 0; }
.ess__problem { padding-left: var(--space-1); }
</style>
