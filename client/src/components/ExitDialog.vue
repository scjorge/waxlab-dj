<template>
<WlDialog ref='dialogRef' size='sm' :title='title' :closable='false' :separator='false'>
    <div v-if='isQt'>{{ t('exit.unsavedMsg') }}</div>
    <div v-else-if='(activeTransfers ?? 0) > 0'>{{ t('exit.transfersMsg', { count: activeTransfers || 0 }) }}</div>
    <div v-else>{{ t('exit.taggingMsg') }}</div>

    <template #actions>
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
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { useDialogPluginComponent } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { computed, toRef } from 'vue';
import { wsUrl } from '../scripts/utils';
import { encodeAction } from '../scripts/protocol';
import { activeJobs } from '../scripts/transfers';
import { WlDialog } from './ui';

const { dialogRef, onDialogCancel } = useDialogPluginComponent();
const $1t = get1t();
const { t } = useI18n();
const props = defineProps({ isQt: Boolean, activeTransfers: Number });
const isQt = toRef(props, 'isQt');
const activeTransfers = toRef(props, 'activeTransfers');
const title = computed(() => isQt.value
    ? t('exit.unsavedTitle')
    : (activeTransfers.value ?? 0) > 0 ? t('exit.transfersTitle') : t('exit.taggingTitle'));

defineEmits([...useDialogPluginComponent.emits]);

function closeWindowOnly() {
    try {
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
