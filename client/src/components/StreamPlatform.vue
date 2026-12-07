<template>
<!-- Not connected -->
<StreamConnect v-if='!usable' :platform='platform'></StreamConnect>

<div v-else class='row no-wrap stream-browser' :class='`stream-platform-${platform}`'>
    <StreamSidebar :platform='platform' @settings='showConnect = true' />

    <!-- Main -->
    <div class='col column no-wrap stream-main'>
        <!-- What is open, and checking its tracks on the other platforms -->
        <div class='stream-head'>
            <q-btn v-if='p.history.length > 0' dense flat round size='sm' icon='mdi-arrow-left' color='wl-1' :aria-label='t("common.back")' @click='goBack(platform)'>
                <q-tooltip>{{ t('common.back') }}</q-tooltip>
            </q-btn>
            <div v-if='p.view.type == "home"' class='col ellipsis text-weight-bold'>{{info.name}}</div>
            <template v-else>
                <img v-if='header.art' :src='header.art' class='stream-thumb'>
                <div class='col stream-head__titles'>
                    <div class='ellipsis'><span class='stream-head__kind'>{{header.kind}}</span><span class='text-weight-bold'>{{header.name}}</span></div>
                    <div class='text-caption wl-text-2 ellipsis'>
                        {{header.subtitle}}
                        <span v-if='p.total != null'> · {{ t('stream.tracksCount', { count: p.total }) }}</span>
                        <span v-if='header.url' class='doc-link clickable q-ml-sm' @click='$1t.url(header.url!)'>{{ t('stream.openIn', { name: info.name }) }}<q-icon name='mdi-open-in-new' class='q-ml-xs'></q-icon></span>
                    </div>
                </div>
                <!-- Batch matching -->
                <div v-if='visibleTracks.length > 0' class='row items-center no-wrap wl-gap-sm'>
                    <span class='text-caption wl-text-2'>{{ t('stream.checkOn') }}</span>
                    <q-chip
                        v-for='tp in otherPlatforms' :key='tp.id' dense clickable
                        :outline='!p.targets.includes(tp.id)' :disable='!isUsable(streamState.platforms[tp.id].status)'
                        :style='p.targets.includes(tp.id) ? `background: ${tp.color}33` : ""'
                        class='stream-target'
                        @click='toggleTarget(tp.id)'
                    >
                        <q-icon :name='tp.icon' :style='`color: ${tp.color}`' class='q-mr-xs'></q-icon>{{tp.name}}
                    </q-chip>
                    <span v-if='queueLeft > 0' class='text-caption wl-text-2'>{{ t('stream.queueLeft', { count: queueLeft }) }}</span>
                    <q-btn v-if='queueLeft > 0' flat dense size='sm' color='wl-2' :label='t("common.cancel")' @click='cancelQueue()'></q-btn>
                    <q-btn unelevated dense no-caps color='primary' text-color='black' class='q-px-sm' icon='mdi-magnify-scan' :label='t("stream.checkAll")' :disable='activeTargets.length == 0 || queueLeft > 0' @click='matchTracks(visibleTracks, activeTargets)'>
                        <q-tooltip v-if='activeTargets.includes("youtube") && streamState.platforms.youtube.status?.hasApiKey'>{{ t('stream.ytQuotaTip') }}</q-tooltip>
                    </q-btn>
                </div>
            </template>
        </div>

        <q-banner v-if='p.error' dense rounded class='wl-alert wl-alert--err stream-alert'>
            <template v-slot:avatar><q-icon name='mdi-alert-circle'></q-icon></template>
            {{p.error}}
            <template v-slot:action>
                <q-btn v-if='p.retry' flat dense icon='mdi-refresh' :label='t("stream.tryAgain")' @click='retry'></q-btn>
                <q-btn flat dense icon='mdi-close' :aria-label='t("common.close")' @click='p.error = undefined'></q-btn>
            </template>
        </q-banner>

        <!-- Home -->
        <div v-if='p.view.type == "home"' class='col column flex-center'>
            <WlEmptyState
                :icon='info.icon'
                :title='p.status?.connected ? t("stream.pickPlaylist", { name: info.name }) : t("stream.searchLeft", { name: info.name })'
                :text='t("stream.homeDesc")'
            />
        </div>

        <!-- Content -->
        <div v-if='p.view.type != "home"' class='col scroll stream-content' @scroll='onScroll'>
            <!-- Search: collections -->
            <template v-if='p.view.type == "search" && p.search'>
                <div v-for='section in searchSections' :key='section.title'>
                    <div v-if='section.items.length > 0'>
                        <div class='text-subtitle2 text-bold text-primary q-mt-sm q-mb-xs'>{{section.title}}</div>
                        <div class='row wl-gap-sm q-mb-md no-wrap scroll-x'>
                            <div v-for='c in section.items' :key='c.id' class='stream-card clickable' @click='openCollection(c)'>
                                <img v-if='c.art' :src='c.art' class='stream-card-art' :class='{"stream-round": c.kind == "artist"}'>
                                <div v-else class='stream-card-art column flex-center wl-bg-1'><q-icon name='mdi-music' size='md' color='wl-3'></q-icon></div>
                                <div class='text-caption wl-text-1 ellipsis q-mt-xs'>{{c.name}}</div>
                                <div class='text-caption wl-text-2 ellipsis' style='font-size: var(--fs-xs);'>{{c.subtitle ?? ''}}</div>
                            </div>
                        </div>
                    </div>
                </div>
                <div v-if='visibleTracks.length > 0' class='text-subtitle2 text-bold text-primary q-mb-xs'>{{ t('stream.tracksHeader') }}</div>
            </template>

            <!-- Artist albums -->
            <div v-if='p.view.type == "artist"' class='row wl-gap-sm'>
                <div v-for='c in p.albums' :key='c.id' class='stream-card clickable' @click='openCollection(c)'>
                    <img v-if='c.art' :src='c.art' class='stream-card-art'>
                    <div class='text-caption wl-text-1 ellipsis q-mt-xs'>{{c.name}}</div>
                </div>
                <div v-if='!p.loading && p.albums.length == 0' class='wl-text-2 q-pa-md'>{{ t('stream.noAlbums') }}</div>
            </div>

            <!-- Tracks -->
            <div v-if='visibleTracks.length > 0'>
                <div class='row no-wrap items-center text-caption wl-text-2 text-uppercase q-px-sm stream-row'>
                    <div class='stream-col-art'></div>
                    <div class='col'>{{ t('stream.colTitle') }}</div>
                    <div class='stream-col-album gt-sm'>{{ t('stream.colAlbum') }}</div>
                    <div class='stream-col-time text-right'>{{ t('stream.colTime') }}</div>
                    <div class='stream-col-isrc'>ISRC</div>
                    <div v-for='tp in activeTargetInfo' :key='tp.id' class='stream-col-match text-center'><q-icon :name='tp.icon' :style='`color: ${tp.color}`'></q-icon></div>
                    <div class='stream-col-actions'></div>
                </div>
                <div
                    v-for='track in visibleTracks' :key='track.id' class='row no-wrap items-center q-px-sm stream-row stream-track'
                    :class='{"stream-highlight": track.id == p.highlight, "stream-playing": isCurrent(track)}' @click='p.highlight = track.id' @dblclick='playStream(track)'
                >
                    <div class='stream-col-art'>
                        <div class='stream-art-play clickable' @click='togglePlay(track)'>
                            <img v-if='track.art' :src='track.art' class='stream-thumb' loading='lazy'>
                            <div v-else class='stream-thumb wl-bg-1'></div>
                            <q-icon :name='isCurrent(track) && streamPlayer.playing ? "mdi-pause" : "mdi-play"' size='20px' class='stream-art-play-icon'></q-icon>
                        </div>
                    </div>
                    <div class='col ellipsis'>
                        <div class='text-body2 ellipsis' :class='isCurrent(track) ? "text-primary" : "wl-text-1"'>
                            <q-icon v-if='isCurrent(track) && streamPlayer.playing' name='mdi-volume-high' size='14px' class='q-mr-xs'></q-icon>{{track.title}}<q-badge v-if='track.explicit' color='raised' class='q-ml-xs' label='E'></q-badge></div>
                        <div class='text-caption wl-text-2 ellipsis'>{{track.artists.join(', ')}}</div>
                    </div>
                    <div class='stream-col-album gt-sm text-caption wl-text-2 ellipsis'>{{track.album ?? ''}}</div>
                    <div class='stream-col-time text-right text-caption monospace wl-text-2'>{{formatDuration(track.duration)}}</div>
                    <div class='stream-col-isrc text-caption monospace wl-text-2 ellipsis'>{{track.isrc ?? matchOf(track)?.isrc ?? ''}}</div>
                    <!-- Match status per target -->
                    <div v-for='tp in activeTargetInfo' :key='tp.id' class='stream-col-match text-center'>
                        <template v-if='matchOf(track)'>
                            <q-spinner v-if='matchOf(track)!.loading' size='14px' color='wl-2'></q-spinner>
                            <template v-else-if='matchOf(track)!.results[tp.id]'>
                                <q-icon v-if='matchOf(track)!.results[tp.id]!.error' name='mdi-alert-circle-outline' color='red-4' size='18px'><q-tooltip>{{matchOf(track)!.results[tp.id]!.error}}</q-tooltip></q-icon>
                                <q-icon
                                    v-else-if='best(track, tp.id)' name='mdi-check-circle' size='18px' class='clickable'
                                    :color='best(track, tp.id)!.reason == "isrc" ? "primary" : "amber-6"'
                                    @click='goTo(best(track, tp.id)!.track)'
                                >
                                    <q-tooltip>{{best(track, tp.id)!.reason == 'isrc' ? t('stream.sameIsrc') : t('stream.byNamePct', { pct: Math.round(best(track, tp.id)!.score * 100) })}}: {{best(track, tp.id)!.track.artists.join(', ')}} - {{best(track, tp.id)!.track.title}} ({{ t('stream.clickToOpenPlay') }})</q-tooltip>
                                </q-icon>
                                <q-icon v-else name='mdi-close-circle-outline' color='wl-3' size='18px'><q-tooltip>{{ t('stream.notFoundOn', { name: tp.name }) }}</q-tooltip></q-icon>
                            </template>
                        </template>
                    </div>
                    <div class='stream-col-actions row no-wrap justify-end'>
                        <q-btn flat round dense size='sm' icon='mdi-magnify-scan' color='wl-1' @click='openMatches(track)'><q-tooltip>{{ t('stream.findOtherPlatforms') }}</q-tooltip></q-btn>
                        <q-btn flat round dense size='sm' :icon='streamState.downloaded[matchKey(track)] ? "mdi-download-circle" : "mdi-download"' :color='streamState.downloaded[matchKey(track)] ? "positive" : "wl-1"' :loading='!!streamState.downloading[matchKey(track)]' @click.stop='downloadTrack(track)'><q-tooltip>{{ t('stream.downloadAudio') }}</q-tooltip></q-btn>
                        <q-btn flat round dense size='sm' icon='mdi-content-copy' color='wl-2' @click.stop='copyUrl(track.url)'><q-tooltip>{{ t('stream.copyUrl') }}</q-tooltip></q-btn>
                        <q-btn flat round dense size='sm' icon='mdi-open-in-new' color='wl-2' @click='$1t.url(track.url)'><q-tooltip>{{ t('stream.openIn', { name: info.name }) }}</q-tooltip></q-btn>
                    </div>
                </div>
            </div>

            <div v-if='p.loading' class='text-center q-my-md'><q-spinner color='primary' size='md'></q-spinner></div>
            <!-- Locked playlist -->
            <WlEmptyState
                v-if='p.view.type == "collection" && p.view.collection.locked'
                icon='mdi-lock-outline' :title='t("stream.lockedTitle", { name: info.name })' :text='t("stream.lockedDesc", { name: info.name })'
            >
                <template v-if='p.view.collection.url' #actions>
                    <q-btn flat no-caps color='primary' icon='mdi-open-in-new' :label='t("stream.openIn", { name: info.name })' @click='$1t.url(p.view.collection.url!)'></q-btn>
                </template>
            </WlEmptyState>
            <WlEmptyState v-else-if='!p.loading && p.view.type != "artist" && visibleTracks.length == 0 && !hasSearchCollections && !p.error' icon='mdi-music-note-off-outline' :title='t("stream.noTracks")' />
            <div v-if='p.next && !p.loading' class='text-center q-my-sm'><q-btn flat color='primary' :label='t("stream.loadMore")' @click='loadMore(platform)'></q-btn></div>
        </div>
    </div>
</div>

<!-- Connection settings while connected -->
<WlDialog v-model='showConnect' size='xl' :title='t("stream.connSettings")'>
    <StreamConnect :platform='platform' embedded></StreamConnect>
</WlDialog>

<!-- Matches of one track -->
<WlDialog v-model='matchDialog' size='xl'>
    <template v-if='matchTrack' #title>
        <div class='row items-center no-wrap'>
            <img v-if='matchTrack.art' :src='matchTrack.art' class='stream-header-art stream-match-art q-mr-md'>
            <div class='col'>
                <div class='text-subtitle1 text-weight-bold ellipsis'>{{matchTrack.title}}</div>
                <div class='text-caption wl-text-2 ellipsis'>{{matchTrack.artists.join(', ')}} · {{formatDuration(matchTrack.duration)}}</div>
                <div class='text-caption monospace wl-text-2'>ISRC: {{matchTrack.isrc ?? matchOf(matchTrack)?.isrc ?? t('stream.unknown')}}</div>
            </div>
        </div>
    </template>
    <template v-if='matchTrack'>
        <div v-for='tp in otherPlatforms' :key='tp.id'>
            <div class='row items-center text-subtitle2 text-bold q-mb-xs'>
                <q-icon :name='tp.icon' :style='`color: ${tp.color}`' class='q-mr-sm'></q-icon>{{tp.name}}
            </div>
            <div v-if='!isUsable(streamState.platforms[tp.id].status)' class='text-caption wl-text-2'>{{ t('stream.notConnected') }}</div>
            <q-spinner v-else-if='!matchOf(matchTrack) || matchOf(matchTrack)!.loading' size='18px' color='primary'></q-spinner>
            <div v-else-if='!matchOf(matchTrack)!.results[tp.id]' class='text-caption wl-text-2'>
                {{ t('stream.notChecked') }} <q-btn flat dense size='sm' color='primary' :label='t("stream.check")' @click='matchTracks([matchTrack!], [...dialogTargets], true)'></q-btn>
            </div>
            <div v-else-if='matchOf(matchTrack)!.results[tp.id]!.error' class='text-caption text-red-4'>
                {{matchOf(matchTrack)!.results[tp.id]!.error}}
                <q-btn flat dense size='sm' color='primary' icon='mdi-refresh' :label='t("stream.tryAgain")' @click='matchTracks([matchTrack!], [...dialogTargets], true)'></q-btn>
            </div>
            <div v-else-if='(matchOf(matchTrack)!.results[tp.id]!.matches ?? []).length == 0' class='text-caption wl-text-2'>{{ t('stream.notFound') }}</div>
            <div v-else>
                <div
                    v-for='m in matchOf(matchTrack)!.results[tp.id]!.matches' :key='m.track.id'
                    class='row no-wrap items-center stream-row stream-track q-px-sm clickable' @click='goTo(m.track)'
                >
                    <div class='stream-col-art'><img v-if='m.track.art' :src='m.track.art' class='stream-thumb'></div>
                    <div class='col ellipsis'>
                        <div class='text-body2 wl-text-1 ellipsis'>{{m.track.title}}</div>
                        <div class='text-caption wl-text-2 ellipsis'>{{m.track.artists.join(', ')}}<span v-if='m.track.album'> · {{m.track.album}}</span></div>
                    </div>
                    <div class='stream-col-time text-right text-caption monospace wl-text-2'>{{formatDuration(m.track.duration)}}</div>
                    <q-badge
                        :color='m.reason == "isrc" ? "primary" : "amber-4"'
                        text-color='black'
                        class='q-mx-sm q-px-sm q-py-xs text-weight-bold'
                        style='font-size: var(--fs-sm); letter-spacing: 0.2px;'
                    >
                        {{m.reason == 'isrc' ? 'ISRC' : t('stream.namePct', { pct: Math.round(m.score * 100) })}}
                    </q-badge>
                    <q-btn flat round dense size='sm' icon='mdi-play' color='wl-1' @click.stop='playStream(m.track)'><q-tooltip>{{ t('stream.playHere') }}</q-tooltip></q-btn>
                    <q-btn flat round dense size='sm' :icon='streamState.downloaded[matchKey(m.track)] ? "mdi-download-circle" : "mdi-download"' :color='streamState.downloaded[matchKey(m.track)] ? "positive" : "wl-1"' :loading='!!streamState.downloading[matchKey(m.track)]' @click.stop='downloadTrack(m.track)'><q-tooltip>{{ t('stream.downloadAudio') }}</q-tooltip></q-btn>
                    <q-btn flat round dense size='sm' icon='mdi-content-copy' color='wl-1' @click.stop='copyUrl(m.track.url)'><q-tooltip>{{ t('stream.copyUrl') }}</q-tooltip></q-btn>
                    <q-btn flat round dense size='sm' icon='mdi-open-in-new' color='wl-1' @click.stop='$1t.url(m.track.url)'><q-tooltip>{{ t('stream.openIn', { name: tp.name }) }}</q-tooltip></q-btn>
                </div>
            </div>
        </div>
    </template>
    <template #actions>
        <q-btn flat color='primary' :label='t("common.close")' v-close-popup></q-btn>
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import StreamConnect from './StreamConnect.vue';
import StreamSidebar from './stream/StreamSidebar.vue';
import { WlDialog, WlEmptyState } from './ui';
import { streamPlayer, playStream, pauseStream, resumeStream } from '../scripts/streamplayer';
import {
    PLATFORMS, Platform, StreamTrack, streamState, isUsable, openCollection, openTrack, goBack, loadMore,
    matchTracks, cancelQueue, downloadTrack, matchKey, formatDuration
} from '../scripts/stream';
import { notify } from '../scripts/notify';

const props = defineProps<{ platform: Platform }>();
const $1t = get1t();
const { t } = useI18n();

const p = computed(() => streamState.value.platforms[props.platform]);
const info = computed(() => PLATFORMS.find(x => x.id == props.platform)!);
const usable = computed(() => isUsable(p.value.status));
const otherPlatforms = computed(() => PLATFORMS.filter(x => x.id != props.platform));
/// Selected targets that are connected
const activeTargets = computed(() => p.value.targets.filter(t => t != props.platform && isUsable(streamState.value.platforms[t].status)));
const activeTargetInfo = computed(() => PLATFORMS.filter(x => activeTargets.value.includes(x.id)));
const queueLeft = computed(() => streamState.value.queue.length);

const showConnect = ref(false);
const matchDialog = ref(false);
const matchTrack = ref<StreamTrack | undefined>();
/// All connected other platforms for the dialog
const dialogTargets = computed(() => otherPlatforms.value.map(x => x.id).filter(t => isUsable(streamState.value.platforms[t].status)));

const visibleTracks = computed(() => {
    if (p.value.view.type == 'search') return p.value.search?.tracks ?? [];
    if (p.value.view.type == 'collection') return p.value.tracks;
    if (p.value.view.type == 'track') return [p.value.view.track];
    return [];
});

const searchSections = computed(() => [
    { title: t('stream.artists'), items: p.value.search?.artists ?? [] },
    { title: t('stream.albums'), items: p.value.search?.albums ?? [] },
    { title: t('stream.playlists'), items: p.value.search?.playlists ?? [] },
]);
const hasSearchCollections = computed(() => searchSections.value.some(s => s.items.length > 0));

const header = computed(() => {
    const view = p.value.view;
    if (view.type == 'collection' || view.type == 'artist') {
        return { kind: view.collection.kind == 'liked' ? t('stream.library') : view.collection.kind, name: view.collection.name, subtitle: view.collection.subtitle, art: view.collection.art, url: view.collection.url };
    }
    if (view.type == 'track') {
        return { kind: t('stream.track'), name: view.track.title, subtitle: view.track.artists.join(', '), art: view.track.art, url: view.track.url };
    }
    return { kind: t('stream.searchKind'), name: p.value.query, subtitle: undefined, art: undefined, url: undefined };
});

function matchOf(track: StreamTrack) {
    return streamState.value.matches[matchKey(track)];
}

/// Best match on platform
function best(track: StreamTrack, platform: Platform) {
    return matchOf(track)?.results[platform]?.matches?.[0];
}

function toggleTarget(id: Platform) {
    const i = p.value.targets.indexOf(id);
    if (i == -1) p.value.targets.push(id); else p.value.targets.splice(i, 1);
}

function copyUrl(url?: string) {
    if (!url) return;
    navigator.clipboard.writeText(url).then(() => notify(t('common.urlCopied'), { timeout: 1000 }));
}

function openMatches(track: StreamTrack) {
    matchTrack.value = track;
    matchDialog.value = true;
    // Check all connected platforms if not done yet
    const entry = matchOf(track);
    const missing = dialogTargets.value.filter(t => !entry?.results[t]);
    if (!entry || (!entry.loading && missing.length > 0)) {
        matchTracks([track], dialogTargets.value, true);
    }
}

/// Open a found track inside OneTagger and play it
function goTo(track: StreamTrack) {
    matchDialog.value = false;
    openTrack(track);
    playStream(track);
}

function isCurrent(track: StreamTrack) {
    const current = streamPlayer.value.appTrack ?? streamPlayer.value.track;
    return current?.platform == track.platform && current.id == track.id;
}

function togglePlay(track: StreamTrack) {
    if (isCurrent(track)) {
        if (streamPlayer.value.playing) pauseStream(); else resumeStream();
        return;
    }
    playStream(track);
}

/// Scroll to the highlighted track once it's rendered (also after switching platform tab)
function scrollToHighlight() {
    if (!p.value.highlight) return;
    nextTick(() => setTimeout(() => {
        document.querySelector(`.stream-platform-${props.platform} .stream-highlight`)?.scrollIntoView({ block: 'center', behavior: 'smooth' });
    }, 350));
}
watch(() => [p.value.tracks, p.value.highlight, p.value.view], scrollToHighlight);
onMounted(scrollToHighlight);

function retry() {
    const action = p.value.retry;
    p.value.error = undefined;
    action?.();
}

/// Infinite scroll
function onScroll(e: Event) {
    const el = e.target as HTMLElement;
    if (el.scrollTop + el.clientHeight > el.scrollHeight - 300) {
        loadMore(props.platform);
    }
}
</script>

<style lang='scss'>
/* The platform fills the panel under the tabs; each column scrolls on its own */
.stream-browser { height: 100%; min-height: 0; }
.stream-main { min-width: 0; min-height: 0; }
/* The headers of both columns: one height, so their bottom lines meet */
.stream-head {
    display: flex; align-items: center; gap: var(--space-3);
    height: 52px; flex-shrink: 0; padding: 0 var(--space-5); box-sizing: border-box;
    border-bottom: 1px solid var(--line-strong);
}
.stream-head__titles { min-width: 0; line-height: 1.3; }
.stream-head__kind {
    margin-right: var(--space-2); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.06em;
    text-transform: uppercase; color: var(--text-3);
}
.stream-target.q-chip { margin: 0; }
.stream-alert { margin: var(--space-4) var(--space-5) 0; }
.stream-content { padding: var(--space-4) var(--space-5); }

.stream-active {
    background: linear-gradient(90deg, color-mix(in srgb, var(--q-primary) 22%, var(--bg-1)) 0%, color-mix(in srgb, var(--q-primary) 10%, var(--bg-1)) 100%) !important;
    border: 1px solid color-mix(in srgb, var(--q-primary) 55%, transparent);
    border-radius: var(--radius-sm);
    color: var(--q-primary);
}

.stream-thumb {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-sm);
    object-fit: cover;
}

.stream-header-art {
    width: 72px;
    height: 72px;
    border-radius: var(--radius-sm);
    object-fit: cover;
}
/* The cover in the header of the matches dialog, smaller than the page header's */
.stream-match-art {
    width: 56px;
    height: 56px;
}

.stream-card {
    width: 128px;
    min-width: 128px;
}

.stream-card-art {
    width: 128px;
    height: 128px;
    border-radius: var(--radius-sm);
    object-fit: cover;
}

.stream-round {
    border-radius: 64px;
}

.scroll-x {
    overflow-x: auto;
    padding-bottom: 6px;
}

.stream-row {
    min-height: 40px;
}

.stream-track {
    background: var(--bg-1);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    margin: var(--space-1) 0;
    transition: background var(--t-fast) var(--ease), border-color var(--t-fast) var(--ease);
}

.stream-track:hover {
    background: var(--bg-hover);
    border-color: var(--line-strong);
}

.stream-playing,
.stream-highlight {
    background: linear-gradient(90deg, color-mix(in srgb, var(--q-primary) 22%, var(--bg-1)) 0%, color-mix(in srgb, var(--q-primary) 10%, var(--bg-1)) 100%) !important;
    border-color: color-mix(in srgb, var(--q-primary) 55%, transparent) !important;
    box-shadow: inset 3px 0 0 var(--q-primary);
}

.stream-art-play {
    position: relative;
    width: 32px;
    height: 32px;
}

.stream-art-play .stream-thumb {
    display: block;
}

/* Higher specificity, q-icon sets position: relative */
.stream-art-play .stream-art-play-icon {
    position: absolute;
    inset: 0;
    margin: auto;
    color: white;
    opacity: 0;
    text-shadow: 0 0 4px var(--black);
    pointer-events: none;
}

.stream-art-play:hover .stream-thumb, .stream-playing .stream-art-play .stream-thumb {
    filter: brightness(0.45);
}

.stream-art-play:hover .stream-art-play-icon, .stream-playing .stream-art-play-icon {
    opacity: 1;
}

.stream-col-art { width: 44px; min-width: 44px; }
.stream-col-album { width: 22%; padding: 0 8px; }
.stream-col-time { width: 52px; min-width: 52px; padding-right: 8px; }
.stream-col-isrc { width: 120px; min-width: 120px; padding-left: 8px; }
.stream-col-match { width: 40px; min-width: 40px; }
.stream-col-actions { width: 128px; min-width: 128px; }
</style>
