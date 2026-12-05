<template>
<q-dialog ref='dialogRef'>
    <q-card class='q-dialog-plugin' style='min-width: 380px;'>

        <q-card-section>
            <div class='text-h6' v-if='isQt'>{{ t('exit.unsavedTitle') }}</div>
            <div class='text-h6' v-else-if='(activeTransfers ?? 0) > 0'>{{ t('exit.transfersTitle') }}</div>
            <div class='text-h6' v-else>{{ t('exit.taggingTitle') }}</div>
        </q-card-section>

        <q-card-section>
            <div v-if='isQt'>{{ t('exit.unsavedMsg') }}</div>
            <div v-else-if='(activeTransfers ?? 0) > 0'>{{ t('exit.transfersMsg', { count: activeTransfers || 0 }) }}</div>
            <div v-else>{{ t('exit.taggingMsg') }}</div>
        </q-card-section>

        <q-card-section class='row q-gutter-xs'>
            <q-space></q-space>
            <q-btn color='white' flat no-caps @click='onDialogCancel()'>
                {{ (activeTransfers ?? 0) > 0 ? t('exit.stayOpen') : t('common.cancel') }}
            </q-btn>
            <template v-if='(activeTransfers ?? 0) > 0 && !isQt'>
                <q-btn color='red' flat no-caps @click='cancelTransfersAndExit()'>
                    {{ t('exit.cancelAndExit') }}
                </q-btn>
                <q-btn color='primary' text-color='black' unelevated no-caps class='text-weight-bold' @click='continueInBackgroundExit()'>
                    {{ t('exit.continueInBg') }}
                </q-btn>
            </template>
            <template v-else>
                <q-btn color='red' flat @click='exit()'>
                    <span v-if='isQt'>{{ t('exit.exitNoSave') }}</span>
                    <span v-else>{{ t('exit.exitAnyway') }}</span>
                </q-btn>
                <q-btn v-if='isQt' color='primary' flat @click='saveExit()'>{{ t('exit.saveExit') }}</q-btn>
            </template>
        </q-card-section>

    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { useDialogPluginComponent } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { toRef } from 'vue';
import { wsUrl } from '../scripts/utils';
import { encodeAction } from '../scripts/protocol';
import { activeJobs } from '../scripts/transfers';

const { dialogRef, onDialogCancel } = useDialogPluginComponent();
const $1t = get1t();
const { t } = useI18n();
const props = defineProps({ isQt: Boolean, activeTransfers: Number });
const isQt = toRef(props, 'isQt');
const activeTransfers = toRef(props, 'activeTransfers');

defineEmits([...useDialogPluginComponent.emits]);

function closeWindowOnly() {
    try {
        // @ts-ignore
        window.ipc.postMessage('exit');
    } catch (_) {
        $1t.send('exit');
    }
}

function continueInBackgroundExit() {
    // Close Webview window without killing the detached transfer worker
    closeWindowOnly();
}

function cancelTransfersAndExit() {
    for (const j of activeJobs.value) {
        $1t.transfers.cancel(j.jobId, false);
    }
    setTimeout(() => {
        closeWindowOnly();
    }, 250);
}

// Exit
function exit() {
    // Use another connection because main thread is locked in AT
    if (!isQt.value) {
        let ws = new WebSocket(wsUrl());
        ws.onopen = () => {
            ws.send(encodeAction('exit'));
        }
        return;
    }

    $1t.send('exit');
}

// Save QT and exit
async function saveExit() {
    $1t.saveQTTrack();
    await $1t.quickTag.value.waitForSave();
    $1t.send('exit');
}

</script>
