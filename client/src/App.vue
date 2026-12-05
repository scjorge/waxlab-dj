<template>
    <div>
        <q-layout view="hHh lpR fFf" class="bg-background">
            <!-- Header -->
            <q-header class="bg-darker text-white" height-hint="98">
                <q-toolbar class="row no-wrap items-center app-toolbar">
                    <div class="row no-wrap items-center app-logo" style="height: 58px">
                        <img src="./assets/icon.png" height="42" @click="home" class="logo q-mt-sm" :class="{ spin: $1t.lock.value.locked }" />
                        <LogoText v-if="!compactLogo" class='q-mt-sm q-ml-xs'></LogoText>
                    </div>

                    <div ref="navHost" class="col app-nav">
                        <q-tabs :model-value="navModel" style="padding-top: var(--space-3)" align="center">
                            <q-tab name="home" :disable="$1t.lock.value.locked" class="text-weight-bold" @click="goTab('/')">
                                <q-icon name="mdi-home" size="sm"></q-icon>
                            </q-tab>
                            <q-tab
                                v-for="item in visibleNav"
                                :key="item.name"
                                :name="item.name"
                                :disable="$1t.lock.value.locked"
                                class="text-weight-bold"
                                @click="goTab(item.path)"
                            >{{ item.label }}</q-tab>
                            <q-tab v-if="overflowNav.length" name="more" :disable="$1t.lock.value.locked" class="text-weight-bold">
                                <div class="row no-wrap items-center">
                                    {{ activeOverflow ? activeOverflow.label : t('nav.more') }}
                                    <q-icon name="mdi-chevron-down" size="18px" class="q-ml-xs" />
                                </div>
                                <q-menu anchor="bottom middle" self="top middle" class="bg-darker">
                                    <q-list dense style="min-width: 170px">
                                        <q-item
                                            v-for="item in overflowNav"
                                            :key="item.name"
                                            clickable
                                            v-close-popup
                                            :active="topTab === item.name"
                                            active-class="text-primary"
                                            @click="goTab(item.path)"
                                        >
                                            <q-item-section avatar style="min-width: 32px"><q-icon :name="item.icon" size="20px" /></q-item-section>
                                            <q-item-section class="text-weight-bold text-uppercase">{{ item.label }}</q-item-section>
                                        </q-item>
                                    </q-list>
                                </q-menu>
                            </q-tab>
                        </q-tabs>
                        <!-- Off-screen copy of the tab labels, used to measure how many tabs fit -->
                        <div ref="navMeasure" class="nav-measure" aria-hidden="true">
                            <span v-for="item in navItems" :key="item.name" :data-name="item.name" class="q-tab__label text-weight-bold">{{ item.label }}</span>
                            <span data-name="more" class="q-tab__label text-weight-bold">{{ t('nav.more') }}<span style="display:inline-block;width:22px"></span></span>
                        </div>
                    </div>

                    <!-- Transfers & Settings -->
                    <div class="row no-wrap justify-end items-center q-gutter-x-xs app-actions">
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
                                style="font-size: var(--fs-2xs);"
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
                    <PanelResizer v-model:panel='panels.quickTagLeft' side='left' class='side-drawer-resizer side-drawer-resizer-left'></PanelResizer>
                </q-drawer>
                <q-drawer :breakpoint="1000" v-model="right" side="right" :width="panels.quickTagRight.hidden ? 14 : panels.quickTagRight.width" class='side-drawer'>
                    <QuickTagRight v-if='!panels.quickTagRight.hidden'></QuickTagRight>
                    <PanelResizer v-model:panel='panels.quickTagRight' side='right' class='side-drawer-resizer side-drawer-resizer-right'></PanelResizer>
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

        <!-- In-app image picker (cover art) -->
        <ImagePickerDialog />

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
import {computed, nextTick, onBeforeUnmount, onMounted, onUpdated, ref, watch} from "vue";
import { useRoute, useRouter } from "vue-router";
import { get1t } from "./scripts/onetagger.js";
import { useI18n } from "./scripts/i18n";
import { useServerEvent } from "./scripts/events";

import HelpButton from './components/HelpButton.vue';
import Settings from './components/Settings.vue';
import QuickTagRight from './components/QuickTagRight.vue';
import QuickTagGenreBar from './components/QuickTagGenreBar.vue';
import QuickTagMoods from './components/QuickTagMoods.vue';
import QuickTagFileBrowser from './components/QuickTagFileBrowser.vue';
import PlayerBar from './components/PlayerBar.vue';
import FolderBrowser from './components/FolderBrowser.vue';
import ImagePickerDialog from './components/ImagePickerDialog.vue';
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

// Top navigation: tabs that don't fit go into a "More" menu.
// Order is the display order; `keep` is the priority (lower stays visible longer).
const navItems = computed(() => [
    { name: 'library', label: t('nav.library'), path: '/library', icon: 'mdi-bookshelf', keep: 0 },
    { name: 'tag', label: t('nav.tag'), path: '/tag', icon: 'mdi-flash', keep: 1 },
    { name: 'playlists', label: t('nav.playlists'), path: '/playlists', icon: 'mdi-playlist-music', keep: 2 },
    { name: 'discovery', label: t('nav.discovery'), path: '/discovery', icon: 'mdi-compass-outline', keep: 6 },
    { name: 'explorer', label: t('nav.explorer'), path: '/explorer', icon: 'mdi-folder-search-outline', keep: 5 },
    { name: 'edit', label: t('nav.edit'), path: '/edit', icon: 'mdi-content-cut', keep: 3 },
    { name: 'stream', label: t('nav.stream'), path: '/stream', icon: 'mdi-access-point', keep: 7 },
    { name: 'tools', label: t('nav.tools'), path: lastToolsRoute.value, icon: 'mdi-toolbox-outline', keep: 4 },
]);
const navHost = ref<HTMLElement>();
const navMeasure = ref<HTMLElement>();
const hiddenNav = ref<string[]>([]);
const compactLogo = ref(false);
const visibleNav = computed(() => navItems.value.filter(i => !hiddenNav.value.includes(i.name)));
const overflowNav = computed(() => navItems.value.filter(i => hiddenNav.value.includes(i.name)));
const activeOverflow = computed(() => overflowNav.value.find(i => i.name === topTab.value));
const navModel = computed(() => activeOverflow.value ? 'more' : topTab.value);

// q-tab horizontal padding (16px each side) and its min-width (also the home icon tab)
const TAB_PADDING = 32;
const TAB_MIN = 72;
const MORE_CHEVRON = 22;
function layoutNav() {
    compactLogo.value = window.innerWidth < 1100;
    const host = navHost.value, measure = navMeasure.value;
    if (!host || !measure) return;
    const available = host.clientWidth - TAB_MIN;
    const widths: Record<string, number> = {};
    measure.querySelectorAll<HTMLElement>('[data-name]').forEach(el => {
        widths[el.dataset.name!] = Math.max(TAB_MIN, el.offsetWidth + TAB_PADDING);
    });
    const total = (names: string[]) => names.reduce((a, n) => a + (widths[n] ?? 0), 0);
    const all = navItems.value.map(i => i.name);
    if (total(all) <= available) { hiddenNav.value = []; return; }
    // Drop the lowest-priority tabs until the rest plus the "More" tab fit
    const byPriority = [...navItems.value].sort((a, b) => b.keep - a.keep).map(i => i.name);
    const hidden: string[] = [];
    for (const name of byPriority) {
        hidden.push(name);
        const shown = all.filter(n => !hidden.includes(n));
        // The "More" tab shows the active hidden module's name, so reserve room for the longest one
        const moreWidth = Math.max(widths['more'], ...hidden.map(n => widths[n] + MORE_CHEVRON));
        if (total(shown) + moreWidth <= available) break;
    }
    hiddenNav.value = hidden;
}
let navObserver: ResizeObserver | undefined;
onMounted(() => {
    navObserver = new ResizeObserver(() => layoutNav());
    if (navHost.value) navObserver.observe(navHost.value);
    window.addEventListener('resize', layoutNav);
    // Fonts load after mount and change label widths
    document.fonts?.ready.then(() => layoutNav());
    nextTick(layoutNav);
});
onBeforeUnmount(() => {
    navObserver?.disconnect();
    window.removeEventListener('resize', layoutNav);
});
watch(() => $1t.settings.value.language, () => nextTick(layoutNav));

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
                label: t('common.show'),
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

/* Header layout: logo and actions keep their size, the nav takes the rest */
.app-toolbar .app-logo,
.app-toolbar .app-actions {
    flex-shrink: 0;
}
.app-toolbar .app-logo {
    min-width: 120px;
}
.app-toolbar .app-actions {
    min-width: 88px;
}
.app-nav {
    min-width: 0;
    position: relative;
}
.nav-measure {
    position: absolute;
    visibility: hidden;
    pointer-events: none;
    white-space: nowrap;
    top: 0;
    left: 0;
    height: 0;
    overflow: hidden;
}
.nav-measure > span {
    display: inline-block;
    text-transform: uppercase;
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