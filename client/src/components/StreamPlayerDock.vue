<template>
<div v-if='sp.track' ref='dock' class='stream-dock bg-darker' :class='onStream ? "stream-dock-side" : "stream-dock-float"' :style='onStream ? "" : floatStyle'>
    <!-- Track, drag it to move the floating player left or right -->
    <div class='row items-center no-wrap q-pa-xs' :class='{ "stream-dock-grab": !onStream }' @pointerdown='dragStart'>
        <img v-if='shown.art' :src='shown.art' class='stream-dock-art q-mr-sm'>
        <div class='col ellipsis' style='min-width: 0;'>
            <div class='text-body2 text-grey-3 ellipsis clickable' @click='open'>{{shown.title}}</div>
            <div class='row items-center no-wrap text-caption text-grey-6'>
                <q-icon :name='info.icon' :style='`color: ${info.color}`' class='q-mr-xs'></q-icon>
                <span class='ellipsis'>{{shown.artists.join(', ')}}</span>
            </div>
        </div>
        <!-- Spotify: app or embedded -->
        <q-btn v-if='sp.track.platform == "spotify"' flat round dense size='sm' :icon='sp.mode == "app" ? "mdi-cast-audio" : "mdi-play-box-outline"' color='grey-5'>
            <q-tooltip>{{ sp.mode == 'app' ? t('sp.playingApp') : t('sp.embedded') }}</q-tooltip>
            <q-menu>
                <q-list dense style='min-width: 240px;'>
                    <q-item clickable v-close-popup :active='sp.mode == "app"' @click='setSpotifyPlayback("app")'>
                        <q-item-section side><q-icon name='mdi-cast-audio' size='xs'></q-icon></q-item-section>
                        <q-item-section>
                            <q-item-label>{{ t('sp.playInApp') }}</q-item-label>
                            <q-item-label caption>{{ t('sp.playInAppDesc') }}</q-item-label>
                        </q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup :active='sp.mode == "embed"' @click='setSpotifyPlayback("embed")'>
                        <q-item-section side><q-icon name='mdi-play-box-outline' size='xs'></q-icon></q-item-section>
                        <q-item-section>
                            <q-item-label>{{ t('sp.embedded') }}</q-item-label>
                            <q-item-label caption>{{ t('sp.embeddedDesc') }}</q-item-label>
                        </q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
        </q-btn>
        <!-- TIDAL: native stream or embedded widget -->
        <q-btn v-if='sp.track.platform == "tidal"' flat round dense size='sm' :icon='sp.mode == "tidal" ? "mdi-waves" : "mdi-play-box-outline"' color='grey-5'>
            <q-tooltip>{{ sp.mode == 'tidal' ? t('sp.tidalNative') : t('sp.embeddedWidget') }}</q-tooltip>
            <q-menu>
                <q-list dense style='min-width: 240px;'>
                    <q-item clickable v-close-popup :active='sp.mode == "tidal"' @click='setTidalPlayback("native")'>
                        <q-item-section side><q-icon name='mdi-waves' size='xs'></q-icon></q-item-section>
                        <q-item-section>
                            <q-item-label>{{ t('sp.nativePlayer') }}</q-item-label>
                            <q-item-label caption>{{ t('sp.nativePlayerDesc') }}</q-item-label>
                        </q-item-section>
                    </q-item>
                    <q-item clickable v-close-popup :active='sp.mode == "tidal-embed"' @click='setTidalPlayback("embed")'>
                        <q-item-section side><q-icon name='mdi-play-box-outline' size='xs'></q-icon></q-item-section>
                        <q-item-section>
                            <q-item-label>{{ t('sp.embeddedWidget') }}</q-item-label>
                            <q-item-label caption>{{ t('sp.embeddedDesc') }}</q-item-label>
                        </q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
        </q-btn>
        <q-btn flat round dense size='sm' :icon='sp.minimized ? "mdi-chevron-up" : "mdi-chevron-down"' color='grey-5' @click='toggleMinimized'>
            <q-tooltip>{{ sp.minimized ? t('sp.showPlayer') : (sp.mode == 'youtube' ? t('sp.hidePauses') : t('sp.hide')) }}</q-tooltip>
        </q-btn>
        <q-btn flat round dense size='sm' icon='mdi-close' color='grey-5' @click='closeStream'><q-tooltip>{{ t('stream.stopClose') }}</q-tooltip></q-btn>
    </div>

    <div v-show='!sp.minimized'>
        <!-- Error -->
        <div v-if='sp.error' class='stream-dock-error q-pa-sm q-mx-xs q-mb-xs text-caption'>
            <q-icon name='mdi-alert-circle' class='q-mr-xs'></q-icon>{{sp.error}}
            <div class='row q-gutter-xs q-mt-xs'>
                <q-btn v-if='sp.error.includes("new permission")' dense flat size='sm' color='primary' :label='t("stream.reconnectSpotify")' @click='login("spotify")'></q-btn>
                <q-btn v-if='sp.mode == "app"' dense flat size='sm' color='primary' :label='t("stream.useEmbedded")' @click='setSpotifyPlayback("embed")'></q-btn>
                <q-btn v-if='sp.mode == "app"' dense flat size='sm' color='grey-4' icon='mdi-refresh' :label='t("stream.tryAgain")' @click='playStream(sp.track!)'></q-btn>
                <q-btn v-if='sp.mode == "tidal"' dense flat size='sm' color='primary' :label='t("stream.useEmbedded")' @click='setTidalPlayback("embed")'></q-btn>
                <q-btn v-if='sp.mode == "tidal"' dense flat size='sm' color='grey-4' icon='mdi-refresh' :label='t("stream.tryAgain")' @click='playStream(sp.track!)'></q-btn>
                <q-btn v-if='sp.mode == "tidal"' dense flat size='sm' color='grey-4' icon='mdi-open-in-new' :label='t("stream.openIn", { name: "TIDAL" })' @click='$1t.url(sp.track!.url)'></q-btn>
                <q-btn v-if='sp.mode == "youtube"' dense flat size='sm' color='primary' icon='mdi-open-in-new' :label='t("stream.openIn", { name: "YouTube" })' @click='$1t.url(sp.track!.url)'></q-btn>
                <q-btn v-if='sp.mode == "soundcloud"' dense flat size='sm' color='primary' icon='mdi-open-in-new' :label='t("stream.openIn", { name: "SoundCloud" })' @click='$1t.url(sp.track!.url)'></q-btn>
                <q-btn v-if='sp.mode == "audio"' dense flat size='sm' color='grey-4' icon='mdi-refresh' :label='t("stream.tryAgain")' @click='playStream(sp.track!)'></q-btn>
                <q-btn v-if='sp.mode == "audio"' dense flat size='sm' color='primary' icon='mdi-open-in-new' :label='t("stream.openIn", { name: info.name })' @click='$1t.url(sp.track!.url)'></q-btn>
            </div>
        </div>

        <!-- YouTube: video without its own controls (the big play button covers the small player) -->
        <div v-if='sp.mode == "youtube"' class='stream-dock-video'><div ref='ytHost' class='full-height'></div></div>
        <div v-if='sp.mode == "youtube" && !sp.error' class='q-px-sm q-pb-xs'>
            <div class='row items-center no-wrap'>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.position) || '0:00'}}</span>
                <q-slider
                    :model-value='sp.position' :min='0' :max='Math.max(sp.duration, 1)' dense class='q-mx-sm col'
                    :disable='!sp.duration' @update:model-value='ytDrag' @change='ytSeek' color='primary'
                ></q-slider>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.duration)}}</span>
            </div>
            <div class='row items-center no-wrap'>
                <div class='col'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' icon='mdi-open-in-new' label='YouTube' @click='ytOpen'>
                        <q-tooltip>{{ t('stream.openYoutubeAt') }}</q-tooltip>
                    </q-btn>
                </div>
                <q-btn flat round dense icon='mdi-rewind-10' color='grey-4' @click='ytSeek(sp.position - 10000)'></q-btn>
                <q-btn round dense unelevated :icon='sp.playing ? "mdi-pause" : "mdi-play"' color='primary' text-color='black' class='q-mx-xs' @click='ytToggle'></q-btn>
                <q-btn flat round dense icon='mdi-fast-forward-10' color='grey-4' @click='ytSeek(sp.position + 10000)'></q-btn>
                <div class='col row justify-end items-center no-wrap'>
                    <q-icon name='mdi-volume-medium' color='grey-6' size='xs'></q-icon>
                    <q-slider v-if='sp.volume != null' :model-value='sp.volume' :min='0' :max='100' dense style='width: 56px;' class='q-ml-xs' @update:model-value='ytVolume' color='grey-5'></q-slider>
                </div>
            </div>
        </div>

        <!-- SoundCloud: official widget as a thin bar (credits SoundCloud, links to the track), controls in the dock -->
        <div v-if='sp.mode == "soundcloud"' class='stream-dock-soundcloud'>
            <iframe :key='sp.embedKey' ref='scFrame' :src='scSrc' allow='autoplay' frameborder='0' scrolling='no'></iframe>
        </div>
        <div v-if='sp.mode == "soundcloud" && !sp.error' class='q-px-sm q-pb-xs'>
            <div class='row items-center no-wrap'>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.position) || '0:00'}}</span>
                <q-slider
                    :model-value='sp.position' :min='0' :max='Math.max(sp.duration, 1)' dense class='q-mx-sm col'
                    :disable='!sp.duration' @update:model-value='scDrag' @change='scSeek' color='primary'
                ></q-slider>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.duration)}}</span>
            </div>
            <div class='row items-center no-wrap'>
                <div class='col'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' icon='mdi-open-in-new' label='SoundCloud' @click='$1t.url(sp.track!.url)'>
                        <q-tooltip>{{ t('stream.openIn', { name: 'SoundCloud' }) }}</q-tooltip>
                    </q-btn>
                </div>
                <q-btn flat round dense icon='mdi-rewind-10' color='grey-4' @click='scSeek(sp.position - 10000)'></q-btn>
                <q-btn round dense unelevated :icon='sp.playing ? "mdi-pause" : "mdi-play"' color='primary' text-color='black' class='q-mx-xs' @click='scToggle'></q-btn>
                <q-btn flat round dense icon='mdi-fast-forward-10' color='grey-4' @click='scSeek(sp.position + 10000)'></q-btn>
                <div class='col row justify-end items-center no-wrap'>
                    <q-icon name='mdi-volume-medium' color='grey-6' size='xs'></q-icon>
                    <q-slider v-if='sp.volume != null' :model-value='sp.volume' :min='0' :max='100' dense style='width: 56px;' class='q-ml-xs' @update:model-value='scVolume' color='grey-5'></q-slider>
                </div>
            </div>
        </div>

        <!-- Spotify widget -->
        <div v-if='sp.mode == "embed" && sp.track.platform == "spotify"' ref='spotifyHost' class='stream-dock-spotify'></div>

        <!-- TIDAL native audio stream -->
        <div v-if='sp.mode == "tidal" && !sp.error' class='q-px-sm q-pb-xs'>
            <div class='row items-center no-wrap'>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.position) || '0:00'}}</span>
                <q-slider
                    :model-value='sp.position' :min='0' :max='Math.max(sp.duration, 1)' dense class='q-mx-sm col'
                    :disable='!sp.tidalStreamUrl && !sp.duration' @update:model-value='tidalDrag' @change='tidalSeek' color='primary'
                ></q-slider>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.duration)}}</span>
            </div>
            <div class='row items-center no-wrap'>
                <div class='col row items-center no-wrap' style='min-width: 0;'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' :label='sp.tidalAudioQuality ?? $1t.settings.value.streamTidalQuality'>
                        <q-tooltip>{{ t('sp.tidalQuality') }}</q-tooltip>
                        <q-menu anchor='top left' self='bottom left' :offset='[0, 4]'>
                            <q-list dense style='min-width: 170px;'>
                                <q-item clickable v-close-popup :active='$1t.settings.value.streamTidalQuality == "LOSSLESS"' active-class='text-primary' @click='setTidalQuality("LOSSLESS")'>
                                    <q-item-section>
                                        <q-item-label>LOSSLESS</q-item-label>
                                        <q-item-label caption>{{ t('sp.flacSupported') }}</q-item-label>
                                    </q-item-section>
                                </q-item>
                                <q-item clickable v-close-popup :active='$1t.settings.value.streamTidalQuality == "HIGH"' active-class='text-primary' @click='setTidalQuality("HIGH")'>
                                    <q-item-section>
                                        <q-item-label>HIGH</q-item-label>
                                        <q-item-label caption>320 kbps AAC</q-item-label>
                                    </q-item-section>
                                </q-item>
                            </q-list>
                        </q-menu>
                    </q-btn>
                    <q-btn flat round dense size='xs' color='grey-5' icon='mdi-open-in-new' @click='$1t.url(sp.track!.url)'>
                        <q-tooltip>{{ t('stream.openIn', { name: 'TIDAL' }) }}</q-tooltip>
                    </q-btn>
                </div>
                <q-btn flat round dense icon='mdi-rewind-10' color='grey-4' :disable='!sp.tidalStreamUrl' @click='tidalSeek(sp.position - 10000)'></q-btn>
                <q-btn round dense unelevated :loading='sp.busy' :icon='sp.playing ? "mdi-pause" : "mdi-play"' color='primary' text-color='black' class='q-mx-xs' @click='tidalToggle'></q-btn>
                <q-btn flat round dense icon='mdi-fast-forward-10' color='grey-4' :disable='!sp.tidalStreamUrl' @click='tidalSeek(sp.position + 10000)'></q-btn>
                <div class='col row justify-end items-center no-wrap'>
                    <q-icon name='mdi-volume-medium' color='grey-6' size='xs'></q-icon>
                    <q-slider v-if='sp.volume != null' :model-value='sp.volume' :min='0' :max='100' dense style='width: 56px;' class='q-ml-xs' @update:model-value='tidalVolume' color='grey-5'></q-slider>
                </div>
            </div>
        </div>

        <!-- Direct HTML5 audio stream (Beatport preview / Bandcamp stream) -->
        <div v-if='sp.mode == "audio" && !sp.error' class='q-px-sm q-pb-xs'>
            <div class='row items-center no-wrap'>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.position) || '0:00'}}</span>
                <q-slider
                    :model-value='sp.position' :min='0' :max='Math.max(sp.duration, 1)' dense class='q-mx-sm col'
                    :disable='!sp.tidalStreamUrl && !sp.duration' @update:model-value='tidalDrag' @change='tidalSeek' color='primary'
                ></q-slider>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.duration)}}</span>
            </div>
            <div class='row items-center no-wrap'>
                <div class='col'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' icon='mdi-open-in-new' :label='info.name' @click='$1t.url(sp.track!.url)'>
                        <q-tooltip>{{ t('stream.openIn', { name: info.name }) }}</q-tooltip>
                    </q-btn>
                </div>
                <q-btn flat round dense icon='mdi-rewind-10' color='grey-4' :disable='!sp.tidalStreamUrl' @click='tidalSeek(sp.position - 10000)'></q-btn>
                <q-btn round dense unelevated :loading='sp.busy' :icon='sp.playing ? "mdi-pause" : "mdi-play"' color='primary' text-color='black' class='q-mx-xs' @click='tidalToggle'></q-btn>
                <q-btn flat round dense icon='mdi-fast-forward-10' color='grey-4' :disable='!sp.tidalStreamUrl' @click='tidalSeek(sp.position + 10000)'></q-btn>
                <div class='col row justify-end items-center no-wrap'>
                    <q-icon name='mdi-volume-medium' color='grey-6' size='xs'></q-icon>
                    <q-slider v-if='sp.volume != null' :model-value='sp.volume' :min='0' :max='100' dense style='width: 56px;' class='q-ml-xs' @update:model-value='tidalVolume' color='grey-5'></q-slider>
                </div>
            </div>
        </div>

        <!-- TIDAL embedded widget fallback -->
        <div v-if='sp.mode == "tidal-embed"' class='stream-dock-tidal' :style='`height: ${TIDAL_CROP.h * tidalScale}px`'>
            <div class='stream-dock-tidal-loading row flex-center text-caption text-grey-6'>
                <q-spinner size='14px' class='q-mr-xs'></q-spinner>{{ t('sp.loadingTidal') }}
            </div>
            <iframe
                :key='sp.embedKey' ref='tidalFrame' @load='startTidal'
                :src='`https://embed.tidal.com/tracks/${sp.track.id}?disableAnalytics=true`'
                allow='encrypted-media; autoplay; clipboard-write' frameborder='0'
                :style='tidalFrameStyle'
            ></iframe>
        </div>

        <!-- Spotify app (Connect) -->
        <div v-if='sp.mode == "app"' class='q-px-sm q-pb-xs'>
            <div class='row items-center no-wrap'>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.position) || '0:00'}}</span>
                <q-slider
                    :model-value='sp.position' :min='0' :max='Math.max(sp.duration, 1)' dense class='q-mx-sm col'
                    :disable='!sp.appTrack' @change='appSeek' color='primary'
                ></q-slider>
                <span class='text-caption monospace text-grey-6'>{{formatDuration(sp.duration)}}</span>
            </div>
            <div class='row items-center no-wrap'>
                <div class='col ellipsis' style='min-width: 0;'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' class='stream-dock-device' :icon='deviceIcon(sp.devices.find(d => d.id == sp.deviceId)?.kind)'>
                        <span class='ellipsis q-ml-xs'>{{sp.device ?? (sp.busy ? t('sp.connecting') : t('sp.pickDevice'))}}</span>
                        <q-menu @before-show='loadDevices' anchor='top left' self='bottom left' :offset='[0, 4]'>
                            <q-list dense style='min-width: 240px;'>
                                <q-item-label header class='row items-center no-wrap'>
                                    <span class='col'>{{ t('sp.playOn') }}</span>
                                    <q-spinner v-if='sp.devicesLoading' size='14px' color='grey-6'></q-spinner>
                                    <q-btn v-else flat round dense size='xs' icon='mdi-refresh' @click.stop='loadDevices'></q-btn>
                                </q-item-label>
                                <q-item
                                    v-for='d in sp.devices' :key='d.id' clickable v-close-popup
                                    :active='d.id == sp.deviceId' active-class='text-primary' @click='selectDevice(d.id)'
                                >
                                    <q-item-section side><q-icon :name='deviceIcon(d.kind)' size='xs'></q-icon></q-item-section>
                                    <q-item-section>
                                        <q-item-label>{{d.name}}</q-item-label>
                                        <q-item-label caption>{{d.kind}}{{d.id == $1t.settings.value.streamSpotifyDevice ? t('sp.default') : ''}}</q-item-label>
                                    </q-item-section>
                                    <q-item-section v-if='d.id == sp.deviceId' side><q-icon name='mdi-volume-high' size='xs' color='primary'></q-icon></q-item-section>
                                </q-item>
                                <q-item v-if='!sp.devicesLoading && sp.devices.length == 0'>
                                    <q-item-section class='text-caption text-grey-6'>{{ t('sp.noDevices') }}</q-item-section>
                                </q-item>
                            </q-list>
                        </q-menu>
                    </q-btn>
                </div>
                <q-btn flat round dense icon='mdi-skip-previous' color='grey-4' @click='appCommand("previous")'></q-btn>
                <q-btn round dense unelevated :loading='sp.busy && !sp.appTrack' :icon='sp.playing ? "mdi-pause" : "mdi-play"' color='primary' text-color='black' class='q-mx-xs' @click='appToggle'></q-btn>
                <q-btn flat round dense icon='mdi-skip-next' color='grey-4' @click='appCommand("next")'></q-btn>
                <div class='col row justify-end items-center no-wrap'>
                    <q-icon name='mdi-volume-medium' color='grey-6' size='xs'></q-icon>
                    <q-slider v-if='sp.volume != null' :model-value='sp.volume' :min='0' :max='100' dense style='width: 56px;' class='q-ml-xs' @change='appVolume' color='grey-5'></q-slider>
                </div>
            </div>
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { PLATFORMS, login, openTrack, formatDuration } from '../scripts/stream';
import {
    streamPlayer as sp, playStream, closeStream, claimAudio, setSpotifyPlayback, setTidalPlayback, setTidalQuality, requestTidalStream,
    appToggle, appCommand, loadDevices, selectDevice, appSeek, appVolume, registerStreamPlayer
} from '../scripts/streamplayer';

declare global {
    interface Window { YT?: any; onYouTubeIframeAPIReady?: () => void; onSpotifyIframeApiReady?: (api: any) => void; spotifyIframeApi?: any; SC?: any; }
}

const $1t = get1t();
const { t } = useI18n();
const route = useRoute();
const onStream = computed(() => route.path.startsWith('/stream'));
const info = computed(() => PLATFORMS.find(x => x.id == sp.value.track?.platform)!);
/// Spotify app may play something else than what was started
const shown = computed(() => (sp.value.mode == 'app' ? sp.value.appTrack : undefined) ?? sp.value.track!);

const dock = ref<HTMLElement>();
const ytHost = ref<HTMLElement>();
const spotifyHost = ref<HTMLElement>();
const tidalFrame = ref<HTMLIFrameElement>();
const scFrame = ref<HTMLIFrameElement>();
const footerHeight = ref(0);
/// Visible Quick Tag drawers, the floating player sits next to them
const drawerLeft = ref(0);
const drawerRight = ref(0);
const dragX = ref<number | undefined>(undefined);
let dragged = false;

const floatStyle = computed(() => {
    const side = $1t.settings.value.streamDockSide == 'left'
        ? `left: ${drawerLeft.value + 16}px;`
        : `right: ${drawerRight.value + 16}px;`;
    const drag = dragX.value != undefined ? `transform: translateX(${dragX.value}px); transition: none; cursor: grabbing;` : '';
    return `bottom: ${footerHeight.value + 12}px; ${side} ${drag}`;
});

function dragStart(e: PointerEvent) {
    dragged = false;
    if (onStream.value || e.button != 0 || (e.target as HTMLElement).closest('.q-btn')) return;
    const startX = e.clientX;
    const move = (e: PointerEvent) => {
        const dx = e.clientX - startX;
        if (!dragged && Math.abs(dx) < 5) return;
        dragged = true;
        dragX.value = dx;
    };
    const up = (e: PointerEvent) => {
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', up);
        window.removeEventListener('pointercancel', up);
        dragX.value = undefined;
        if (!dragged) return;
        // Snap to the side the player was dropped on
        const rect = dock.value!.getBoundingClientRect();
        const side = rect.left + rect.width / 2 + (e.clientX - startX) < window.innerWidth / 2 ? 'left' : 'right';
        if (side != $1t.settings.value.streamDockSide) {
            $1t.settings.value.streamDockSide = side;
            $1t.saveSettings(false);
        }
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', up);
}

let yt: any;
let spotify: any;
let sc: any;
const tidalAudio = new Audio();
tidalAudio.preload = 'auto';
let tidalDragging = false;

// Load external player APIs once
let ytApi: Promise<any> | undefined;
let spotifyApi: Promise<any> | undefined;
let scApi: Promise<any> | undefined;

function loadScript(src: string) {
    const script = document.createElement('script');
    script.src = src;
    script.async = true;
    document.head.appendChild(script);
}

function loadYouTube(): Promise<any> {
    ytApi ??= new Promise((res) => {
        if (window.YT?.loaded) return res(window.YT);
        window.onYouTubeIframeAPIReady = () => res(window.YT);
        loadScript('https://www.youtube.com/iframe_api');
    });
    return ytApi;
}

function loadSpotify(): Promise<any> {
    spotifyApi ??= new Promise((res) => {
        if (window.spotifyIframeApi) return res(window.spotifyIframeApi);
        window.onSpotifyIframeApiReady = (api) => { window.spotifyIframeApi = api; res(api); };
        loadScript('https://open.spotify.com/embed/iframe-api/v1');
    });
    return spotifyApi;
}

/// SoundCloud Widget API (https://developers.soundcloud.com/docs/api/html5-widget)
function loadSoundCloud(): Promise<any> {
    scApi ??= new Promise((res) => {
        if (window.SC?.Widget) return res(window.SC);
        const script = document.createElement('script');
        script.src = 'https://w.soundcloud.com/player/api.js';
        script.async = true;
        script.onload = () => res(window.SC);
        document.head.appendChild(script);
    });
    return scApi;
}

/// Thin widget without artwork / comments / related tracks, playing on open
const scSrc = computed(() => {
    const track = sp.value.track;
    if (!track) return '';
    const url = /^\d+$/.test(track.id) ? `https://api.soundcloud.com/tracks/${track.id}` : track.url;
    const params = new URLSearchParams({
        url, auto_play: 'true', visual: 'false', show_artwork: 'false', show_comments: 'false', show_user: 'true',
        show_reposts: 'false', show_teaser: 'false', hide_related: 'true', buying: 'false', sharing: 'false', download: 'false',
    });
    return `https://w.soundcloud.com/player/?${params}`;
});

/// Fresh element for the API to replace with its iframe
function mountPoint(host: HTMLElement) {
    host.innerHTML = '';
    const el = document.createElement('div');
    host.appendChild(el);
    return el;
}

function destroyEmbeds() {
    try { yt?.destroy(); } catch (_) {}
    try { spotify?.destroy(); } catch (_) {}
    yt = undefined;
    spotify = undefined;
    sc = undefined;
    tidalAudio.pause();
    if (tidalAudio.getAttribute('src')) {
        tidalAudio.removeAttribute('src');
        tidalAudio.load();
    }
}

async function setupEmbed() {
    destroyEmbeds();
    const track = sp.value.track;
    if (!track) return;
    const key = sp.value.embedKey;
    await nextTick();

    if (sp.value.mode == 'youtube' && ytHost.value) {
        const YT = await loadYouTube();
        if (key != sp.value.embedKey || !ytHost.value) return;
        yt = new YT.Player(mountPoint(ytHost.value), {
            videoId: track.id,
            width: '100%',
            height: '100%',
            // Controls are in the dock, YouTube's are too big for the small player
            playerVars: { autoplay: 1, playsinline: 1, rel: 0, controls: 0, disablekb: 1, fs: 0, iv_load_policy: 3, origin: window.location.origin },
            events: {
                onReady: () => {
                    sp.value.volume = yt?.getVolume?.();
                },
                onStateChange: (e: any) => {
                    sp.value.playing = e.data == 1;
                    if (e.data == 1) claimAudio();
                },
                onError: (e: any) => {
                    sp.value.error = [101, 150].includes(e.data)
                        ? `The owner of this video doesn't allow playing it outside YouTube (${e.data}), try another version`
                        : `YouTube player error ${e.data}`;
                },
            },
        });
    }

    if (sp.value.mode == 'soundcloud' && scFrame.value) {
        const SC = await loadSoundCloud();
        if (key != sp.value.embedKey || !scFrame.value) return;
        sc = SC.Widget(scFrame.value);
        const events = SC.Widget.Events;
        const update = () => {
            sc?.getDuration((d: number) => sp.value.duration = d ?? 0);
            sc?.getVolume((v: number) => sp.value.volume = Math.round(v ?? 0));
        };
        sc.bind(events.READY, update);
        sc.bind(events.PLAY, () => {
            if (!sp.value.playing) claimAudio();
            sp.value.playing = true;
            update();
        });
        sc.bind(events.PAUSE, () => sp.value.playing = false);
        sc.bind(events.FINISH, () => sp.value.playing = false);
        sc.bind(events.PLAY_PROGRESS, (e: any) => {
            if (!scDragging) sp.value.position = Math.round(e.currentPosition ?? 0);
        });
        sc.bind(events.ERROR, () => {
            sp.value.error = "SoundCloud can't play this track here (private, removed or not available in your country)";
        });
    }

    if (sp.value.mode == 'embed' && track.platform == 'spotify' && spotifyHost.value) {
        const api = await loadSpotify();
        if (key != sp.value.embedKey || !spotifyHost.value) return;
        api.createController(mountPoint(spotifyHost.value), { uri: `spotify:track:${track.id}`, width: '100%', height: 80 }, (controller: any) => {
            if (key != sp.value.embedKey) { controller.destroy(); return; }
            spotify = controller;
            controller.addListener('ready', () => controller.play());
            controller.addListener('playback_update', (e: any) => {
                const playing = !e.data.isPaused && !e.data.isBuffering;
                if (playing && !sp.value.playing) claimAudio();
                sp.value.playing = playing;
            });
        });
    }
}

/// Local player started
function pause() {
    const s = sp.value;
    if (s.mode == 'youtube') yt?.pauseVideo?.();
    if (s.mode == 'soundcloud') sc?.pause?.();
    if (s.mode == 'embed' && s.track?.platform == 'spotify') spotify?.pause?.();
    if (s.mode == 'tidal' || s.mode == 'audio') tidalAudio.pause();
    if (s.mode == 'tidal-embed') {
        stopTidalStart();
        tidalCommand('pause');
    }
    s.playing = false;
}

/// Native TIDAL audio controls
function tidalToggle() {
    if (!sp.value.track) return;
    if (sp.value.playing) {
        tidalAudio.pause();
    } else if (tidalAudio.getAttribute('src')) {
        claimAudio();
        tidalAudio.play().catch((e) => {
            sp.value.error = `Unable to play TIDAL audio: ${e?.message ?? e}`;
            sp.value.playing = false;
        });
    } else {
        playStream(sp.value.track);
    }
}

function tidalDrag(ms: number | null) {
    tidalDragging = true;
    sp.value.position = ms ?? 0;
}

function tidalSeek(ms: number) {
    tidalDragging = false;
    const position = Math.min(Math.max(ms, 0), sp.value.duration || ms);
    sp.value.position = position;
    if (isFinite(tidalAudio.duration) && tidalAudio.duration > 0) {
        tidalAudio.currentTime = position / 1000;
    }
}

function tidalVolume(volume: number | null) {
    const v = volume ?? 0;
    sp.value.volume = v;
    tidalAudio.volume = Math.min(Math.max(v / 100, 0), 1);
}

/// YouTube controls in the dock
function ytToggle() {
    if (!yt) return;
    if (sp.value.playing) {
        yt.pauseVideo();
    } else {
        claimAudio();
        yt.playVideo();
    }
}

/// While dragging the time slider, polling doesn't move it
let ytDragging = false;
function ytDrag(ms: number | null) {
    ytDragging = true;
    sp.value.position = ms ?? 0;
}

function ytSeek(ms: number) {
    ytDragging = false;
    const position = Math.min(Math.max(ms, 0), sp.value.duration || ms);
    sp.value.position = position;
    yt?.seekTo?.(position / 1000, true);
}

function ytVolume(volume: number | null) {
    sp.value.volume = volume ?? 0;
    yt?.setVolume?.(sp.value.volume);
}

function ytOpen() {
    yt?.pauseVideo?.();
    $1t.url(`${sp.value.track!.url}&t=${Math.floor(sp.value.position / 1000)}s`);
}

/// SoundCloud controls in the dock
function scToggle() {
    if (!sc) return;
    if (!sp.value.playing) claimAudio();
    sc.toggle();
}

/// While dragging the time slider, progress events don't move it
let scDragging = false;
function scDrag(ms: number | null) {
    scDragging = true;
    sp.value.position = ms ?? 0;
}

function scSeek(ms: number) {
    scDragging = false;
    const position = Math.min(Math.max(ms, 0), sp.value.duration || ms);
    sp.value.position = position;
    sc?.seekTo?.(position);
}

function scVolume(volume: number | null) {
    sp.value.volume = volume ?? 0;
    sc?.setVolume?.(sp.value.volume);
}

/// Player has no time events
let ytTimer: ReturnType<typeof setInterval> | undefined;
function pollYouTube() {
    if (sp.value.mode != 'youtube' || !yt?.getCurrentTime || ytDragging) return;
    sp.value.position = Math.round(yt.getCurrentTime() * 1000);
    sp.value.duration = Math.round((yt.getDuration?.() ?? 0) * 1000);
}

/// TIDAL widget listens for {commandName: play / pause} and posts activatePlayerId when it starts playing
function tidalCommand(commandName: 'play' | 'pause') {
    tidalFrame.value?.contentWindow?.postMessage(JSON.stringify({ commandName }), '*');
}

/// Widget takes a moment to accept commands after loading, retry until it plays.
/// If autoplay is blocked, its play button still works.
let tidalStart: ReturnType<typeof setInterval> | undefined;
function startTidal() {
    stopTidalStart();
    if (sp.value.mode != 'tidal-embed' || !sp.value.busy) return;
    const started = Date.now();
    tidalStart = setInterval(() => {
        if (Date.now() - started > 8000) {
            stopTidalStart();
            sp.value.busy = false;
            return;
        }
        tidalCommand('play');
    }, 300);
}

function stopTidalStart() {
    if (tidalStart) clearInterval(tidalStart);
    tidalStart = undefined;
}

/// Widget laid out at 420 x 120 (long timeline), cropped to the timeline and play button, scaled to the dock
const TIDAL_FRAME = { w: 420, h: 120 };
const TIDAL_CROP = { x: 112, y: 64, w: 300, h: 48 };
const tidalScale = computed(() => ((onStream.value ? 270 : 340) - 2) / TIDAL_CROP.w);
const tidalFrameStyle = computed(() => {
    const s = tidalScale.value;
    return `width: ${TIDAL_FRAME.w - (tidalNudge.value ? 1 : 0)}px; height: ${TIDAL_FRAME.h}px; `
        + `transform: translate(${-TIDAL_CROP.x * s}px, ${-TIDAL_CROP.y * s}px) scale(${s});`;
});

/// Continue the paused track (from the list's play button)
function resume() {
    const s = sp.value;
    if (s.mode == 'youtube') yt?.playVideo?.();
    if (s.mode == 'soundcloud') sc?.play?.();
    if (s.mode == 'embed' && s.track?.platform == 'spotify') spotify?.resume?.();
    if (s.mode == 'tidal' || s.mode == 'audio') {
        tidalToggle();
    }
    if (s.mode == 'tidal-embed') {
        s.busy = true;
        startTidal();
    }
}

function onMessage(e: MessageEvent) {
    if (e.source !== tidalFrame.value?.contentWindow || typeof e.data != 'string' || !e.data.includes('activatePlayerId')) return;
    stopTidalStart();
    sp.value.busy = false;
    if (!sp.value.playing) claimAudio();
    sp.value.playing = true;
}

/// TIDAL widget stays blank until its frame is resized after it renders
const tidalNudge = ref(false);
let nudgeTimers: ReturnType<typeof setTimeout>[] = [];
function nudgeTidal() {
    nudgeTimers.forEach(clearTimeout);
    nudgeTimers = [800, 1600, 3000, 5000, 8000, 12000, 18000, 25000].flatMap(delay => [
        setTimeout(() => tidalNudge.value = true, delay),
        setTimeout(() => tidalNudge.value = false, delay + 100),
    ]);
}
watch(() => [sp.value.track?.id, sp.value.embedKey, sp.value.minimized, onStream.value], () => {
    if (sp.value.mode == 'tidal-embed') nudgeTidal();
});

function toggleMinimized() {
    sp.value.minimized = !sp.value.minimized;
    // Video must stay visible while playing
    if (sp.value.minimized && sp.value.mode == 'youtube') yt?.pauseVideo?.();
}

function deviceIcon(kind?: string) {
    switch (kind?.toLowerCase()) {
        case 'computer': return 'mdi-laptop';
        case 'smartphone': return 'mdi-cellphone';
        case 'tablet': return 'mdi-tablet';
        case 'tv': return 'mdi-television';
        case 'avr': case 'stb': case 'speaker': return 'mdi-speaker';
        case 'castaudio': case 'castvideo': return 'mdi-cast';
        default: return 'mdi-speaker-wireless';
    }
}

function open() {
    if (dragged) return;
    if (shown.value) openTrack(shown.value);
}

/// Clicking into an embed (TIDAL has no events): window loses focus to the iframe
function onBlur() {
    setTimeout(() => {
        const active = document.activeElement;
        if (active?.tagName == 'IFRAME' && dock.value?.contains(active)) claimAudio();
    }, 0);
}

watch(() => [sp.value.track?.id, sp.value.mode, sp.value.embedKey], () => setupEmbed(), { flush: 'post' });
watch(() => sp.value.tidalStreamUrl, (url) => {
    if (!url || (sp.value.mode != 'tidal' && sp.value.mode != 'audio')) return;
    tidalDragging = false;
    tidalAudio.src = url;
    tidalAudio.volume = Math.min(Math.max((sp.value.volume ?? 80) / 100, 0), 1);
    claimAudio();
    tidalAudio.play().catch((e) => {
        sp.value.busy = false;
        sp.value.playing = false;
        if (e?.name !== 'NotAllowedError') {
            sp.value.error = `Unable to play TIDAL audio: ${e?.message ?? e}`;
        }
    });
});

// Keep the floating dock above the footer (Quick Tag player) and give the Stream sidebar room
let resize: ResizeObserver | undefined;
let footerTimer: ReturnType<typeof setInterval> | undefined;
watch(dock, (el) => {
    resize?.disconnect();
    if (!el) { sp.value.dockHeight = 0; return; }
    resize = new ResizeObserver(() => sp.value.dockHeight = el.offsetHeight);
    resize.observe(el);
});

function onTidalLoadedMetadata() {
    if (sp.value.mode != 'tidal' && sp.value.mode != 'audio') return;
    if (isFinite(tidalAudio.duration) && tidalAudio.duration > 0) {
        sp.value.duration = Math.round(tidalAudio.duration * 1000);
    }
}
function onTidalTimeUpdate() {
    if ((sp.value.mode != 'tidal' && sp.value.mode != 'audio') || tidalDragging) return;
    sp.value.position = Math.round(tidalAudio.currentTime * 1000);
}
function onTidalPlaying() {
    if (sp.value.mode != 'tidal' && sp.value.mode != 'audio') return;
    sp.value.busy = false;
    sp.value.playing = true;
    claimAudio();
}
function onTidalPause() {
    if (sp.value.mode != 'tidal' && sp.value.mode != 'audio') return;
    sp.value.playing = false;
}
function onTidalWaiting() {
    if (sp.value.mode != 'tidal' && sp.value.mode != 'audio') return;
    sp.value.busy = true;
}
function onTidalCanPlay() {
    if (sp.value.mode != 'tidal' && sp.value.mode != 'audio') return;
    sp.value.busy = false;
}
function onTidalEnded() {
    if (sp.value.mode != 'tidal' && sp.value.mode != 'audio') return;
    sp.value.playing = false;
    sp.value.position = 0;
}
function onTidalError() {
    if ((sp.value.mode != 'tidal' && sp.value.mode != 'audio') || !tidalAudio.getAttribute('src')) return;
    if (sp.value.mode == 'tidal' && sp.value.tidalAudioQuality == 'LOSSLESS' && !sp.value.tidalFallbackTried && sp.value.track) {
        sp.value.tidalFallbackTried = true;
        requestTidalStream(sp.value.track.id, 'HIGH');
        return;
    }
    sp.value.busy = false;
    sp.value.playing = false;
    sp.value.error = 'Failed to play audio stream';
}

onMounted(() => {
    registerStreamPlayer(pause, resume);
    ytTimer = setInterval(pollYouTube, 500);
    window.addEventListener('blur', onBlur);
    window.addEventListener('message', onMessage);
    tidalAudio.addEventListener('loadedmetadata', onTidalLoadedMetadata);
    tidalAudio.addEventListener('timeupdate', onTidalTimeUpdate);
    tidalAudio.addEventListener('playing', onTidalPlaying);
    tidalAudio.addEventListener('pause', onTidalPause);
    tidalAudio.addEventListener('waiting', onTidalWaiting);
    tidalAudio.addEventListener('canplay', onTidalCanPlay);
    tidalAudio.addEventListener('ended', onTidalEnded);
    tidalAudio.addEventListener('error', onTidalError);
    footerTimer = setInterval(() => {
        footerHeight.value = (document.querySelector('.q-footer') as HTMLElement | null)?.offsetHeight ?? 0;
        // Closed drawers are moved off screen
        const left = document.querySelector('.q-drawer--left')?.getBoundingClientRect();
        const right = document.querySelector('.q-drawer--right')?.getBoundingClientRect();
        drawerLeft.value = left && left.right > 1 ? left.right : 0;
        drawerRight.value = right && right.left < window.innerWidth - 1 ? window.innerWidth - right.left : 0;
    }, 500);
});

onBeforeUnmount(() => {
    window.removeEventListener('blur', onBlur);
    window.removeEventListener('message', onMessage);
    tidalAudio.removeEventListener('loadedmetadata', onTidalLoadedMetadata);
    tidalAudio.removeEventListener('timeupdate', onTidalTimeUpdate);
    tidalAudio.removeEventListener('playing', onTidalPlaying);
    tidalAudio.removeEventListener('pause', onTidalPause);
    tidalAudio.removeEventListener('waiting', onTidalWaiting);
    tidalAudio.removeEventListener('canplay', onTidalCanPlay);
    tidalAudio.removeEventListener('ended', onTidalEnded);
    tidalAudio.removeEventListener('error', onTidalError);
    stopTidalStart();
    if (ytTimer) clearInterval(ytTimer);
    if (footerTimer) clearInterval(footerTimer);
    resize?.disconnect();
    destroyEmbeds();
});
</script>

<style lang='scss'>
.stream-dock {
    position: fixed;
    z-index: 2100;
    border-radius: var(--radius-md);
    border: 1px solid #ffffff18;
    box-shadow: 0 6px 24px #000a;
    overflow: hidden;
}

/// Under the Stream sidebar
.stream-dock-side {
    left: 16px;
    bottom: 8px;
    width: 270px;
}

.stream-dock-float {
    transition: left 0.2s, right 0.2s;
    width: 340px;
}

.stream-dock-grab {
    cursor: grab;
    touch-action: none;
    user-select: none;
}

.stream-dock-art {
    width: 36px;
    height: 36px;
    border-radius: var(--radius-sm);
    object-fit: cover;
}

.stream-dock-video {
    aspect-ratio: 16 / 9;
    background: #000;
    iframe { display: block; }
}

.stream-dock-soundcloud {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
    pointer-events: none;
    overflow: hidden;
    iframe { display: block; width: 1px; height: 1px; }
}

.stream-dock-spotify {
    height: 80px;
    iframe { display: block; border-radius: 0 !important; }
}

.stream-dock-tidal {
    position: relative;
    overflow: hidden;
    margin-bottom: 4px;
    iframe {
        position: absolute;
        left: 0;
        top: 0;
        display: block;
        transform-origin: 0 0;
        // White widget to the dark theme
        filter: invert(1) hue-rotate(180deg);
    }
}

.stream-dock-tidal-loading {
    position: absolute;
    inset: 0;
}

.stream-dock-device {
    max-width: 100%;
    .q-btn__content { flex-wrap: nowrap; }
}

.stream-dock-error {
    background: #5c1a1a;
    color: #fff;
    border-radius: var(--radius-sm);
}
</style>
