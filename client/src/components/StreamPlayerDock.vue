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
        <StreamTransport
            v-if='sp.mode == "youtube" && !sp.error'
            :position='sp.position' :duration='sp.duration' :playing='sp.playing' :volume='sp.volume' :slider-disabled='!sp.duration'
            @drag='ytDrag' @seek='ytSeek' @toggle='ytToggle' @back='ytSeek(sp.position - 10000)' @forward='ytSeek(sp.position + 10000)' @volume='ytVolume'
        >
            <template #left>
                <div class='col'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' icon='mdi-open-in-new' label='YouTube' @click='ytOpen'>
                        <q-tooltip>{{ t('stream.openYoutubeAt') }}</q-tooltip>
                    </q-btn>
                </div>
            </template>
        </StreamTransport>

        <!-- SoundCloud: official widget as a thin bar (credits SoundCloud, links to the track), controls in the dock -->
        <div v-if='sp.mode == "soundcloud"' class='stream-dock-soundcloud'>
            <iframe :key='sp.embedKey' ref='scFrame' :src='scSrc' allow='autoplay' frameborder='0' scrolling='no'></iframe>
        </div>
        <StreamTransport
            v-if='sp.mode == "soundcloud" && !sp.error'
            :position='sp.position' :duration='sp.duration' :playing='sp.playing' :volume='sp.volume' :slider-disabled='!sp.duration'
            @drag='scDrag' @seek='scSeek' @toggle='scToggle' @back='scSeek(sp.position - 10000)' @forward='scSeek(sp.position + 10000)' @volume='scVolume'
        >
            <template #left>
                <div class='col'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' icon='mdi-open-in-new' label='SoundCloud' @click='$1t.url(sp.track!.url)'>
                        <q-tooltip>{{ t('stream.openIn', { name: 'SoundCloud' }) }}</q-tooltip>
                    </q-btn>
                </div>
            </template>
        </StreamTransport>

        <!-- Spotify widget -->
        <div v-if='sp.mode == "embed" && sp.track.platform == "spotify"' ref='spotifyHost' class='stream-dock-spotify'></div>

        <!-- TIDAL native audio stream -->
        <StreamTransport
            v-if='sp.mode == "tidal" && !sp.error'
            :position='sp.position' :duration='sp.duration' :playing='sp.playing' :volume='sp.volume' :busy='sp.busy' :slider-disabled='!sp.tidalStreamUrl && !sp.duration' :back-disabled='!sp.tidalStreamUrl'
            @drag='tidalDrag' @seek='tidalSeek' @toggle='tidalToggle' @back='tidalSeek(sp.position - 10000)' @forward='tidalSeek(sp.position + 10000)' @volume='tidalVolume'
        >
            <template #left>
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
            </template>
        </StreamTransport>

        <!-- Direct HTML5 audio stream (Beatport preview / Bandcamp stream) -->
        <StreamTransport
            v-if='sp.mode == "audio" && !sp.error'
            :position='sp.position' :duration='sp.duration' :playing='sp.playing' :volume='sp.volume' :busy='sp.busy' :slider-disabled='!sp.tidalStreamUrl && !sp.duration' :back-disabled='!sp.tidalStreamUrl'
            @drag='tidalDrag' @seek='tidalSeek' @toggle='tidalToggle' @back='tidalSeek(sp.position - 10000)' @forward='tidalSeek(sp.position + 10000)' @volume='tidalVolume'
        >
            <template #left>
                <div class='col'>
                    <q-btn flat dense no-caps size='sm' color='grey-5' icon='mdi-open-in-new' :label='info.name' @click='$1t.url(sp.track!.url)'>
                        <q-tooltip>{{ t('stream.openIn', { name: info.name }) }}</q-tooltip>
                    </q-btn>
                </div>
            </template>
        </StreamTransport>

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
        <StreamTransport
            v-if='sp.mode == "app"'
            :position='sp.position' :duration='sp.duration' :playing='sp.playing' :volume='sp.volume' :busy='sp.busy && !sp.appTrack' :slider-disabled='!sp.appTrack' skip-tracks volume-on-release
            @seek='appSeek' @toggle='appToggle' @back='appCommand("previous")' @forward='appCommand("next")' @volume='appVolume'
        >
            <template #left>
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
            </template>
        </StreamTransport>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { PLATFORMS, login, openTrack, formatDuration } from '../scripts/stream';
import { loadSoundCloud, loadSpotify, loadYouTube } from './stream/embedApis';
import { useFloatingDock } from './stream/useFloatingDock';
import { useNativeStreamAudio } from './stream/useNativeStreamAudio';
import StreamTransport from './stream/StreamTransport.vue';
import {
    streamPlayer as sp, playStream, closeStream, claimAudio, setSpotifyPlayback, setTidalPlayback, setTidalQuality, requestTidalStream,
    appToggle, appCommand, loadDevices, selectDevice, appSeek, appVolume, registerStreamPlayer
} from '../scripts/streamplayer';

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
const { floatStyle, dragStart, wasDragged } = useFloatingDock(dock, onStream);

let yt: any;
let spotify: any;
let sc: any;
const native = useNativeStreamAudio();
const tidalAudio = native.audio;
const tidalToggle = native.toggle;
const tidalDrag = native.drag;
const tidalSeek = native.seek;
const tidalVolume = native.volume;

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
    if (wasDragged()) return;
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
onMounted(() => {
    registerStreamPlayer(pause, resume);
    ytTimer = setInterval(pollYouTube, 500);
    window.addEventListener('blur', onBlur);
    window.addEventListener('message', onMessage);
});

onBeforeUnmount(() => {
    window.removeEventListener('blur', onBlur);
    window.removeEventListener('message', onMessage);
    stopTidalStart();
    if (ytTimer) clearInterval(ytTimer);
    destroyEmbeds();
});
</script>

<style lang='scss' src='./StreamPlayerDock.scss'></style>
