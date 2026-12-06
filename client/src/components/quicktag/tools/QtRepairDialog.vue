<!-- Batch repair (scan or fix) of the listed or chosen tracks (Tag screen) -->
<template>
<QtToolDialog v-model='repairDialog' :persistent='repairState.running' :title="t('repair.title').toUpperCase()" :subtitle="repairCustomPaths?.length === 1 ? repairCustomPaths[0].split(/[\\/]/).pop() : t('qt.rpModal.desc', { count: repairCustomPaths ? repairCustomPaths.length : tracks.length })">
    <QtToolProgress v-if='repairState.started' :label="repairState.running ? (repairState.lastDryRun ? t('repair.scanning') : t('repair.fixing')) : t('repair.done')" :count="`${repairProcessed} / ${repairState.total}`" :value="repairState.total > 0 ? repairProcessed / repairState.total : 0">
        <div class='row items-center text-caption text-grey-5 q-mt-xs repair-counts'>
            <span>OK: <b class='monospace text-grey-3'>{{ repairState.okCount }}</b></span>
            <span>{{ t('repair.issuesLabel') }}: <b class='monospace text-amber-4'>{{ repairState.needsFixCount }}</b></span>
            <span>{{ t('repair.fixedLabel') }}: <b class='monospace text-positive'>{{ repairState.fixedCount }}</b></span>
            <span>{{ t('loudness.failed') }}: <b class='monospace text-red'>{{ repairState.failedCount }}</b></span>
        </div>
    </QtToolProgress>
    <template #actions>
        <q-btn v-if='repairState.running' flat color='red' :loading='repairState.stopping' :label="t('common.stop')" @click='stopRepairFiltered' />
        <template v-else>
            <q-btn flat color='grey-5' :label="t('common.close')" v-close-popup />
            <q-btn flat color='grey-3' icon='mdi-magnify-scan' :label="t('repair.scan')" @click='startRepairFiltered(true)' />
            <q-btn flat color='primary' icon='mdi-auto-fix' :label="t('repair.scanAndFix')" @click='startRepairFiltered(false)' />
        </template>
    </template>
</QtToolDialog>
</template>

<script lang='ts' setup>
import QtToolDialog from './QtToolDialog.vue';
import QtToolProgress from './QtToolProgress.vue';
import { computed, ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../../../scripts/onetagger';
import { events } from '../../../scripts/events';
import { busyWithJob, notifyStartedInBackground } from '../../../stores/toolJobs';
import { useI18n } from '../../../scripts/i18n';
import { repairState, resetRepairRun } from '../../../scripts/repair';
import { useQtToolHost } from '../context';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const { tracks, stoppedSuffix, listen, reloadQuickTagKeepingSelection } = useQtToolHost();

const repairDialog = ref(false);
const repairCustomPaths = ref<string[] | undefined>(undefined);
const repairProcessed = computed(() => repairState.okCount + repairState.needsFixCount + repairState.fixedCount + repairState.failedCount);

function open(target?: string | string[]) {
    if (busyWithJob()) return;
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    repairCustomPaths.value = custom;
    repairDialog.value = true;
}

function stopRepairFiltered() {
    repairState.stopping = true;
    $1t.send('repairStop');
}

function startRepairFiltered(dryRun: boolean) {
    const targetFiles = repairCustomPaths.value
        ? [...repairCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || repairState.running) return;
    resetRepairRun(dryRun);
    listen('repair', events.onPrefix('repair', (json) => {
        if (json.action === 'repairDone') {
            $q.notify({
                message: t('repair.done') + stoppedSuffix(!!json.stopped, repairState.failedCount),
                color: json.stopped || repairState.failedCount > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            if (!dryRun && repairState.fixedCount > 0) {
                reloadQuickTagKeepingSelection(targetFiles);
            }
        }
    }));
    $1t.send('repairStart', {
        config: {
            path: $1t.settings.value.path || targetFiles[0],
            subfolders: false,
            dryRun,
        },
        files: targetFiles,
    });
    // A scan stays in the dialog (its counts lead to Fix); a fix goes to the background
    if (!dryRun) {
        repairDialog.value = false;
        notifyStartedInBackground();
    }
}

defineExpose({ open });
</script>

<style scoped>
.repair-counts { gap: var(--space-5); }
</style>
