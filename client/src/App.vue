<template>
    <div class='app-shell'>
        <!-- Always rendered: the layout beside it must know its width from the first paint -->
        <AppSidebar :tools-path='lastToolsRoute' />
        <q-layout view="hHh lpR fFf" container class="app-main bg-background">
            <!-- Top bar -->
            <q-header class="app-header text-white">
                <AppTopBar @palette='palette = true' @settings='settings = true' />

                <!-- Tools sub-tabs -->
                <q-tabs
                    v-if="activeNav === 'tools'"
                    dense
                    align="center"
                    class="app-subtabs wl-text-1"
                    indicator-color="primary"
                    active-color="primary"
                >
                    <q-route-tab :disable="$1t.lock.value.locked" to="/autotagger" :label="t('nav.autotag')" class="text-weight-bold" />
                    <q-route-tab :disable="$1t.lock.value.locked" to="/renamer" :label="t('nav.renamer')" class="text-weight-bold" />
                    <q-route-tab :disable="$1t.lock.value.locked" to="/loudness" :label="t('nav.loudness')" class="text-weight-bold" />
                    <q-route-tab :disable="$1t.lock.value.locked" to="/converter" :label="t('nav.converter')" class="text-weight-bold" />
                    <q-route-tab :disable="$1t.lock.value.locked" to="/analyzer" :label="t('nav.analyzer')" class="text-weight-bold" />
                    <q-route-tab :disable="$1t.lock.value.locked" to="/repair" :label="t('nav.repair')" class="text-weight-bold" />
                </q-tabs>
            </q-header>

            <!-- Help button -->
            <HelpButton v-if='$1t.info.value.ready'></HelpButton>

            <!-- Drawers -->
            <div v-if='$1t.info.value.ready'>
                <!-- Hidden panels keep a strip with the button to show them -->
                <q-drawer :breakpoint="DRAWER_BREAKPOINT" v-model="left" side="left" :width="panels.quickTagLeft.hidden ? 14 : panels.quickTagLeft.width" class='side-drawer'>
                    <QuickTagFileBrowser v-if='left && !panels.quickTagLeft.hidden'></QuickTagFileBrowser>
                    <PanelResizer v-model:panel='panels.quickTagLeft' side='left' class='side-drawer-resizer side-drawer-resizer-left'></PanelResizer>
                </q-drawer>
            </div>

            <!-- Content -->
            <q-page-container class="content" ref="contentContainer">
                <router-view v-slot='{ Component }' v-if='$1t.info.value.ready'>
                    <transition name="fade">
                        <component :is='Component'></component>
                    </transition>
                </router-view>
                <!-- Loading -->
                <div v-if='!$1t.info.value.ready' class='row justify-center items-center app-loading'>
                    <q-circular-progress indeterminate color='primary' size='64px'></q-circular-progress>
                </div>
            </q-page-container>



            <!-- Footer -->
            <q-footer reveal class="wl-bg-1 text-white" v-if="$1t.info.value.ready" :model-value="isRoute('library') || isRoute('tag') || isRoute('explorer') || isRoute('playlists') || isRoute('discovery')">
                
                <div v-if='isRoute("tag")'>
                    <template v-if="$1t.quickTag.value.track && $1t.settings.value.quickTag.tagLayout">
                        <QuickTagMoods></QuickTagMoods>
                        <QuickTagGenreBar></QuickTagGenreBar>
                    </template>
                </div>

                <PlayerBar v-show='isRoute("library") || isRoute("tag") || isRoute("explorer") || isRoute("playlists") || isRoute("discovery")'></PlayerBar>
                
            </q-footer>
        </q-layout>

        <!-- Stream player, kept across tabs -->
        <StreamPlayerDock v-if='$1t.info.value.ready'></StreamPlayerDock>

        <!-- Background File Transfers Dock -->
        <TransferDock v-if='$1t.info.value.ready'></TransferDock>
        <ToolJobsDock v-if='$1t.info.value.ready'></ToolJobsDock>

        <!-- Settings -->
        <Settings v-model="settings" @close="settingsClosed"></Settings>

        <AppMinSizeDialog v-model="sizeDialog" />
        <AppUpdateDialog v-model="updateDialog" :update="update" :updating="updatingApp" :status-text="updateStatusText" @install="installUpdate" />

        <!-- In-app image picker (cover art) -->
        <ImagePickerDialog />

        <FolderBrowserDialog />

        <WlCommandPalette
            v-model='palette'
            :commands='commands'
            :placeholder='t("palette.placeholder")'
            :empty='t("palette.empty")'
            @run='c => runCommand(c.id)'
        />
    </div>
</template>

<script lang='ts' setup>
import axios from 'axios';

import { compareVersions } from 'compare-versions';
import { useQuasar } from 'quasar';
import { computed, onBeforeUnmount, onMounted, onUpdated, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { get1t } from "./scripts/onetagger.js";
import { useI18n } from "./scripts/i18n";
import { useServerEvent } from "./scripts/events";

import HelpButton from './components/HelpButton.vue';
import Settings from './components/Settings.vue';
import QuickTagGenreBar from './components/QuickTagGenreBar.vue';
import QuickTagMoods from './components/QuickTagMoods.vue';
import QuickTagFileBrowser from './components/QuickTagFileBrowser.vue';
import PlayerBar from './components/PlayerBar.vue';
import FolderBrowserDialog from './components/FolderBrowserDialog.vue';
import AppMinSizeDialog from './components/app/AppMinSizeDialog.vue';
import AppUpdateDialog, { type AppUpdate } from './components/app/AppUpdateDialog.vue';
import ImagePickerDialog from './components/ImagePickerDialog.vue';
import AppSidebar from './components/app/AppSidebar.vue';
import AppTopBar from './components/app/AppTopBar.vue';
import { appCommands, runAppCommand } from './components/app/appCommands';
import { WlCommandPalette } from './components/ui';
import { navItemFor, TOOL_ROUTES } from './logic/shellNav';
import { playlistState } from './scripts/playlists';
import { playlists } from './stores/files';
import { togglePanel } from './stores/toolJobs';
import StreamPlayerDock from './components/StreamPlayerDock.vue';
import TransferDock from './components/TransferDock.vue';
import ToolJobsDock from './components/jobs/ToolJobsDock.vue';
import PanelResizer from './components/PanelResizer.vue';
import { transferState } from './scripts/transfers';
import { notify } from './scripts/notify';

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();
const router = useRouter();

const panels = computed(() => $1t.settings.value.sidePanels);
const left = ref(false);
const footer = ref(false);
const settings = ref(false);
const sizeDialog = ref(false);
const update = ref<AppUpdate | undefined>(undefined);
const updateDialog = ref(false);
const updatingApp = ref(false);
const updateStatusText = ref('');

// Hide/Show footer and drawer
function hideSide() {
    left.value = false;
    footer.value = false;
};

function showSide() {
    left.value = true;
    footer.value = true;
}

/// The Quick Tag drawers float over the screen below this layout width. The layout is the window
/// less the sidebar (ADR 004): 768 keeps them beside the list down to a 1000 px window, as before.
const DRAWER_BREAKPOINT = 768;

const lastToolsRoute = ref('/autotagger');
const activeNav = computed(() => navItemFor(router.currentRoute.value.path));

watch(() => router.currentRoute.value.path, (path) => {
    if (path.startsWith('/tag')) showSide();
    else hideSide();
    if (TOOL_ROUTES.includes(path) && path !== '/tools') lastToolsRoute.value = path;
});

// Command palette (⌘K / Ctrl+K)
const palette = ref(false);
const commands = computed(() => appCommands(t, playlistState.value.nodes));
function runCommand(id: string) {
    if ($1t.lock.value.locked) return;
    runAppCommand(id, {
        router,
        toolsPath: lastToolsRoute.value,
        selectPlaylist: (nodeId) => playlists.selectNode(nodeId),
        action: (a) => {
            if (a === 'settings') settings.value = true;
            else if (a === 'tasks') togglePanel(true);
            else transferState.value.drawerOpen = true;
        },
    });
}
function paletteKey(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        e.stopPropagation();
        palette.value = !palette.value;
    }
}
onMounted(() => window.addEventListener('keydown', paletteKey, true));
onBeforeUnmount(() => window.removeEventListener('keydown', paletteKey, true));

/// Check if is on route
function isRoute(route: string) {
    const p = router.currentRoute.value.path;
    return p === `/${route}` || p.startsWith(`/${route}/`);
}

/// Check for updates from GitHub Releases
async function checkUpdates() {
    const url = "https://api.github.com/repos/scjorge/waxlab-dj/releases/latest";
    let release: any = null;
    try {
        const res = await axios.get(url, { headers: { Accept: 'application/vnd.github+json' } });
        release = res.data;
    } catch {
        return;
    }
    if (!release || !release.tag_name) return;
    const latestVersion = String(release.tag_name).replace(/^v/i, '');
    const currentVersion = String($1t.info.value.version || '0.0.0').replace(/^v/i, '');
    try {
        if (compareVersions(latestVersion, currentVersion) !== 1) return;
    } catch {
        return;
    }

    const os = $1t.info.value.os;
    const targetAssetName = os === 'macos'
        ? 'WaxLabDJ-mac.zip'
        : os === 'windows'
            ? 'WaxLabDJ-windows.exe'
            : 'WaxLabDJ-linux.tar.gz';
    const assets: any[] = Array.isArray(release.assets) ? release.assets : [];
    const matchedAsset = assets.find(a => a.name === targetAssetName);

    update.value = {
        version: release.tag_name,
        changelog: release.body || '',
        url: release.html_url || 'https://github.com/scjorge/waxlab-dj/releases/latest',
        assetUrl: matchedAsset?.browser_download_url,
    };
    notify(`${t('app.newUpdate')} (${release.tag_name})`, { tone: 'dark', timeout: 10000, icon: 'mdi-update', progress: true, actions: [
            {
                label: t('common.show'),
                color: 'primary',
                handler: () => {
                    updateDialog.value = true;
                },
            },
        ] });
}

function installUpdate() {
    if (!update.value?.assetUrl || updatingApp.value) return;
    updatingApp.value = true;
    updateStatusText.value = t('app.downloadingUpdate');
    $1t.send('appSelfUpdate', { url: update.value.assetUrl });
}

// Status of an update started from this dialog (Settings listens to its own)
useServerEvent('appUpdateStatus', (json) => {
    if (!updatingApp.value) return;
    if (json.status === 'downloading') {
        updateStatusText.value = t('app.downloadingUpdate');
    } else if (json.status === 'restarting') {
        updateStatusText.value = t('app.restartingUpdate');
    } else if (json.status === 'error') {
        updatingApp.value = false;
        updateStatusText.value = `${t('app.updateError')}: ${json.message || ''}`;
    }
});

// When settings closed
function settingsClosed() {
    settings.value = false;
    $1t.quickTagUnfocus();
}

function setWaveformWidth() {
    document.documentElement.style.setProperty('--waveform-wave', Math.min(Math.round(20 + ((window.innerWidth - 1200) / 10)), 70).toString());
}

// Setup
onMounted(() => {
    $q.dark.set(true);

    // Handle resize to apply min height/width
    setWaveformWidth();
    window.addEventListener("resize", () => {
        // Fix waveform
        setWaveformWidth();
        
        if (window.innerHeight < 550 || window.innerWidth < 1200) {
            sizeDialog.value = true;
        } else {
            sizeDialog.value = false;
        }
    });

    // Show QT sidebar
    if (isRoute('tag')) {
        showSide();
    }

    // Wait for app to load to check for updates
    setTimeout(() => checkUpdates(), 5000);
});

// Dont show scrollbar while transition
const contentContainer = ref<{ $el: HTMLElement } | null>(null);
watch(useRoute(), (r) => {
    contentContainer.value!.$el.style.overflowY = "hidden";
    if (r.path == '/tag') showSide();
});

// Show again scrollbar after transition
onUpdated(() => {
    setTimeout(() => {
        contentContainer.value!.$el.style.overflowY = "auto";
    }, 250);
});

</script>

<style lang='scss'>
/// Resizer on the inner edge of the Quick Tag drawers
.side-drawer .q-drawer__content {
    overflow-x: hidden;
}

.side-drawer-resizer {
    position: absolute !important;
    top: 0;
    bottom: 0;
}

.side-drawer-resizer-left {
    right: 0;
}

.content {
    overflow-y: auto !important;
    height: calc(100vh);
    min-height: 100vh;
}

/* Screen change: a short fade out, then in (ADR 005 motion tokens) */
.fade-enter-active,
.fade-leave-active {
    transition-property: opacity;
    transition-duration: var(--t-fast);
    transition-timing-function: var(--ease);
}
.fade-enter-active {
    transition-delay: var(--t-fast);
}
.fade-enter,
.fade-leave-active {
    opacity: 0;
}

@keyframes rotation {
    from {
        transform: rotate(0deg);
    }
    to {
        transform: rotate(360deg);
    }
}

.spin {
    animation: rotation 2s infinite linear;
}

/* Hide tabs arrow */
.q-tabs__arrow { 
    opacity: 0 !important;
}
.q-tab__indicator {
    background-color: var(--q-primary) !important;
    color: var(--q-primary) !important;
}
</style>

<style scoped>
/* The sidebar beside the layout, both the window's height (q-layout in container mode) */
/* clip, not hidden: nothing (a click's scroll into view, focus) can scroll the layout sideways */
.app-shell { display: flex; width: 100vw; height: 100vh; overflow: clip; }
.app-main { flex: 1 1 auto; min-width: 0; height: 100vh; overflow: clip !important; }
.app-header { background: var(--bg-1); }
.app-subtabs { background: var(--bg-1); border-top: 1px solid var(--line); }
/* The loading screen fills the window under the top bar */
.app-loading { height: calc(100vh - var(--topbar-h)); }
</style>
