<!-- Auto Tag profile picker and progress for the listed or chosen tracks (Tag screen) -->
<template>
<q-dialog v-model='autoTagDialog' :persistent='autoTagRunning'>
    <q-card style='min-width: 440px;'>
        <q-card-section class='q-pb-sm'>
            <div class='text-subtitle2 text-bold text-primary'>AUTO TAG</div>
            <div class='text-caption text-grey-5'>
                {{ autoTagCustomPaths?.length === 1 ? autoTagCustomPaths[0].split(/[\\/]/).pop() : t('qt.atModal.desc', { count: autoTagCustomPaths ? autoTagCustomPaths.length : tracks.length }) }}
            </div>
        </q-card-section>
        <q-card-section class='q-gutter-sm'>
            <q-select
                filled
                dense
                v-model='selectedAutoTagProfile'
                :options='autoTagProfiles'
                :label="t('qt.atModal.profile')"
                :disable='autoTagRunning'
                popup-content-class='no-shadow'
                @update:model-value='onSelectAutoTagProfile'
            />
            <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                <div class='text-grey-4'>
                    <span class='text-grey-6'>{{ t('qt.atModal.platforms') }}</span>
                    <span v-if='$1t.config.value.platforms.length > 0' class='text-white q-ml-xs'>
                        {{ $1t.config.value.platforms.join(', ') }}
                    </span>
                    <span v-else class='text-red-4 q-ml-xs'>{{ t('qt.atModal.none') }}</span>
                </div>
                <div class='text-grey-4 q-mt-xs'>
                    <span class='text-grey-6'>Shazam:</span>
                    <span class='text-white q-ml-xs'>
                        {{ $1t.config.value.enableShazam ? ($1t.config.value.forceShazam ? t('qt.modal.force') : t('qt.modal.fallback')) : t('common.off') }}
                    </span>
                    <span class='text-grey-6 q-ml-md'>{{ t('field.tags') }}:</span>
                    <span class='text-white q-ml-xs'>{{ t('qt.atModal.selected', { count: $1t.config.value.tags.length }) }}</span>
                </div>
            </div>
            <div v-if='autoTagRunning || autoTagDone' class='q-pa-sm bg-darker rounded-borders'>
                <div class='row items-center justify-between text-caption q-mb-xs'>
                    <span class='text-grey-4'>{{ autoTagRunning ? t('qt.atModal.tagging') : t('qt.atModal.done') }}</span>
                    <span class='monospace text-primary'>{{ Math.round(($1t.taggerStatus.value.progress || 0) * 100) }}%</span>
                </div>
                <q-linear-progress :value='$1t.taggerStatus.value.progress || 0' color='primary' />
                <div v-if='$1t.taggerStatus.value.statuses.length > 0' class='q-mt-sm column q-gutter-y-xs' style='max-height: 150px; overflow-y: auto;'>
                    <div
                        v-for='(item, idx) in $1t.taggerStatus.value.statuses'
                        :key='"at-st-" + idx'
                        class='row items-center justify-between no-wrap text-caption'
                        style='gap: var(--space-3);'
                    >
                        <span class='col ellipsis text-grey-3'>
                            {{ item[0]?.status?.path?.split(/[\\/]/).pop() }}
                        </span>
                        <div class='row items-center no-wrap' style='gap: var(--space-3);'>
                            <span
                                v-for='(st, si) in item'
                                :key='"at-p-" + si'
                                class='row items-center no-wrap'
                                style='gap: var(--space-2);'
                            >
                                <span class='text-weight-bold' :class='st.status.status === "ok" ? "text-positive" : (st.status.status === "skipped" ? "text-grey-5" : "text-red-4")'>
                                    {{ st.platform === 'junodownload' ? 'JUNO' : st.platform.toUpperCase() }}
                                </span>
                                <q-badge v-if='st.status.usedShazam' color='blue-8' text-color='white' class='q-px-xs' style='font-size: var(--fs-2xs);'>
                                    Shazam
                                </q-badge>
                                <q-icon
                                    size='14px'
                                    :name='st.status.status === "ok" ? "mdi-check-circle" : (st.status.status === "skipped" ? "mdi-skip-next-circle" : "mdi-alert-circle")'
                                    :color='st.status.status === "ok" ? "positive" : (st.status.status === "skipped" ? "grey-5" : "red-4")'
                                >
                                    <q-tooltip v-if='st.status.status === "ok"'>
                                        {{ Math.round((st.status.accuracy || 0) * 100) }}%
                                    </q-tooltip>
                                    <q-tooltip v-else-if='st.status.message'>
                                        {{ st.status.message }}
                                    </q-tooltip>
                                </q-icon>
                            </span>
                        </div>
                    </div>
                </div>
            </div>
        </q-card-section>
        <q-card-actions align='right'>
            <q-btn v-if='autoTagRunning' flat color='red' :loading='autoTagStopping' :label="t('common.stop')" @click='stopAutoTagFiltered' />
            <q-btn v-else flat color='grey-5' :label="autoTagDone ? t('common.close') : t('common.cancel')" v-close-popup />
            <q-btn
                v-if='!autoTagRunning'
                flat
                color='primary'
                icon='mdi-play'
                :label="t('common.start')"
                :disable='$1t.config.value.platforms.length == 0'
                @click='startAutoTagFiltered'
            />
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
import { useRouter } from 'vue-router';
import type { UIPlaylist } from '../../../generated/protocol';
import { useQtToolHost } from '../context';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const router = useRouter();
const { tracks, stoppedSuffix, listen, reloadQuickTagKeepingSelection, releaseTrack, noArtCacheList } = useQtToolHost();

const autoTagDialog = ref(false);
const autoTagCustomPaths = ref<string[] | undefined>(undefined);
const autoTagRunning = ref(false);
const autoTagStopping = ref(false);
const autoTagDone = ref(false);
const selectedAutoTagProfile = ref($1t.settings.value.autoTaggerProfile || 'Default');
const autoTagProfiles = computed(() =>
    $1t.settings.value.autoTaggerProfiles.map((p: any) => p.name)
);

function open(customPaths?: string[]) {
    const targetCount = customPaths ? customPaths.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    autoTagCustomPaths.value = customPaths ? [...customPaths] : undefined;
    autoTagRunning.value = false;
    autoTagDone.value = false;
    selectedAutoTagProfile.value = $1t.settings.value.autoTaggerProfile || 'Default';
    $1t.loadATProfile(selectedAutoTagProfile.value);
    autoTagDialog.value = true;
}

function onSelectAutoTagProfile(name: string) {
    $1t.loadATProfile(name);
    $1t.saveSettings(false);
}

function stopAutoTagFiltered() {
    // Stays running (spinner) until taggingDone: tracks being tagged right now still finish
    autoTagStopping.value = true;
    $1t.send('stopTagging');
}

async function startAutoTagFiltered() {
    const targetPaths = autoTagCustomPaths.value
        ? [...autoTagCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetPaths.length == 0 || $1t.lock.value.locked || autoTagRunning.value) return;

    const m3u = targetPaths.map(p => encodeURIComponent(p)).join('\n');
    const playlist: UIPlaylist = {
        filename: 'quicktag.m3u',
        format: 'm3u',
        data: `data:audio/x-mpegurl;base64,${btoa(m3u)}`,
    };

    if ($1t.config.value.platforms.length == 0) {
        $1t.autoTaggerPlaylist.value = playlist;
        autoTagDialog.value = false;
        $q.notify({
            message: t('qt.needPlatform'),
            color: 'warning',
            textColor: 'black',
            position: 'top-right',
            timeout: 3000,
        });
        router.push('/autotagger');
        return;
    }

    await releaseTrack();
    autoTagRunning.value = true;
    autoTagStopping.value = false;
    autoTagDone.value = false;
    $1t.saveSettings(false);
    $1t.config.value.type = 'autoTagger';
    const config = JSON.parse(JSON.stringify($1t.config.value));

    listen('taggingDone', events.on('taggingDone', () => {
        const stopped = autoTagStopping.value;
        autoTagRunning.value = false;
        autoTagStopping.value = false;
        autoTagDone.value = true;
        $q.notify({
            message: t('qt.atModal.done') + stoppedSuffix(stopped, 0),
            color: 'positive',
            textColor: 'black',
            position: 'top-right',
            timeout: 3000,
        });
        noArtCacheList.value.push(...targetPaths);
        reloadQuickTagKeepingSelection(targetPaths);
    }));

    setTimeout(() => {
        $1t.send('startTagging', {
            config,
            playlist,
        });
    }, 100);
}
/// Open for these exact tracks (also a single one), without the empty-list check
function openFor(target: string | string[]) {
    if ($1t.lock.value.locked) return;
    autoTagCustomPaths.value = Array.isArray(target) ? [...target] : [target];
    autoTagRunning.value = false;
    autoTagDone.value = false;
    selectedAutoTagProfile.value = $1t.settings.value.autoTaggerProfile || 'Default';
    $1t.loadATProfile(selectedAutoTagProfile.value);
    autoTagDialog.value = true;
}

defineExpose({ open, openFor });
</script>
