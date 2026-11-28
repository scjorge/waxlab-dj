<template>
<!-- Not connected -->
<StreamConnect v-if='!usable' :platform='platform'></StreamConnect>

<div v-else class='row no-wrap stream-browser' :class='`stream-platform-${platform}`'>
    <!-- Sidebar -->
    <div class='stream-sidebar column no-wrap q-pr-md'>
        <div class='row items-center no-wrap q-mb-sm'>
            <q-icon :name='info.icon' size='sm' :style='`color: ${info.color}`' class='q-mr-sm'></q-icon>
            <div class='col ellipsis text-subtitle2 text-grey-4'>{{p.status?.user ?? (p.status?.hasApiKey ? t('stream.apiKeyChip', { name: info.name }) : info.name)}}</div>
            <q-btn v-if='platform == "spotify" || platform == "tidal"' flat round dense size='sm' icon='mdi-cog-outline' color='grey-5'>
                <q-menu>
                    <q-list dense style='min-width: 160px;'>
                        <q-item v-if='p.status?.connected' clickable v-close-popup @click='loadLibrary(platform)'>
                            <q-item-section side><q-icon name='mdi-refresh' size='xs'></q-icon></q-item-section><q-item-section>{{ t('stream.reloadLib') }}</q-item-section>
                        </q-item>
                        <q-item clickable v-close-popup @click='showConnect = true'>
                            <q-item-section side><q-icon name='mdi-key-outline' size='xs'></q-icon></q-item-section><q-item-section>{{ t('stream.connSettings') }}</q-item-section>
                        </q-item>
                        <q-separator v-if='platform == "tidal"'></q-separator>
                        <q-item v-if='platform == "tidal"' clickable v-close-popup :active='$1t.settings.value.streamTidalQuality == "LOSSLESS"' active-class='text-primary' @click='setTidalQuality("LOSSLESS")'>
                            <q-item-section side><q-icon name='mdi-high-definition' size='xs'></q-icon></q-item-section>
                            <q-item-section>
                                <q-item-label>{{ t('stream.qualityLossless') }}</q-item-label>
                                <q-item-label caption>FLAC</q-item-label>
                            </q-item-section>
                        </q-item>
                        <q-item v-if='platform == "tidal"' clickable v-close-popup :active='$1t.settings.value.streamTidalQuality == "HIGH"' active-class='text-primary' @click='setTidalQuality("HIGH")'>
                            <q-item-section side><q-icon name='mdi-music-note' size='xs'></q-icon></q-item-section>
                            <q-item-section>
                                <q-item-label>{{ t('stream.qualityHigh') }}</q-item-label>
                                <q-item-label caption>320 kbps AAC</q-item-label>
                            </q-item-section>
                        </q-item>
                        <q-item v-if='p.status?.connected' clickable v-close-popup @click='logout'>
                            <q-item-section side><q-icon name='mdi-logout' size='xs'></q-icon></q-item-section><q-item-section>{{ t('stream.disconnect') }}</q-item-section>
                        </q-item>
                    </q-list>
                </q-menu>
            </q-btn>
        </div>

        <q-input v-model='p.query' dense filled :placeholder='t("stream.searchOrLink")' @keyup.enter='search(platform, p.query)' class='q-mb-sm'>
            <template v-slot:prepend><q-icon name='mdi-magnify' size='xs'></q-icon></template>
        </q-input>

        <div class='col scroll' :style='dockRoom'>
            <div v-if='p.libraryLoading' class='text-center q-my-md'><q-spinner color='primary' size='sm'></q-spinner></div>
            <div v-if='!p.libraryLoading && !p.libraryLoaded && p.status?.connected' class='text-center q-my-md'>
                <div class='text-caption text-grey-6'>{{ t('stream.libNotLoaded') }}</div>
                <q-btn flat dense size='sm' color='primary' icon='mdi-refresh' :label='t("stream.load")' @click='loadLibrary(platform)'></q-btn>
            </div>
            <q-list dense>
                <q-item
                    v-for='c in p.library' :key='c.kind + c.id' clickable dense
                    :active='p.view.type == "collection" && p.view.collection.id == c.id' active-class='stream-active'
                    :class='{"stream-locked": c.locked}'
                    @click='openCollection(c)'
                >
                    <q-item-section avatar style='min-width: 36px;'>
                        <img v-if='c.art' :src='c.art' class='stream-thumb'>
                        <q-icon v-else :name='c.kind == "liked" ? "mdi-heart" : "mdi-playlist-music"' :color='c.kind == "liked" ? "primary" : "grey-6"'></q-icon>
                    </q-item-section>
                    <q-item-section>
                        <q-item-label class='ellipsis text-grey-4'>{{c.name}}</q-item-label>
                        <q-item-label caption class='ellipsis'>{{c.subtitle ?? ''}}<span v-if='c.count != null'> · {{c.count}}</span></q-item-label>
                    </q-item-section>
                    <q-item-section v-if='c.locked' side>
                        <q-icon name='mdi-lock-outline' size='xs' color='grey-7'><q-tooltip>{{ t('stream.lockedPlaylistTip', { name: info.name }) }}</q-tooltip></q-icon>
                    </q-item-section>
                </q-item>
            </q-list>
        </div>
    </div>

    <!-- Main -->
    <div class='col column no-wrap stream-main'>
        <q-banner v-if='p.error' dense class='bg-red-10 text-white q-mb-sm' rounded>
            <template v-slot:avatar><q-icon name='mdi-alert-circle'></q-icon></template>
            {{p.error}}
            <template v-slot:action>
                <q-btn v-if='p.retry' flat dense icon='mdi-refresh' :label='t("stream.tryAgain")' @click='retry'></q-btn>
                <q-btn flat dense icon='mdi-close' @click='p.error = undefined'></q-btn>
            </template>
        </q-banner>

        <!-- Home -->
        <div v-if='p.view.type == "home"' class='col column flex-center text-grey-6'>
            <q-icon :name='info.icon' size='64px' :style='`color: ${info.color}`'></q-icon>
            <div class='text-subtitle1 q-mt-md'>{{p.status?.connected ? t('stream.pickPlaylist', { name: info.name }) : t('stream.searchLeft', { name: info.name })}}</div>
            <div class='text-caption q-mt-xs' style='max-width: 460px; text-align: center;'>
                {{ t('stream.homeDesc') }}
            </div>
        </div>

        <!-- Collection / search header -->
        <div v-else class='row items-center no-wrap q-mb-sm'>
            <q-btn
                v-if='p.history.length > 0'
                dense
                flat
                round
                size='sm'
                icon='mdi-arrow-left'
                color='grey-3'
                class='q-mr-sm'
                @click='goBack(platform)'
            >
                <q-tooltip>Voltar</q-tooltip>
            </q-btn>
            <img v-if='header.art' :src='header.art' class='stream-header-art q-mr-md'>
            <div class='col'>
                <div class='text-caption text-grey-6 text-uppercase'>{{header.kind}}</div>
                <div class='text-h6 text-weight-bold ellipsis'>{{header.name}}</div>
                <div class='text-caption text-grey-5 ellipsis'>
                    {{header.subtitle}}
                    <span v-if='p.total != null'> · {{ t('stream.tracksCount', { count: p.total }) }}</span>
                    <span v-if='header.url' class='doc-link clickable q-ml-sm' @click='$1t.url(header.url!)'>{{ t('stream.openIn', { name: info.name }) }}<q-icon name='mdi-open-in-new' class='q-ml-xs'></q-icon></span>
                </div>
            </div>
            <!-- Batch matching -->
            <div v-if='visibleTracks.length > 0' class='column items-end q-gutter-xs'>
                <div class='row items-center q-gutter-xs'>
                    <span class='text-caption text-grey-6'>{{ t('stream.checkOn') }}</span>
                    <q-chip
                        v-for='tp in otherPlatforms' :key='tp.id' dense clickable
                        :outline='!p.targets.includes(tp.id)' :disable='!isUsable(streamState.platforms[tp.id].status)'
                        :style='p.targets.includes(tp.id) ? `background: ${tp.color}33` : ""'
                        @click='toggleTarget(tp.id)'
                    >
                        <q-icon :name='tp.icon' :style='`color: ${tp.color}`' class='q-mr-xs'></q-icon>{{tp.name}}
                    </q-chip>
                </div>
                <div class='row items-center q-gutter-sm'>
                    <span v-if='queueLeft > 0' class='text-caption text-grey-5'>{{ t('stream.queueLeft', { count: queueLeft }) }}</span>
                    <q-btn v-if='queueLeft > 0' flat dense size='sm' color='grey-5' :label='t("common.cancel")' @click='cancelQueue()'></q-btn>
                    <q-btn push dense size='sm' color='primary' class='text-black q-px-sm' icon='mdi-magnify-scan' :label='t("stream.checkAll")' :disable='activeTargets.length == 0 || queueLeft > 0' @click='matchTracks(visibleTracks, activeTargets)'>
                        <q-tooltip v-if='activeTargets.includes("youtube") && streamState.platforms.youtube.status?.hasApiKey'>{{ t('stream.ytQuotaTip') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>
        </div>

        <!-- Content -->
        <div v-if='p.view.type != "home"' class='col scroll' @scroll='onScroll'>
            <!-- Search: collections -->
            <template v-if='p.view.type == "search" && p.search'>
                <div v-for='section in searchSections' :key='section.title'>
                    <div v-if='section.items.length > 0'>
                        <div class='text-subtitle2 text-bold text-primary q-mt-sm q-mb-xs'>{{section.title}}</div>
                        <div class='row q-gutter-sm q-mb-md no-wrap scroll-x'>
                            <div v-for='c in section.items' :key='c.id' class='stream-card clickable' @click='openCollection(c)'>
                                <img v-if='c.art' :src='c.art' class='stream-card-art' :class='{"stream-round": c.kind == "artist"}'>
                                <div v-else class='stream-card-art column flex-center bg-darker'><q-icon name='mdi-music' size='md' color='grey-7'></q-icon></div>
                                <div class='text-caption text-grey-4 ellipsis q-mt-xs'>{{c.name}}</div>
                                <div class='text-caption text-grey-6 ellipsis' style='font-size: 11px;'>{{c.subtitle ?? ''}}</div>
                            </div>
                        </div>
                    </div>
                </div>
                <div v-if='visibleTracks.length > 0' class='text-subtitle2 text-bold text-primary q-mb-xs'>{{ t('stream.tracksHeader') }}</div>
            </template>

            <!-- Artist albums -->
            <div v-if='p.view.type == "artist"' class='row q-gutter-sm'>
                <div v-for='c in p.albums' :key='c.id' class='stream-card clickable' @click='openCollection(c)'>
                    <img v-if='c.art' :src='c.art' class='stream-card-art'>
                    <div class='text-caption text-grey-4 ellipsis q-mt-xs'>{{c.name}}</div>
                </div>
                <div v-if='!p.loading && p.albums.length == 0' class='text-grey-6 q-pa-md'>{{ t('stream.noAlbums') }}</div>
            </div>

            <!-- Tracks -->
            <div v-if='visibleTracks.length > 0'>
                <div class='row no-wrap items-center text-caption text-grey-6 text-uppercase q-px-sm stream-row'>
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
                            <div v-else class='stream-thumb bg-darker'></div>
                            <q-icon :name='isCurrent(track) && streamPlayer.playing ? "mdi-pause" : "mdi-play"' size='20px' class='stream-art-play-icon'></q-icon>
                        </div>
                    </div>
                    <div class='col ellipsis'>
                        <div class='text-body2 ellipsis' :class='isCurrent(track) ? "text-primary" : "text-grey-3"'>
                            <q-icon v-if='isCurrent(track) && streamPlayer.playing' name='mdi-volume-high' size='14px' class='q-mr-xs'></q-icon>{{track.title}}<q-badge v-if='track.explicit' color='grey-8' class='q-ml-xs' label='E'></q-badge></div>
                        <div class='text-caption text-grey-6 ellipsis'>{{track.artists.join(', ')}}</div>
                    </div>
                    <div class='stream-col-album gt-sm text-caption text-grey-5 ellipsis'>{{track.album ?? ''}}</div>
                    <div class='stream-col-time text-right text-caption monospace text-grey-5'>{{formatDuration(track.duration)}}</div>
                    <div class='stream-col-isrc text-caption monospace text-grey-6 ellipsis'>{{track.isrc ?? matchOf(track)?.isrc ?? ''}}</div>
                    <!-- Match status per target -->
                    <div v-for='tp in activeTargetInfo' :key='tp.id' class='stream-col-match text-center'>
                        <template v-if='matchOf(track)'>
                            <q-spinner v-if='matchOf(track)!.loading' size='14px' color='grey-6'></q-spinner>
                            <template v-else-if='matchOf(track)!.results[tp.id]'>
                                <q-icon v-if='matchOf(track)!.results[tp.id]!.error' name='mdi-alert-circle-outline' color='red-4' size='18px'><q-tooltip>{{matchOf(track)!.results[tp.id]!.error}}</q-tooltip></q-icon>
                                <q-icon
                                    v-else-if='best(track, tp.id)' name='mdi-check-circle' size='18px' class='clickable'
                                    :color='best(track, tp.id)!.reason == "isrc" ? "primary" : "amber-6"'
                                    @click='goTo(best(track, tp.id)!.track)'
                                >
                                    <q-tooltip>{{best(track, tp.id)!.reason == 'isrc' ? t('stream.sameIsrc') : t('stream.byNamePct', { pct: Math.round(best(track, tp.id)!.score * 100) })}}: {{best(track, tp.id)!.track.artists.join(', ')}} - {{best(track, tp.id)!.track.title}} ({{ t('stream.clickToOpenPlay') }})</q-tooltip>
                                </q-icon>
                                <q-icon v-else name='mdi-close-circle-outline' color='grey-7' size='18px'><q-tooltip>{{ t('stream.notFoundOn', { name: tp.name }) }}</q-tooltip></q-icon>
                            </template>
                        </template>
                    </div>
                    <div class='stream-col-actions row no-wrap justify-end'>
                        <q-btn flat round dense size='sm' icon='mdi-magnify-scan' color='grey-4' @click='openMatches(track)'><q-tooltip>{{ t('stream.findOtherPlatforms') }}</q-tooltip></q-btn>
                        <q-btn flat round dense size='sm' icon='mdi-download' color='grey-4' :loading='!!streamState.downloading[matchKey(track)]' @click.stop='downloadTrack(track)'><q-tooltip>{{ t('stream.downloadAudio') }}</q-tooltip></q-btn>
                        <q-btn flat round dense size='sm' icon='mdi-content-copy' color='grey-5' @click.stop='copyUrl(track.url)'><q-tooltip>{{ t('stream.copyUrl') }}</q-tooltip></q-btn>
                        <q-btn flat round dense size='sm' icon='mdi-open-in-new' color='grey-5' @click='$1t.url(track.url)'><q-tooltip>{{ t('stream.openIn', { name: info.name }) }}</q-tooltip></q-btn>
                    </div>
                </div>
            </div>

            <div v-if='p.loading' class='text-center q-my-md'><q-spinner color='primary' size='md'></q-spinner></div>
            <!-- Locked playlist -->
            <div v-if='p.view.type == "collection" && p.view.collection.locked' class='column flex-center text-center text-grey-5 q-pa-lg'>
                <q-icon name='mdi-lock-outline' size='48px' color='grey-7'></q-icon>
                <div class='text-subtitle1 q-mt-sm'>{{ t('stream.lockedTitle', { name: info.name }) }}</div>
                <div class='text-caption text-grey-6 q-mt-xs' style='max-width: 520px;'>
                    {{ t('stream.lockedDesc', { name: info.name }) }}
                </div>
                <q-btn v-if='p.view.collection.url' flat color='primary' icon='mdi-open-in-new' :label='t("stream.openIn", { name: info.name })' class='q-mt-sm' @click='$1t.url(p.view.collection.url!)'></q-btn>
            </div>
            <div v-else-if='!p.loading && p.view.type != "artist" && visibleTracks.length == 0 && !hasSearchCollections && !p.error' class='text-grey-6 text-center q-pa-lg'>{{ t('stream.noTracks') }}</div>
            <div v-if='p.next && !p.loading' class='text-center q-my-sm'><q-btn flat color='primary' :label='t("stream.loadMore")' @click='loadMore(platform)'></q-btn></div>
        </div>
    </div>
</div>

<!-- Connection settings while connected -->
<q-dialog v-model='showConnect'>
    <q-card style='min-width: 760px;' class='q-pa-md'>
        <StreamConnect :platform='platform'></StreamConnect>
    </q-card>
</q-dialog>

<!-- Matches of one track -->
<q-dialog v-model='matchDialog'>
    <q-card v-if='matchTrack' style='min-width: 640px; max-width: 800px;' class='q-pa-md'>
        <div class='row items-center no-wrap q-mb-md'>
            <img v-if='matchTrack.art' :src='matchTrack.art' class='stream-header-art q-mr-md' style='width: 56px; height: 56px;'>
            <div class='col'>
                <div class='text-subtitle1 text-weight-bold'>{{matchTrack.title}}</div>
                <div class='text-caption text-grey-5'>{{matchTrack.artists.join(', ')}} · {{formatDuration(matchTrack.duration)}}</div>
                <div class='text-caption monospace text-grey-6'>ISRC: {{matchTrack.isrc ?? matchOf(matchTrack)?.isrc ?? t('stream.unknown')}}</div>
            </div>
        </div>
        <div v-for='tp in otherPlatforms' :key='tp.id' class='q-mb-md'>
            <div class='row items-center text-subtitle2 text-bold q-mb-xs'>
                <q-icon :name='tp.icon' :style='`color: ${tp.color}`' class='q-mr-sm'></q-icon>{{tp.name}}
            </div>
            <div v-if='!isUsable(streamState.platforms[tp.id].status)' class='text-caption text-grey-6'>{{ t('stream.notConnected') }}</div>
            <q-spinner v-else-if='!matchOf(matchTrack) || matchOf(matchTrack)!.loading' size='18px' color='primary'></q-spinner>
            <div v-else-if='!matchOf(matchTrack)!.results[tp.id]' class='text-caption text-grey-6'>
                {{ t('stream.notChecked') }} <q-btn flat dense size='sm' color='primary' :label='t("stream.check")' @click='matchTracks([matchTrack!], [...dialogTargets], true)'></q-btn>
            </div>
            <div v-else-if='matchOf(matchTrack)!.results[tp.id]!.error' class='text-caption text-red-4'>
                {{matchOf(matchTrack)!.results[tp.id]!.error}}
                <q-btn flat dense size='sm' color='primary' icon='mdi-refresh' :label='t("stream.tryAgain")' @click='matchTracks([matchTrack!], [...dialogTargets], true)'></q-btn>
            </div>
            <div v-else-if='(matchOf(matchTrack)!.results[tp.id]!.matches ?? []).length == 0' class='text-caption text-grey-6'>{{ t('stream.notFound') }}</div>
            <div v-else>
                <div
                    v-for='m in matchOf(matchTrack)!.results[tp.id]!.matches' :key='m.track.id'
                    class='row no-wrap items-center stream-row stream-track q-px-sm clickable' @click='goTo(m.track)'
                >
                    <div class='stream-col-art'><img v-if='m.track.art' :src='m.track.art' class='stream-thumb'></div>
                    <div class='col ellipsis'>
                        <div class='text-body2 text-grey-3 ellipsis'>{{m.track.title}}</div>
                        <div class='text-caption text-grey-6 ellipsis'>{{m.track.artists.join(', ')}}<span v-if='m.track.album'> · {{m.track.album}}</span></div>
                    </div>
                    <div class='stream-col-time text-right text-caption monospace text-grey-5'>{{formatDuration(m.track.duration)}}</div>
                    <q-badge
                        :color='m.reason == "isrc" ? "primary" : "amber-4"'
                        text-color='black'
                        class='q-mx-sm q-px-sm q-py-xs text-weight-bold'
                        style='font-size: 12px; letter-spacing: 0.2px;'
                    >
                        {{m.reason == 'isrc' ? 'ISRC' : t('stream.namePct', { pct: Math.round(m.score * 100) })}}
                    </q-badge>
                    <q-btn flat round dense size='sm' icon='mdi-play' color='grey-4' @click.stop='playStream(m.track)'><q-tooltip>{{ t('stream.playHere') }}</q-tooltip></q-btn>
                    <q-btn flat round dense size='sm' icon='mdi-download' color='grey-4' :loading='!!streamState.downloading[matchKey(m.track)]' @click.stop='downloadTrack(m.track)'><q-tooltip>{{ t('stream.downloadAudio') }}</q-tooltip></q-btn>
                    <q-btn flat round dense size='sm' icon='mdi-content-copy' color='grey-4' @click.stop='copyUrl(m.track.url)'><q-tooltip>{{ t('stream.copyUrl') }}</q-tooltip></q-btn>
                    <q-btn flat round dense size='sm' icon='mdi-open-in-new' color='grey-4' @click.stop='$1t.url(m.track.url)'><q-tooltip>{{ t('stream.openIn', { name: tp.name }) }}</q-tooltip></q-btn>
                </div>
            </div>
        </div>
        <div class='row justify-end'><q-btn flat color='primary' :label='t("common.close")' v-close-popup></q-btn></div>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import StreamConnect from './StreamConnect.vue';
import { streamPlayer, playStream, pauseStream, resumeStream, setTidalQuality } from '../scripts/streamplayer';
import {
    PLATFORMS, Platform, StreamTrack, streamState, isUsable, streamSend, loadLibrary, openCollection, openTrack, goBack, loadMore,
    search, matchTracks, cancelQueue, downloadTrack, matchKey, formatDuration
} from '../scripts/stream';

const props = defineProps<{ platform: Platform }>();
const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();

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
    navigator.clipboard.writeText(url).then(() => $q.notify({ message: 'URL copied', timeout: 1000, position: 'top-right' }));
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

/// Player dock sits under the sidebar
const dockRoom = computed(() => streamPlayer.value.track ? `margin-bottom: ${streamPlayer.value.dockHeight + 8}px` : '');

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

function logout() {
    streamSend('streamLogout', { platform: props.platform });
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
.stream-browser {
    height: calc(100vh - 150px);
}

.stream-sidebar {
    width: 270px;
    min-width: 270px;
    border-right: 1px solid #ffffff10;
}

.stream-main {
    padding-left: 16px;
    min-width: 0;
}

.stream-locked {
    opacity: 0.55;
}

.stream-active {
    background: linear-gradient(90deg, color-mix(in srgb, var(--q-primary) 22%, #141518) 0%, color-mix(in srgb, var(--q-primary) 10%, #141518) 100%) !important;
    border: 1px solid color-mix(in srgb, var(--q-primary) 55%, transparent);
    border-radius: 5px;
    color: var(--q-primary);
}

.stream-thumb {
    width: 32px;
    height: 32px;
    border-radius: 3px;
    object-fit: cover;
}

.stream-header-art {
    width: 72px;
    height: 72px;
    border-radius: 4px;
    object-fit: cover;
}

.stream-card {
    width: 128px;
    min-width: 128px;
}

.stream-card-art {
    width: 128px;
    height: 128px;
    border-radius: 4px;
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
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.04);
    border-radius: 5px;
    margin: 2px 0;
    transition: background 0.1s ease, border-color 0.1s ease;
}

.stream-track:hover {
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(255, 255, 255, 0.12);
}

.stream-playing,
.stream-highlight {
    background: linear-gradient(90deg, color-mix(in srgb, var(--q-primary) 22%, #141518) 0%, color-mix(in srgb, var(--q-primary) 10%, #141518) 100%) !important;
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
    text-shadow: 0 0 4px #000;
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
