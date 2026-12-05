use anyhow::Error;
use axum::extract::ws::{Message, WebSocket};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use waxlab_loudness::LoudnessConfig;
use waxlab_platforms::spotify::Spotify;
use waxlab_player::AudioPlayer;
use waxlab_playlist::UIPlaylist;
use waxlab_renamer::RenamerConfig;
use waxlab_stream::spotify::PlayerCommand;
use waxlab_stream::{CollectionKind, Platform, StreamTrack};
use waxlab_tag::{TagChanges, TagSeparators};
use waxlab_tagger::{TaggerConfig, TrackMatch};

use crate::dialogs;
use crate::StartContext;
use waxlab_app::autotag::{self, TaggerConfigs};
use waxlab_app::repair::{self, RepairConfig};
use waxlab_app::{converter, edit, explorer, library, loudness, playlists, renamer, tags, transfer};
use waxlab_app::{player, stream, system};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
enum Action {
    Init,
    Exit,
    SaveSettings {
        settings: Value,
    },
    LoadSettings,
    DefaultCustomPlatformSettings,
    Browse {
        path: Option<String>,
        context: Option<String>,
    },
    Browser {
        url: String,
    },
    OpenSettingsFolder,
    OpenFolder {
        path: PathBuf,
    },
    OpenFile {
        path: PathBuf,
    },
    RevealFile {
        path: PathBuf,
    },
    #[serde(rename_all = "camelCase")]
    ConvertAudio {
        path: PathBuf,
        format: String,
        delete_original: bool,
    },
    EditPickFile,
    ReadImageFile {
        path: String,
    },
    EditLoad {
        path: PathBuf,
    },
    #[serde(rename_all = "camelCase")]
    EditAnalyzeKey {
        path: PathBuf,
        clip_id: String,
    },
    EditExport(edit::ExportRequest),
    EditMixdown(edit::MixdownRequest),
    EditListProjects,
    #[serde(rename_all = "camelCase")]
    EditCreateProject {
        name: String,
        copy_audio: bool,
    },
    EditLoadProject {
        id: String,
    },
    EditSaveProject {
        project: Value,
    },
    EditRenameProject {
        id: String,
        name: String,
    },
    EditDeleteProject {
        id: String,
    },
    #[serde(rename_all = "camelCase")]
    EditImportAudio {
        project_id: String,
        path: PathBuf,
        copy_audio: bool,
    },
    DeleteFiles {
        paths: Vec<String>,
    },
    GetLog,
    AppSelfUpdate {
        url: String,
    },
    GeneratePlaylist {
        paths: Vec<String>,
    },

    LoadPlatforms,
    StartTagging {
        config: TaggerConfigs,
        playlist: Option<UIPlaylist>,
    },
    StopTagging,
    ConfigCallback {
        config: Value,
        platform: String,
        id: String,
    },
    RepoManifest,
    #[serde(rename_all = "camelCase")]
    InstallPlatform {
        id: String,
        version: String,
        is_native: bool,
    },

    Waveform {
        path: PathBuf,
    },
    PlayerLoad {
        path: PathBuf,
    },
    PlayerPlay,
    PlayerPause,
    PlayerSeek {
        pos: u64,
    },
    PlayerVolume {
        volume: f32,
    },
    PlayerStop,

    QuickTagLoad {
        path: Option<String>,
        playlist: Option<UIPlaylist>,
        recursive: Option<bool>,
        separators: TagSeparators,
        limit: Option<bool>,
    },
    QuickTagLoadFiles {
        paths: Vec<PathBuf>,
        separators: TagSeparators,
        path: Option<String>,
    },
    QuickTagLoadTrack {
        path: PathBuf,
        separators: TagSeparators,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadPause {
        job_id: String,
        paused: bool,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadCancel {
        job_id: String,
    },
    QuickTagSave {
        changes: TagChanges,
    },
    QuickTagFolder {
        path: Option<String>,
        subdir: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    SpotifyAuthorize {
        client_id: String,
        client_secret: String,
    },
    SpotifyAuthorized,

    TagEditorFolder {
        path: Option<String>,
        subdir: Option<String>,
        recursive: Option<bool>,
    },
    TagEditorLoad {
        path: PathBuf,
    },
    TagEditorSave {
        changes: TagChanges,
    },

    RenamerSyntaxHighlight {
        template: String,
    },
    RenamerAutocomplete {
        template: String,
    },
    RenamerPreview {
        config: RenamerConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    RenamerStart {
        config: RenamerConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },

    FolderBrowser {
        path: PathBuf,
        child: String,
        base: bool,
    },
    ExternalStorages,

    #[serde(rename_all = "camelCase")]
    ExplorerList {
        path: Option<String>,
        show_hidden: Option<bool>,
        pane_id: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerCopy {
        sources: Vec<PathBuf>,
        dest_dir: PathBuf,
        overwrite: Option<bool>,
        pane_id: Option<String>,
        conflict_policy: Option<waxlab_transfer::ConflictPolicy>,
        verify_checksum: Option<bool>,
        sanitize_fat_names: Option<bool>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerMove {
        sources: Vec<PathBuf>,
        dest_dir: PathBuf,
        overwrite: Option<bool>,
        pane_id: Option<String>,
        conflict_policy: Option<waxlab_transfer::ConflictPolicy>,
        verify_checksum: Option<bool>,
        sanitize_fat_names: Option<bool>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerDelete {
        paths: Vec<PathBuf>,
        permanent: Option<bool>,
        pane_id: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerRename {
        path: PathBuf,
        new_name: String,
        pane_id: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerMkdir {
        parent: PathBuf,
        name: String,
        pane_id: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerDuplicate {
        sources: Vec<PathBuf>,
        pane_id: Option<String>,
        conflict_policy: Option<waxlab_transfer::ConflictPolicy>,
        verify_checksum: Option<bool>,
        sanitize_fat_names: Option<bool>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerReveal {
        path: PathBuf,
    },

    TransferList,
    #[serde(rename_all = "camelCase")]
    TransferPause {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferResume {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferCancel {
        job_id: String,
        cleanup_partial: Option<bool>,
    },
    #[serde(rename_all = "camelCase")]
    TransferRetryFailed {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferPrioritize {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferDismiss {
        job_id: String,
    },
    TransferClearFinished,
    #[serde(rename_all = "camelCase")]
    TransferMarkUiSynced {
        job_id: String,
    },

    ManualTag {
        config: TaggerConfig,
        path: PathBuf,
    },
    ManualTagApply {
        matches: Vec<TrackMatch>,
        path: PathBuf,
        config: TaggerConfig,
    },

    LoudnessStart {
        config: LoudnessConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    LoudnessStop,

    ConverterStart {
        config: converter::ConverterConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    ConverterStop,
    RenamerStop,

    AnalyzerStart {
        config: waxlab_app::analyzer::AnalyzerConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    AnalyzerStop,

    RepairStart {
        config: RepairConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    RepairStop,

    StemsListModels,
    #[serde(rename_all = "camelCase")]
    StemsCheckCache {
        path: PathBuf,
        model_id: String,
    },
    StemsSeparate(waxlab_app::stems::SeparateRequest),
    #[serde(rename_all = "camelCase")]
    StemsCancel {
        job_id: String,
    },

    SimilarityFind {
        query: waxlab_app::similarity::search::SimilarityQuery,
    },
    #[serde(rename_all = "camelCase")]
    SimilarityScoreTracks {
        source_path: String,
        target_track_ids: Vec<String>,
    },
    SimilarityStats,
    SimilarityRebuildIndex,
    SimilarityPurgeMissing,
    #[serde(rename_all = "camelCase")]
    SimilarityRootsList {
        stream_download_dir: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    SimilarityRootRelink {
        root_id: String,
        new_path: PathBuf,
    },
    #[serde(rename_all = "camelCase")]
    SimilarityRelocateMissing {
        old_path: PathBuf,
        new_path: PathBuf,
    },

    DiscoveryBySeeds {
        query: waxlab_app::similarity::discovery::DiscoverySeedQuery,
    },
    DiscoveryJourney {
        query: waxlab_app::similarity::discovery::DiscoveryJourneyQuery,
    },
    DiscoveryJourneyAlternatives {
        query: waxlab_app::similarity::discovery::DiscoveryJourneyAlternativesQuery,
    },
    DiscoveryGalaxyMap {
        query: waxlab_app::similarity::discovery::DiscoveryMapQuery,
    },
    DiscoveryClusters {
        query: waxlab_app::similarity::discovery::DiscoveryClustersQuery,
    },
    #[serde(rename_all = "camelCase")]
    DiscoveryTrackSearch {
        query: String,
        limit: Option<usize>,
    },
    #[serde(rename_all = "camelCase")]
    LibrarySyncConfig {
        roots: Vec<String>,
        excluded: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    LibraryGetTracks {
        query: Option<String>,
        only_unanalyzed: Option<bool>,
        limit: Option<usize>,
    },
    LibraryGetAnalyzedPaths,
    LibraryDashboard,
    LibraryDuplicatePaths,
    #[serde(rename_all = "camelCase")]
    LibraryScanRoots {
        roots: Vec<String>,
        excluded: Vec<String>,
    },
    LibraryScanCancel,

    PlaylistListTree,
    PlaylistCreateNode(playlists::NewNode),
    PlaylistUpdateNode(playlists::NodeUpdate),
    #[serde(rename_all = "camelCase")]
    PlaylistReorderNodes {
        parent_id: Option<String>,
        ordered_node_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistDeleteNode {
        node_id: String,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistGetTracks {
        node_id: String,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistAddTracks {
        playlist_id: String,
        paths: Vec<PathBuf>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistRemoveItems {
        playlist_id: String,
        item_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistDuplicateItems {
        playlist_id: String,
        item_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistReorderItems {
        playlist_id: String,
        ordered_item_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistExportM3u {
        node_id: String,
        dest_path: PathBuf,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistImportM3u {
        m3u_path: PathBuf,
        parent_id: Option<String>,
        name: Option<String>,
    },

    YtdlpVersion,
    YtdlpUpdate,

    StreamStatus,
    #[serde(rename_all = "camelCase")]
    StreamConfigure {
        platform: Platform,
        client_id: String,
        client_secret: Option<String>,
        api_key: Option<String>,
    },
    StreamLogin {
        platform: Platform,
    },
    StreamLoginCancel {
        platform: Platform,
    },
    StreamLogout {
        platform: Platform,
    },
    StreamLibrary {
        platform: Platform,
    },
    StreamTracks {
        platform: Platform,
        kind: CollectionKind,
        id: String,
        cursor: Option<String>,
    },
    StreamArtist {
        platform: Platform,
        id: String,
    },
    /// `cursor`: next page of tracks
    StreamSearch {
        platform: Platform,
        query: String,
        cursor: Option<String>,
    },
    StreamMatch {
        track: StreamTrack,
        targets: Vec<Platform>,
    },
    /// Spotify Connect playback
    StreamPlayer {
        player: PlayerCommand,
    },
    /// TIDAL stream playback manifest
    #[serde(rename_all = "camelCase")]
    StreamTidalPlay {
        track_id: String,
        audio_quality: Option<String>,
    },
    /// Direct audio stream URL resolution (Beatport preview / Bandcamp stream)
    #[serde(rename_all = "camelCase")]
    StreamAudioPlay {
        platform: Platform,
        track_id: String,
        url: String,
    },
    /// Download a stream track to disk
    StreamDownload(stream::DownloadRequest),
    StreamDownloadedKeys,

    /// Read embedded Serato Hot Cues & Main CUE from audio file
    #[serde(rename_all = "camelCase")]
    TrackCuesLoad {
        path: PathBuf,
    },
    /// Write embedded Serato Hot Cues & Main CUE (plus optional Loops / Color / BeatGrid / Autotags) into audio file
    #[serde(rename_all = "camelCase")]
    TrackCuesSave {
        path: PathBuf,
        main_cue_ms: Option<u32>,
        hot_cues: Vec<waxlab_tag::serato::HotCuePoint>,
        #[serde(default)]
        saved_loops: Option<Vec<waxlab_tag::serato::SavedLoopPoint>>,
        #[serde(default)]
        track_color: Option<String>,
        #[serde(default)]
        bpm_lock: Option<bool>,
        #[serde(default)]
        beatgrid: Option<waxlab_tag::serato::SeratoBeatGrid>,
        #[serde(default)]
        autotags: Option<waxlab_tag::serato::SeratoAutotags>,
    },
}

// Shared variables in socket
struct SocketContext {
    player: AudioPlayer,
    spotify: Option<Spotify>,
    start_context: StartContext,
    bg_tx: tokio::sync::mpsc::UnboundedSender<Value>,
    /// Use cases (`waxlab-app`), events to this connection
    app: waxlab_app::AppContext,
}

impl SocketContext {
    pub fn new(start_context: StartContext, bg_tx: tokio::sync::mpsc::UnboundedSender<Value>) -> SocketContext {
        SocketContext {
            player: AudioPlayer::new(),
            spotify: None,
            start_context,
            app: crate::app::for_connection(Arc::new(bg_tx.clone())),
            bg_tx,
        }
    }
}

pub(crate) async fn handle_ws_connection(mut websocket: WebSocket, context: StartContext) -> Result<(), Error> {
    let (bg_tx, mut bg_rx) = tokio::sync::mpsc::unbounded_channel::<Value>();
    let mut context = SocketContext::new(context, bg_tx);
    let transfers = context.app.transfers.bridge();
    if let Err(e) = &transfers {
        error!("Transfer worker unavailable: {e}");
    }
    let mut transfer_rx = transfers.as_ref().ok().map(|b| b.subscribe());

    loop {
        tokio::select! {
            biased;
            maybe_msg = websocket.recv() => {
                let Some(message) = maybe_msg else {
                    break;
                };
                match message {
                    Ok(msg) => {
                        match msg.to_text() {
                            Ok(text) => {
                                // Handle the WS message
                                match handle_message(text, &mut websocket, &mut context).await {
                                    Ok(_) => {},
                                    Err(err) => {
                                        // Send error to UI
                                        error!("Websocket: {:?}, Data: {}", err, text);
                                        send_socket(&mut websocket, json!({
                                            "action": "error",
                                            "message": &format!("{}", err)
                                        })).await.ok();
                                    }
                                }
                            },
                            Err(e) => warn!("WebSocket Message is not text: {e}"),
                        }
                    }

                    Err(e) => {
                        warn!("WebSocket error: {e}");
                    }
                }
            }
            Some(bg_val) = bg_rx.recv() => {
                send_socket(&mut websocket, bg_val).await.ok();
            }
            ev_res = async {
                match transfer_rx.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                match ev_res {
                    Ok(ev) => {
                        if let Some(payload) = transfer::event_message(ev) {
                            send_socket(&mut websocket, payload).await.ok();
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        if let Ok(msg) = transfer::snapshot(&context.app) {
                            send_socket(&mut websocket, msg).await.ok();
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => transfer_rx = None,
                }
            }
        }
    }

    Ok(())
}

/// Stream error event, `needsLogin` when the platform got disconnected by the error
/// Send several replies in order
async fn send_all(ws: &mut WebSocket, msgs: Vec<Value>) -> Result<(), Error> {
    for m in msgs {
        send_socket(ws, m).await?;
    }
    Ok(())
}

/// Serialize and send to socket with warning intercept
async fn send_socket<D: Serialize>(ws: &mut WebSocket, json: D) -> Result<(), Error> {
    match send_socket_inner(ws, json).await {
        Ok(_) => Ok(()),
        Err(e) => {
            warn!("Failed sending to socket: {e}");
            Err(e)
        }
    }
}

/// Serialize and send to socket
async fn send_socket_inner<D: Serialize>(ws: &mut WebSocket, json: D) -> Result<(), Error> {
    ws.send(Message::from(serde_json::to_string(&json)?)).await?;
    Ok(())
}

async fn handle_message(text: &str, websocket: &mut WebSocket, context: &mut SocketContext) -> Result<(), Error> {
    // Parse JSON
    let action: Action = serde_json::from_str(text)?;
    match action {
        // Get initial info
        Action::Init => {
            let start_context = serde_json::to_value(&context.start_context)?;
            send_socket(websocket, system::init(&context.app, start_context))
                .await
                .ok();
            let app = context.app.clone();
            tokio::spawn(async move {
                let events = app.events.clone();
                if let Ok(Ok(msg)) = tokio::task::spawn_blocking(move || transfer::snapshot(&app)).await {
                    events.emit(msg);
                }
            });
        }
        Action::Exit => {
            context.app.transfers.shutdown_if_idle();
            std::process::exit(0);
        }
        Action::SaveSettings { settings } => system::save_settings(&settings)?,
        Action::LoadSettings => {
            if let Some(msg) = system::load_settings() {
                send_socket(websocket, msg).await.ok();
            }
        }
        Action::DefaultCustomPlatformSettings => {
            send_socket(websocket, system::default_custom_platform_settings())
                .await
                .ok();
        }
        Action::Browse { path, context } => {
            if let Some(path) = tokio::task::spawn_blocking(move || dialogs::pick_folder(path)).await? {
                send_socket(
                    websocket,
                    json!({ "action": "browse", "path": path, "context": context }),
                )
                .await
                .ok();
            }
        }
        Action::GetLog => {
            send_socket(websocket, system::log()).await.ok();
        }
        Action::Browser { url } => webbrowser::open(&url)?,
        Action::OpenSettingsFolder => system::open_settings_folder(&context.app)?,
        Action::OpenFolder { path } | Action::OpenFile { path } => explorer::open(&context.app, &path),
        Action::RevealFile { path } | Action::ExplorerReveal { path } => explorer::reveal(&context.app, &path),
        Action::ConvertAudio {
            path,
            format,
            delete_original,
        } => {
            converter::convert_one(&context.app, path, format, delete_original);
        }
        Action::EditPickFile => {
            if let Some(picked) = tokio::task::spawn_blocking(dialogs::pick_audio_file).await? {
                send_socket(websocket, json!({ "action": "editFilePicked", "path": picked }))
                    .await
                    .ok();
            }
        }
        // Cover art chosen in the in-app image picker (drag & drop into the webview is disabled)
        Action::ReadImageFile { path } => {
            let msg = tokio::task::spawn_blocking(move || system::read_image(&path)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditLoad { path } => {
            let msg = tokio::task::spawn_blocking(move || edit::load(&path)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditAnalyzeKey { path, clip_id } => {
            let msg = tokio::task::spawn_blocking(move || edit::analyze_key(&path, &clip_id)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditExport(req) => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || edit::export(&app, &req)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditMixdown(req) => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || edit::mixdown(&app, &req)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditListProjects => {
            send_socket(websocket, edit::Projects::new(&context.app)?.list()?)
                .await
                .ok();
        }
        Action::EditCreateProject { name, copy_audio } => {
            let msg = edit::Projects::new(&context.app)?.create(&name, copy_audio)?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditLoadProject { id } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.load(&id)?)
                .await
                .ok();
        }
        Action::EditSaveProject { project } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.save(project)?)
                .await
                .ok();
        }
        Action::EditRenameProject { id, name } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.rename(&id, &name)?)
                .await
                .ok();
        }
        Action::EditDeleteProject { id } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.delete(&id)?)
                .await
                .ok();
        }
        Action::EditImportAudio {
            project_id,
            path,
            copy_audio,
        } => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || {
                edit::Projects::new(&app)?.import_audio(&project_id, &path, copy_audio)
            })
            .await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::DeleteFiles { paths } => {
            let app = context.app.clone();
            tokio::task::spawn_blocking(move || explorer::trash_files(&app, &paths)).await??;
        }
        Action::AppSelfUpdate { url } => {
            send_socket(websocket, system::update_status("downloading", None))
                .await
                .ok();
            match tokio::task::spawn_blocking(move || system::perform_self_update(&url)).await? {
                Ok(()) => {
                    send_socket(websocket, system::update_status("restarting", None))
                        .await
                        .ok();
                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                    std::process::exit(0);
                }
                Err(e) => {
                    error!("Self-update failed: {e}");
                    send_socket(websocket, system::update_status("error", Some(e.to_string())))
                        .await
                        .ok();
                }
            }
        }
        Action::YtdlpVersion => {
            let msg = tokio::task::spawn_blocking(stream::ytdlp_version).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::YtdlpUpdate => {
            let msg = tokio::task::spawn_blocking(stream::ytdlp_update).await?;
            send_socket(websocket, msg).await.ok();
        }

        Action::GeneratePlaylist { paths } => {
            if let Some(path) = tokio::task::spawn_blocking(dialogs::save_playlist_path).await? {
                send_socket(websocket, playlists::save_m3u(&context.app, &paths, Path::new(&path))?)
                    .await
                    .ok();
            }
        }
        Action::LoadPlatforms => {
            let msg = tokio::task::spawn_blocking(autotag::platforms).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::ConfigCallback { config, platform, id } => {
            let msg = tokio::task::spawn_blocking(move || autotag::config_callback(&platform, &id, config)).await?;
            if let Some(msg) = msg {
                send_socket(websocket, msg).await.ok();
            }
        }
        Action::StartTagging { config, playlist } => {
            autotag::start(&context.app, config, playlist, context.spotify.clone())?;
        }
        Action::StopTagging => autotag::stop(),
        Action::LoudnessStart { config, files } => {
            info!("Loudness config: {config:?}");
            loudness::start(&context.app, config, files);
        }
        Action::LoudnessStop => {
            info!("LoudnessStop requested");
            loudness::stop(&context.app);
        }

        Action::ConverterStart { config, files } => {
            converter::start(&context.app, config, files);
        }
        Action::ConverterStop => converter::stop(&context.app),

        Action::StemsListModels => {
            send_socket(websocket, waxlab_app::stems::models_reply()).await.ok();
        }
        Action::StemsCheckCache { path, model_id } => {
            let msg = tokio::task::spawn_blocking(move || waxlab_app::stems::cache_reply(&path, &model_id)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::StemsCancel { job_id } => waxlab_app::stems::cancel_job(&job_id),
        Action::StemsSeparate(req) => {
            waxlab_app::stems::separate(&context.app, req);
        }

        Action::AnalyzerStart { config, files } => {
            waxlab_app::analyzer::start(&context.app, config, files);
        }
        Action::AnalyzerStop => waxlab_app::analyzer::stop(&context.app),
        Action::RepairStart { config, files } => {
            repair::start(&context.app, config, files);
        }
        Action::RepairStop => repair::stop(&context.app),

        Action::SimilarityFind { query } => {
            let msg = tokio::task::spawn_blocking(move || library::find_similar(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityScoreTracks {
            source_path,
            target_track_ids,
        } => {
            let msg = tokio::task::spawn_blocking(move || library::score_tracks(source_path, target_track_ids)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryBySeeds { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_by_seeds(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryJourney { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_journey(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryGalaxyMap { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_galaxy_map(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryJourneyAlternatives { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_journey_alternatives(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryClusters { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_clusters(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryTrackSearch { query, limit } => {
            let msg = tokio::task::spawn_blocking(move || library::discovery_track_search(&query, limit)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibrarySyncConfig { roots, excluded } => {
            send_socket(websocket, library::sync_config(roots, excluded)).await.ok();
        }
        Action::LibraryGetAnalyzedPaths => {
            let msg = tokio::task::spawn_blocking(move || library::analyzed_paths()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryGetTracks {
            query,
            only_unanalyzed,
            limit,
        } => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || {
                library::tracks(&app, query.as_deref(), only_unanalyzed.unwrap_or(false), limit)
            })
            .await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryDashboard => {
            let msg = tokio::task::spawn_blocking(move || library::dashboard()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryDuplicatePaths => {
            let msg = tokio::task::spawn_blocking(move || library::duplicate_paths()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryScanCancel => library::scan_cancel(&context.app),
        Action::LibraryScanRoots { roots, excluded } => {
            library::scan(&context.app, roots, excluded);
        }
        Action::SimilarityStats => {
            let msg = tokio::task::spawn_blocking(move || library::stats()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRebuildIndex => {
            let msg = tokio::task::spawn_blocking(move || library::rebuild_index()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityPurgeMissing => {
            let msg = tokio::task::spawn_blocking(move || library::purge_missing()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRootsList { stream_download_dir } => {
            let msg = tokio::task::spawn_blocking(move || library::roots(stream_download_dir.as_deref())).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRootRelink { root_id, new_path } => {
            let msg = tokio::task::spawn_blocking(move || library::relink_root(&root_id, &new_path)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRelocateMissing { old_path, new_path } => {
            let msg = tokio::task::spawn_blocking(move || library::relocate_missing(&old_path, &new_path)).await??;
            send_socket(websocket, msg).await.ok();
        }

        Action::PlaylistListTree => {
            let msg = tokio::task::spawn_blocking(move || playlists::tree()).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistCreateNode(node) => {
            let msg = tokio::task::spawn_blocking(move || playlists::create(node)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistUpdateNode(update) => {
            let msg = tokio::task::spawn_blocking(move || playlists::update(update)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistDeleteNode { node_id } => {
            let msg = tokio::task::spawn_blocking(move || playlists::delete(&node_id)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistReorderNodes {
            parent_id,
            ordered_node_ids,
        } => {
            let msg =
                tokio::task::spawn_blocking(move || playlists::reorder_nodes(parent_id, &ordered_node_ids)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistGetTracks { node_id } => {
            let msg = tokio::task::spawn_blocking(move || playlists::tracks(&node_id)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistAddTracks { playlist_id, paths } => {
            let msg = tokio::task::spawn_blocking(move || playlists::add_tracks(&playlist_id, &paths)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistRemoveItems { playlist_id, item_ids } => {
            let msg = tokio::task::spawn_blocking(move || playlists::remove_items(&playlist_id, &item_ids)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistDuplicateItems { playlist_id, item_ids } => {
            let msg =
                tokio::task::spawn_blocking(move || playlists::duplicate_items(&playlist_id, &item_ids)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistReorderItems {
            playlist_id,
            ordered_item_ids,
        } => {
            let msg = tokio::task::spawn_blocking(move || playlists::reorder_items(&playlist_id, &ordered_item_ids))
                .await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistExportM3u { node_id, dest_path } => {
            let msg = tokio::task::spawn_blocking(move || playlists::export_m3u(&node_id, &dest_path)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistImportM3u {
            m3u_path,
            parent_id,
            name,
        } => {
            let msg = tokio::task::spawn_blocking(move || playlists::import_m3u(&m3u_path, parent_id, name)).await??;
            send_socket(websocket, msg).await.ok();
        }

        // Stream platforms, API calls are blocking. Errors are sent as `streamError` so the UI can recover.
        Action::StreamStatus => send_socket(websocket, stream::status()).await?,
        Action::StreamConfigure {
            platform,
            client_id,
            client_secret,
            api_key,
        } => {
            let msgs = tokio::task::spawn_blocking(move || {
                stream::configure(platform, &client_id, client_secret.as_deref(), api_key.as_deref())
            })
            .await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamLogin { platform } => {
            let msgs = tokio::task::spawn_blocking(move || {
                stream::login(platform, |url| {
                    webbrowser::open(url).ok();
                })
            })
            .await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamLoginCancel { platform } => send_socket(websocket, stream::login_cancel(platform)).await?,
        Action::StreamLogout { platform } => {
            let msgs = tokio::task::spawn_blocking(move || stream::logout(platform)).await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamLibrary { platform } => {
            let msg = tokio::task::spawn_blocking(move || stream::library(platform)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamTracks {
            platform,
            kind,
            id,
            cursor,
        } => {
            let msg =
                tokio::task::spawn_blocking(move || stream::tracks(platform, kind, &id, cursor.as_deref())).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamArtist { platform, id } => {
            let msg = tokio::task::spawn_blocking(move || stream::artist(platform, &id)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamSearch {
            platform,
            query,
            cursor,
        } => {
            let msg = tokio::task::spawn_blocking(move || stream::search(platform, &query, cursor.as_deref())).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamMatch { track, targets } => {
            let msgs = tokio::task::spawn_blocking(move || stream::match_track(&track, &targets)).await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamPlayer { player } => {
            let msg = tokio::task::spawn_blocking(move || stream::player(player)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamTidalPlay {
            track_id,
            audio_quality,
        } => {
            let msg =
                tokio::task::spawn_blocking(move || stream::tidal_play(&track_id, audio_quality.as_deref())).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamAudioPlay {
            platform,
            track_id,
            url,
        } => {
            let msg = tokio::task::spawn_blocking(move || stream::audio_play(platform, &track_id, &url)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamDownload(req) => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || stream::download(&app, req)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamDownloadedKeys => {
            let msg = tokio::task::spawn_blocking(stream::downloaded_keys).await?;
            send_socket(websocket, msg).await?;
        }
        Action::TrackCuesLoad { path } => tags::track_cues_load(&context.app, path),
        Action::TrackCuesSave {
            path,
            main_cue_ms,
            hot_cues,
            saved_loops,
            track_color,
            bpm_lock,
            beatgrid,
            autotags,
        } => tags::track_cues_save(
            &context.app,
            path,
            waxlab_tag::serato::TrackCueData {
                main_cue_ms,
                hot_cues,
                has_embedded: true,
                has_cue_tags: true,
                saved_loops,
                track_color,
                bpm_lock,
                beatgrid,
                autotags,
            },
        ),
        Action::Waveform { path } => {
            let (waveform_rx, cancel_tx) = player::waveform(&path)?;
            // Streamed; the UI acknowledges each bar, a closed socket stops the generation
            for wave in waveform_rx {
                send_socket(websocket, player::wave_message(wave)).await.ok();
                if websocket.recv().await.is_none() {
                    cancel_tx.send(true).ok();
                }
            }
            send_socket(websocket, player::waveform_done()).await.ok();
        }
        Action::PlayerLoad { path } => {
            let (msg, source) = player::load(&path)?;
            send_socket(websocket, msg).await.ok();
            context.player.load_file(source);
        }
        Action::PlayerPlay => context.player.play(),
        Action::PlayerPause => context.player.pause(),
        Action::PlayerSeek { pos } => {
            send_socket(websocket, player::sync_reply(context.player.seek(pos)))
                .await
                .ok();
        }
        Action::PlayerVolume { volume } => context.player.volume(volume),
        Action::PlayerStop => context.player.stop(),
        // Load quicktag files or playlist
        Action::QuickTagLoad {
            path,
            playlist,
            recursive,
            separators,
            limit,
        } => tags::quicktag_load(&context.app, path, playlist, recursive, separators, limit),
        Action::QuickTagLoadFiles {
            paths,
            separators,
            path,
        } => tags::quicktag_load_files(&context.app, paths, separators, path),
        Action::QuickTagLoadTrack { path, separators } => tags::quicktag_load_track(&context.app, path, separators),
        Action::QuickTagLoadPause { job_id, paused } => tags::quicktag_load_pause(&job_id, paused),
        Action::QuickTagLoadCancel { job_id } => tags::quicktag_load_cancel(&job_id),
        Action::QuickTagSave { changes } => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || tags::quicktag_save(&app, changes)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::QuickTagFolder { path, subdir } => {
            send_socket(websocket, tags::quicktag_folder(path, subdir)?).await.ok();
        }
        Action::SpotifyAuthorize {
            client_id,
            client_secret,
        } => {
            let spotify = tokio::task::spawn_blocking(move || {
                autotag::spotify_authorize(&client_id, &client_secret, |url| Ok(webbrowser::open(url)?))
            })
            .await??;
            context.spotify = Some(spotify);
            send_socket(websocket, autotag::spotify_authorized_reply(true))
                .await
                .ok();
            debug!("Spotify Authorized!");
        }
        Action::SpotifyAuthorized => {
            send_socket(websocket, autotag::spotify_authorized_reply(context.spotify.is_some()))
                .await
                .ok();
        }
        Action::TagEditorFolder {
            path,
            subdir,
            recursive,
        } => {
            send_socket(websocket, tags::tag_editor_folder(path, subdir, recursive)?)
                .await
                .ok();
        }
        Action::TagEditorLoad { path } => {
            send_socket(websocket, tags::tag_editor_load(&path)?).await.ok();
        }
        Action::TagEditorSave { changes } => {
            let app = context.app.clone();
            for msg in tokio::task::spawn_blocking(move || tags::tag_editor_save(&app, changes)).await?? {
                send_socket(websocket, msg).await.ok();
            }
        }
        // Syntax highlight for renamer
        Action::RenamerSyntaxHighlight { template } => {
            send_socket(
                websocket,
                json!({ "action": "renamerSyntaxHighlight", "html": renamer::highlight(&template) }),
            )
            .await
            .ok();
        }
        // Autocomplete data
        Action::RenamerAutocomplete { template } => {
            let mut msg = renamer::autocomplete(&template);
            msg["action"] = json!("renamerAutocomplete");
            send_socket(websocket, msg).await.ok();
        }
        // Generate new names but don't rename
        Action::RenamerPreview { config, files } => {
            let files = tokio::task::spawn_blocking(move || renamer::preview(&config, files)).await?;
            send_socket(websocket, json!({ "action": "renamerPreview", "files": files }))
                .await
                .ok();
        }
        Action::RenamerStart { config, files } => {
            renamer::start(&context.app, config, files);
        }
        Action::RenamerStop => renamer::stop(&context.app),
        // File browser list dir
        Action::FolderBrowser { path, child, base } => {
            let msg = tokio::task::spawn_blocking(move || system::folder_browser(&path, &child, base)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::ExternalStorages => {
            let msg = tokio::task::spawn_blocking(system::external_storages).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::ExplorerList {
            path,
            show_hidden,
            pane_id,
        } => {
            let target = path.map(PathBuf::from);
            let requested = target.clone();
            let show = show_hidden.unwrap_or(false);
            // Listing a huge folder or a sleeping external drive can take seconds: do it off the
            // socket loop so the rest of the app (player, other panes, transfers) stays responsive.
            let tx = context.bg_tx.clone();
            let app = context.app.clone();
            tokio::spawn(async move {
                let res = tokio::task::spawn_blocking(move || explorer::list(&app, target, show)).await;
                let msg = match res {
                    Ok(Ok((resolved, entries))) => json!({
                        "action": "explorerList",
                        "paneId": pane_id,
                        "path": resolved,
                        "entries": entries,
                    }),
                    // Answer the pane even on failure so it never stays stuck in "loading"
                    Ok(Err(e)) => json!({
                        "action": "explorerList",
                        "paneId": pane_id,
                        "path": requested,
                        "error": e.to_string(),
                    }),
                    Err(e) => json!({
                        "action": "explorerList",
                        "paneId": pane_id,
                        "path": requested,
                        "error": e.to_string(),
                    }),
                };
                let _ = tx.send(msg);
            });
        }
        Action::ExplorerCopy {
            sources,
            dest_dir,
            overwrite,
            pane_id,
            conflict_policy,
            verify_checksum,
            sanitize_fat_names,
        } => {
            let req = explorer::transfer_request(
                waxlab_transfer::TransferOp::Copy,
                sources,
                Some(dest_dir),
                pane_id,
                explorer::TransferOptions {
                    overwrite,
                    conflict_policy,
                    verify_checksum,
                    sanitize_fat_names,
                },
            );
            transfer::submit(&context.app, req);
        }
        Action::ExplorerMove {
            sources,
            dest_dir,
            overwrite,
            pane_id,
            conflict_policy,
            verify_checksum,
            sanitize_fat_names,
        } => {
            let req = explorer::transfer_request(
                waxlab_transfer::TransferOp::Move,
                sources,
                Some(dest_dir),
                pane_id,
                explorer::TransferOptions {
                    overwrite,
                    conflict_policy,
                    verify_checksum,
                    sanitize_fat_names,
                },
            );
            transfer::submit(&context.app, req);
        }
        Action::ExplorerDelete {
            paths,
            permanent,
            pane_id,
        } => {
            let op = if permanent.unwrap_or(false) {
                waxlab_transfer::TransferOp::DeletePermanent
            } else {
                waxlab_transfer::TransferOp::Delete
            };
            let req = explorer::transfer_request(op, paths, None, pane_id, Default::default());
            transfer::submit(&context.app, req);
        }
        Action::ExplorerRename {
            path,
            new_name,
            pane_id,
        } => {
            let app = context.app.clone();
            let res = tokio::task::spawn_blocking(move || explorer::rename(&app, &path, &new_name)).await?;
            match res {
                Ok(pair) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "explorerOpDone",
                            "op": "rename",
                            "paneId": pane_id,
                            "pairs": [pair],
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(websocket, json!({ "action": "error", "message": e.to_string() }))
                        .await
                        .ok();
                }
            }
        }
        Action::ExplorerMkdir { parent, name, pane_id } => {
            let app = context.app.clone();
            let res = tokio::task::spawn_blocking(move || explorer::mkdir(&app, &parent, &name)).await?;
            match res {
                Ok(created) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "explorerOpDone",
                            "op": "mkdir",
                            "paneId": pane_id,
                            "createdPath": created,
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(websocket, json!({ "action": "error", "message": e.to_string() }))
                        .await
                        .ok();
                }
            }
        }
        Action::ExplorerDuplicate {
            sources,
            pane_id,
            conflict_policy,
            verify_checksum,
            sanitize_fat_names,
        } => {
            let req = explorer::transfer_request(
                waxlab_transfer::TransferOp::Duplicate,
                sources,
                None,
                pane_id,
                explorer::TransferOptions {
                    conflict_policy,
                    verify_checksum,
                    sanitize_fat_names,
                    ..Default::default()
                },
            );
            transfer::submit(&context.app, req);
        }
        Action::TransferList => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || transfer::snapshot(&app)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::TransferPause { job_id } => {
            transfer::command(&context.app, transfer::Command::Pause(job_id));
        }
        Action::TransferResume { job_id } => {
            transfer::command(&context.app, transfer::Command::Resume(job_id));
        }
        Action::TransferPrioritize { job_id } => {
            transfer::command(&context.app, transfer::Command::Prioritize(job_id));
        }
        Action::TransferCancel {
            job_id,
            cleanup_partial,
        } => {
            let cleanup_partial = cleanup_partial.unwrap_or(false);
            transfer::command(
                &context.app,
                transfer::Command::Cancel {
                    job_id,
                    cleanup_partial,
                },
            );
        }
        Action::TransferRetryFailed { job_id } => {
            transfer::command(&context.app, transfer::Command::RetryFailed(job_id));
        }
        Action::TransferDismiss { job_id } => {
            transfer::command(&context.app, transfer::Command::Dismiss(job_id));
        }
        Action::TransferClearFinished => {
            transfer::command(&context.app, transfer::Command::ClearFinished);
        }
        Action::TransferMarkUiSynced { job_id } => {
            transfer::command(&context.app, transfer::Command::MarkUiSynced(job_id));
        }

        // Manually tag a file
        Action::ManualTag { config, path } => tags::manual_tag(&context.app, config, path),
        // Apply the tags from manual tagger (writes files: keep it off the socket loop)
        Action::ManualTagApply { matches, path, config } => tags::manual_tag_apply(&context.app, matches, path, config),

        Action::RepoManifest => {
            send_socket(websocket, autotag::manifest().await?).await.ok();
        }
        Action::InstallPlatform { id, version, is_native } => {
            let msg = tokio::task::spawn_blocking(move || autotag::install_platform(&id, &version, is_native)).await?;
            send_socket(websocket, msg).await.ok();
        }
    }

    Ok(())
}
