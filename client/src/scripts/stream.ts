import { ref } from 'vue';
import { Notify } from 'quasar';
import { t } from './i18n';
import { get1t } from './onetagger';
import { onStreamPlayerEvent, onStreamTidalEvent, onStreamAudioEvent } from './streamplayer';

type Platform = 'spotify' | 'tidal' | 'youtube' | 'soundcloud' | 'bandcamp';
type CollectionKind = 'liked' | 'playlist' | 'album' | 'artist';

interface StreamTrack {
    platform: Platform;
    id: string;
    title: string;
    artists: string[];
    album?: string;
    albumId?: string;
    duration?: number;
    isrc?: string;
    url: string;
    art?: string;
    explicit: boolean;
}

interface StreamCollection {
    platform: Platform;
    kind: CollectionKind;
    id: string;
    name: string;
    subtitle?: string;
    art?: string;
    count?: number;
    url?: string;
    /// Tracks can't be read (Spotify playlists of other users)
    locked?: boolean;
}

interface SearchResults {
    tracks: StreamTrack[];
    albums: StreamCollection[];
    artists: StreamCollection[];
    playlists: StreamCollection[];
    /// More tracks (YouTube)
    next?: string;
}

interface PlatformStatus {
    platform: Platform;
    clientId: string;
    hasSecret: boolean;
    hasApiKey: boolean;
    connected: boolean;
    user?: string;
    redirectUri: string;
    loginPending: boolean;
    userCode?: string;
    loginError?: string;
    lastError?: string;
}

interface TrackMatch {
    track: StreamTrack;
    reason: 'isrc' | 'name';
    score: number;
}

/// Result of matching one track on other platforms
interface MatchEntry {
    loading: boolean;
    isrc?: string;
    results: Partial<Record<Platform, { matches?: TrackMatch[], error?: string }>>;
}

/// What is shown in the main area
type View = { type: 'home' } | { type: 'collection', collection: StreamCollection } | { type: 'artist', collection: StreamCollection }
    | { type: 'search', query: string } | { type: 'track', track: StreamTrack };

const PLATFORMS: { id: Platform, name: string, icon: string, color: string }[] = [
    { id: 'spotify', name: 'Spotify', icon: 'mdi-spotify', color: '#1DB954' },
    { id: 'tidal', name: 'TIDAL', icon: 'mdi-waves', color: '#33FFEE' },
    { id: 'soundcloud', name: 'SoundCloud', icon: 'mdi-soundcloud', color: '#FF5500' },
    { id: 'bandcamp', name: 'Bandcamp', icon: 'mdi-music-box', color: '#1DA0C3' },
    { id: 'youtube', name: 'YouTube', icon: 'mdi-youtube', color: '#FF3333' },
];

class PlatformState {
    status?: PlatformStatus;
    loginPending = false;
    loginUrl?: string;
    userCode?: string;
    /// Saving / validating credentials
    saving = false;
    library: StreamCollection[] = [];
    libraryLoading = false;
    libraryLoaded = false;
    view: View = { type: 'home' };
    tracks: StreamTrack[] = [];
    next?: string;
    total?: number;
    loading = false;
    query = '';
    search?: SearchResults;
    albums: StreamCollection[] = [];
    error?: string;
    /// Repeats the action that failed
    retry?: () => void;
    /// Track id to highlight (opened from a match)
    highlight?: string;
    /// Navigation history stack for back button
    history: {
        view: View;
        tracks: StreamTrack[];
        albums: StreamCollection[];
        next?: string;
        total?: number;
        highlight?: string;
    }[] = [];
    /// Platforms to check tracks on
    targets: Platform[] = [];
}

/// Polls status while a login waits for the browser
let loginPoll: ReturnType<typeof setInterval> | undefined;

const state = ref({
    active: 'spotify' as Platform,
    platforms: {
        spotify: new PlatformState(),
        tidal: new PlatformState(),
        youtube: new PlatformState(),
        soundcloud: new PlatformState(),
        bandcamp: new PlatformState(),
    } as Record<Platform, PlatformState>,
    /// Key: platform:id
    matches: {} as Record<string, MatchEntry>,
    /// Tracks currently downloading (key: platform:id)
    downloading: {} as Record<string, boolean>,
    /// Tracks already downloaded (key: platform:id), loaded from SQLite
    downloaded: {} as Record<string, boolean>,
    /// Tracks waiting for matching (sent one by one)
    queue: [] as { track: StreamTrack, targets: Platform[] }[],
    queueRunning: false,
});

function matchKey(track: { platform: Platform, id: string }) {
    return `${track.platform}:${track.id}`;
}

/// Can browse / search (YouTube, SoundCloud and Bandcamp work without login)
function isUsable(status?: PlatformStatus) {
    if (!status) return false;
    return status.connected || status.platform == 'youtube' || status.platform == 'soundcloud' || status.platform == 'bandcamp';
}

function send(action: string, params: any = {}) {
    get1t().send(action, params);
}

function loadLibrary(platform: Platform) {
    const p = state.value.platforms[platform];
    p.libraryLoading = true;
    p.error = undefined;
    p.retry = () => loadLibrary(platform);
    send('streamLibrary', { platform });
}

function login(platform: Platform) {
    const p = state.value.platforms[platform];
    p.loginPending = true;
    send('streamLogin', { platform });
    startLoginPoll();
}

function cancelLogin(platform: Platform) {
    send('streamLoginCancel', { platform });
}

function startLoginPoll() {
    if (loginPoll) return;
    loginPoll = setInterval(() => send('streamStatus'), 1500);
}

function stopLoginPoll() {
    if (!loginPoll) return;
    clearInterval(loginPoll);
    loginPoll = undefined;
}

function pushHistory(p: PlatformState) {
    if (p.view.type == 'home') return;
    p.history.push({
        view: p.view,
        tracks: [...p.tracks],
        albums: [...p.albums],
        next: p.next,
        total: p.total,
        highlight: p.highlight,
    });
    if (p.history.length > 20) p.history.shift();
}

function goBack(platform: Platform) {
    const p = state.value.platforms[platform];
    const prev = p.history.pop();
    if (!prev) return;
    p.error = undefined;
    p.loading = false;
    p.view = prev.view;
    p.tracks = prev.tracks;
    p.albums = prev.albums;
    p.next = prev.next;
    p.total = prev.total;
    p.highlight = prev.highlight;
}

function openCollection(collection: StreamCollection, skipHistory = false) {
    const p = state.value.platforms[collection.platform];
    if (!skipHistory) pushHistory(p);
    p.error = undefined;
    p.highlight = undefined;
    p.tracks = [];
    p.next = undefined;
    p.total = undefined;
    p.loading = true;
    p.retry = () => openCollection(collection, true);
    // Platform doesn't allow reading the tracks, don't request
    if (collection.locked) {
        p.view = { type: 'collection', collection };
        p.loading = false;
        return;
    }
    if (collection.kind == 'artist') {
        p.view = { type: 'artist', collection };
        p.albums = [];
        send('streamArtist', { platform: collection.platform, id: collection.id });
        return;
    }
    p.view = { type: 'collection', collection };
    send('streamTracks', { platform: collection.platform, kind: collection.kind, id: collection.id, cursor: null });
}

/// Show track inside OneTagger: its album with the track highlighted, or just the track (YouTube)
function openTrack(track: StreamTrack) {
    state.value.active = track.platform;
    const p = state.value.platforms[track.platform];
    if (track.albumId) {
        openCollection({
            platform: track.platform, kind: 'album', id: track.albumId, name: track.album ?? track.title,
            subtitle: track.artists.join(', '), art: track.art,
        });
    } else {
        pushHistory(p);
        p.error = undefined;
        p.loading = false;
        p.view = { type: 'track', track };
        p.retry = () => openTrack(track);
    }
    p.highlight = track.id;
}

function loadMore(platform: Platform) {
    const p = state.value.platforms[platform];
    if (!p.next || p.loading) return;
    if (p.view.type == 'search') {
        p.loading = true;
        p.error = undefined;
        p.retry = () => loadMore(platform);
        send('streamSearch', { platform, query: p.view.query, cursor: p.next });
        return;
    }
    if (p.view.type != 'collection') return;
    p.loading = true;
    p.error = undefined;
    p.retry = () => loadMore(platform);
    send('streamTracks', { platform, kind: p.view.collection.kind, id: p.view.collection.id, cursor: p.next });
}

function search(platform: Platform, query: string) {
    const p = state.value.platforms[platform];
    if (!query.trim()) return;
    p.history = [];
    p.view = { type: 'search', query };
    p.error = undefined;
    p.retry = () => search(platform, query);
    p.loading = true;
    p.search = undefined;
    p.next = undefined;
    send('streamSearch', { platform, query, cursor: null });
}

/// Match tracks on target platforms, one request at a time
function matchTracks(tracks: StreamTrack[], targets: Platform[], force = false) {
    for (const track of tracks) {
        const key = matchKey(track);
        const existing = state.value.matches[key];
        if (existing?.loading || state.value.queue.some(q => matchKey(q.track) == key)) continue;
        const needed = force ? targets : targets.filter(t => !existing?.results[t]);
        if (needed.length == 0) continue;
        state.value.matches[key] = { loading: true, isrc: existing?.isrc, results: { ...(existing?.results ?? {}) } };
        state.value.queue.push({ track, targets: needed });
    }
    runQueue();
}

function runQueue() {
    if (state.value.queueRunning) return;
    const next = state.value.queue[0];
    if (!next) return;
    state.value.queueRunning = true;
    send('streamMatch', { track: next.track, targets: next.targets });
}

function cancelQueue() {
    for (const item of state.value.queue.slice(1)) {
        const key = matchKey(item.track);
        const entry = state.value.matches[key];
        if (entry && Object.keys(entry.results).length > 0) {
            entry.loading = false;
        } else {
            delete state.value.matches[key];
        }
    }
    state.value.queue = state.value.queue.slice(0, 1);
}

function downloadTrack(track: StreamTrack) {
    const key = matchKey(track);
    if (state.value.downloading[key]) return;
    state.value.downloading[key] = true;
    const settings = get1t().settings.value;
    send('streamDownload', {
        track,
        outputDir: settings.streamDownloadDir ?? '',
        template: settings.streamDownloadTemplate ?? '${artists} - ${title}',
        tidalQuality: settings.streamTidalQuality ?? 'LOSSLESS',
        convertFormat: settings.streamConvertOnDownload ? (settings.streamConvertFormat || 'mp3_320') : null,
    });
}

/// Handle `stream*` events from backend
function onStreamEvent(json: any) {
    const p: PlatformState | undefined = json.platform ? state.value.platforms[json.platform as Platform] : undefined;
    switch (json.action) {
        case 'streamStatus':
            for (const status of json.platforms as PlatformStatus[]) {
                const s = state.value.platforms[status.platform];
                const wasUsable = isUsable(s.status);
                s.status = status;
                s.loginPending = status.loginPending;
                s.userCode = status.loginPending ? (status.userCode ?? s.userCode) : undefined;
                s.saving = false;
                // Default targets: other platforms except YouTube / SoundCloud / Bandcamp
                if (s.targets.length == 0) {
                    s.targets = PLATFORMS.map(x => x.id).filter(x => x != status.platform && x != 'youtube' && x != 'soundcloud' && x != 'bandcamp');
                }
                if (isUsable(status) && (!wasUsable || !s.libraryLoaded) && status.connected) {
                    loadLibrary(status.platform);
                }
                if (!isUsable(status)) {
                    s.library = [];
                    s.libraryLoaded = false;
                    s.view = { type: 'home' };
                    s.error = undefined;
                }
            }
            // Keep polling only while some login waits for the browser
            if ((json.platforms as PlatformStatus[]).some(x => x.loginPending)) startLoginPoll(); else stopLoginPoll();
            break;
        case 'streamLoginUrl':
            p!.loginPending = true;
            p!.loginUrl = json.url;
            p!.userCode = json.userCode ?? undefined;
            break;
        case 'streamLibrary':
            p!.library = json.collections;
            p!.libraryLoading = false;
            p!.libraryLoaded = true;
            break;
        case 'streamTracks':
            if (p!.view.type != 'collection' || p!.view.collection.id != json.id) break;
            p!.tracks = json.append ? [...p!.tracks, ...json.page.tracks] : json.page.tracks;
            p!.next = json.page.next ?? undefined;
            p!.total = json.page.total ?? undefined;
            p!.loading = false;
            break;
        case 'streamArtist':
            p!.albums = json.albums;
            p!.loading = false;
            break;
        case 'streamSearch':
            if (p!.view.type != 'search' || p!.view.query != json.query) break;
            if (json.append && p!.search) {
                // Pages can repeat videos
                const ids = new Set(p!.search.tracks.map(t => t.id));
                p!.search.tracks.push(...json.results.tracks.filter((t: StreamTrack) => !ids.has(t.id)));
            } else {
                p!.search = json.results;
            }
            p!.next = json.results.next ?? undefined;
            p!.loading = false;
            break;
        // Link pasted in search, open it on its platform
        case 'streamLink':
            p!.loading = false;
            if (json.target != json.platform) p!.view = { type: 'home' };
            state.value.active = json.target;
            if (json.track) openTrack(json.track); else openCollection(json.collection);
            break;
        case 'streamMatch': {
            const key = matchKey(json);
            const prev = state.value.matches[key];
            state.value.matches[key] = {
                loading: false,
                isrc: json.isrc ?? prev?.isrc ?? undefined,
                results: { ...(prev?.results ?? {}), ...json.results },
            };
            state.value.queue.shift();
            state.value.queueRunning = false;
            runQueue();
            break;
        }
        case 'streamPlayer':
            onStreamPlayerEvent(json);
            break;
        case 'streamTidalPlay':
            onStreamTidalEvent(json);
            break;
        case 'streamAudioPlay':
            onStreamAudioEvent(json);
            break;
        case 'streamDownloadedKeys': {
            const next: Record<string, boolean> = {};
            if (Array.isArray(json.keys)) {
                for (const k of json.keys) {
                    next[String(k)] = true;
                }
            }
            state.value.downloaded = next;
            break;
        }
        case 'streamDownload': {
            const key = `${json.platform}:${json.trackId}`;
            delete state.value.downloading[key];
            if (json.platform && json.trackId) {
                state.value.downloaded[key] = true;
            }
            if (!get1t().settings.value.streamDownloadDir && json.dir) {
                get1t().settings.value.streamDownloadDir = json.dir;
                get1t().saveSettings(false);
            }
            const fileName = String(json.path ?? '').split(/[/\\]/).pop() || json.path;
            Notify.create({ message: t('notify.downloaded', { name: fileName }), color: 'positive', timeout: 3000, position: 'top-right' });
            break;
        }
        case 'streamError':
            if (json.context == 'download') {
                if (json.trackId) delete state.value.downloading[`${json.platform}:${json.trackId}`];
                Notify.create({ message: json.message, color: 'negative', timeout: 5000, position: 'top-right' });
                break;
            }
            if (json.context == 'player') {
                onStreamPlayerEvent(json);
                if (json.needsLogin) send('streamStatus');
                break;
            }
            p!.loading = false;
            p!.libraryLoading = false;
            if (json.context == 'login' || json.context == 'configure') {
                p!.loginPending = false;
                p!.saving = false;
            }
            p!.error = json.message;
            // Session was removed, refresh status (shows the connect screen with the reason)
            if (json.needsLogin) {
                p!.retry = undefined;
                send('streamStatus');
            }
            break;
    }
}

function formatDuration(ms?: number) {
    if (!ms) return '';
    const s = Math.round(ms / 1000);
    const pad = (n: number) => n.toString().padStart(2, '0');
    if (s >= 3600) return `${Math.floor(s / 3600)}:${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}`;
    return `${Math.floor(s / 60)}:${pad(s % 60)}`;
}

/// Register event handler, kept after the view is unmounted (eg. login finishing later).
/// Not done on import because of the router <-> onetagger import cycle.
function registerStreamEvents() {
    get1t().onStreamEvent = onStreamEvent;
}

export type { Platform, CollectionKind, StreamTrack, StreamCollection, SearchResults, PlatformStatus, TrackMatch, MatchEntry, View };
export { PLATFORMS, PlatformState, state as streamState, matchKey, isUsable, send as streamSend, loadLibrary, login, cancelLogin, openCollection, openTrack, goBack, loadMore, search, matchTracks, cancelQueue, downloadTrack, onStreamEvent, registerStreamEvents, formatDuration };
