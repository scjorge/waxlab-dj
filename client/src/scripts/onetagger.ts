// `$1t`: a thin facade over the stores in `../stores` (CLAUDE.md, Frontend). The state and the logic
// live in the stores; this keeps the screens' `$1t.x` working while they move to importing the
// stores directly. Server messages go through `events` (`./events`).
import type { Send } from './protocol';
import * as connection from '../stores/connection';
import * as app from '../stores/app';
import * as settingsStore from '../stores/settings';
import * as autotagger from '../stores/autotagger';
import * as playerStore from '../stores/player';
import * as qt from '../stores/quicktag';
import * as files from '../stores/files';
import * as toolJobs from '../stores/toolJobs';
import * as standardize from '../stores/standardize';
import * as exportStore from '../stores/export';
import * as trackWavesStore from '../stores/trackWaves';
import * as keyboard from '../stores/keyboard';
import { onOSMessage } from '../stores/os';

export type { BrowseEvent } from '../stores/app';

class OneTagger {
    // State (the same refs the stores hold)
    info = app.info;
    lock = app.lock;
    spotify = app.spotify;
    helpDialog = app.helpDialog;
    folderBrowser = app.folderBrowser;
    editPath = app.editPath;
    editProjectId = app.editProjectId;
    editViewStates = app.editViewStates;
    settings = settingsStore.settings;
    config = autotagger.config;
    taggerStatus = autotagger.taggerStatus;
    autoTaggerPlaylist = autotagger.autoTaggerPlaylist;
    player = playerStore.player;
    quickTag = qt.quickTag;
    explorerState = files.explorerState;
    explorer = files.explorer;
    transferState = files.transferState;
    transfers = files.transfers;
    playlistState = files.playlistState;
    playlists = files.playlists;

    // Actions
    send: Send = connection.send;
    onError = app.onError;
    url = app.url;
    readImageFile = app.readImageFile;
    browse = app.browse;
    onBrowse = app.onBrowse;
    onOSMessage = onOSMessage;
    saveSettings = settingsStore.saveSettings;
    loadSettings = settingsStore.loadSettings;
    loadATProfile = autotagger.loadATProfile;
    loadPlatforms = autotagger.loadPlatforms;
    stopTagging = autotagger.stopTagging;
    loadQTTrack = qt.loadQTTrack;
    addQTTrack = qt.addQTTrack;
    toggleQTTrack = qt.toggleQTTrack;
    saveQTTrack = qt.saveQTTrack;
    loadQuickTag = qt.loadQuickTag;
    isTrackSaved = qt.isTrackSaved;
    syncTrackMetadataInMemory = qt.syncTrackMetadataInMemory;
    toggleSavedTrack = qt.toggleSavedTrack;
    loadSavedTracks = qt.loadSavedTracks;
    loadLibraryTracksInQuickTag = qt.loadLibraryTracksInQuickTag;
    loadPlaylistInQuickTag = qt.loadPlaylistInQuickTag;
    handleKeyDown = keyboard.handleKeyDown;

    stopLoudness() {
        connection.send('loudnessStop');
    }

    // Callbacks between screens (one owner each), kept in the stores
    get onQuickTagEvent() { return qt.quickTagHooks.onQuickTagEvent; }
    set onQuickTagEvent(f) { qt.quickTagHooks.onQuickTagEvent = f; }
    get quickTagUnfocus() { return qt.quickTagHooks.quickTagUnfocus; }
    set quickTagUnfocus(f) { qt.quickTagHooks.quickTagUnfocus = f; }
    get pendingQuickTagTool() { return qt.quickTagHooks.pendingQuickTagTool; }
    set pendingQuickTagTool(v) { qt.quickTagHooks.pendingQuickTagTool = v; }
    get onLocalAudioPlay() { return playerStore.playerHooks.onLocalAudioPlay; }
    set onLocalAudioPlay(f) { playerStore.playerHooks.onLocalAudioPlay = f; }
    get onPlayerTrackEnded() { return playerStore.playerHooks.onPlayerTrackEnded; }
    set onPlayerTrackEnded(f) { playerStore.playerHooks.onPlayerTrackEnded = f; }
    get tagEditorSave() { return keyboard.keyboardHooks.tagEditorSave; }
    set tagEditorSave(f) { keyboard.keyboardHooks.tagEditorSave = f; }
}

let instance: OneTagger | undefined;

/** Start the app side: store listeners, the connection, the keyboard (once) */
function start(): OneTagger {
    const $1t = new OneTagger();
    instance = $1t;
    app.registerAppEvents();
    settingsStore.registerSettingsEvents();
    autotagger.registerAutotaggerEvents();
    playerStore.registerPlayerEvents();
    qt.registerQuickTagEvents();
    files.registerFilesEvents();
    toolJobs.registerToolJobsEvents();
    standardize.registerStandardizeEvents();
    exportStore.registerExportEvents();
    trackWavesStore.registerTrackWavesEvents();
    connection.connect({
        onError: app.onError,
        onOpen: () => {
            // Load initial data
            connection.send('loadSettings');
            setTimeout(() => {
                connection.send('init');
                files.transfers.requestList();
                connection.send('spotifyAuthorized');
                setTimeout(() => autotagger.loadPlatforms(), 25);
            }, 100);
        },
    });
    keyboard.installKeyboard();
    return $1t;
}

/** The `$1t` facade (starts the app side on first use) */
function get1t(): OneTagger {
    return instance ?? start();
}

export { OneTagger, get1t };
