<template>
<div>
<div class='text-uppercase text-primary text-subtitle1 text-bold q-mb-md text-center'>{{ t('settings.tab.downloads') }}</div>
<div class='row items-center justify-between q-mt-sm q-mb-xs'>
    <div class='text-uppercase text-primary text-subtitle2 text-bold'>{{ t('settings.downloadsFolder') }}</div>
    <q-btn
        v-if='defaultStreamDir && $1t.settings.value.streamDownloadDir !== defaultStreamDir'
        flat dense no-caps size='xs' icon='mdi-restore' color='grey-4'
        :label='t("settings.resetDefault")'
        @click='$1t.settings.value.streamDownloadDir = defaultStreamDir; $1t.saveSettings(false)'
    />
</div>
<ToolInputExplorer
    v-model='$1t.settings.value.streamDownloadDir'
    :folders-only='true'
    :label='t("settings.downloadsFolder")'
    @update:model-value='$1t.saveSettings(false)'
/>

<q-separator class='q-my-lg' color='darker' />

<div class='text-uppercase text-primary text-subtitle2 text-bold q-mb-xs'>{{ t('settings.downloadsTemplate') }}</div>
<q-input
    filled
    dense
    class='monospace'
    v-model='$1t.settings.value.streamDownloadTemplate'
    :label='t("settings.downloadsTemplate")'
    placeholder='${artists} - ${title}'
    @update:model-value='$1t.saveSettings(false)'
></q-input>

<div class='row items-center wl-gap-xs q-mt-sm q-pt-xs'>
    <q-chip
        v-for='tok in DOWNLOAD_TOKENS'
        :key='tok.token'
        dense
        clickable
        outline
        color='primary'
        class='monospace'
        @click='insertDownloadToken(tok.token)'
    >
        {{tok.token}}
        <q-tooltip>{{tok.desc}}</q-tooltip>
    </q-chip>
</div>

<div class='row items-center wl-gap-xs q-mt-xs q-pt-xs'>
    <q-btn flat dense no-caps size='sm' color='grey-4' label='${artists} - ${title}' @click='setDownloadTemplate("${artists} - ${title}")'></q-btn>
    <q-btn flat dense no-caps size='sm' color='grey-4' label='${title} - ${album}' @click='setDownloadTemplate("${title} - ${album}")'></q-btn>
    <q-btn flat dense no-caps size='sm' color='grey-4' label='${artist} - ${title} [${platform}]' @click='setDownloadTemplate("${artist} - ${title} [${platform}]")'></q-btn>
</div>

<div class='q-mt-md q-pa-sm bg-darker rounded-borders'>
    <div class='text-body2 monospace text-primary q-mt-xs'>{{downloadPreview}}.{{downloadPreviewExt}}</div>
</div>

<q-separator class='q-my-lg' color='darker' />

<q-checkbox
    v-model='$1t.settings.value.streamConvertOnDownload'
    :label='t("settings.downloadsConvert")'
    @update:model-value='$1t.saveSettings(false)'
></q-checkbox>
<q-select
    v-if='$1t.settings.value.streamConvertOnDownload'
    filled
    dense
    class='q-mt-sm'
    v-model='$1t.settings.value.streamConvertFormat'
    :options='DOWNLOAD_CONVERT_FORMATS'
    emit-value
    map-options
    :label='t("settings.downloadsConvertFormat")'
    @update:model-value='$1t.saveSettings(false)'
></q-select>
</div>
</template>

<script lang='ts' setup>
// Settings, Stream tab: downloads folder, file name template, converting downloads (6.3, from Settings)
import { computed } from 'vue';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import ToolInputExplorer from '../ToolInputExplorer.vue';

const $1t = get1t();
const { t } = useI18n();
const defaultStreamDir = computed(() => $1t.info.value.systemDirs?.defaultStreamDir || '');

const DOWNLOAD_TOKENS = computed(() => [
    { token: '${title}', desc: t('settings.dlToken.title') },
    { token: '${artists}', desc: t('settings.dlToken.artists') },
    { token: '${artist}', desc: t('settings.dlToken.artist') },
    { token: '${album}', desc: t('settings.dlToken.album') },
    { token: '${isrc}', desc: t('settings.dlToken.isrc') },
    { token: '${platform}', desc: t('settings.dlToken.platform') },
    { token: '${id}', desc: t('settings.dlToken.id') },
]);

const DOWNLOAD_CONVERT_FORMATS = [
    { label: 'MP3 (320 kbps)', value: 'mp3_320', ext: 'mp3' },
    { label: 'MP3 (VBR V0)', value: 'mp3_v0', ext: 'mp3' },
    { label: 'FLAC (Lossless)', value: 'flac', ext: 'flac' },
    { label: 'WAV (16-bit PCM)', value: 'wav', ext: 'wav' },
    { label: 'AIFF (16-bit PCM)', value: 'aiff', ext: 'aiff' },
    { label: 'M4A / AAC (256 kbps)', value: 'm4a_256', ext: 'm4a' },
    { label: 'OGG Vorbis (q8)', value: 'ogg', ext: 'ogg' },
];

const downloadPreviewExt = computed(() => {
    if (!$1t.settings.value.streamConvertOnDownload) return 'flac';
    const found = DOWNLOAD_CONVERT_FORMATS.find(f => f.value === ($1t.settings.value.streamConvertFormat || 'mp3_320'));
    return found ? found.ext : 'mp3';
});

const downloadPreview = computed(() => {
    const raw = ($1t.settings.value.streamDownloadTemplate || '${artists} - ${title}').trim();
    return raw
        .replace(/\$\{artists\}/g, 'Daft Punk')
        .replace(/\$\{artist\}/g, 'Daft Punk')
        .replace(/\$\{title\}/g, 'One More Time')
        .replace(/\$\{album\}/g, 'Discovery')
        .replace(/\$\{isrc\}/g, 'GBDUW0000053')
        .replace(/\$\{platform\}/g, 'TIDAL')
        .replace(/\$\{id\}/g, '77646168')
        .replace(/[/\\:*?"<>|]/g, '_') || 'Daft Punk - One More Time';
});

function insertDownloadToken(token: string) {
    const cur = $1t.settings.value.streamDownloadTemplate || '';
    $1t.settings.value.streamDownloadTemplate = cur ? `${cur} ${token}` : token;
    $1t.saveSettings(false);
}

function setDownloadTemplate(tmpl: string) {
    $1t.settings.value.streamDownloadTemplate = tmpl;
    $1t.saveSettings(false);
}
</script>
