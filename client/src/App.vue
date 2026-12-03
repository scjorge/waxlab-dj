<template>
    <div>
        <q-layout view="hHh lpR fFf" class="bg-background">
            <!-- Header -->
            <q-header class="bg-darker text-white" height-hint="98">
                <q-toolbar class="row justify-between">
                    <div class="col-2 row" style="height: 58px">
                        <img src="./assets/icon.png" height="42" @click="home" class="logo q-mt-sm" :class="{ spin: $1t.lock.value.locked }" />
                        <LogoText class='q-mt-sm q-ml-xs'></LogoText>
                    </div>
                    
                    <div class="col-8">
                        <q-tabs :model-value="topTab" style="padding-top: 8px">
                            <q-tab name="home" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/')">
                                <q-icon name="mdi-home" size="sm"></q-icon>
                            </q-tab>
                            <q-tab name="library" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/library')">{{ t('nav.library') }}</q-tab>
                            <q-tab name="tag" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/tag')">{{ t('nav.tag') }}</q-tab>
                            <q-tab name="playlists" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/playlists')">{{ t('nav.playlists') }}</q-tab>
                            <q-tab name="discovery" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/discovery')">{{ t('nav.discovery') }}</q-tab>
                            <q-tab name="explorer" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/explorer')">{{ t('nav.explorer') }}</q-tab>
                            <q-tab name="edit" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/edit')">{{ t('nav.edit') }}</q-tab>
                            <q-tab name="stream" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/stream')">{{ t('nav.stream') }}</q-tab>
                            <q-tab name="tools" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab(lastToolsRoute)">{{ t('nav.tools') }}</q-tab>
                        </q-tabs>
                    </div>

                    <!-- Transfers & Settings -->
                    <div class="col-2 row justify-end items-center q-gutter-x-xs">
                        <q-btn
                            v-if="$1t.info.value.ready"
                            flat
                            round
                            dense
                            :color="attentionJobs.length > 0 ? 'amber-5' : activeJobs.length > 0 ? 'primary' : 'grey-4'"
                            @click="transferState.drawerOpen = !transferState.drawerOpen"
                        >
                            <q-circular-progress
                                v-if="activeJobs.length > 0"
                                :value="Math.round(aggregateProgress * 100)"
                                size="22px"
                                :thickness="0.22"
                                color="primary"
                                track-color="grey-8"
                            />
                            <q-icon v-else name="mdi-swap-vertical" />
                            <q-badge
                                v-if="activeJobs.length > 0 || attentionJobs.length > 0"
                                floating
                                :color="attentionJobs.length > 0 ? 'amber-8' : 'primary'"
                                :text-color="attentionJobs.length > 0 ? 'white' : 'black'"
                                style="font-size: 10px;"
                            >
                                {{ activeJobs.length || attentionJobs.length }}
                            </q-badge>
                            <q-tooltip>{{ t('transfer.title') }}</q-tooltip>
                        </q-btn>
                        <q-btn flat round dense icon="mdi-cog" @click="settings = true" ></q-btn>
                    </div>
                </q-toolbar>

                <!-- Tools sub-tabs -->
                <q-tabs
                    v-if="topTab === 'tools'"
                    dense
                    align="center"
                    class="bg-dark text-grey-4"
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
                <q-drawer :breakpoint="1000" v-model="left" side="left" :width="panels.quickTagLeft.hidden ? 14 : panels.quickTagLeft.width" class='side-drawer'>
                    <QuickTagFileBrowser v-if='left && !panels.quickTagLeft.hidden'></QuickTagFileBrowser>
                    <PanelResizer :panel='panels.quickTagLeft' side='left' class='side-drawer-resizer side-drawer-resizer-left'></PanelResizer>
                </q-drawer>
                <q-drawer :breakpoint="1000" v-model="right" side="right" :width="panels.quickTagRight.hidden ? 14 : panels.quickTagRight.width" class='side-drawer'>
                    <QuickTagRight v-if='!panels.quickTagRight.hidden'></QuickTagRight>
                    <PanelResizer :panel='panels.quickTagRight' side='right' class='side-drawer-resizer side-drawer-resizer-right'></PanelResizer>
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
                <div v-if='!$1t.info.value.ready' class='row justify-center items-center' style='height: calc(100vh - 64px)'>
                    <q-circular-progress indeterminate color='primary' size='64px'></q-circular-progress>
                </div>
            </q-page-container>



            <!-- Footer -->
            <q-footer reveal class="bg-darker text-white" v-if="$1t.info.value.ready" :model-value="isRoute('library') || isRoute('tag') || isRoute('explorer') || isRoute('playlists') || isRoute('discovery')">
                
                <div v-if='isRoute("tag")'>
                    <QuickTagMoods v-if="$1t.quickTag.value.track"></QuickTagMoods>
                    <QuickTagGenreBar v-if="$1t.quickTag.value.track"></QuickTagGenreBar>
                </div>

                <PlayerBar v-show='isRoute("library") || isRoute("tag") || isRoute("explorer") || isRoute("playlists") || isRoute("discovery")'></PlayerBar>
                
            </q-footer>
        </q-layout>

        <!-- Stream player, kept across tabs -->
        <StreamPlayerDock v-if='$1t.info.value.ready'></StreamPlayerDock>

        <!-- Background File Transfers Dock -->
        <TransferDock v-if='$1t.info.value.ready'></TransferDock>

        <!-- Settings -->
        <Settings v-model="settings" @close="settingsClosed"></Settings>

        <!-- Min size dialog -->
        <q-dialog v-model="sizeDialog" persistent>
            <q-card>
                <q-card-section>
                    <div class="text-h6">{{ t('app.warning') }}</div>
                </q-card-section>
                <q-card-section>
                    {{ t('app.minSize') }}
                </q-card-section>
            </q-card>
        </q-dialog>

        <!-- Update dialog -->
        <q-dialog v-model="updateDialog" :persistent="updatingApp">
            <q-card v-if="update" class="bg-dark text-white" style="min-width: 400px; max-width: 520px;">
                <q-card-section class="text-center q-pb-sm">
                    <div class="text-h6 text-weight-bold">{{ t('app.newUpdate') }}</div>
                </q-card-section>
                <q-separator dark />
                <q-card-section>
                    <div class="text-center">
                        <div class="text-h6 text-weight-bold text-primary monospace">
                            {{ update.version }}
                        </div>
                        <div v-if="update.changelog" class="dj-pill-group text-body2 text-grey-4 q-mt-md q-pa-sm text-left" style="white-space: pre-wrap; max-height: 220px; overflow-y: auto;">{{ update.changelog }}</div>
                    </div>
                    <div v-if="updatingApp || updateStatusText" class="dj-pill-group q-mt-md q-pa-sm">
                        <div class="text-caption text-grey-3 q-mb-xs">{{ updateStatusText }}</div>
                        <q-linear-progress v-if="updatingApp" indeterminate color="primary" />
                    </div>
                </q-card-section>
                <q-card-actions class="justify-center q-gutter-sm q-pb-md">
                    <q-btn v-if="update.assetUrl" unelevated no-caps color="primary" text-color="black" class="text-weight-bold" :loading="updatingApp" :disable="updatingApp" @click="installUpdate">
                        {{ t('app.updateNow') }}
                    </q-btn>
                    <q-btn flat no-caps color="grey-4" :disable="updatingApp" @click="$1t.url(update!.url)">
                        {{ t('app.openGithub') }}
                    </q-btn>
                </q-card-actions>
            </q-card>
        </q-dialog>

        <!-- Folder browser dialog -->
        <q-dialog v-model='$1t.folderBrowser.value.open'>
            <FolderBrowser v-if='$1t.folderBrowser.value.open' :base='$1t.folderBrowser.value.basePath'></FolderBrowser>
        </q-dialog>
    </div>
</template>

<script lang='ts' setup>
import axios from 'axios';

import { compareVersions } from 'compare-versions';
import { useQuasar } from 'quasar';
import {computed, onMounted, onUpdated, ref, watch} from "vue";
import { useRoute, useRouter } from "vue-router";
import { get1t } from "./scripts/onetagger.js";
import { useI18n } from "./scripts/i18n";

import HelpButton from './components/HelpButton.vue';
import Settings from './components/Settings.vue';
import QuickTagRight from './components/QuickTagRight.vue';
import QuickTagGenreBar from './components/QuickTagGenreBar.vue';
import QuickTagMoods from './components/QuickTagMoods.vue';
import QuickTagFileBrowser from './components/QuickTagFileBrowser.vue';
import PlayerBar from './components/PlayerBar.vue';
import FolderBrowser from './components/FolderBrowser.vue';
import LogoText from './components/LogoText.vue';
import StreamPlayerDock from './components/StreamPlayerDock.vue';
import TransferDock from './components/TransferDock.vue';
import PanelResizer from './components/PanelResizer.vue';
import { activeJobs, aggregateProgress, attentionJobs, transferState } from './scripts/transfers';

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();
const router = useRouter();

const panels = computed(() => $1t.settings.value.sidePanels);
const left = ref(false);
const right = ref(false);
const footer = ref(false);
const settings = ref(false);
const sizeDialog = ref(false);
const update = ref<undefined | { url: string, version: string, changelog: string, assetUrl?: string }>(undefined);
const updateDialog = ref(false);
const updatingApp = ref(false);
const updateStatusText = ref('');

// Hide/Show footer and drawer
function hideSide() {
    left.value = false;
    right.value = false;
    footer.value = false;
};

function showSide() {
    left.value = true;
    right.value = true;
    footer.value = true;
}

const lastToolsRoute = ref('/autotagger');
const topTab = computed(() => {
    const p = router.currentRoute.value.path;
    if (p.startsWith('/library')) return 'library';
    if (p.startsWith('/tag')) return 'tag';
    if (p.startsWith('/explorer')) return 'explorer';
    if (p.startsWith('/playlists')) return 'playlists';
    if (p.startsWith('/discovery')) return 'discovery';
    if (p.startsWith('/edit')) return 'edit';
    if (p.startsWith('/stream')) return 'stream';
    if (p.startsWith('/autotagger') || p.startsWith('/renamer') || p.startsWith('/loudness') || p.startsWith('/converter') || p.startsWith('/analyzer') || p.startsWith('/repair') || p.startsWith('/tools')) return 'tools';
    return 'home';
});

function goTab(path: string) {
    if ($1t.lock.value.locked) return;
    if (path.startsWith('/tag')) showSide();
    else hideSide();
    router.push(path);
}

watch(() => router.currentRoute.value.path, (path) => {
    if (path.startsWith('/tag')) showSide();
    else hideSide();
    if (path === '/autotagger' || path === '/renamer' || path === '/loudness' || path === '/converter' || path === '/analyzer' || path === '/repair') {
        lastToolsRoute.value = path;
    }
});

// Navigate to homepage
function home() {
    if (!$1t.lock.value.locked) {
        hideSide();
        router.push("/");
    }
};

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
    $q.notify({
        message: `${t('app.newUpdate')} (${release.tag_name})`,
        icon: 'mdi-update',
        color: 'dark',
        textColor: 'white',
        timeout: 10000,
        progress: true,
        actions: [
            {
                label: 'Show',
                color: 'primary',
                handler: () => {
                    updateDialog.value = true;
                },
            },
        ],
        position: 'top-right'
    });
}

function installUpdate() {
    if (!update.value?.assetUrl || updatingApp.value) return;
    updatingApp.value = true;
    updateStatusText.value = t('app.downloadingUpdate');
    $1t.onAppUpdateEvent = (json: any) => {
        if (json.status === 'downloading') {
            updateStatusText.value = t('app.downloadingUpdate');
        } else if (json.status === 'restarting') {
            updateStatusText.value = t('app.restartingUpdate');
        } else if (json.status === 'error') {
            updatingApp.value = false;
            updateStatusText.value = `${t('app.updateError')}: ${json.message || ''}`;
        }
    };
    $1t.send('appSelfUpdate', { url: update.value.assetUrl });
}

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
const contentContainer = ref(null);
watch(useRoute(), (r) => {
    // @ts-ignore
    contentContainer.value!.$el.style.overflowY = "hidden";
    if (r.path == '/tag') showSide();
});

// Show again scrollbar after transition
onUpdated(() => {
    setTimeout(() => {
        // @ts-ignore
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

.side-drawer-resizer-right {
    left: 0;
}

.content {
    overflow-y: auto !important;
    height: calc(100vh);
    min-height: 100vh;
}

.logo {
    cursor: pointer;
}

.fade-enter-active,
.fade-leave-active {
    transition-property: opacity;
    transition-duration: 0.25s;
}
.fade-enter-active {
    transition-delay: 0.25s;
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