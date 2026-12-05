<!-- Convert one file to another format (Tag screen) -->
<template>
<q-dialog v-model='convertDialog' :persistent='converting'>
    <q-card style='min-width: 440px;'>
        <q-card-section class='q-pb-sm'>
            <div class='text-subtitle2 text-bold text-primary'>{{ t('qt.convert.title') }}</div>
            <div class='text-caption text-grey-5 monospace' style='word-break: break-all;'>{{ convertPath }}</div>
        </q-card-section>
        <q-card-section class='q-gutter-sm'>
            <q-select
                filled
                dense
                v-model='convertFormat'
                :options='CONVERT_FORMATS'
                emit-value
                map-options
                :label="t('qt.convert.format')"
                :disable='converting'
            />
            <q-checkbox
                v-model='convertDeleteOriginal'
                :label="t('qt.convert.deleteOriginal')"
                :disable='converting'
            />
            <div v-if='converting || convertDone' class='q-pa-sm bg-darker rounded-borders'>
                <div class='row items-center justify-between text-caption q-mb-xs'>
                    <span class='text-grey-4'>{{ converting ? t('converter.converting') : t('converter.done') }}</span>
                    <span class='monospace text-primary'>{{ convertDone ? '100%' : '...' }}</span>
                </div>
                <q-linear-progress :indeterminate='converting' :value='convertDone ? 1 : 0' color='primary' />
            </div>
        </q-card-section>
        <q-card-actions align='right'>
            <q-btn flat color='grey-5' :label="convertDone ? t('common.close') : t('common.cancel')" :disable='converting' v-close-popup />
            <q-btn v-if='!converting' flat color='primary' :label="t('qt.convert.convert')" @click='startConvert' />
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../../../scripts/onetagger';
import { events } from '../../../scripts/events';
import { useI18n, backendError } from '../../../scripts/i18n';
import { useQtToolHost } from '../context';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const { listen, reloadQuickTagKeepingSelection } = useQtToolHost();

const CONVERT_FORMATS = [
    { label: 'MP3 (320 kbps)', value: 'mp3_320' },
    { label: 'MP3 (VBR V0)', value: 'mp3_v0' },
    { label: 'FLAC (Lossless)', value: 'flac' },
    { label: 'WAV (16-bit PCM)', value: 'wav' },
    { label: 'AIFF (16-bit PCM)', value: 'aiff' },
    { label: 'M4A / AAC (256 kbps)', value: 'm4a_256' },
    { label: 'OGG Vorbis (q8)', value: 'ogg' },
];

const convertDialog = ref(false);
const convertPath = ref('');
const convertFormat = ref('mp3_320');
const convertDeleteOriginal = ref(false);
const converting = ref(false);
const convertDone = ref(false);

function open(path: string) {
    convertPath.value = path;
    converting.value = false;
    convertDone.value = false;
    convertDialog.value = true;
}

function startConvert() {
    if (!convertPath.value || converting.value) return;
    converting.value = true;
    convertDone.value = false;
    if (convertDeleteOriginal.value && $1t.player.value.path == convertPath.value) {
        $1t.player.value.stop();
    }
    listen('convertAudioDone', events.on('convertAudioDone', (json) => {
        converting.value = false;
        if (json.status === 'ok') {
            convertDone.value = true;
            $q.notify({
                message: t('qt.convert.done', { path: json.outputPath }),
                color: 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3500,
            });
            // Original gone (trash/delete): keep the converted file selected instead
            reloadQuickTagKeepingSelection([convertDeleteOriginal.value && json.outputPath ? json.outputPath : convertPath.value]);
        } else {
            $q.notify({
                message: t('qt.convert.failed', { error: backendError(json) }),
                color: 'negative',
                position: 'top-right',
                timeout: 5000,
            });
        }
    }));
    $1t.send('convertAudio', {
        path: convertPath.value,
        format: convertFormat.value,
        deleteOriginal: convertDeleteOriginal.value,
    });
}

defineExpose({ open });
</script>
