<template>
<div>

<!-- Open settings folder -->
<div class='text-center q-mb-xl'>
<q-btn dense unelevated
    color='primary'
    class='rounded-borders q-px-md q-mt-xs text-weight-medium text-black'
    @click='$1t.send("openSettingsFolder")'
>{{ t('settings.gen.openDataFolder') }}</q-btn>
</div>

<q-separator class='q-mx-auto wl-line' style='margin-top: calc(-1 * var(--space-3)); margin-bottom: var(--space-7);' inset color="darker"/>

<div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-xs text-left'>{{ t('settings.gen.display') }}</div>
<q-checkbox
    v-model='$1t.settings.value.helpButton'
    :label='t("settings.gen.showHelp")'
    class='checkbox'
></q-checkbox>     

<div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-xs text-left'>{{ t('common.player') }}</div>
<q-checkbox
    v-model='$1t.settings.value.continuePlayback'
    :label='t("settings.gen.continuePlayback")'
    class='checkbox'
    @update:model-value='$1t.saveSettings(false)'
></q-checkbox><br>
<q-checkbox
    v-model='$1t.settings.value.playOnSeek'
    :label='t("settings.gen.playOnSeek")'
    class='checkbox'
    @update:model-value='$1t.saveSettings(false)'
></q-checkbox><br>
<q-checkbox
    v-model='$1t.settings.value.autoPlayNext'
    :label='t("settings.gen.autoPlayNext")'
    class='checkbox'
    @update:model-value='$1t.saveSettings(false)'
></q-checkbox><br>
<q-checkbox
    v-model='$1t.settings.value.alwaysStream'
    :label='t("settings.gen.alwaysStream")'
    class='checkbox'
    @update:model-value='$1t.saveSettings(false)'
></q-checkbox>
<div class='text-caption wl-text-2 text-left q-ml-xl sg-hint'>
    {{ t('settings.gen.alwaysStreamHint') }}
</div>
        
<div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-sm text-left'>{{ t('settings.density') }}</div>
<WlSegmented
    v-model='$1t.settings.value.density'
    :options='[{ value: "comfortable", label: t("settings.densityComfortable") }, { value: "compact", label: t("settings.densityCompact") }]'
    data-test='settings-density'
    @update:model-value='$1t.saveSettings(false)'
/>

<!-- Color picker -->
<div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-sm text-left'>{{ t('settings.language') }}</div>
<q-select class='sg-select'
    v-model='$1t.settings.value.language'
    filled
    dense
    emit-value
    map-options
    :options='LOCALE_OPTIONS'
    @update:model-value='$1t.saveSettings(false)'
></q-select>

<div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-md text-left'>{{ t('settings.primaryColor') }}</div>
<q-color 
    v-model='$1t.settings.value.primaryColor'
    @change='colorChange'
    flat
></q-color>
<q-btn
    @click='$1t.settings.value.primaryColor = DEFAULT_PRIMARY_COLOR; colorChange()'
    color='primary'
    flat
    class='q-mt-sm'
>
    {{ t('settings.gen.resetColor') }}
</q-btn>

<!-- Library Roots & Smart Relocate (SQLite) -->
<div class='q-mt-lg q-pt-md' style='border-top: 1px solid rgba(255,255,255,0.08);'>
    <div class='row items-center justify-between q-mb-sm'>
        <div class='text-subtitle1 text-primary text-bold'>{{ t('settings.roots.title') }}</div>
        <q-btn flat dense no-caps size='sm' icon='mdi-refresh' color='primary' :label='t("settings.roots.scan")' @click='loadLibraryRoots' />
    </div>
    <div class='text-caption wl-text-2 q-mb-sm'>{{ t('settings.roots.desc') }}</div>
    <div v-if='explorerState.libraryRoots.length === 0' class='text-caption wl-text-2 q-mb-sm'>
        {{ t('settings.roots.empty') }}
    </div>
    <div v-for='root in explorerState.libraryRoots' :key='root.rootId' class='q-pa-xs q-mb-xs rounded-borders row items-center justify-between no-wrap' style='background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.06);'>
        <div class='col ellipsis q-pr-sm'>
            <div class='row items-center no-wrap wl-gap-x-xs'>
                <span class='text-caption text-weight-bold wl-text-1 ellipsis'>{{ root.label || root.rootId }}</span>
                <q-badge dense :color='root.mounted ? "primary" : "amber-9"' :text-color='root.mounted ? "black" : "white"' style='font-size: var(--fs-2xs);'>
                    {{ root.mounted ? 'ONLINE' : 'OFFLINE' }}
                </q-badge>
                <span class='text-caption wl-text-2 monospace'>{{ root.trackCount }} {{ t('exp.items') }}</span>
                <span v-if='root.missingCount > 0' class='text-caption text-amber-4 monospace'>({{ root.missingCount }} missing)</span>
            </div>
            <div class='text-caption wl-text-2 ellipsis monospace' style='font-size: var(--fs-2xs);'>{{ root.lastMountPath || root.rootId }}</div>
        </div>
        <q-btn flat dense no-caps size='xs' color='primary' icon='mdi-link-variant' :label='t("settings.roots.relink")' @click='promptRelinkRoot(root.rootId, root.lastMountPath)' />
    </div>

    <div v-if='explorerState.missingSamples.length > 0' class='q-mt-sm'>
        <div class='text-caption text-amber-4 text-weight-bold q-mb-xs'>{{ t('settings.roots.missingTitle') }}</div>
        <div v-for='mp in explorerState.missingSamples.slice(0, 5)' :key='mp' class='row items-center justify-between no-wrap q-py-xs'>
            <span class='col text-caption wl-text-2 ellipsis monospace' style='font-size: var(--fs-2xs);'>{{ mp }}</span>
            <q-btn flat dense no-caps size='xs' color='primary' icon='mdi-folder-search-outline' :label='t("settings.roots.locate")' @click='promptRelocateMissing(mp)' />
        </div>
    </div>
</div>

<!-- Updates section -->
<div class='q-mt-lg q-pt-md' style='border-top: 1px solid rgba(255,255,255,0.08);'>
    <div class='text-subtitle1 text-primary text-bold q-mb-sm'>{{ t('settings.gen.updates') }}</div>

    <!-- WaxLab DJ -->
    <div class='row items-center justify-between q-py-xs'>
        <div class='column'>
            <div class='text-body2 text-white text-weight-medium'>
                WaxLab DJ
                <span class='monospace text-caption wl-text-1 q-ml-xs'>v{{ $1t.info.value.version || '—' }}</span>
            </div>
            <div v-if='appUpdateStatus' class='text-caption' :class='appUpdateInfo ? "text-primary" : "wl-text-2"'>
                {{ appUpdateStatus }}
            </div>
        </div>
        <div class='row items-center wl-gap-xs'>
            <q-btn
                dense
                flat
                no-caps
                size='sm'
                color='wl-1'
                icon='mdi-refresh'
                :label='t("settings.gen.checkUpdate")'
                :loading='checkingAppUpdate'
                :disable='updatingApp'
                @click='checkAppUpdateNow'
            />
            <q-btn
                v-if='appUpdateInfo'
                dense
                unelevated
                no-caps
                size='sm'
                color='primary'
                text-color='black'
                icon='mdi-download'
                :label='t("settings.gen.installUpdate")'
                :loading='updatingApp'
                @click='applyAppUpdateNow'
            />
        </div>
    </div>

    <!-- yt-dlp -->
    <div class='row items-center justify-between q-py-xs q-mt-xs'>
        <div class='column'>
            <div class='text-body2 text-white text-weight-medium'>
                yt-dlp
                <span class='monospace text-caption wl-text-1 q-ml-xs'>{{ ytdlpVersion || t('settings.gen.notInstalled') }}</span>
            </div>
            <div v-if='ytdlpStatus' class='text-caption' :class='ytdlpUpdateAvailable ? "text-primary" : "wl-text-2"'>
                {{ ytdlpStatus }}
            </div>
        </div>
        <div class='row items-center wl-gap-xs'>
            <q-btn
                dense
                flat
                no-caps
                size='sm'
                color='wl-1'
                icon='mdi-refresh'
                :label='t("settings.gen.checkUpdate")'
                :loading='checkingYtdlp'
                :disable='updatingYtdlp'
                @click='checkYtdlpNow'
            />
            <q-btn
                v-if='ytdlpUpdateAvailable || !ytdlpVersion'
                dense
                unelevated
                no-caps
                size='sm'
                color='primary'
                text-color='black'
                icon='mdi-download'
                :label='t("settings.gen.installUpdate")'
                :loading='updatingYtdlp'
                @click='applyYtdlpUpdateNow'
            />
        </div>
    </div>
</div>
</div>
</template>

<script lang='ts' setup>
// Settings, General tab: settings folder, language, color, library roots, updates (6.3, from Settings)
import { onMounted, ref } from 'vue';
import axios from 'axios';
import { compareVersions } from 'compare-versions';
import { setCssVar, useQuasar } from 'quasar';
import { get1t } from '../../scripts/onetagger';
import { useServerEvent } from '../../scripts/events';
import { LOCALE_OPTIONS, useI18n } from '../../scripts/i18n';
import { explorerState } from '../../scripts/explorer';
import { DEFAULT_PRIMARY_COLOR } from '../../scripts/settings';
import { WlSegmented } from '../ui';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();

function loadLibraryRoots() {
    $1t.send('similarityRootsList', {
        streamDownloadDir: $1t.settings.value.streamDownloadDir || undefined,
    });
}

function promptRelinkRoot(rootId: string, currentPath: string) {
    $q.dialog({
        title: t('settings.roots.relink'),
        message: t('settings.roots.relinkPrompt'),
        prompt: { model: currentPath || '', type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
        ok: { color: 'primary', flat: true },
        cancel: { color: 'wl-2', flat: true },
    }).onOk((newPath: string) => {
        $1t.send('similarityRootRelink', { rootId, newPath: newPath.trim() });
    });
}

function promptRelocateMissing(oldPath: string) {
    $q.dialog({
        title: t('settings.roots.locate'),
        message: oldPath,
        prompt: { model: oldPath, type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
        ok: { color: 'primary', flat: true },
        cancel: { color: 'wl-2', flat: true },
    }).onOk((newPath: string) => {
        $1t.send('similarityRelocateMissing', { oldPath, newPath: newPath.trim() });
    });
}

// Primary color change
function colorChange() {
    setCssVar('primary', $1t.settings.value.primaryColor);
}

// Updates state (WaxLab DJ + yt-dlp)
const checkingAppUpdate = ref(false);

const updatingApp = ref(false);

const appUpdateStatus = ref('');

const appUpdateInfo = ref<{ version: string; url: string; assetUrl?: string } | null>(null);

const ytdlpVersion = ref<string | null>(null);

const checkingYtdlp = ref(false);

const updatingYtdlp = ref(false);

const ytdlpStatus = ref('');

const ytdlpUpdateAvailable = ref(false);

useServerEvent('ytdlpVersion', (json) => {
    ytdlpVersion.value = json.version || null;
});

useServerEvent('ytdlpUpdateResult', (json) => {
    updatingYtdlp.value = false;
    if (json.ok) {
        ytdlpVersion.value = json.version || ytdlpVersion.value;
        ytdlpUpdateAvailable.value = false;
        ytdlpStatus.value = `${t('settings.gen.upToDate')} (${ytdlpVersion.value || 'OK'})`;
    } else {
        ytdlpStatus.value = json.error || t('settings.gen.checkError');
    }
});

async function checkAppUpdateNow() {
    checkingAppUpdate.value = true;
    appUpdateStatus.value = t('settings.gen.checking');
    appUpdateInfo.value = null;
    try {
        const res = await axios.get('https://api.github.com/repos/scjorge/waxlab-dj/releases/latest', {
            headers: { Accept: 'application/vnd.github+json' },
        });
        const release = res.data;
        const latest = String(release?.tag_name || '').replace(/^v/i, '');
        const current = String($1t.info.value.version || '0.0.0').replace(/^v/i, '');
        if (latest && compareVersions(latest, current) === 1) {
            const os = $1t.info.value.os;
            const targetAssetName = os === 'macos'
                ? 'WaxLabDJ-mac.zip'
                : os === 'windows'
                    ? 'WaxLabDJ-windows.exe'
                    : 'WaxLabDJ-linux.tar.gz';
            const assets: any[] = Array.isArray(release.assets) ? release.assets : [];
            const matched = assets.find(a => a.name === targetAssetName);
            appUpdateInfo.value = {
                version: release.tag_name,
                url: release.html_url || 'https://github.com/scjorge/waxlab-dj/releases/latest',
                assetUrl: matched?.browser_download_url,
            };
            appUpdateStatus.value = `${t('settings.gen.updateAvailable')}: ${release.tag_name}`;
        } else {
            appUpdateStatus.value = `${t('settings.gen.upToDate')} (v${current})`;
        }
    } catch {
        appUpdateStatus.value = t('settings.gen.checkError');
    } finally {
        checkingAppUpdate.value = false;
    }
}

function applyAppUpdateNow() {
    if (!appUpdateInfo.value || updatingApp.value) return;
    if (!appUpdateInfo.value.assetUrl) {
        $1t.url(appUpdateInfo.value.url);
        return;
    }
    updatingApp.value = true;
    appUpdateStatus.value = t('settings.gen.updating');
    $1t.send('appSelfUpdate', { url: appUpdateInfo.value.assetUrl });
}

// Status of an update started here
// Status of an update started here
useServerEvent('appUpdateStatus', (json) => {
    if (updatingApp.value && json.status === 'error') {
        updatingApp.value = false;
        appUpdateStatus.value = json.message || t('settings.gen.checkError');
    }
});

async function checkYtdlpNow() {
    checkingYtdlp.value = true;
    ytdlpStatus.value = t('settings.gen.checking');
    ytdlpUpdateAvailable.value = false;
    $1t.send('ytdlpVersion');
    try {
        const res = await axios.get('https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest', {
            headers: { Accept: 'application/vnd.github+json' },
        });
        const latest = String(res.data?.tag_name || '').trim();
        if (!ytdlpVersion.value) {
            ytdlpUpdateAvailable.value = true;
            ytdlpStatus.value = latest ? `${t('settings.gen.updateAvailable')}: ${latest}` : t('settings.gen.notInstalled');
        } else if (latest && latest !== ytdlpVersion.value) {
            ytdlpUpdateAvailable.value = true;
            ytdlpStatus.value = `${t('settings.gen.updateAvailable')}: ${latest}`;
        } else {
            ytdlpStatus.value = `${t('settings.gen.upToDate')} (${ytdlpVersion.value})`;
        }
    } catch {
        ytdlpStatus.value = t('settings.gen.checkError');
    } finally {
        checkingYtdlp.value = false;
    }
}

function applyYtdlpUpdateNow() {
    if (updatingYtdlp.value) return;
    updatingYtdlp.value = true;
    ytdlpStatus.value = t('settings.gen.updating');
    $1t.send('ytdlpUpdate');
}

// The installed yt-dlp, asked when the dialog opens
onMounted(() => $1t.send('ytdlpVersion'));
</script>

<style scoped>
/* A setting's hint, tucked under its toggle */
.sg-hint { max-width: 520px; margin-top: -4px; }
/* The language and theme selects */
.sg-select { max-width: 260px; }
</style>
