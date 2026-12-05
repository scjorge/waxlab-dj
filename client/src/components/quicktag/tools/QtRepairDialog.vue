<!-- Batch repair (scan or fix) of the listed or chosen tracks (Tag screen) -->
<template>
<q-dialog v-model='repairDialog' :persistent='repairState.running'>
    <q-card style='min-width: 460px; max-width: 90vw;'>
        <q-card-section class='q-pb-sm'>
            <div class='text-subtitle2 text-bold text-primary'>{{ t('repair.title').toUpperCase() }}</div>
            <div class='text-caption text-grey-5'>
                {{ repairCustomPaths?.length === 1 ? repairCustomPaths[0].split(/[\\/]/).pop() : t('qt.rpModal.desc', { count: repairCustomPaths ? repairCustomPaths.length : tracks.length }) }}
            </div>
        </q-card-section>
        <q-card-section class='q-gutter-sm'>
            <div v-if='repairState.started' class='q-pa-sm bg-darker rounded-borders'>
                <div class='row items-center justify-between text-caption q-mb-xs'>
                    <span class='text-grey-4'>{{ repairState.running ? (repairState.lastDryRun ? t('repair.scanning') : t('repair.fixing')) : t('repair.done') }}</span>
                    <span class='monospace text-primary'>{{ repairProcessed }} / {{ repairState.total }}</span>
                </div>
                <q-linear-progress :value='repairState.total > 0 ? repairProcessed / repairState.total : 0' color='primary' />
                <div class='row items-center q-gutter-x-md text-caption text-grey-5 q-mt-xs'>
                    <span>OK: <b class='monospace text-grey-3'>{{ repairState.okCount }}</b></span>
                    <span>{{ t('repair.issuesLabel') }}: <b class='monospace text-amber-4'>{{ repairState.needsFixCount }}</b></span>
                    <span>{{ t('repair.fixedLabel') }}: <b class='monospace text-positive'>{{ repairState.fixedCount }}</b></span>
                    <span>{{ t('loudness.failed') }}: <b class='monospace text-red'>{{ repairState.failedCount }}</b></span>
                </div>
            </div>
        </q-card-section>
        <q-card-actions align='right'>
            <q-btn v-if='repairState.running' flat color='red' :loading='repairState.stopping' :label="t('common.stop')" @click='stopRepairFiltered' />
            <template v-else>
                <q-btn flat color='grey-5' :label="t('common.close')" v-close-popup />
                <q-btn flat color='grey-3' icon='mdi-magnify-scan' :label="t('repair.scan')" @click='startRepairFiltered(true)' />
                <q-btn flat color='primary' icon='mdi-auto-fix' :label="t('repair.scanAndFix')" @click='startRepairFiltered(false)' />
            </template>
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../../../scripts/onetagger';
import { events } from '../../../scripts/events';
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
}

defineExpose({ open });
</script>
