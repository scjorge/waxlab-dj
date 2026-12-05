import { Dialog, DialogChainObject, Notify, setCssVar } from 'quasar';
import { playbackOpt } from './playbackOptions';
import { markRaw, ref, Ref } from 'vue';
import { AutotaggerConfig, AutotaggerPlatform, ConfigCallbackResponse, TaggerStatus } from './autotagger';
import { Player } from './player';
import { QTTrack, QuickTag, QuickTagFile } from './quicktag';
import { libraryState, loadAnalyzedPaths, loadLibraryDashboard, loadLibraryTracks, markTrackAnalyzed, patchLibraryTracks, pathsOverlap, registerLibraryEvents, type LibraryQuickFilter, type LibraryTrackItem } from './library';
import { handleRepairSocketEvent } from './repair';
import { Settings } from './settings';
import { Keybind, Playlist, Spotify, toUIPlaylist, wsUrl } from './utils';
import { useExplorerActions, explorerState } from './explorer';
import { useTransferActions, transferState } from './transfers';
import { usePlaylistActions, playlistState } from './playlists';
import { ManualTag } from './manualtag';
import ExitDialog from '../components/ExitDialog.vue';
import router from './router';
import DevToolsVue from '../components/DevTools.vue';
import PlatformsRepoVue from '../components/PlatformsRepo.vue';
import { t, translateError, backendError } from './i18n';
import { encodeAction, hasPrefix, type EventOf, type EventsWithPrefix, type OsBrowse, type Send, type ServerEvent } from './protocol';
import { PROTOCOL_VERSION } from '../generated/protocol';

class OneTagger {
    // Singleton
    private static instance: OneTagger;

    info: Ref<AppInfo> = ref({}) as Ref<AppInfo>;
    config: Ref<AutotaggerConfig> = ref(new AutotaggerConfig());
    lock: Ref<{ locked: boolean }> = ref({ locked: false });
    player: Ref<Player> = ref(new Player(this));
    quickTag: Ref<QuickTag> = ref(new QuickTag());
    settings: Ref<Settings> = ref(new Settings());
    spotify: Ref<Spotify> = ref(new Spotify());
    helpDialog: Ref<{ open: boolean, route?: string }> = ref({ open: false });
    folderBrowser: Ref<FolderBrowser> = ref(new FolderBrowser());
    editPath: Ref<string | undefined> = ref(undefined);
    editProjectId: Ref<string | undefined> = ref(undefined);
    editViewStates: Record<string, any> = {};
    taggerStatus: Ref<TaggerStatus> = ref(new TaggerStatus());
    autoTaggerPlaylist: Ref<Playlist> = ref({});
    manualTag: Ref<ManualTag> = ref(new ManualTag());

    // Websocket
    private ws!: WebSocket;
    private wsPromiseResolve?: (_: any) => void;
    private wsPromise?;

    // Quicktag track loading
    private nextQTTrack?: QTTrack;

    // Dialog when loading platforms
    loadingPlatformsDialog?: DialogChainObject;
    explorerState = explorerState;
    explorer = useExplorerActions(
        (action, ...params) => this.send(action, ...params),
        (op, pairs, deleted) => this.syncSavedTracksWithExplorerOp(op, pairs, deleted)
    );
    transferState = transferState;
    transfers = useTransferActions(
        (action, ...params) => this.send(action, ...params),
        {
            onSyncBatch: (op, pairs, deleted) => this.syncSavedTracksWithExplorerOp(op, pairs, deleted),
            onRefreshExplorer: () => this.explorer.refreshVisiblePanes(),
        }
    );
    playlistState = playlistState;
    playlists = usePlaylistActions((action, ...params) => this.send(action, ...params));
    private pendingQuickTagPlaylistId: string | null = null;
    private pendingSpecialLoadedPath: string | null = null;
    pendingQuickTagTool: { tool: 'manual-tag' | 'auto-rename' | 'loudness' | 'convert' | 'analyzer' | 'repair'; paths: string[] } | null = null;
    private libraryStubPaths = new Set<string>();

    constructor() {
        // Singleton
        if (OneTagger.instance) {
            return OneTagger.instance;
        }
        OneTagger.instance = this;


        // WS connection promise
        this.wsPromise = new Promise((res) => this.wsPromiseResolve = res);
        // Setup WS connection
        this.ws = new WebSocket(wsUrl());
        this.ws.addEventListener('error', (e) => this.onError(e instanceof Event ? 'Websocket error!' : (e ?? 'Websocket error!')));
        this.ws.addEventListener('close', (_) => this.onError('WebSocket closed!'));
        this.ws.addEventListener('open', (_) => {
            // Resolve connection promise
            if (this.wsPromiseResolve) {
                this.wsPromiseResolve(null);
                this.wsPromiseResolve = undefined;
            }

            // Load initial data
            this.send('loadSettings');
            setTimeout(() => {
                this.send('init');
                this.transfers.requestList();
                this.send('spotifyAuthorized');
                // Load platforms
                setTimeout(() => this.loadPlatforms(), 25);
            }, 100);
        });
        this.ws.addEventListener('message', (event) => {
            // Parse incoming message
            let json = JSON.parse(event.data);
            if (!json.action) return;
            this.incomingEvent(json);
        });

        // Keybinds (capture phase on window so Space/Alt+Arrows are caught before scrollable containers)
        window.addEventListener('keydown', (e) => {
            // @ts-ignore
            if (e.target && (e.target.nodeName == "INPUT" || e.target.nodeName == "TEXTAREA" || e.target.nodeName == "SELECT" || e.target.isContentEditable)) return true;

            // Dev tools
            if (e.key == 'F3') {
                Dialog.create({ component: DevToolsVue });
                e.preventDefault();
                e.stopPropagation();
                return true;
            }

            if (this.handleKeyDown(e)) {
                e.preventDefault();
                e.stopPropagation();
                return false;
            }
        }, true);
    }

    // SHOULD BE OVERWRITTEN
    quickTagUnfocus() {}
    onTaggingDone(_: string | null) {}
    onQuickTagEvent(_: any, __?: any) {}
    onQuickTagBrowserEvent(_: EventOf<'quickTagFolder' | 'externalStorages'> | { action: 'pathUpdate' }) {}
    onTagEditorEvent(_: EventsWithPrefix<'tagEditor'> | { action: '_tagEditorSave' }) {}
    onAudioFeaturesEvent(_: BrowseEvent | OsBrowse) {}
    onRenamerEvent(_: EventsWithPrefix<'renamer'> | BrowseEvent | OsBrowse) {}
    onLoudnessEvent(_: EventsWithPrefix<'loudness'> | BrowseEvent | OsBrowse) {}
    onConverterEvent(_: EventsWithPrefix<'converter'> | BrowseEvent | OsBrowse) {}
    onAnalyzerEvent(_: EventsWithPrefix<'analyzer'> | BrowseEvent | OsBrowse) {}
    onRepairEvent(_: EventsWithPrefix<'repair'> | BrowseEvent) {}
    onSimilarityEvent(_: EventsWithPrefix<'similarity'>) {}
    onDiscoveryEvent(_: EventsWithPrefix<'discovery'>) {}
    onLibraryEvent(_: EventsWithPrefix<'library'>) {}
    onSimilarityScoresEvent(_: EventOf<'similarityTrackScores'>) {}
    onStreamEvent(_: EventsWithPrefix<'stream'>) {}
    onStemsEvent(_: EventsWithPrefix<'stems'>) {}
    onEditEvent(_: EventsWithPrefix<'edit'>) {}
    onConvertAudioDone(_: EventOf<'convertAudioDone'>) {}
    onAppUpdateEvent(_: EventOf<'appUpdateStatus'>) {}
    onYtdlpVersionEvent(_: EventOf<'ytdlpVersion'>) {}
    onYtdlpUpdateResult(_: EventOf<'ytdlpUpdateResult'>) {}
    onTrackCuesEvent(_: EventsWithPrefix<'trackCues'>) {}
    /// Local player started, other audio must stop
    onLocalAudioPlay() {}
    onPlayerTrackEnded: (() => boolean) | null = null;
    onFolderBrowserEvent(_: EventOf<'folderBrowser'>) {}
    // =======================

    private quickTagSaveHadError = false;

    // Display error to the user
    /// `msg`: an `error` event (its code is translated) or a raw message
    onError(msg: any) {
        // Release any UI locks / pending modals or save waits on error
        this.lock.value.locked = false;
        if (this.quickTag.value.saving > 0) {
            this.quickTag.value.saving = 0;
            this.quickTagSaveHadError = true;
        }
        if (this.loadingPlatformsDialog) {
            this.loadingPlatformsDialog.hide();
            this.loadingPlatformsDialog = undefined;
        }

        // Show error dialog (allow closing with Enter / Escape regardless of focus)
        const dlg = Dialog.create({
            title: t('common.error'),
            message: msg && typeof msg === 'object' && 'action' in msg ? backendError(msg) : translateError(msg),
            focus: 'ok',
            ok: {
                color: 'primary',
                autofocus: true,
            }
        });
        const onKey = (e: KeyboardEvent) => {
            if (e.key === 'Enter' || e.key === 'Escape') {
                e.preventDefault();
                e.stopPropagation();
                dlg.hide();
            }
        };
        document.addEventListener('keydown', onKey, true);
        dlg.onDismiss(() => {
            document.removeEventListener('keydown', onKey, true);
        });

        console.error(msg);
    }

    // Send action to WebSocket
    send: Send = (action, ...params) => {
        void this.sendText(encodeAction(action, ...params));
    };

    private async sendText(text: string) {
        // Wait for WS connection
        if (this.wsPromise) {
            await this.wsPromise;
            this.wsPromise = undefined;
        }
        this.ws.send(text);
    }

    // Process incoming event
    private async incomingEvent(json: ServerEvent) {
        /*eslint-disable no-case-declarations*/
        switch (json.action) {
            // Initial info
            case 'init':
                // A UI built for another message contract (stale cache, mismatched build) breaks in
                // subtle ways: say so instead
                if (json.protocolVersion !== PROTOCOL_VERSION) {
                    console.warn(`Protocol mismatch: server ${json.protocolVersion}, client ${PROTOCOL_VERSION}`);
                    Notify.create({
                        message: t('notify.protocolMismatch'),
                        color: 'warning',
                        textColor: 'black',
                        position: 'top',
                        timeout: 0,
                        actions: [
                            { label: t('notify.protocolReload'), color: 'black', handler: () => window.location.reload() },
                            { icon: 'close', color: 'black' },
                        ],
                    });
                }
                // Fill AppInfo
                Object.assign(this.info.value, json);
                this.info.value.platforms = [];
                // Path from args
                if (json.startContext.startPath) {
                    this.settings.value.path = json.startContext.startPath;
                    this.config.value.path = json.startContext.startPath;
                }
                if (!this.settings.value.streamDownloadDir?.trim() && json.systemDirs?.defaultStreamDir) {
                    this.settings.value.streamDownloadDir = json.systemDirs.defaultStreamDir;
                }
                if (!this.settings.value.editsExportDir?.trim() && json.systemDirs?.defaultEditsDir) {
                    this.settings.value.editsExportDir = json.systemDirs.defaultEditsDir;
                }

                this.info.value.ready = true;
                break;
        
            // Load log
            case 'log':
                this.info.value.log = json.log;
                break;

            // Settings loaded
            case 'loadSettings':
                this.loadSettings(json.settings);
                if (!Array.isArray(this.settings.value.libraryRoots)) {
                    this.settings.value.libraryRoots = [];
                }
                if (!Array.isArray(this.settings.value.libraryExcluded)) {
                    this.settings.value.libraryExcluded = [];
                }
                if (!this.settings.value.libraryRootsInitialized) {
                    if (this.settings.value.libraryRoots.length === 0 && this.settings.value.path?.trim()) {
                        this.settings.value.libraryRoots = [this.settings.value.path.trim()];
                    }
                    this.settings.value.libraryRootsInitialized = true;
                }
                this.send('librarySyncConfig', {
                    roots: this.settings.value.libraryRoots,
                    excluded: this.settings.value.libraryExcluded,
                });
                if (!this.settings.value.streamDownloadDir?.trim() && this.info.value.systemDirs?.defaultStreamDir) {
                    this.settings.value.streamDownloadDir = this.info.value.systemDirs.defaultStreamDir;
                }
                if (!this.settings.value.editsExportDir?.trim() && this.info.value.systemDirs?.defaultEditsDir) {
                    this.settings.value.editsExportDir = this.info.value.systemDirs.defaultEditsDir;
                }
                break;
            // Load custom platform settings
            case 'defaultCustomPlatformSettings':
                // Update custom platform settings to V2
                if (!this.config.value.custom['beatport'] || typeof this.config.value.custom['beatport']['art_resolution'] === 'object') {
                    this.config.value.custom = json.custom;
                }
                // Merge platform custom
                for (let platform of Object.keys(json.custom)) {
                    // All keys
                    if (!this.config.value.custom[platform]) {
                        this.config.value.custom[platform] = json.custom[platform];
                        continue;
                    }
                    // Per key
                    for (let key of Object.keys(json.custom[platform])) {
                        if (!this.config.value.custom[platform][key]) {
                            this.config.value.custom[platform][key] = json.custom[platform][key];
                        }
                    }
                }
                
                break;
            // Path selected
            case 'browse':
                this.onBrowse(json);
                break;
            // Error
            case 'error':
                // Unlock, reset pending save counter, callback
                this.lock.value.locked = false;
                if (this.quickTag.value.saving > 0) {
                    this.quickTag.value.saving = 0;
                    this.quickTagSaveHadError = true;
                }
                this.onError(json);
                break;
            case 'startTagging':
                this.lock.value.locked = true;
                this.taggerStatus.value.reset();
                this.taggerStatus.value.total = json.files;
                this.taggerStatus.value.type = json.type;
                break;
            // Status
            case 'taggingProgress':
                this.taggerStatus.value.progress = json.status.progress;
                // De duplicate failed
                var i = this.taggerStatus.value.statuses.findIndex((s) => s[0].status.path == json.status.status.path)
                if (i != -1) {
                    this.taggerStatus.value.statuses[i].push(json.status);
                    return;
                }
                this.taggerStatus.value.statuses.unshift([json.status]);
                
                break;
            // Tagging done
            case 'taggingDone':
                this.lock.value.locked = false;
                this.taggerStatus.value.done = true;
                this.taggerStatus.value.progress = 1.0;
                this.taggerStatus.value.data = json.data;
                this.onTaggingDone(json.path);
                if (libraryState.tracks.length > 0) {
                    loadLibraryTracks();
                }
                if (libraryState.dashboard) {
                    loadLibraryDashboard();
                }
                if (playlistState.value.selectedNodeId) {
                    this.playlists.selectNode(playlistState.value.selectedNodeId);
                }
                break;
            // Player load track
            case 'playerLoad':
                this.player.value.duration = json.duration;
                this.player.value.position = 0;
                this.player.value.playing = false;
                this.player.value.title = json.title ?? undefined;
                this.player.value.artists = json.artists;
                this.player.value.updateCurrentHistoryMeta(json.title ?? undefined, json.artists);
                // Resolve promise
                if (this.player.value._playerLoadResolve) {
                    this.player.value._playerLoadResolve();
                    this.player.value._playerLoadResolve = undefined;
                }
                break;
            case 'playerSync':
                this.player.value.playing = json.playing;
                // Play after seeking
                if (playbackOpt(this.settings.value, 'playOnSeek') && !json.playing)
                    this.player.value.play();
                break;
            // Quicktag
            case 'quickTagLoad': {
                this.lock.value.locked = false;
                const pendingSpecial = this.pendingSpecialLoadedPath;
                if (pendingSpecial) {
                    this.pendingSpecialLoadedPath = null;
                    this.quickTag.value.loadedPath = pendingSpecial;
                } else {
                    if (json.path && json.path !== '__saved__' && this.settings.value.path && json.path !== this.settings.value.path) {
                        break;
                    }
                    this.quickTag.value.loadedPath = json.path || this.settings.value.path;
                }
                this.quickTag.value.loadJobs = this.quickTag.value.loadJobs.filter(
                    j => !(j.scanning && j.path === (json.path || this.settings.value.path))
                );
                this.quickTag.value.tracks = json.data.files.map((t: QuickTagFile) => markRaw(new QTTrack(t, this.settings.value.quickTag)));
                this.quickTag.value.failed = json.data.failed;
                this.quickTag.value.wasLimited =
                    this.quickTag.value.wasLimited &&
                    (this.quickTag.value.tracks.length + this.quickTag.value.failed.length) >= 300;
                this.onQuickTagEvent('quickTagLoad');
                break;
            }
            case 'quickTagLoadStart': {
                const jobPath = json.path || '';
                const folderName = jobPath === '__library__'
                    ? t('nav.library')
                    : jobPath === '__saved__'
                        ? t('explorer.savedTracks')
                        : (jobPath.split(/[\\/]/).filter(Boolean).pop() || jobPath || 'Playlist');
                this.quickTag.value.loadJobs = this.quickTag.value.loadJobs.filter(
                    j => j.jobId !== json.jobId && !(j.scanning && j.path === jobPath)
                );
                this.quickTag.value.loadJobs.push({
                    jobId: json.jobId,
                    path: jobPath,
                    folderName,
                    paused: false,
                    loaded: 0,
                    total: json.total || 0,
                    scanning: false,
                });
                if (jobPath === this.settings.value.path || jobPath === '__library__' || jobPath === '__saved__') {
                    this.quickTag.value.loadedPath = jobPath;
                    this.quickTag.value.tracks = [];
                    this.quickTag.value.failed = [];
                    this.quickTag.value.wasLimited = false;
                }
                this.lock.value.locked = false;
                break;
            }
            case 'quickTagLoadScanning': {
                const job = this.quickTag.value.loadJobs.find(j => j.jobId === json.jobId);
                if (job) {
                    job.scanning = true;
                }
                break;
            }
            case 'quickTagLoadChunk': {
                this.lock.value.locked = false;
                const job = this.quickTag.value.loadJobs.find(j => j.jobId === json.jobId);
                if (job) {
                    job.scanning = false;
                    job.loaded = json.loaded ?? job.loaded;
                    job.total = json.total ?? job.total;
                }
                // Only inject tracks into the visible list if this job belongs to the currently open folder or collection
                if (json.path === this.settings.value.path || json.path === this.quickTag.value.loadedPath) {
                    if (json.data?.files?.length) {
                        const existing = new Set(this.quickTag.value.tracks.map(t => t.path));
                        const mapped = json.data.files
                            .filter((t: QuickTagFile) => !existing.has(t.path))
                            .map((t: QuickTagFile) => markRaw(new QTTrack(t, this.settings.value.quickTag)));
                        if (mapped.length > 0) {
                            this.quickTag.value.tracks.push(...mapped);
                        }
                    }
                    if (json.data?.failed?.length) {
                        const existingFailed = new Set(this.quickTag.value.failed.map(f => f.path));
                        const newFailed = json.data.failed.filter((f: any) => !existingFailed.has(f.path));
                        if (newFailed.length > 0) {
                            this.quickTag.value.failed.push(...newFailed);
                        }
                    }
                    if ((json.loaded ?? 0) <= 300) {
                        this.onQuickTagEvent('quickTagLoad');
                    }
                }
                break;
            }
            case 'quickTagLoadDone': {
                this.lock.value.locked = false;
                this.quickTag.value.loadJobs = this.quickTag.value.loadJobs.filter(j => j.jobId !== json.jobId);
                if (json.disconnected) {
                    Notify.create({
                        message: t('err.driveDisconnected', { path: json.path }),
                        color: 'warning',
                        textColor: 'black',
                        position: 'top-right',
                        timeout: 4500,
                    });
                }
                if (json.path === this.settings.value.path) {
                    this.quickTag.value.wasLimited = !!json.cancelled;
                    this.onQuickTagEvent('quickTagLoad');
                }
                break;
            }
            case 'quickTagCoveredByParent': {
                this.lock.value.locked = false;
                this.quickTag.value.loadJobs = this.quickTag.value.loadJobs.filter(
                    j => !(j.scanning && j.path === json.childPath)
                );
                const parentName = (json.parentPath || '').split(/[\\/]/).filter(Boolean).pop() || json.parentPath;
                Notify.create({
                    message: t('qt.subfolderAlreadyScanning', { parent: parentName }),
                    color: 'info',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 3500,
                });
                break;
            }
            case 'quickTagTrackLoaded': {
                const file: QuickTagFile | undefined = json.file;
                if (!file?.path) break;
                this.libraryStubPaths.delete(file.path);
                const full = markRaw(new QTTrack(file, this.settings.value.quickTag));
                const idx = this.quickTag.value.tracks.findIndex(t => t.path === file.path);
                if (idx !== -1) {
                    this.quickTag.value.tracks[idx] = full;
                }
                const selIdx = this.quickTag.value.track.tracks.findIndex(t => t.path === file.path);
                if (selIdx !== -1 && !this.quickTag.value.track.isChanged()) {
                    const copy = new QTTrack(JSON.parse(JSON.stringify(full)), this.settings.value.quickTag);
                    if (this.quickTag.value.track.tracks.length === 1) {
                        this.quickTag.value.track.loadSingle(copy);
                    } else {
                        this.quickTag.value.track.tracks[selIdx] = copy;
                    }
                }
                break;
            }
            /*eslint-disable no-case-declarations*/
            case 'quickTagSaved':
                this.libraryStubPaths.delete(json.path);
                var i = this.quickTag.value.tracks.findIndex((t) => t.path == json.path);
                if (i != -1) {
                    this.quickTag.value.tracks[i] = markRaw(new QTTrack(json.file, this.settings.value.quickTag));
                } else {
                    // this.onError('quickTagSaved: Invalid track');
                }
                if (json.file) {
                    this.syncTrackMetadataInMemory(json.file);
                }
                this.quickTag.value.saving = Math.max(0, this.quickTag.value.saving - 1);
                this.onQuickTagEvent('quickTagSaved');

                break;
            case 'trackMetadataUpdated':
                if (json.file) {
                    const qtIdx = this.quickTag.value.tracks.findIndex(t => t.path === json.file.path);
                    if (qtIdx !== -1) {
                        this.quickTag.value.tracks[qtIdx] = markRaw(new QTTrack(json.file, this.settings.value.quickTag));
                    }
                    this.syncTrackMetadataInMemory(json.file);
                }
                break;
            case 'libraryDurationsUpdated':
                if (Array.isArray(json.updates) && json.updates.length > 0) {
                    const durMap = new Map<string, number>();
                    for (const u of json.updates) {
                        if (u?.path && u.durationSec > 0) durMap.set(u.path, u.durationSec);
                    }
                    if (durMap.size > 0) {
                        patchLibraryTracks(tr => durMap.has(tr.path), tr => ({ durationSec: durMap.get(tr.path)! }));
                        for (const tr of playlistState.value.tracks) {
                            const d = durMap.get(tr.path);
                            if (d !== undefined) tr.durationSec = d;
                        }
                    }
                }
                break;
            case 'quickTagSaveError':
                this.quickTag.value.saving = Math.max(0, this.quickTag.value.saving - 1);
                this.quickTagSaveHadError = true;
                if (!this.nextQTTrack && json.path) {
                    const orig = this.quickTag.value.tracks.find((t) => t.path == json.path);
                    if (orig) {
                        this.quickTag.value.track.loadSingle(new QTTrack(JSON.parse(JSON.stringify(orig)), this.settings.value.quickTag));
                    }
                }
                this.onError(json.message);
                break;
            case 'convertAudioDone':
                this.onConvertAudioDone(json);
                break;
            case 'imageFileRead': {
                // Only the latest request matters (the picker previews as the selection moves)
                if (json.path !== this.imageReadPath) break;
                const resolve = this.imageReadResolver;
                this.imageReadResolver = undefined;
                this.imageReadPath = undefined;
                resolve?.({ data: json.data ?? null, error: json.error ?? null });
                break;
            }
            case 'editFilePicked':
            case 'editLoaded':
            case 'editExportDone':
            case 'editMixdownDone':
            case 'editProjectsList':
            case 'editProjectLoaded':
            case 'editProjectSaved':
            case 'editAudioImported':
            case 'editKeyAnalyzed':
                this.onEditEvent(json);
                break;
            // Browser folder
            case 'quickTagFolder':
                this.onQuickTagBrowserEvent(json);
                break;
            case 'externalStorages':
                this.explorer.handleExplorerEvent(json);
                this.onQuickTagBrowserEvent(json);
                break;
            case 'explorerList':
            case 'explorerOpDone':
            case 'similarityRoots':
            case 'similarityRootRelinked':
            case 'similarityMissingRelocated':
                this.explorer.handleExplorerEvent(json);
                break;
            case 'transferSnapshot':
            case 'transferJobUpdated':
            case 'transferBatchSynced':
            case 'transferJobRemoved':
                this.transfers.handleTransferEvent(json);
                break;
            case 'libraryDuplicatePaths': {
                // A newer load replaced the duplicates request
                if (this.quickTag.value.pendingFilter !== 'duplicates') break;
                const items: { path: string; trackId: string }[] = json.items || [];
                this.withLibraryTracks(() => {
                    const byId = new Map(libraryState.tracks.map(tr => [tr.trackId, tr]));
                    const entries: [LibraryTrackItem, string][] = [];
                    for (const it of items) {
                        const tr = byId.get(it.trackId);
                        if (tr) entries.push([tr, it.path]);
                    }
                    this.showLibraryStubs(entries);
                });
                break;
            }
            case 'playlistTracks':
                this.playlists.handlePlaylistEvent(json);
                if (this.pendingQuickTagPlaylistId && json.nodeId === this.pendingQuickTagPlaylistId) {
                    this.pendingQuickTagPlaylistId = null;
                    const allTracks = json.tracks || [];
                    const paths = allTracks.filter((t: any) => t.available).map((t: any) => t.path);
                    const missingCount = allTracks.length - paths.length;
                    this.quickTag.value.wasLimited = false;
                    this.quickTag.value.loadedPath = `__playlist__:${json.nodeId}`;
                    if (missingCount > 0) {
                        Notify.create({
                            message: t('playlists.missingOnDisk', { count: missingCount }),
                            color: 'warning',
                            textColor: 'black',
                            position: 'top-right',
                            timeout: 3000,
                        });
                    }
                    if (paths.length > 0) {
                        this.pendingSpecialLoadedPath = `__playlist__:${json.nodeId}`;
                        this.lock.value.locked = true;
                        this.send('quickTagLoadFiles', {
                            paths,
                            separators: this.settings.value.quickTag.separators
                        });
                    } else {
                        this.pendingSpecialLoadedPath = null;
                        this.quickTag.value.tracks = [];
                    }
                }
                break;
            case 'playlistTree':
            case 'playlistNodeCreated':
            case 'playlistNodeUpdated':
            case 'playlistNodeDeleted':
            case 'playlistTracksAdded':
            case 'playlistItemsRemoved':
            case 'playlistItemsDuplicated':
            case 'playlistItemsReordered':
            case 'playlistM3uExported':
            case 'playlistM3uImported':
                this.playlists.handlePlaylistEvent(json);
                break;
            case 'trackCuesLoaded':
            case 'trackCuesSaved':
                this.onTrackCuesEvent(json);
                break;
            // Spotify
            case 'spotifyAuthorized':
                this.spotify.value.authorized = json.value;
                break;
            // Folder browser
            case 'folderBrowser':
                this.onFolderBrowserEvent(json);
                break;
            // Manual tag applied tags
            case 'manualTagApplied':
                this.manualTag.value._resolveSaving!(json);
                break;

            // Callback from config
            case 'configCallback':
                let response = json.response as ConfigCallbackResponse;
                switch (response.type) {
                    case 'empty':
                        break;
                    case 'error':
                        this.onError(response.error);
                        break;
                    case 'updateConfig':
                        if (['__proto__', 'constructor', 'prototype'].includes(json.platform)) {
                            console.error(`Invalid platform key: ${json.platform}`);
                            break;
                        }
                        Object.assign(this.config.value.custom[json.platform], response.config);
                        break;
                }
                break;
            // Platforms loaded
            case 'loadPlatforms':
                this.info.value.platforms = json.platforms;
                this.send('defaultCustomPlatformSettings');
                this.loadingPlatformsDialog!.hide();
                this.loadingPlatformsDialog = undefined;
                break;

            // Show repo dialog
            case 'repoManifest':
                Dialog.create({
                    component: PlatformsRepoVue,
                    componentProps: {
                        manifest: json.manifest
                    }
                });
                break;

            // Platform installed
            case 'installPlatform':
                let isOk = json.status == 'ok';
                Dialog.create({
                    title: isOk ? t('at.platformInstalledTitle') : t('at.platformInstallFailedTitle'),
                    message: isOk ? t('at.platformInstalledMsg') : translateError(json.error),
                    persistent: true,
                    cancel: false,
                    ok: {
                        color: 'primary'
                    }
                })
                .onOk(() => {
                    window.location.reload();
                });
                break;

            // Show notification
            case 'notify':
                Notify.create({
                    position: 'top-right',
                    timeout: 5000,
                    progress: true,
                    message: json.message
                });
                break

            // Debug
            default:
                // Tag editor
                if (hasPrefix(json, 'tagEditor')) {
                    this.onTagEditorEvent(json);
                    break;
                }
                // Renamer
                if (hasPrefix(json, 'renamer')) {
                    this.onRenamerEvent(json);
                    break;
                }
                // Loudness
                if (hasPrefix(json, 'loudness')) {
                    this.onLoudnessEvent(json);
                    break;
                }
                // Converter
                if (hasPrefix(json, 'converter')) {
                    this.onConverterEvent(json);
                    break;
                }
                // Analyzer
                if (hasPrefix(json, 'analyzer')) {
                    if (json.action === 'analyzerProgress' && json.status?.path) {
                        const simStatus = json.status.similarityStatus;
                        if (simStatus === 'computed' || simStatus === 'reused') {
                            markTrackAnalyzed(json.status.path);
                            for (const pt of playlistState.value.tracks) {
                                if (pt.path === json.status.path && !pt.analyzed) {
                                    pt.analyzed = true;
                                }
                            }
                        }
                    } else if (json.action === 'analyzerDone') {
                        registerLibraryEvents();
                        if (!json.stopped) {
                            loadAnalyzedPaths();
                            if (libraryState.tracks.length > 0) {
                                loadLibraryTracks();
                            }
                        }
                        if (libraryState.dashboard) {
                            loadLibraryDashboard();
                        }
                        if (!json.stopped && playlistState.value.selectedNodeId) {
                            this.playlists.selectNode(playlistState.value.selectedNodeId);
                        }
                    }
                    this.onAnalyzerEvent(json);
                    break;
                }
                // Repair
                if (hasPrefix(json, 'repair')) {
                    handleRepairSocketEvent(json);
                    if (json.action === 'repairDone' && !json.stopped && (json.fixedCount ?? 0) > 0) {
                        registerLibraryEvents();
                        loadLibraryTracks();
                        if (libraryState.dashboard) {
                            loadLibraryDashboard();
                        }
                        if (playlistState.value.selectedNodeId) {
                            this.playlists.selectNode(playlistState.value.selectedNodeId);
                        }
                    }
                    this.onRepairEvent(json);
                    break;
                }
                // Similarity
                if (json.action === 'similarityTrackScores') {
                    this.onSimilarityScoresEvent(json);
                    break;
                }
                if (hasPrefix(json, 'similarity')) {
                    this.onSimilarityEvent(json);
                    break;
                }
                // Discovery
                if (hasPrefix(json, 'discovery')) {
                    this.onDiscoveryEvent(json);
                    break;
                }
                // Library
                if (hasPrefix(json, 'library')) {
                    this.onLibraryEvent(json);
                    break;
                }
                // Stream platforms
                if (hasPrefix(json, 'stream')) {
                    this.onStreamEvent(json);
                    break;
                }
                // Stem separation
                if (hasPrefix(json, 'stems')) {
                    this.onStemsEvent(json);
                    break;
                }
                if (json.action === 'appUpdateStatus') {
                    this.onAppUpdateEvent(json);
                    break;
                }
                if (json.action === 'ytdlpVersion') {
                    this.onYtdlpVersionEvent(json);
                    break;
                }
                if (json.action === 'ytdlpUpdateResult') {
                    this.onYtdlpUpdateResult(json);
                    break;
                }

                console.log(`Unknown action: ${json.action}`);
                console.log(json);
                break;
        }
    }

    // Handle message from Webview/OS
    onOSMessage(json: any) {
        let route = router.currentRoute.value.path.substring(1).split('/')[0].toLowerCase();

        switch (json.action) {
            // Drag and drop path
            case 'browse':
                // Callback by route
                switch (route) {
                    case 'autotagger':
                        this.config.value.path = json.path;
                        break;
                    case 'audiofeatures':
                        this.onAudioFeaturesEvent(json);
                        break;
                    case 'quicktag':
                        this.settings.value.path = json.path;
                        this.loadQuickTag();
                        break;
                    case 'renamer':
                        this.onRenamerEvent(json);
                        break;
                    case 'loudness':
                        this.onLoudnessEvent(json);
                        break;
                    case 'converter':
                        this.onConverterEvent(json);
                        break;
                    case 'analyzer':
                        this.onAnalyzerEvent(json);
                        break;
                    case 'downloads':
                        this.settings.value.streamDownloadDir = json.path;
                        this.saveSettings(false);
                        break;
                    case 'edits':
                        this.settings.value.editsExportDir = json.path;
                        this.saveSettings(false);
                        break;
                    default:
                        this.settings.value.path = json.path;
                        break;
                }
                break;

            // Exit app
            case 'exit':
                // QT pending changes
                if (route == 'library' && this.quickTag.value.track.isChanged()) {
                    Dialog.create({
                        component: ExitDialog,
                        componentProps: {
                            isQt: true
                        },
                        persistent: true,
                        ok: false,
                        cancel: false,
                    });
                }
                // AT
                else if (this.lock.value.locked && !this.taggerStatus.value.done) {
                    Dialog.create({
                        component: ExitDialog,
                        componentProps: {
                            isQt: false
                        },
                        persistent: true,
                        ok: false,
                        cancel: false,
                    });
                }
                // Active detached transfers
                else if (this.transfers.hasActiveJobs()) {
                    Dialog.create({
                        component: ExitDialog,
                        componentProps: {
                            isQt: false,
                            activeTransfers: this.transfers.activeJobsCount(),
                        },
                        persistent: true,
                        ok: false,
                        cancel: false,
                    });
                }
                // Exit anyway
                else {
                    try {
                        // @ts-ignore
                        window.ipc.postMessage('exit');
                    } catch (e) {
                        this.send('exit');
                    }
                }
                break;
            default:
                console.log(`Unknown OS action: ${json}`);
                break;
        }
    }

    // Open URL in external browser
    url(url: string) {
        this.send('browser', {url});
    }

    imageReadResolver?: (r: { data: string | null; error: string | null }) => void;
    imageReadPath?: string;

    /** Read an image file chosen in the in-app picker; resolves with a data URL. A newer
     *  request supersedes one still waiting (resolved with no data). */
    readImageFile(path: string): Promise<{ data: string | null; error: string | null }> {
        this.imageReadResolver?.({ data: null, error: null });
        return new Promise((resolve) => {
            this.imageReadResolver = resolve;
            this.imageReadPath = path;
            this.send('readImageFile', { path });
        });
    }

    // Open native folder browser
    browse(context: string, path?: string) {
        if (this.settings.value.nonNativeBrowser) {
            this.folderBrowser.value.context = context;
            if (path)
                this.folderBrowser.value.basePath = path;
            this.folderBrowser.value.open = true;
            return;
        }
        this.send('browse', { context, path });        
    }

    // onBrowse event
    onBrowse(json: BrowseEvent) {
        // Autotagger path
        if (json.context == 'at')
            this.config.value.path = json.path;
        // Quicktag path
        if (json.context == 'qt') {
            this.settings.value.path = json.path;
            this.onQuickTagBrowserEvent({action: 'pathUpdate'});
            this.loadQuickTag();
        }
        // Audio features path
        if (json.context == 'af')
            this.onAudioFeaturesEvent(json);
        // Renamer
        if (json.context == 'rn' || json.context == 'rnOutput')
            this.onRenamerEvent(json)
        // Loudness
        if (json.context == 'ln')
            this.onLoudnessEvent(json);
        if (json.context == 'cv' || json.context == 'cvOutput')
            this.onConverterEvent(json);
        if (json.context == 'an')
            this.onAnalyzerEvent(json);
        if (json.context == 'rp') {
            handleRepairSocketEvent(json);
            this.onRepairEvent(json);
        }
        // Stream downloads folder
        if (json.context == 'dl') {
            this.settings.value.streamDownloadDir = json.path;
            this.saveSettings(false);
        }
        // Edits export folder
        if (json.context == 'edits') {
            this.settings.value.editsExportDir = json.path;
            this.saveSettings(false);
        }
    }

    // Save settings to file
    saveSettings(notif = true) {
        this.settings.value.saveATProfile(this.settings.value.autoTaggerProfile, this.config.value);
        // Very dirty way to clone a dict, but eh
        this.settings.value.autoTaggerConfig = JSON.parse(JSON.stringify(this.config.value));
        this.settings.value.volume = this.player.value.volume;
        // Save
        this.send("saveSettings", {settings: JSON.parse(JSON.stringify(this.settings.value))});
        // Notification
        if (notif)
            Notify.create({
                message: t('settings.saved'),
                color: 'primary',
                textColor: 'black',
                timeout: 500,
                position: 'top-right'
            });
    }

    // Load settings from JSON
    loadSettings(data: any) {
        this.settings.value = Settings.fromJson(data);
        
        // AT config (nested)
        this.config.value.loadSettings(this.settings.value.autoTaggerConfig);
 
        // Restore specific
        this.player.value.volume = this.settings.value.volume??0.5;
        this.player.value.audio.volume = this.player.value.volume;
        this.player.value.setVolume(this.player.value.volume);
        setCssVar('primary', this.settings.value.primaryColor??'#00D2BF');
        this.spotify.value.clientId = this.settings.value.audioFeatures.spotifyClientId;
        this.spotify.value.clientSecret = this.settings.value.audioFeatures.spotifyClientSecret;

        // Migrate to enable subgenres
        for (let i=0; i<this.settings.value.quickTag.genres.length; i++) {
            if (!this.settings.value.quickTag.genres[i].subgenres) {
                this.settings.value.quickTag.genres[i]['subgenres'] = [];
            }
        }
    }

    // Load autotagger profile
    loadATProfile(name: string) {
        let profile = this.settings.value.autoTaggerProfiles.find(p => p.name == name);
        if (profile == null) throw Error('Invalid profile');

        this.config.value.loadSettings(profile.config);
        this.settings.value.autoTaggerProfile = name;
        // Update custom values in case
        this.send('defaultCustomPlatformSettings');
    }

    // Load quicktag track
    loadQTTrack(track?: QTTrack, force = false) {
        // Check for unsaved changes
        if (force || !this.quickTag.value.track.isChanged()) {
            if (!track && !this.nextQTTrack)
                return;
            if (!track)
                track = this.quickTag.value.tracks.find(t => t.path == this.nextQTTrack!.path);

            const samePlayerTrack = !!track && this.player.value.path === track.path;

            // For autoplay
            if (!samePlayerTrack && this.player.value.playing)
                this.player.value.wasPlaying = true;

            this.quickTag.value.track.loadSingle(new QTTrack(JSON.parse(JSON.stringify(track)), this.settings.value.quickTag));
            if (track && this.libraryStubPaths.has(track.path)) {
                this.libraryStubPaths.delete(track.path);
                this.send('quickTagLoadTrack', {
                    path: track.path,
                    separators: this.settings.value.quickTag.separators,
                });
            }
            if (!samePlayerTrack) {
                this.player.value.loadTrack(track!.path);
            }
            this.nextQTTrack = undefined;
            return;
        }
        // Prompt for unsaved changes
        this.nextQTTrack = track;
        this.onQuickTagEvent('onUnsavedChanges');
    }

    /// Load AT platforms
    loadPlatforms() {
        this.send('loadPlatforms');
        this.loadingPlatformsDialog = Dialog.create({
            title: t('at.loadingPlatforms'),
            progress: {
                color: 'primary'
            },
            persistent: true,
            ok: false,
            cancel: false,
        });
    }

    addQTTrack(track: QTTrack) {
        this.quickTag.value.track.addTrack(new QTTrack(JSON.parse(JSON.stringify(track)), this.settings.value.quickTag));
        if (this.libraryStubPaths.has(track.path)) {
            this.libraryStubPaths.delete(track.path);
            this.send('quickTagLoadTrack', {
                path: track.path,
                separators: this.settings.value.quickTag.separators,
            });
        }
    }

    /// Add or remove a track to the multitrack
    toggleQTTrack(track: QTTrack) {
        if (this.quickTag.value.track.getTrack(track.path)) {
            this.quickTag.value.track.removeTrack(track);
            return;
        }
        this.addQTTrack(track);
    }

    // Save quickTagTrack
    async saveQTTrack(): Promise<boolean> {
        this.quickTagSaveHadError = false;
        let changes = this.quickTag.value.track.getOutputs();
        for (const change of changes) {
            this.quickTag.value.saving += 1;
            this.send('quickTagSave', { changes: change });
        }
        await this.quickTag.value.waitForSave();
        return !this.quickTagSaveHadError;
    }


    // Quicktag
    loadQuickTag(playlist?: Playlist, limit?: boolean) { 
        const currentPath = this.settings.value.path;
        if (!playlist && currentPath && libraryState.scanning && libraryState.scanningRoots.some(r => pathsOverlap(r, currentPath))) {
            Notify.create({
                message: t('notify.libraryScanningFolder'),
                color: 'warning',
                textColor: 'black',
                position: 'top-right',
                timeout: 3200,
            });
            return;
        }
        const effectiveLimit = limit !== undefined
            ? limit
            : (currentPath ? !this.quickTag.value.expandedPaths.has(currentPath) : true);

        if (!playlist && currentPath && limit === false) {
            this.quickTag.value.expandedPaths.add(currentPath);
            const folderName = currentPath.split(/[\\/]/).filter(Boolean).pop() || currentPath;
            this.quickTag.value.loadJobs = this.quickTag.value.loadJobs.filter(
                j => !(j.scanning && j.path === currentPath)
            );
            this.quickTag.value.loadJobs.push({
                jobId: `pending:${currentPath}`,
                path: currentPath,
                folderName,
                paused: false,
                loaded: 0,
                total: 0,
                scanning: true,
            });
        }

        // Loading
        if (playlist || currentPath) {
            this.lock.value.locked = true;
            if (playlist || effectiveLimit) {
                this.quickTag.value.tracks = [];
            }
        }

        // Load playlist
        if (playlist) {
            this.send('quickTagLoad', { playlist: toUIPlaylist(playlist), separators: this.settings.value.quickTag.separators });
            this.quickTag.value.wasLimited = false;
            return;
        }

        // Load by path
        if (currentPath) {
            this.quickTag.value.loadedPath = currentPath;
            this.lock.value.locked = true;
            this.send('quickTagLoad', {
                path: currentPath,
                recursive: this.settings.value.quickTag.recursive,
                separators: this.settings.value.quickTag.separators,
                limit: effectiveLimit
            });
            this.saveSettings(false);
            // Save limit info
            this.quickTag.value.wasLimited = effectiveLimit;
        }
    }

    isTrackSaved(path?: string): boolean {
        if (!path) return false;
        return this.settings.value.savedTracks.includes(path);
    }

    /// Sync all edited track metadata in-memory across Library and Playlists immediately
    syncTrackMetadataInMemory(file: QuickTagFile) {
        if (!file?.path) return;
        const artistStr = Array.isArray(file.artists) ? file.artists.join(', ') : '';
        const genreStr = Array.isArray(file.genres) ? file.genres.join(', ') : '';
        const durSec = file.duration && file.duration > 0 ? file.duration / 1000 : undefined;
        const tags = (file.tags || {}) as Record<string, string[]>;
        const firstRaw = (keys: string[]): string => {
            for (const k of keys) {
                const v = tags[k];
                if (Array.isArray(v)) {
                    const joined = v.map(s => String(s || '').trim()).filter(Boolean).join(', ');
                    if (joined) return joined;
                }
            }
            return '';
        };
        const mood = firstRaw(['1T_MOOD', 'MOOD', 'TMOO', '©moo']);
        const comments = firstRaw(['COMM', 'COMMENT', '©cmt', 'COMMENTS']);
        const album = firstRaw(['TALB', 'ALBUM', '©alb']);
        const rating = typeof file.rating === 'number' && file.rating > 0 ? file.rating : null;

        patchLibraryTracks(tr => tr.path === file.path, tr => ({
            title: file.title || tr.title,
            artist: artistStr,
            album,
            genre: genreStr,
            year: file.year ?? null,
            bpm: file.bpm ?? null,
            key: file.key ?? null,
            mood,
            comments,
            rating,
            ...(durSec !== undefined ? { durationSec: durSec } : {}),
        }));
        for (const tr of playlistState.value.tracks) {
            if (tr.path === file.path) {
                tr.title = file.title || tr.title;
                tr.artist = artistStr;
                tr.album = album;
                tr.genre = genreStr;
                tr.bpm = file.bpm ?? null;
                tr.key = file.key ?? null;
                tr.mood = mood;
                tr.comments = comments;
                tr.rating = rating;
                if (durSec !== undefined) tr.durationSec = durSec;
            }
        }
        if (libraryState.dashboard) {
            if (router.currentRoute.value.path.startsWith('/library')) {
                loadLibraryDashboard();
            } else {
                libraryState.dashboard = null;
            }
        }
    }

    toggleSavedTrack(path?: string) {
        if (!path) return;
        const idx = this.settings.value.savedTracks.indexOf(path);
        if (idx >= 0) {
            this.settings.value.savedTracks.splice(idx, 1);
            if (this.quickTag.value.loadedPath === '__saved__') {
                this.quickTag.value.tracks = this.quickTag.value.tracks.filter(t => t.path !== path);
            }
        } else {
            this.settings.value.savedTracks.unshift(path);
        }
        this.saveSettings(false);
    }

    loadSavedTracks() {
        this.pendingSpecialLoadedPath = '__saved__';
        this.lock.value.locked = true;
        this.quickTag.value.wasLimited = false;
        this.send('quickTagLoadFiles', {
            paths: this.settings.value.savedTracks,
            separators: this.settings.value.quickTag.separators,
            path: '__saved__'
        });
    }

    loadLibraryTracksInQuickTag(filter: LibraryQuickFilter | null = null) {
        // Field filters ("no genre", …) are applied by the Tag view on top of the whole library
        this.quickTag.value.pendingFilter = filter;
        if (filter === 'duplicates') {
            // Copies share one track row, so the backend resolves every duplicate file path.
            // Mark the library as loaded now so opening Tag doesn't load the default folder meanwhile.
            this.quickTag.value.loadedPath = '__library__';
            this.quickTag.value.tracks = [];
            this.quickTag.value.failed = [];
            this.lock.value.locked = true;
            this.send('libraryDuplicatePaths');
            return;
        }
        this.withLibraryTracks(() => {
            const entries: [LibraryTrackItem, string][] = [];
            for (const item of libraryState.tracks) {
                if (!item.available) continue;
                entries.push([item, item.path]);
            }
            this.showLibraryStubs(entries);
        });
    }

    /** Runs `fn` once the library track list is in memory, loading it first if needed. */
    private withLibraryTracks(fn: () => void) {
        if (libraryState.tracks.length > 0) {
            fn();
            return;
        }
        registerLibraryEvents();
        loadLibraryTracks();
        const timer = setInterval(() => {
            if (!libraryState.loading) {
                clearInterval(timer);
                fn();
            }
        }, 80);
    }

    /** Fills Tag with library metadata (no tag reads), one row per `[track, file path]`. */
    private showLibraryStubs(entries: [LibraryTrackItem, string][]) {
        this.libraryStubPaths.clear();
        const qtSettings = this.settings.value.quickTag;
        const mapped: QTTrack[] = [];
        for (const [item, path] of entries) {
            const ext = (path.split('.').pop() || 'mp3').toLowerCase();
            const format = (
                ['flac', 'aiff', 'mp3', 'mp4', 'wav', 'ogg'].includes(ext)
                    ? ext
                    : ext === 'aif'
                        ? 'aiff'
                        : ext === 'm4a'
                            ? 'mp4'
                            : 'mp3'
            ) as QuickTagFile['format'];
            const genres = item.genre
                ? item.genre.split(',').map(g => g.trim()).filter(Boolean)
                : [];
            const filename = path.split(/[\\/]/).pop() || item.filename;
            const qtf: QuickTagFile = {
                path,
                format,
                title: item.title || filename.replace(/\.[^.]+$/, ''),
                artists: item.artist ? [item.artist] : [],
                genres,
                bpm: item.bpm ?? null,
                rating: 0,
                tags: {},
                year: null,
                key: item.key ?? null,
                duration: item.durationSec > 0 ? Math.round(item.durationSec * 1000) : null,
                bitrate: null,
                sampleRate: null,
                bitDepth: null,
                channels: null,
                fileSize: null,
                modifiedAt: null,
            };
            this.libraryStubPaths.add(path);
            mapped.push(markRaw(new QTTrack(qtf, qtSettings)));
        }
        this.pendingSpecialLoadedPath = null;
        this.lock.value.locked = false;
        this.quickTag.value.loadedPath = '__library__';
        this.quickTag.value.tracks = mapped;
        this.quickTag.value.failed = [];
        this.quickTag.value.wasLimited = false;
        this.onQuickTagEvent('quickTagLoad');
    }

    loadPlaylistInQuickTag(nodeId: string) {
        this.pendingQuickTagPlaylistId = nodeId;
        this.playlists.selectNode(nodeId);
    }

    private syncSavedTracksWithExplorerOp(op: string, pairs: [string, string][], deleted: string[]) {
        let changed = false;
        if ((op === 'move' || op === 'rename') && pairs.length > 0) {
            this.settings.value.savedTracks = this.settings.value.savedTracks.map((saved) => {
                for (const [oldP, newP] of pairs) {
                    if (saved === oldP) {
                        changed = true;
                        return newP;
                    }
                    const sep = oldP.includes('\\') ? '\\' : '/';
                    const prefix = oldP.endsWith('/') || oldP.endsWith('\\') ? oldP : `${oldP}${sep}`;
                    if (saved.startsWith(prefix)) {
                        changed = true;
                        const newSep = newP.includes('\\') ? '\\' : '/';
                        const newPrefix = newP.endsWith('/') || newP.endsWith('\\') ? newP : `${newP}${newSep}`;
                        return `${newPrefix}${saved.slice(prefix.length)}`;
                    }
                }
                return saved;
            });
        } else if ((op === 'delete' || op === 'deletePermanent') && deleted.length > 0) {
            const before = this.settings.value.savedTracks.length;
            this.settings.value.savedTracks = this.settings.value.savedTracks.filter((saved) => {
                return !deleted.some((del) => {
                    if (saved === del) return true;
                    const prefix = del.endsWith('/') || del.endsWith('\\') ? del : `${del}/`;
                    return saved.startsWith(prefix);
                });
            });
            if (this.settings.value.savedTracks.length !== before) {
                changed = true;
            }
        }
        if (changed) {
            this.saveSettings(false);
        }
    }

    /// Stop the tagging process
    stopTagging() {
        this.send('stopTagging');
    }

    /// Stop the loudness analysis
    stopLoudness() {
        this.send('loudnessStop');
    }

    // Handle keydown event for keyboard bindings
    handleKeyDown(event: KeyboardEvent) {
        // Space is always Play/Pause on Quick Tag when a track is loaded
        if (event.code == "Space" && router.currentRoute.value.path.startsWith('/tag') && (this.player.value.path || this.quickTag.value.track.hasTracks())) {
            if (this.player.value.playing)
                this.player.value.pause();
            else
                this.player.value.play();
            return true;
        }

        // M toggles bookmark/saved status for the track currently loaded in the player
        if (event.code == "KeyM" && !event.ctrlKey && !event.metaKey && !event.altKey && this.player.value.path) {
            this.toggleSavedTrack(this.player.value.path);
            return true;
        }

        // QT Keybinds (only active on Quick Tag route)
        if (router.currentRoute.value.path.startsWith('/tag') && (this.quickTag.value.track.hasTracks() || this.quickTag.value.tracks.length > 0)) {
            // Arrow keys
            if (event.key.startsWith('Arrow') || event.code.startsWith('Arrow')) {
                if (this.quickTag.value.track.hasTracks()) {
                    // Seek audio
                    if (event.key == 'ArrowLeft' || event.code == 'ArrowLeft') {
                        let pos = this.player.value.position - 10000;
                        if (pos < 0)
                            this.player.value.seek(0);
                        else
                            this.player.value.seek(pos)
                    }
                    // Seek forward
                    if (event.key == 'ArrowRight' || event.code == 'ArrowRight') {
                        let pos = this.player.value.position + 30000;
                        if (pos > this.player.value.duration)
                            this.player.value.seek(this.player.value.duration);
                        else
                            this.player.value.seek(pos);
                    }
                }

                // Skip tracks using arrow keys (hold Alt/Option or Ctrl/Cmd to jump 10 tracks)
                const step = (event.altKey || event.ctrlKey || event.metaKey) ? 10 : 1;
                if (event.key == 'ArrowUp' || event.code == 'ArrowUp') {
                    this.onQuickTagEvent(event.shiftKey && this.quickTag.value.track.hasTracks() ? 'addTrack' : 'changeTrack', { offset: -step });
                }
                if (event.key == 'ArrowDown' || event.code == 'ArrowDown') {
                    this.onQuickTagEvent(event.shiftKey && this.quickTag.value.track.hasTracks() ? 'addTrack' : 'changeTrack', { offset: step });
                }
                return true;
            }

            // Optional H/J/K/L Vim-style navigation (H = left, J = down, K = up, L = right)
            {
                if (event.code == 'KeyH' && !event.altKey && this.quickTag.value.track.hasTracks()) {
                    const pos = this.player.value.position - 10000;
                    this.player.value.seek(pos < 0 ? 0 : pos);
                    return true;
                }
                if (event.code == 'KeyL' && !event.altKey && this.quickTag.value.track.hasTracks()) {
                    const pos = this.player.value.position + 30000;
                    this.player.value.seek(pos > this.player.value.duration ? this.player.value.duration : pos);
                    return true;
                }
                const isJ = event.code == 'KeyJ' || event.key == 'j' || event.key == 'J' || event.key == '∆' || (event as any).keyCode === 74;
                const isK = event.code == 'KeyK' || event.key == 'k' || event.key == 'K' || event.key == '˚' || (event as any).keyCode === 75;
                if (isJ || isK) {
                    const step = (event.altKey || event.ctrlKey || event.metaKey) ? 10 : 1;
                    const offset = isK ? -step : step;
                    this.onQuickTagEvent(event.shiftKey && this.quickTag.value.track.hasTracks() ? 'addTrack' : 'changeTrack', { offset });
                    return true;
                }
            }
            
            // Play pause
            if (event.code == "Space") {
                if (this.player.value.playing)
                    this.player.value.pause();
                else 
                    this.player.value.play();
                return true;
            }

            // Save
            if (event.code == "KeyS" && (event.ctrlKey || event.metaKey)) {
                this.saveQTTrack().then(() => {
                    Notify.create({
                        message: t('qt.trackSaved'),
                        timeout: 3000,
                        position: 'top-right'
                    });
                });
                return true;
            }

            // Note tag
            if (Keybind.check(event, this.settings.value.quickTag.noteTag.keybind)) {
                this.onQuickTagEvent('onNoteTag');
            }

            // Moods
            this.settings.value.quickTag.moods.forEach((mood) => {
                if (Keybind.check(event, mood.keybind)) {
                    this.quickTag.value.track!.mood = mood.mood;
                }
            });
            // Genres
            this.settings.value.quickTag.genres.forEach((genre) => {
                if (Keybind.check(event, genre.keybind)) {
                    this.quickTag.value.track!.toggleGenre(genre.genre);
                }
            });

            // Energy
            for (let i=0; i<5; i++) {
                if (Keybind.check(event, this.settings.value.quickTag.energyKeys[i])) {
                    this.quickTag.value.track.energy = i+1;
                    return true;
                }
            }

            // Custom values
            this.settings.value.quickTag.custom.forEach((tag, tagIndex) => {
                for (let i=0; i<tag.values.length; i++) {
                    if (Keybind.check(event, tag.values[i].keybind)) {
                        this.quickTag.value.track!.toggleCustom(tagIndex, tag.values[i].val);
                    }
                }
            });

            // Delete tracks
            if ((event.code == "Delete" && (event.ctrlKey || event.metaKey)) || (event.code == 'Backspace' && (event.ctrlKey || event.metaKey))) {
                this.onQuickTagEvent('onDeleteTrack');
            }

            return true;
        }

        // Tag editor save
        if (event.code == "KeyS" && (event.ctrlKey || event.metaKey) && this.onTagEditorEvent) {
            this.onTagEditorEvent({action: '_tagEditorSave'});
            return true;
        }

        return false;
    }
    
}

interface AppInfo {
    version: string;
    os: string;
    arch: string;
    customPlatformCompat: number;
    ready: boolean;
    platforms: AutotaggerPlatform[];
    renamerDocs: any,
    commit: string,
    workDir: string,
    dataDir: string,
    systemDirs?: { music?: string, downloads?: string, documents?: string, desktop?: string, defaultStreamDir?: string, defaultEditsDir?: string },
    startContext: { serverMode: boolean, expose: boolean, startPath?: string, browser: boolean },
    log?: string,
}

class FolderBrowser {
    open: boolean = false;
    basePath: string = '/';
    context?: string;
}

export interface BrowseEvent {
    path: string;
    context?: string | null;
    action: 'browse';
}


/// Get OneTagger instance
function get1t(): OneTagger {
    return new OneTagger();
}

export { OneTagger, get1t };