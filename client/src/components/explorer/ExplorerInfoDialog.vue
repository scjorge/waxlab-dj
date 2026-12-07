<!-- What a file, a folder or a selection holds (docs/specs/explorer-info.md). Opened with the
     Dialog plugin (`openExplorerInfo`). A folder's totals grow while the backend walks it; Stop or
     closing the dialog ends the walk. Read-only: nothing here changes the disk. -->
<template>
<WlDialog ref='dialogRef' size='md' :title='title' :icon='icon' @hide='onHide'>
    <div v-if='failure' class='text-negative' data-test='info-error'>{{ failure }}</div>
    <template v-else-if='info'>
        <div class='wl-text-2' data-test='info-kind'>{{ kind }}</div>
        <dl class='info-rows'>
            <template v-if='single'>
                <dt>{{ t('expInfo.location') }}</dt>
                <dd><WlPathText :value='location' /></dd>
            </template>
            <dt>{{ t('expInfo.size') }}</dt>
            <dd class='text-weight-bold' data-test='info-size'>
                {{ sizeText }}
                <span v-if='!info.done' class='wl-text-2 text-weight-regular'>· {{ t('expInfo.calculating') }}</span>
            </dd>
            <template v-if='hasFolder || !single'>
                <dt>{{ t('expInfo.contents') }}</dt>
                <dd data-test='info-contents'>{{ t('expInfo.filesFolders', { files: n(info.totals.files), dirs: n(info.totals.dirs) }) }}</dd>
                <dt>{{ t('expInfo.audioFiles') }}</dt>
                <dd>{{ t('expInfo.tracks', { n: n(info.totals.audioFiles) }) }}</dd>
            </template>
            <template v-for='row in audioRows' :key='row.label'>
                <dt>{{ row.label }}</dt>
                <dd class='ellipsis'>{{ row.value }}</dd>
            </template>
            <template v-if='single'>
                <dt>{{ t('expInfo.modified') }}</dt>
                <dd>{{ modified }}</dd>
                <dt>{{ t('exp.readOnly') }}</dt>
                <dd>{{ info.items[0].readonly ? t('common.yes') : t('common.no') }}</dd>
            </template>
        </dl>
        <WlSection v-if='shares.length > 1 || (shares.length === 1 && shares[0].format)' :title='t("expInfo.byFormat")'>
            <div class='info-bar' data-test='info-bar'>
                <span v-for='s in shares' :key='s.format' :style='{ flexGrow: s.bytes, background: `var(${s.tone})` }' />
            </div>
            <div class='wl-text-2 info-legend'>
                <span v-for='s in shares' :key='s.format'>
                    <span class='info-dot' :style='{ background: `var(${s.tone})` }' />{{ s.format || t('expInfo.other') }} {{ formatBytes(s.bytes) }}
                </span>
            </div>
        </WlSection>
        <div v-if='info.stopped' class='text-warning'>{{ t('expInfo.stopped') }}</div>
        <div v-if='info.totals.unreadable > 0' class='text-warning' data-test='info-unreadable'>
            {{ t('expInfo.unreadable', { n: info.totals.unreadable }) }}
            <div v-if='isMac' class='wl-text-2 q-mt-xs'>{{ t('err.macPrivacyHint') }}</div>
        </div>
    </template>
    <div v-else class='wl-text-2'>{{ t('expInfo.calculating') }}</div>
    <template #actions>
        <q-btn v-if='info && info.totals.unreadable > 0 && isMac' flat no-caps color='primary' :label='t("err.openPrivacySettings")' @click='send("openPrivacySettings")' />
        <q-btn v-if='walking' flat no-caps color='warning' :label='t("common.stop")' data-test='info-stop' @click='stop' />
        <q-btn flat no-caps color='primary' :label='t("common.close")' @click='onDialogCancel' />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { computed, onMounted, ref } from 'vue';
import { useDialogPluginComponent } from 'quasar';
import type { EventOf } from '../../scripts/protocol';
import { useI18n, backendError } from '../../scripts/i18n';
import { useServerEvent } from '../../scripts/events';
import { formatBytes } from '../../scripts/explorer';
import { send } from '../../stores/connection';
import { info as appInfo } from '../../stores/app';
import { audioQuality, formatDuration, formatShares, itemKind, parentFolder } from '../../logic/explorerInfo';
import { WlDialog, WlPathText, WlSection } from '../ui';

const props = defineProps<{ paths: string[]; requestId: number }>();
defineEmits([...useDialogPluginComponent.emits]);
const { dialogRef, onDialogCancel, onDialogHide } = useDialogPluginComponent();
const { t } = useI18n();

const id = props.requestId;
const info = ref<EventOf<'explorerInfo'> | null>(null);
const failure = ref('');

useServerEvent('explorerInfo', (e) => {
    if (e.id === id) info.value = e;
});
useServerEvent('explorerInfoFailed', (e) => {
    if (e.id === id) failure.value = backendError({ message: e.message, code: e.code ?? undefined, params: e.params });
});

onMounted(() => send('explorerInfo', { id, paths: props.paths }));

const walking = computed(() => !failure.value && !info.value?.done);
const isMac = computed(() => appInfo.value.os === 'macos');
const single = computed(() => info.value?.items.length === 1);
const hasFolder = computed(() => !!info.value?.items.some(i => i.dir));
const n = (v: number) => v.toLocaleString();

const title = computed(() => {
    const items = info.value?.items;
    if (items && items.length === 1) return items[0].name;
    if (items) return t('expInfo.items', { n: items.length });
    return props.paths.length === 1 ? (props.paths[0].split(/[\\/]/).filter(Boolean).pop() ?? props.paths[0]) : t('expInfo.items', { n: props.paths.length });
});
const icon = computed(() => {
    const items = info.value?.items ?? [];
    if (items.length !== 1) return 'mdi-file-multiple-outline';
    return items[0].dir ? 'mdi-folder-outline' : items[0].format ? 'mdi-music-note' : 'mdi-file-outline';
});
const kind = computed(() => (info.value && single.value ? itemKind(info.value.items[0], t) : ''));
const location = computed(() => (info.value ? parentFolder(info.value.items[0].path) : ''));
const sizeText = computed(() => {
    const bytes = info.value?.totals.bytes ?? 0;
    return bytes > 0 ? `${formatBytes(bytes)} (${n(bytes)} bytes)` : '0 bytes';
});
const modified = computed(() => {
    const sec = info.value?.items[0].modifiedSec;
    return sec ? new Date(sec * 1000).toLocaleString(undefined, { dateStyle: 'short', timeStyle: 'short' }) : '';
});
const shares = computed(() => (info.value && (hasFolder.value || !single.value) ? formatShares(info.value.totals) : []));

const audioRows = computed(() => {
    const a = info.value?.audio;
    if (!a) return [];
    const rows = [
        { label: t('expInfo.duration'), value: formatDuration(a.durationMs) },
        { label: t('expInfo.quality'), value: audioQuality(a, t) },
        { label: t('expInfo.titleTag'), value: a.title ?? '' },
        { label: t('expInfo.artist'), value: a.artist ?? '' },
        { label: t('expInfo.bpmKey'), value: [a.bpm, a.key].filter(Boolean).join(' · ') },
    ];
    return rows.filter(r => r.value);
});

function stop() {
    send('explorerInfoCancel', { id });
}

function onHide() {
    if (walking.value) stop();
    onDialogHide();
}
</script>

<style scoped>
/* Label and value side by side, labels in one column */
.info-rows { display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: var(--space-3) var(--space-5); margin: 0; }
.info-rows dt { color: var(--text-2); }
.info-rows dd { margin: 0; min-width: 0; }
/* The space of each format, as one thin bar */
.info-bar { display: flex; height: var(--space-3); border-radius: var(--radius-pill); overflow: hidden; background: var(--bg-3); }
.info-bar > span { flex-basis: 0; min-width: var(--space-1); }
.info-legend { display: flex; flex-wrap: wrap; gap: var(--space-2) var(--space-4); font-size: var(--fs-sm); }
.info-dot { display: inline-block; width: var(--space-3); height: var(--space-3); border-radius: var(--radius-pill); margin-right: var(--space-2); }
</style>
