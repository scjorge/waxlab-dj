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
                            <q-tab name="tools" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab(lastToolsRoute)">{{ t('nav.tools') }}</q-tab>
                            <q-tab name="quicktag" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/quicktag')">{{ t('nav.quicktag') }}</q-tab>
                            <q-tab name="edit" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/edit')">{{ t('nav.edit') }}</q-tab>
                            <q-tab name="stream" :disable="$1t.lock.value.locked" class="text-weight-bolder" @click="goTab('/stream')">{{ t('nav.stream') }}</q-tab>
                        </q-tabs>
                    </div>

                    <!-- Settings -->
                    <div class="col-2 row justify-end items-center">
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
            <q-footer reveal class="bg-darker text-white" v-if="footer">
                
                <div v-if='isRoute("quicktag")'>
                    <QuickTagMoods v-if="$1t.quickTag.value.track"></QuickTagMoods>
                    <QuickTagGenreBar v-if="$1t.quickTag.value.track"></QuickTagGenreBar>
                </div>

                <PlayerBar v-if='isRoute("quicktag")'></PlayerBar>
                
            </q-footer>
        </q-layout>

        <!-- Stream player, kept across tabs -->
        <StreamPlayerDock v-if='$1t.info.value.ready'></StreamPlayerDock>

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
        <q-dialog v-model="updateDialog">
            <q-card v-if="update">
                <q-card-section class="text-center">
                    <div class="text-h5">{{ t('app.newUpdate') }}</div>
                </q-card-section>
                <q-card-section>
                    <div class="text-center">
                        <div class="text-h6 text-weight-bold">
                            {{ update.version }}
                        </div>
                        <br />
                        <div v-html="update.changelog" class="text-subtitle1"></div>
                    </div>
                </q-card-section>
                <q-card-section class="justify-center row">
                    <q-btn color="primary" class="text-black" @click="$1t.url(update!.url)" > {{ t('app.download') }} </q-btn>
                </q-card-section>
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
import PanelResizer from './components/PanelResizer.vue';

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
const update = ref<undefined | { url: string, version: string, changelog: string }>(undefined);
const updateDialog = ref(false);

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
    if (p.startsWith('/quicktag')) return 'quicktag';
    if (p.startsWith('/edit')) return 'edit';
    if (p.startsWith('/stream')) return 'stream';
    if (p.startsWith('/autotagger') || p.startsWith('/renamer') || p.startsWith('/loudness') || p.startsWith('/converter') || p.startsWith('/analyzer') || p.startsWith('/tools')) return 'tools';
    return 'home';
});

function goTab(path: string) {
    if ($1t.lock.value.locked) return;
    if (path.startsWith('/quicktag')) showSide();
    else hideSide();
    router.push(path);
}

watch(() => router.currentRoute.value.path, (path) => {
    if (path.startsWith('/quicktag')) showSide();
    else hideSide();
    if (path === '/autotagger' || path === '/renamer' || path === '/loudness' || path === '/converter' || path === '/analyzer') {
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
    return router.currentRoute.value.path.includes(route);
}

/// Check for updates
async function checkUpdates() {
    // Fetch latest version info
    let url = "https://1t.marekkon5.workers.dev/latest";
    let data = null;
    try {
        let res = await axios.get(url);
        data = res.data;
    } catch (e) {
        return;
    }
    if (!data) return;
    // New version
    if (compareVersions(data.version, $1t.info.value.version) == 1) {
        update.value = data;
        $q.notify({
            message: `New update available (${data.version})!`,
            timeout: 10000,
            progress: true,
            actions: [
                {
                    label: "Show",
                    handler: () => {
                        updateDialog.value = true;
                    },
                },
            ],
            position: 'top-right'
        });
    }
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
    if (isRoute('quicktag')) {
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
    if (r.path == '/quicktag') showSide();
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