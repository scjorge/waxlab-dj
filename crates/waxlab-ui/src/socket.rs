use anyhow::Error;
use axum::extract::ws::{Message, WebSocket};
use std::collections::HashMap;

use dunce::canonicalize;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use waxlab_autotag::audiofeatures::{AudioFeatures, AudioFeaturesConfig};
use waxlab_autotag::{AudioFileInfoImpl, Tagger, TaggerConfigExt, AUTOTAGGER_PLATFORMS};
use waxlab_loudness::LoudnessConfig;
use waxlab_platforms::spotify::Spotify;
use waxlab_player::{AudioPlayer, AudioSources};
use waxlab_playlist::UIPlaylist;
use waxlab_renamer::docs::FullDocs;
use waxlab_renamer::RenamerConfig;
use waxlab_shared::{Settings, COMMIT};
use waxlab_stream::spotify::PlayerCommand;
use waxlab_stream::{CollectionKind, LinkKind, Platform, StreamTrack};
use waxlab_tag::{Field, Tag, TagChanges, TagSeparators};
use waxlab_tagger::{AudioFileInfo, TaggerConfig, TrackMatch};

use crate::StartContext;
use waxlab_app::browser::FolderBrowser;
use waxlab_app::repair::{self, RepairConfig};
use waxlab_app::scan::{is_m3u_file, m3u_audio_files as resolve_m3u_audio_files};
use waxlab_app::{converter, edit, explorer, loudness, renamer, tags};

fn deserialize_double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Ok(Some(Option::<T>::deserialize(deserializer)?))
}

static TRANSFER_BRIDGE: std::sync::OnceLock<Arc<waxlab_transfer::TransferBridge>> = std::sync::OnceLock::new();

pub(crate) fn transfer_bridge() -> &'static Arc<waxlab_transfer::TransferBridge> {
    TRANSFER_BRIDGE
        .get_or_init(|| waxlab_transfer::TransferBridge::new_default().expect("Failed initializing transfer bridge"))
}

fn worker_event_to_ws_json(ev: waxlab_transfer::WorkerEvent) -> Option<Value> {
    use waxlab_transfer::WorkerEvent;
    match ev {
        WorkerEvent::Snapshot { jobs } => Some(json!({
            "action": "transferSnapshot",
            "jobs": jobs,
        })),
        WorkerEvent::JobUpdated { job } => Some(json!({
            "action": "transferJobUpdated",
            "job": job,
        })),
        WorkerEvent::BatchSynced { batch } => Some(json!({
            "action": "transferBatchSynced",
            "batch": batch,
        })),
        WorkerEvent::JobRemoved { job_id } => Some(json!({
            "action": "transferJobRemoved",
            "jobId": job_id,
        })),
        WorkerEvent::Error { message } => Some(json!({
            "action": "error",
            "message": message,
        })),
        WorkerEvent::Ack { .. } => None,
    }
}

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
    #[serde(rename_all = "camelCase")]
    StemsSeparate {
        path: PathBuf,
        model_id: String,
        job_id: String,
        #[serde(default)]
        context: Option<String>,
        #[serde(default)]
        clip_id: Option<String>,
        #[serde(default)]
        force: Option<bool>,
    },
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
    #[serde(rename_all = "camelCase")]
    PlaylistCreateNode {
        parent_id: Option<String>,
        kind: String,
        name: String,
        #[serde(default)]
        color: String,
        #[serde(default)]
        smart_rules_json: String,
        smart_limit: Option<i64>,
        #[serde(default)]
        smart_sort: String,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistUpdateNode {
        node_id: String,
        name: Option<String>,
        #[serde(default, deserialize_with = "deserialize_double_option")]
        parent_id: Option<Option<String>>,
        color: Option<String>,
        smart_rules_json: Option<String>,
        #[serde(default, deserialize_with = "deserialize_double_option")]
        smart_limit: Option<Option<i64>>,
        smart_sort: Option<String>,
    },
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
    #[serde(rename_all = "camelCase")]
    StreamDownload {
        track: StreamTrack,
        output_dir: String,
        template: String,
        tidal_quality: Option<String>,
        convert_format: Option<String>,
    },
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
enum TaggerConfigs {
    AutoTagger(TaggerConfig),
    AudioFeatures(AudioFeaturesConfig),
}

impl TaggerConfigs {
    // Print to log for later easier debug
    pub fn debug_print(&self) {
        match self {
            TaggerConfigs::AutoTagger(c) => {
                let mut c = c.clone();
                // don't leak secrets
                c.custom = HashMap::new().into();
                c.spotify = None;
                info!("AutoTagger config: {:?}", c);
            }
            TaggerConfigs::AudioFeatures(c) => {
                info!("AudioFeatures Config: {:?}", c);
            }
        }
    }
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

/// System user directories
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct SystemDirs {
    music: Option<PathBuf>,
    downloads: Option<PathBuf>,
    documents: Option<PathBuf>,
    desktop: Option<PathBuf>,
    default_stream_dir: Option<PathBuf>,
    default_edits_dir: Option<PathBuf>,
}

/// Reply to init call
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InitData {
    action: &'static str,
    version: &'static str,
    os: &'static str,
    arch: &'static str,
    custom_platform_compat: i32,
    start_context: StartContext,
    renamer_docs: FullDocs,
    commit: &'static str,
    work_dir: PathBuf,
    data_dir: PathBuf,
    system_dirs: SystemDirs,
}

impl InitData {
    /// Create new default instance
    pub fn new(start_context: StartContext) -> InitData {
        let user_dirs = directories::UserDirs::new();
        let music_dir = user_dirs
            .as_ref()
            .and_then(|d| d.audio_dir().map(|p| p.to_path_buf()))
            .or_else(|| {
                std::env::var_os("HOME")
                    .or_else(|| std::env::var_os("USERPROFILE"))
                    .map(|h| PathBuf::from(h).join("Music"))
            });
        let default_stream_dir = music_dir.as_ref().map(|m| m.join("waxlab").join("stream_downloads"));
        let default_edits_dir = music_dir.as_ref().map(|m| m.join("waxlab").join("edits"));
        if let Some(ref d) = default_stream_dir {
            let _ = waxlab_fs::create_dir_all(waxlab_fs::real(), d);
        }
        if let Some(ref d) = default_edits_dir {
            let _ = waxlab_fs::create_dir_all(waxlab_fs::real(), d);
        }
        let system_dirs = SystemDirs {
            music: music_dir,
            downloads: user_dirs
                .as_ref()
                .and_then(|d| d.download_dir().map(|p| p.to_path_buf())),
            documents: user_dirs
                .as_ref()
                .and_then(|d| d.document_dir().map(|p| p.to_path_buf())),
            desktop: user_dirs
                .as_ref()
                .and_then(|d| d.desktop_dir().map(|p| p.to_path_buf())),
            default_stream_dir,
            default_edits_dir,
        };
        InitData {
            action: "init",
            version: waxlab_shared::VERSION,
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            custom_platform_compat: waxlab_tagger::custom::CUSTOM_PLATFORM_COMPATIBILITY,
            start_context,
            renamer_docs: FullDocs::get().html(),
            commit: COMMIT,
            work_dir: std::env::current_dir().unwrap_or_default(),
            data_dir: Settings::get_folder().unwrap_or_default(),
            system_dirs,
        }
    }
}

pub(crate) async fn handle_ws_connection(mut websocket: WebSocket, context: StartContext) -> Result<(), Error> {
    let (bg_tx, mut bg_rx) = tokio::sync::mpsc::unbounded_channel::<Value>();
    let mut context = SocketContext::new(context, bg_tx);
    let mut transfer_rx = transfer_bridge().subscribe();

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
            ev_res = transfer_rx.recv() => {
                match ev_res {
                    Ok(ev) => {
                        if matches!(ev, waxlab_transfer::WorkerEvent::BatchSynced { .. }) {
                            waxlab_app::similarity::search::invalidate_vector_cache();
                        }
                        if let Some(payload) = worker_event_to_ws_json(ev) {
                            send_socket(&mut websocket, payload).await.ok();
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        if let Ok(jobs) = transfer_bridge().list_jobs() {
                            send_socket(&mut websocket, json!({
                                "action": "transferSnapshot",
                                "jobs": jobs,
                            })).await.ok();
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => {}
                }
            }
        }
    }

    Ok(())
}

/// Stream error event, `needsLogin` when the platform got disconnected by the error
fn stream_error(platform: Platform, context: &str, error: Error) -> Value {
    warn!("Stream {} {context}: {error}", platform.id());
    json!({
        "action": "streamError",
        "platform": platform,
        "context": context,
        "message": error.to_string(),
        "needsLogin": !waxlab_stream::is_connected(platform),
    })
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
            send_socket(websocket, InitData::new(context.start_context.clone()))
                .await
                .ok();
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Ok(jobs) = tokio::task::spawn_blocking(|| transfer_bridge().list_jobs())
                    .await
                    .unwrap_or(Err(anyhow!("Task join error")))
                {
                    let _ = tx.send(json!({
                        "action": "transferSnapshot",
                        "jobs": jobs,
                    }));
                }
            });
        }
        Action::Exit => {
            transfer_bridge().shutdown_worker_if_idle();
            std::process::exit(0);
        }
        Action::SaveSettings { settings } => {
            sync_library_scope_from_ui(&settings);
            Settings::from_ui(&settings).save()?;
        }
        Action::LoadSettings => match Settings::load() {
            Ok(settings) => {
                sync_library_scope_from_ui(&settings.ui);
                send_socket(
                    websocket,
                    json!({
                        "action": "loadSettings",
                        "settings": settings.ui
                    }),
                )
                .await
                .ok();
            }
            // Ignore settings if they don't exist (might be initial load)
            Err(e) => error!("Failed loading settings, using defaults. {}", e),
        },
        // Get the default custom platform options
        Action::DefaultCustomPlatformSettings => {
            send_socket(
                websocket,
                json!({
                    "action": "defaultCustomPlatformSettings",
                    "custom": TaggerConfig::custom_default().custom
                }),
            )
            .await
            .ok();
        }
        // Browse for folder
        Action::Browse { path, context } => {
            let mut initial = path.unwrap_or(".".to_string());
            if initial.is_empty() || !Path::new(&initial).exists() {
                initial = ".".to_string()
            }
            if let Some(path) = tinyfiledialogs::select_folder_dialog("Select path", &initial) {
                send_socket(
                    websocket,
                    json!({
                        "action": "browse",
                        "path": path,
                        "context": context
                    }),
                )
                .await
                .ok();
            }
        }
        // Get 1t Log
        Action::GetLog => {
            log::logger().flush();
            let log = Settings::get_current_log_path()
                .ok()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .unwrap_or_default();
            send_socket(
                websocket,
                json!({
                    "action": "log",
                    "log": log
                }),
            )
            .await
            .ok();
        }
        // Open URL in external browser
        Action::Browser { url } => {
            webbrowser::open(&url)?;
        }
        Action::OpenSettingsFolder => opener::open(Settings::get_folder()?.to_str().unwrap())?,
        Action::OpenFolder { path } | Action::OpenFile { path } => explorer::open(&context.app, &path),
        Action::RevealFile { path } | Action::ExplorerReveal { path } => explorer::reveal(&context.app, &path),
        Action::ConvertAudio {
            path,
            format,
            delete_original,
        } => {
            // Runs in the background: a long ffmpeg job must not freeze the socket loop
            let tx = context.bg_tx.clone();
            let app = context.app.clone();
            tokio::spawn(async move {
                let result = tokio::task::spawn_blocking(move || {
                    converter::convert_audio(&app, &path, &format, delete_original.then_some(true))
                })
                .await
                .unwrap_or_else(|e| Err(anyhow!("{e}")));
                let _ = tx.send(match result {
                    Ok(output_path) => json!({
                        "action": "convertAudioDone",
                        "status": "ok",
                        "outputPath": output_path
                    }),
                    Err(e) => json!({
                        "action": "convertAudioDone",
                        "status": "error",
                        "error": e.to_string()
                    }),
                });
            });
        }
        Action::EditPickFile => {
            use std::sync::atomic::{AtomicBool, Ordering};
            static PICKING_FILE: AtomicBool = AtomicBool::new(false);
            if PICKING_FILE
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                let picked = tokio::task::spawn_blocking(|| {
                    tinyfiledialogs::open_file_dialog(
                        "Open audio file",
                        "",
                        Some((
                            &["*.mp3", "*.flac", "*.wav", "*.aiff", "*.aif", "*.m4a", "*.ogg"],
                            "Audio files",
                        )),
                    )
                })
                .await
                .unwrap_or(None);
                PICKING_FILE.store(false, Ordering::SeqCst);
                send_socket(
                    websocket,
                    json!({
                        "action": "editFilePicked",
                        "path": picked
                    }),
                )
                .await
                .ok();
            }
        }
        // Native picker for cover art (drag & drop into the webview is disabled)
        // Cover art chosen in the in-app image picker (the native Finder dialog is not used)
        Action::ReadImageFile { path } => {
            let p = path.clone();
            let result = tokio::task::spawn_blocking(move || read_image_data_url(Path::new(&p)))
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
            let (data, error) = match result {
                Ok(d) => (Some(d), None),
                Err(e) => (None, Some(e)),
            };
            send_socket(
                websocket,
                json!({
                    "action": "imageFileRead",
                    "path": path,
                    "data": data,
                    "error": error
                }),
            )
            .await
            .ok();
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
            send_socket(
                websocket,
                json!({
                    "action": "appUpdateStatus",
                    "status": "downloading"
                }),
            )
            .await
            .ok();

            let res = tokio::task::spawn_blocking(move || -> anyhow::Result<()> { perform_self_update(&url) }).await?;

            match res {
                Ok(()) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "appUpdateStatus",
                            "status": "restarting"
                        }),
                    )
                    .await
                    .ok();
                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                    std::process::exit(0);
                }
                Err(e) => {
                    error!("Self-update failed: {e}");
                    send_socket(
                        websocket,
                        json!({
                            "action": "appUpdateStatus",
                            "status": "error",
                            "message": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::YtdlpVersion => {
            let ver = tokio::task::spawn_blocking(waxlab_stream::ytdlp::ytdlp_version)
                .await
                .ok()
                .and_then(|r| r.ok())
                .flatten();
            send_socket(
                websocket,
                json!({
                    "action": "ytdlpVersion",
                    "version": ver
                }),
            )
            .await
            .ok();
        }
        Action::YtdlpUpdate => {
            let res = tokio::task::spawn_blocking(waxlab_stream::ytdlp::update_now).await?;
            match res {
                Ok(ver) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "ytdlpUpdateResult",
                            "ok": true,
                            "version": ver
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "ytdlpUpdateResult",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }

        Action::GeneratePlaylist { paths } => {
            let playlist =
                waxlab_playlist::create_m3u_playlist(&paths.into_iter().map(|i| i.into()).collect::<Vec<_>>());
            if let Some(path) = tinyfiledialogs::save_file_dialog_with_filter(
                "Save playlist",
                &std::env::current_dir()?.to_string_lossy().to_string(),
                &["m3u", "m3u8"],
                "Save playlist",
            ) {
                waxlab_fs::write_atomic(waxlab_fs::real(), Path::new(&path), playlist.as_bytes())?;
                send_socket(
                    websocket,
                    json!({
                        "action": "notify",
                        "message": format!("Playlist saved to: {path}")
                    }),
                )
                .await
                .ok();
            }
        }

        Action::LoadPlatforms => {
            let platforms = tokio::task::spawn_blocking(|| {
                let mut platforms = AUTOTAGGER_PLATFORMS.lock().unwrap();
                platforms.load_all();
                platforms.platforms.iter().map(|p| p.info.clone()).collect::<Vec<_>>()
            })
            .await?;
            send_socket(
                websocket,
                json!({
                    "action": "loadPlatforms",
                    "platforms": platforms
                }),
            )
            .await
            .ok();
        }
        Action::ConfigCallback { config, platform, id } => {
            let platform_clone = platform.clone();
            let response = tokio::task::spawn_blocking(move || {
                if let Some(p) = AUTOTAGGER_PLATFORMS.lock().unwrap().get_builder(&platform) {
                    Some(p.config_callback(&id, config))
                } else {
                    None
                }
            })
            .await?;
            if let Some(r) = response {
                send_socket(
                    websocket,
                    json!({
                        "action": "configCallback",
                        "platform": platform_clone,
                        "response": r
                    }),
                )
                .await
                .ok();
            }
        }
        Action::StartTagging { config, playlist } => {
            config.debug_print();

            // Load playlist
            let mut files = if let Some(playlist) = playlist {
                playlist.get_files()?
            } else {
                vec![]
            };
            let mut file_count = files.len();
            let mut folder_path = None;
            let tagger_finished = Arc::new(Mutex::new(None));
            // Load taggers
            let (tagger_type, rx) = match config {
                TaggerConfigs::AutoTagger(c) => {
                    // Load file list
                    if files.is_empty() {
                        let path = c.path.as_ref().map(|p| p.to_owned()).unwrap_or_default();
                        files = if is_m3u_file(&path) {
                            resolve_m3u_audio_files(&path)
                        } else {
                            AudioFileInfo::get_file_list(&path, c.include_subfolders)
                        };
                        file_count = files.len();
                        folder_path = Some(path);
                    }
                    let rx = Tagger::tag_files(&c, files, tagger_finished.clone());
                    ("autoTagger", rx)
                }
                TaggerConfigs::AudioFeatures(c) => {
                    if files.is_empty() {
                        let path = c.path.as_ref().map(|i| i.to_owned()).unwrap_or_default().to_owned();
                        files = if is_m3u_file(&path) {
                            resolve_m3u_audio_files(&path)
                        } else {
                            AudioFileInfo::get_file_list(&path, c.include_subfolders)
                        };
                        folder_path = Some(path);
                        file_count = files.len();
                    }
                    // Authorize spotify
                    let spotify = context
                        .spotify
                        .as_ref()
                        .ok_or(anyhow!("Spotify unauthorized!"))?
                        .to_owned()
                        .to_owned();
                    let rx = AudioFeatures::start_tagging(c.clone(), spotify, files);
                    ("audioFeatures", rx)
                }
            };

            // Start
            let start = timestamp!();
            let tx = context.bg_tx.clone();
            let _ = tx.send(json!({
                "action": "startTagging",
                "files": file_count,
                "type": tagger_type
            }));
            // Tagging in background task so WebSocket stays responsive for `stopTagging`
            tokio::spawn(async move {
                let (async_tx, mut async_rx) = tokio::sync::mpsc::unbounded_channel();
                tokio::task::spawn_blocking(move || {
                    for status in rx {
                        // Keep Library/Playlists/QuickTag cache in sync with what AutoTag wrote
                        if matches!(status.status.status, waxlab_autotag::TaggingState::Ok) {
                            let p = status.status.path.clone();
                            let _ = waxlab_app::similarity::db::with_db(|db| {
                                db.on_track_tags_updated(&p);
                                Ok(())
                            });
                        }
                        if async_tx.send(status).is_err() {
                            break;
                        }
                    }
                });
                while let Some(status) = async_rx.recv().await {
                    let _ = tx.send(json!({
                        "action": "taggingProgress",
                        "status": status
                    }));
                }
                info!("Tagging finished, took: {} seconds.", (timestamp!() - start) / 1000);
                let _ = tx.send(json!({
                    "action": "taggingDone",
                    "path": folder_path,
                    "data": *tagger_finished.lock().unwrap()
                }));
            });
        }
        Action::StopTagging => {
            waxlab_autotag::STOP_TAGGING.stop();
        }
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
            send_socket(
                websocket,
                json!({
                    "action": "stemsModels",
                    "models": waxlab_app::stems::list_models()
                }),
            )
            .await
            .ok();
        }
        Action::StemsCheckCache { path, model_id } => {
            let stems = waxlab_app::stems::check_cache(&path, &model_id).ok().flatten();
            send_socket(
                websocket,
                json!({
                    "action": "stemsCacheResult",
                    "path": path,
                    "modelId": model_id,
                    "ready": stems.is_some(),
                    "stems": stems.unwrap_or_default()
                }),
            )
            .await
            .ok();
        }
        Action::StemsCancel { job_id } => {
            waxlab_app::stems::cancel_job(&job_id);
        }
        Action::StemsSeparate {
            path,
            model_id,
            job_id,
            context: job_context,
            clip_id,
            force,
        } => {
            let tx = context.bg_tx.clone();
            let cancel = waxlab_app::stems::register_cancel(&job_id);
            let force = force.unwrap_or(false);
            let _ = tx.send(json!({
                "action": "stemsStart",
                "jobId": job_id,
                "path": path,
                "modelId": model_id,
                "context": job_context,
                "clipId": clip_id
            }));

            tokio::spawn(async move {
                // Prevent macOS idle sleep during long separation
                #[cfg(target_os = "macos")]
                let mut sleep_guard = waxlab_media::command("caffeinate")
                    .args(["-i", "-w", &std::process::id().to_string()])
                    .spawn()
                    .ok();

                let tx_work = tx.clone();
                let job_id_work = job_id.clone();
                let path_work = path.clone();
                let model_work = model_id.clone();
                let ctx_work = job_context.clone();
                let clip_work = clip_id.clone();
                let cancel_work = cancel.clone();
                let result = tokio::task::spawn_blocking(move || {
                    let mut last_sent = std::time::Instant::now() - std::time::Duration::from_secs(1);
                    let mut last_stage = String::new();
                    waxlab_app::stems::separate_track(&path_work, &model_work, force, &cancel_work, |p| {
                        // Throttle progress events, always emit on stage change / completion
                        if p.stage != last_stage
                            || p.progress >= 1.0
                            || last_sent.elapsed() >= std::time::Duration::from_millis(250)
                        {
                            last_sent = std::time::Instant::now();
                            last_stage = p.stage.clone();
                            let _ = tx_work.send(json!({
                                "action": "stemsProgress",
                                "jobId": job_id_work,
                                "context": ctx_work,
                                "clipId": clip_work,
                                "stage": p.stage,
                                "progress": p.progress,
                                "downloadedBytes": p.downloaded_bytes,
                                "totalBytes": p.total_bytes
                            }));
                        }
                    })
                })
                .await;

                #[cfg(target_os = "macos")]
                if let Some(ref mut child) = sleep_guard {
                    let _ = child.kill();
                    let _ = child.wait();
                }

                waxlab_app::stems::finish_job_cancel(&job_id);
                waxlab_app::stems::release_cached_session();
                let cancelled = cancel.load(std::sync::atomic::Ordering::SeqCst);
                match result {
                    Ok(Ok(stems)) => {
                        let _ = tx.send(json!({
                            "action": "stemsDone",
                            "jobId": job_id,
                            "path": path,
                            "modelId": model_id,
                            "context": job_context,
                            "clipId": clip_id,
                            "stems": stems
                        }));
                    }
                    Ok(Err(e)) => {
                        if !cancelled {
                            error!("Stems separation failed ({model_id}): {e}");
                        }
                        let _ = tx.send(json!({
                            "action": "stemsError",
                            "jobId": job_id,
                            "context": job_context,
                            "clipId": clip_id,
                            "cancelled": cancelled,
                            "error": e.to_string()
                        }));
                    }
                    Err(e) => {
                        let _ = tx.send(json!({
                            "action": "stemsError",
                            "jobId": job_id,
                            "context": job_context,
                            "clipId": clip_id,
                            "cancelled": false,
                            "error": format!("Stems worker crashed: {e}")
                        }));
                    }
                }
            });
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
            let res = tokio::task::spawn_blocking(move || waxlab_app::similarity::search::find_similar(query)).await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::SimilarityScoreTracks {
            source_path,
            target_track_ids,
        } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::search::score_tracks(waxlab_app::similarity::search::TrackScoreQuery {
                    source_path,
                    target_track_ids,
                })
            })
            .await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityTrackScores",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityTrackScores",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::DiscoveryBySeeds { query } => {
            let res = tokio::task::spawn_blocking(move || waxlab_app::similarity::discovery::discover_by_seeds(query))
                .await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::DiscoveryJourney { query } => {
            let res =
                tokio::task::spawn_blocking(move || waxlab_app::similarity::discovery::discover_journey(query)).await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryJourneyResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryJourneyResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::DiscoveryGalaxyMap { query } => {
            let res =
                tokio::task::spawn_blocking(move || waxlab_app::similarity::discovery::discover_galaxy_map(query))
                    .await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryMapResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryMapResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::DiscoveryJourneyAlternatives { query } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::discovery::discover_journey_alternatives(query)
            })
            .await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryJourneyAlternativesResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryJourneyAlternativesResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::DiscoveryClusters { query } => {
            let res = tokio::task::spawn_blocking(move || waxlab_app::similarity::discovery::discover_clusters(query))
                .await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryClustersResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryClustersResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::DiscoveryTrackSearch { query, limit } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::discovery::search_tracks_for_discovery(&query, limit.unwrap_or(25))
            })
            .await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryTrackSearchResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "discoveryTrackSearchResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::LibrarySyncConfig { roots, excluded } => {
            waxlab_app::similarity::set_library_scope(roots, excluded);
            send_socket(
                websocket,
                json!({
                    "action": "libraryConfigSynced",
                    "ok": true
                }),
            )
            .await
            .ok();
        }
        Action::LibraryGetAnalyzedPaths => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::db::with_db(|db| Ok(db.list_analyzed_paths()))
            })
            .await?;
            match res {
                Ok(paths) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "libraryAnalyzedPaths",
                            "ok": true,
                            "paths": paths
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "libraryAnalyzedPaths",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::LibraryGetTracks {
            query,
            only_unanalyzed,
            limit,
        } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::db::with_db(|db| {
                    Ok(db.list_library_tracks(
                        query.as_deref().unwrap_or(""),
                        only_unanalyzed.unwrap_or(false),
                        limit.unwrap_or(1_000_000),
                    ))
                })
            })
            .await?;
            match res {
                Ok(data) => {
                    let has_missing_dur = data.tracks.iter().any(|t| t.available && t.duration_sec <= 0.0);
                    send_socket(
                        websocket,
                        json!({
                            "action": "libraryTracksResults",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();

                    static DURATION_BACKFILL_STARTED: std::sync::atomic::AtomicBool =
                        std::sync::atomic::AtomicBool::new(false);
                    if has_missing_dur
                        && DURATION_BACKFILL_STARTED
                            .compare_exchange(
                                false,
                                true,
                                std::sync::atomic::Ordering::SeqCst,
                                std::sync::atomic::Ordering::SeqCst,
                            )
                            .is_ok()
                    {
                        let tx = context.bg_tx.clone();
                        tokio::spawn(async move {
                            let missing = tokio::task::spawn_blocking(|| {
                                waxlab_app::similarity::db::with_db(|db| Ok(db.list_tracks_missing_duration()))
                                    .unwrap_or_default()
                            })
                            .await
                            .unwrap_or_default();

                            for chunk in missing.chunks(200) {
                                let chunk_vec = chunk.to_vec();
                                let resolved = tokio::task::spawn_blocking(move || {
                                    let workers = std::thread::available_parallelism()
                                        .map(|n| n.get().clamp(2, 4))
                                        .unwrap_or(4)
                                        .min(chunk_vec.len());
                                    let next_i = std::sync::atomic::AtomicUsize::new(0);
                                    let out = std::sync::Mutex::new(Vec::<(String, String, String, f32)>::new());
                                    std::thread::scope(|s| {
                                        for _ in 0..workers {
                                            s.spawn(|| loop {
                                                let i = next_i.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                                if i >= chunk_vec.len() {
                                                    break;
                                                }
                                                let (ref fid, ref tid, ref p) = chunk_vec[i];
                                                if let Some(ms) = waxlab_tag::read_audio_properties(p).duration_ms {
                                                    let dur = (ms as f32) / 1000.0;
                                                    if dur > 0.0 {
                                                        if let Ok(mut g) = out.lock() {
                                                            g.push((
                                                                fid.clone(),
                                                                tid.clone(),
                                                                p.to_string_lossy().to_string(),
                                                                dur,
                                                            ));
                                                        }
                                                    }
                                                }
                                            });
                                        }
                                    });
                                    let rows = out.into_inner().unwrap_or_default();
                                    let db_rows: Vec<(String, String, f32)> =
                                        rows.iter().map(|(f, t, _, d)| (f.clone(), t.clone(), *d)).collect();
                                    let ui_rows: Vec<serde_json::Value> = rows
                                        .into_iter()
                                        .map(|(_, _, p, d)| json!({ "path": p, "durationSec": d }))
                                        .collect();
                                    if !db_rows.is_empty() {
                                        let _ = waxlab_app::similarity::db::with_db(|db| {
                                            db.update_track_durations_batch(&db_rows);
                                            Ok(())
                                        });
                                    }
                                    ui_rows
                                })
                                .await
                                .unwrap_or_default();

                                if !resolved.is_empty() {
                                    let _ = tx.send(json!({
                                        "action": "libraryDurationsUpdated",
                                        "updates": resolved,
                                    }));
                                }
                            }
                        });
                    }
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "libraryTracksResults",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::LibraryDashboard => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::db::with_db(|db| Ok(db.library_dashboard_stats()))
            })
            .await?;
            match res {
                Ok(data) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "libraryDashboard",
                            "ok": true,
                            "data": data
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "libraryDashboard",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::LibraryDuplicatePaths => {
            let paths = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::db::with_db(|db| Ok(db.library_duplicate_paths()))
            })
            .await?
            .unwrap_or_default();
            let items: Vec<_> = paths
                .into_iter()
                .map(|(path, track_id)| json!({ "path": path, "trackId": track_id }))
                .collect();
            send_socket(
                websocket,
                json!({
                    "action": "libraryDuplicatePaths",
                    "items": items
                }),
            )
            .await
            .ok();
        }
        Action::LibraryScanCancel => {
            LIBRARY_SCAN_CANCELLED.store(true, std::sync::atomic::Ordering::Relaxed);
            library_scan_notify().notify_waiters();
        }
        Action::LibraryScanRoots { roots, excluded } => {
            waxlab_app::similarity::set_library_scope(roots.clone(), excluded);
            LIBRARY_SCAN_CANCELLED.store(false, std::sync::atomic::Ordering::Relaxed);
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                let existing_paths = std::sync::Arc::new(
                    waxlab_app::similarity::db::with_db(|db| Ok(db.list_all_indexed_paths())).unwrap_or_default(),
                );
                let existing_ref = existing_paths.clone();
                let notify = library_scan_notify();

                // Stage 1: Discover audio files without holding DB lock
                let tx_disc = tx.clone();
                let roots_clone = roots.clone();
                let discover_fut = tokio::task::spawn_blocking(move || {
                    let mut files: Vec<(usize, String, PathBuf)> = Vec::new();
                    let mut dirs_scanned = 0usize;
                    let mut last_emit = std::time::Instant::now() - std::time::Duration::from_millis(200);
                    let valid_roots: Vec<String> = roots_clone.into_iter().filter(|r| Path::new(r).is_dir()).collect();
                    let total_folders = valid_roots.len();

                    for (fi, root_str) in valid_roots.iter().enumerate() {
                        let mut stack: Vec<PathBuf> = vec![PathBuf::from(root_str)];
                        while let Some(dir) = stack.pop() {
                            if LIBRARY_SCAN_CANCELLED.load(std::sync::atomic::Ordering::Relaxed) {
                                return (files, total_folders, dirs_scanned, true);
                            }
                            dirs_scanned += 1;
                            let dir_str = dir.to_string_lossy().to_string();
                            let now = std::time::Instant::now();
                            if now.duration_since(last_emit).as_millis() >= 80 {
                                last_emit = now;
                                let _ = tx_disc.send(json!({
                                    "action": "libraryScanProgress",
                                    "stage": "scanning",
                                    "folder": root_str,
                                    "currentSubdir": dir_str,
                                    "folderIndex": fi + 1,
                                    "totalFolders": total_folders,
                                    "dirsScanned": dirs_scanned,
                                    "loaded": 0,
                                    "total": files.len(),
                                    "added": 0,
                                }));
                            }
                            if !waxlab_app::similarity::is_path_in_library(&dir_str) {
                                continue;
                            }
                            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
                            for entry in entries.flatten() {
                                let p = entry.path();
                                let name = entry.file_name().to_string_lossy().to_string();
                                if name.starts_with('.') {
                                    // Stale leftover of a write interrupted by crash/power loss
                                    // (tags, loudness, repair, converter; original is intact): reclaim the space.
                                    if waxlab_tag::is_safe_rewrite_temp(&name) {
                                        let stale = entry
                                            .metadata()
                                            .and_then(|m| m.modified())
                                            .ok()
                                            .and_then(|t| t.elapsed().ok())
                                            .map_or(false, |age| age.as_secs() > 3600);
                                        if stale {
                                            let _ = waxlab_fs::remove_temp_file(waxlab_fs::real(), &p);
                                        }
                                    }
                                    continue;
                                }
                                if p.is_dir() {
                                    let p_str = p.to_string_lossy().to_string();
                                    if waxlab_app::similarity::is_path_in_library(&p_str) {
                                        stack.push(p);
                                    }
                                    continue;
                                }
                                let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                                if waxlab_app::similarity::db::is_library_audio_ext(ext) {
                                    let p_str = p.to_string_lossy().to_string();
                                    match existing_paths.get(&p_str) {
                                        None => files.push((fi, root_str.clone(), p)),
                                        Some(&(size, mtime)) => {
                                            // Already indexed: re-read only if it changed on disk
                                            if waxlab_app::similarity::identity::get_file_stat(&p) != (size, mtime) {
                                                files.push((fi, root_str.clone(), p));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    (files, total_folders, dirs_scanned, false)
                });

                let (files, total_folders, dirs_scanned, disc_cancelled) = tokio::select! {
                    res = discover_fut => res.unwrap_or((Vec::new(), 0, 0, true)),
                    _ = notify.notified() => (Vec::new(), 0, 0, true),
                };

                let total_files = files.len();
                let mut total_added = 0usize;
                let mut total_updated = 0usize;
                let mut loaded = 0usize;
                let mut cancelled = disc_cancelled || LIBRARY_SCAN_CANCELLED.load(std::sync::atomic::Ordering::Relaxed);

                // Stage 2: Read tags in small chunks of 50 without holding DB lock, then commit batch
                if !cancelled && total_files > 0 {
                    for chunk in files.chunks(50) {
                        if LIBRARY_SCAN_CANCELLED.load(std::sync::atomic::Ordering::Relaxed) {
                            cancelled = true;
                            break;
                        }
                        let chunk_vec = chunk.to_vec();
                        let last_fi = chunk_vec.last().map(|x| x.0).unwrap_or(0);
                        let last_root = chunk_vec.last().map(|x| x.1.clone()).unwrap_or_default();
                        let last_subdir = chunk_vec
                            .last()
                            .and_then(|x| x.2.parent().map(|d| d.to_string_lossy().to_string()))
                            .unwrap_or_else(|| last_root.clone());

                        let parse_fut = tokio::task::spawn_blocking(move || {
                            let mut parsed = Vec::with_capacity(chunk_vec.len());
                            for (_, _, p) in chunk_vec {
                                if LIBRARY_SCAN_CANCELLED.load(std::sync::atomic::Ordering::Relaxed) {
                                    break;
                                }
                                parsed.push(waxlab_app::similarity::db::read_scanned_track(&p));
                            }
                            parsed
                        });

                        let parsed_opt = tokio::select! {
                            res = parse_fut => res.ok(),
                            _ = notify.notified() => {
                                cancelled = true;
                                None
                            },
                            _ = tokio::time::sleep(std::time::Duration::from_secs(15)) => None,
                        };

                        if cancelled {
                            break;
                        }
                        if let Some(parsed) = parsed_opt {
                            loaded += parsed.len();
                            if !parsed.is_empty() {
                                let (fresh, changed): (Vec<_>, Vec<_>) = parsed
                                    .into_iter()
                                    .partition(|t| !existing_ref.contains_key(t.path.to_string_lossy().as_ref()));
                                let (added_now, updated_now) = waxlab_app::similarity::db::with_db(|db| {
                                    Ok((db.insert_library_batch(&fresh), db.update_library_batch(&changed)))
                                })
                                .unwrap_or((0, 0));
                                total_added += added_now;
                                total_updated += updated_now;
                            }
                        } else {
                            // Chunk timed out on a bad file: skip chunk and keep going
                            loaded += chunk.len();
                        }

                        let _ = tx.send(json!({
                            "action": "libraryScanProgress",
                            "stage": "indexing",
                            "folder": last_root,
                            "currentSubdir": last_subdir,
                            "folderIndex": last_fi + 1,
                            "totalFolders": total_folders,
                            "dirsScanned": dirs_scanned,
                            "loaded": loaded,
                            "total": total_files,
                            "added": total_added,
                        }));
                    }
                }

                let list_res =
                    waxlab_app::similarity::db::with_db(|db| Ok(db.list_library_tracks("", false, 1_000_000)));
                match list_res {
                    Ok(data) => {
                        let _ = tx.send(json!({
                            "action": "libraryScanDone",
                            "ok": true,
                            "cancelled": cancelled,
                            "added": total_added,
                            "updated": total_updated,
                            "data": data
                        }));
                    }
                    Err(e) => {
                        let _ = tx.send(json!({
                            "action": "libraryScanDone",
                            "ok": false,
                            "error": e.to_string()
                        }));
                    }
                }
            });
        }
        Action::SimilarityStats => {
            let res = tokio::task::spawn_blocking(waxlab_app::similarity::search::get_stats).await?;
            match res {
                Ok(stats) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityStats",
                            "ok": true,
                            "stats": stats
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityStats",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::SimilarityRebuildIndex => {
            let res = tokio::task::spawn_blocking(waxlab_app::similarity::search::rebuild_index).await?;
            match res {
                Ok(stats) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityStats",
                            "ok": true,
                            "stats": stats
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityStats",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::SimilarityPurgeMissing => {
            let res = tokio::task::spawn_blocking(waxlab_app::similarity::search::purge_missing).await?;
            match res {
                Ok((purged, stats)) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityPurged",
                            "ok": true,
                            "purged": purged,
                            "stats": stats
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityPurged",
                            "ok": false,
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::SimilarityRootsList { stream_download_dir } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::db::with_db(|db| {
                    let auto_updated = db.sync_mounted_roots(stream_download_dir.as_deref());
                    let roots = db.list_library_roots();
                    let missing = db.list_missing_files(20);
                    Ok((auto_updated, roots, missing))
                })
            })
            .await?;
            match res {
                Ok((auto_updated, roots, missing)) => {
                    if auto_updated > 0 {
                        waxlab_app::similarity::search::invalidate_vector_cache();
                    }
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityRoots",
                            "autoUpdated": auto_updated,
                            "roots": roots,
                            "missingSamples": missing,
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
        Action::SimilarityRootRelink { root_id, new_path } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::db::with_db(|db| {
                    let updated = db.relink_root(&root_id, &new_path);
                    let roots = db.list_library_roots();
                    let missing = db.list_missing_files(20);
                    Ok((updated, roots, missing))
                })
            })
            .await?;
            match res {
                Ok((updated, roots, missing)) => {
                    waxlab_app::similarity::search::invalidate_vector_cache();
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityRootRelinked",
                            "updated": updated,
                            "roots": roots,
                            "missingSamples": missing,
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
        Action::SimilarityRelocateMissing { old_path, new_path } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::db::with_db(|db| {
                    let updated = db.relocate_missing_prefix(&old_path, &new_path);
                    let roots = db.list_library_roots();
                    let missing = db.list_missing_files(20);
                    Ok((updated, roots, missing))
                })
            })
            .await?;
            match res {
                Ok((updated, roots, missing)) => {
                    waxlab_app::similarity::search::invalidate_vector_cache();
                    send_socket(
                        websocket,
                        json!({
                            "action": "similarityMissingRelocated",
                            "updated": updated,
                            "roots": roots,
                            "missingSamples": missing,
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

        Action::PlaylistListTree => {
            let res = tokio::task::spawn_blocking(waxlab_app::similarity::playlists::list_nodes).await?;
            match res {
                Ok(nodes) => {
                    send_socket(websocket, json!({ "action": "playlistTree", "nodes": nodes }))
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
        Action::PlaylistCreateNode {
            parent_id,
            kind,
            name,
            color,
            smart_rules_json,
            smart_limit,
            smart_sort,
        } => {
            let res = tokio::task::spawn_blocking(move || {
                let node = waxlab_app::similarity::playlists::create_node(
                    parent_id,
                    &kind,
                    &name,
                    &color,
                    &smart_rules_json,
                    smart_limit,
                    &smart_sort,
                )?;
                let nodes = waxlab_app::similarity::playlists::list_nodes()?;
                Ok::<_, Error>((node, nodes))
            })
            .await?;
            match res {
                Ok((node, nodes)) => {
                    send_socket(
                        websocket,
                        json!({ "action": "playlistNodeCreated", "node": node, "nodes": nodes }),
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
        Action::PlaylistUpdateNode {
            node_id,
            name,
            parent_id,
            color,
            smart_rules_json,
            smart_limit,
            smart_sort,
        } => {
            let res = tokio::task::spawn_blocking(move || {
                let node = waxlab_app::similarity::playlists::update_node(
                    &node_id,
                    name,
                    parent_id,
                    color,
                    smart_rules_json,
                    smart_limit,
                    smart_sort,
                )?;
                let nodes = waxlab_app::similarity::playlists::list_nodes()?;
                Ok::<_, Error>((node, nodes))
            })
            .await?;
            match res {
                Ok((node, nodes)) => {
                    send_socket(
                        websocket,
                        json!({ "action": "playlistNodeUpdated", "node": node, "nodes": nodes }),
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
        Action::PlaylistDeleteNode { node_id } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::playlists::delete_node(&node_id)?;
                let nodes = waxlab_app::similarity::playlists::list_nodes()?;
                Ok::<_, Error>((node_id, nodes))
            })
            .await?;
            match res {
                Ok((deleted_id, nodes)) => {
                    send_socket(
                        websocket,
                        json!({ "action": "playlistNodeDeleted", "nodeId": deleted_id, "nodes": nodes }),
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
        Action::PlaylistReorderNodes {
            parent_id,
            ordered_node_ids,
        } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::playlists::reorder_nodes(parent_id, &ordered_node_ids)
            })
            .await?;
            match res {
                Ok(nodes) => {
                    send_socket(websocket, json!({ "action": "playlistTree", "nodes": nodes }))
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
        Action::PlaylistGetTracks { node_id } => {
            let nid = node_id.clone();
            let res = tokio::task::spawn_blocking(move || waxlab_app::similarity::playlists::get_tracks(&nid)).await?;
            match res {
                Ok(tracks) => {
                    send_socket(
                        websocket,
                        json!({ "action": "playlistTracks", "nodeId": node_id, "tracks": tracks }),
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
        Action::PlaylistAddTracks { playlist_id, paths } => {
            let pid = playlist_id.clone();
            let res = tokio::task::spawn_blocking(move || {
                let added = waxlab_app::similarity::playlists::add_tracks(&pid, &paths)?;
                let nodes = waxlab_app::similarity::playlists::list_nodes()?;
                Ok::<_, Error>((added, nodes))
            })
            .await?;
            match res {
                Ok((added, nodes)) => {
                    send_socket(websocket, json!({ "action": "playlistTracksAdded", "playlistId": playlist_id, "added": added, "nodes": nodes })).await.ok();
                }
                Err(e) => {
                    send_socket(websocket, json!({ "action": "error", "message": e.to_string() }))
                        .await
                        .ok();
                }
            }
        }
        Action::PlaylistRemoveItems { playlist_id, item_ids } => {
            let pid = playlist_id.clone();
            let res = tokio::task::spawn_blocking(move || {
                let removed = waxlab_app::similarity::playlists::remove_items(&pid, &item_ids)?;
                let tracks = waxlab_app::similarity::playlists::get_tracks(&pid)?;
                let nodes = waxlab_app::similarity::playlists::list_nodes()?;
                Ok::<_, Error>((removed, tracks, nodes))
            })
            .await?;
            match res {
                Ok((removed, tracks, nodes)) => {
                    send_socket(websocket, json!({ "action": "playlistItemsRemoved", "playlistId": playlist_id, "removed": removed, "tracks": tracks, "nodes": nodes })).await.ok();
                }
                Err(e) => {
                    send_socket(websocket, json!({ "action": "error", "message": e.to_string() }))
                        .await
                        .ok();
                }
            }
        }
        Action::PlaylistDuplicateItems { playlist_id, item_ids } => {
            let pid = playlist_id.clone();
            let res = tokio::task::spawn_blocking(move || {
                let new_ids = waxlab_app::similarity::playlists::duplicate_items(&pid, &item_ids)?;
                let tracks = waxlab_app::similarity::playlists::get_tracks(&pid)?;
                let nodes = waxlab_app::similarity::playlists::list_nodes()?;
                Ok::<_, Error>((new_ids, tracks, nodes))
            })
            .await?;
            match res {
                Ok((new_ids, tracks, nodes)) => {
                    send_socket(websocket, json!({ "action": "playlistItemsDuplicated", "playlistId": playlist_id, "newItemIds": new_ids, "tracks": tracks, "nodes": nodes })).await.ok();
                }
                Err(e) => {
                    send_socket(websocket, json!({ "action": "error", "message": e.to_string() }))
                        .await
                        .ok();
                }
            }
        }
        Action::PlaylistReorderItems {
            playlist_id,
            ordered_item_ids,
        } => {
            let pid = playlist_id.clone();
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::playlists::reorder_items(&pid, &ordered_item_ids)?;
                waxlab_app::similarity::playlists::get_tracks(&pid)
            })
            .await?;
            match res {
                Ok(tracks) => {
                    send_socket(
                        websocket,
                        json!({ "action": "playlistItemsReordered", "playlistId": playlist_id, "tracks": tracks }),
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
        Action::PlaylistExportM3u { node_id, dest_path } => {
            let res = tokio::task::spawn_blocking(move || {
                waxlab_app::similarity::playlists::export_m3u(&node_id, &dest_path)
            })
            .await?;
            match res {
                Ok(count) => {
                    send_socket(websocket, json!({ "action": "playlistM3uExported", "count": count }))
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
        Action::PlaylistImportM3u {
            m3u_path,
            parent_id,
            name,
        } => {
            let res = tokio::task::spawn_blocking(move || {
                let (node, count) = waxlab_app::similarity::playlists::import_m3u(&m3u_path, parent_id, name)?;
                let nodes = waxlab_app::similarity::playlists::list_nodes()?;
                Ok::<_, Error>((node, count, nodes))
            })
            .await?;
            match res {
                Ok((node, count, nodes)) => {
                    send_socket(
                        websocket,
                        json!({ "action": "playlistM3uImported", "node": node, "count": count, "nodes": nodes }),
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

        // Stream platforms, API calls are blocking. Errors are sent as `streamError` so the UI can recover.
        Action::StreamStatus => {
            send_socket(
                websocket,
                json!({ "action": "streamStatus", "platforms": waxlab_stream::status() }),
            )
            .await?;
        }
        Action::StreamConfigure {
            platform,
            client_id,
            client_secret,
            api_key,
        } => {
            // YouTube API key is validated with a request
            if let Err(e) = tokio::task::block_in_place(|| {
                waxlab_stream::configure(platform, &client_id, client_secret.as_deref(), api_key.as_deref())
            }) {
                send_socket(websocket, stream_error(platform, "configure", e)).await?;
            }
            send_socket(
                websocket,
                json!({ "action": "streamStatus", "platforms": waxlab_stream::status() }),
            )
            .await?;
        }
        Action::StreamLogin { platform } => {
            // Waits for browser authorization in background, UI polls `streamStatus`
            match waxlab_stream::login_start(platform) {
                Ok(login) => {
                    webbrowser::open(&login.url).ok();
                    send_socket(websocket, json!({ "action": "streamLoginUrl", "platform": platform, "url": login.url, "userCode": login.user_code })).await?;
                }
                Err(e) => send_socket(websocket, stream_error(platform, "login", e)).await?,
            }
            send_socket(
                websocket,
                json!({ "action": "streamStatus", "platforms": waxlab_stream::status() }),
            )
            .await?;
        }
        Action::StreamLoginCancel { platform } => {
            waxlab_stream::login_cancel(platform);
            send_socket(
                websocket,
                json!({ "action": "streamStatus", "platforms": waxlab_stream::status() }),
            )
            .await?;
        }
        Action::StreamLogout { platform } => {
            if let Err(e) = waxlab_stream::logout(platform) {
                send_socket(websocket, stream_error(platform, "logout", e)).await?;
            }
            send_socket(
                websocket,
                json!({ "action": "streamStatus", "platforms": waxlab_stream::status() }),
            )
            .await?;
        }
        Action::StreamLibrary { platform } => {
            let result = tokio::task::block_in_place(|| waxlab_stream::provider(platform)?.library());
            send_socket(
                websocket,
                match result {
                    Ok(collections) => {
                        json!({ "action": "streamLibrary", "platform": platform, "collections": collections })
                    }
                    Err(e) => stream_error(platform, "library", e),
                },
            )
            .await?;
        }
        Action::StreamTracks {
            platform,
            kind,
            id,
            cursor,
        } => {
            let result =
                tokio::task::block_in_place(|| waxlab_stream::provider(platform)?.tracks(kind, &id, cursor.as_deref()));
            send_socket(websocket, match result {
                Ok(page) => json!({ "action": "streamTracks", "platform": platform, "kind": kind, "id": id, "append": cursor.is_some(), "page": page }),
                Err(e) => stream_error(platform, "tracks", e),
            }).await?;
        }
        Action::StreamArtist { platform, id } => {
            let result = tokio::task::block_in_place(|| waxlab_stream::provider(platform)?.artist_albums(&id));
            send_socket(
                websocket,
                match result {
                    Ok(albums) => json!({ "action": "streamArtist", "platform": platform, "id": id, "albums": albums }),
                    Err(e) => stream_error(platform, "artist", e),
                },
            )
            .await?;
        }
        // Pasted link: open what it points to, on its own platform
        Action::StreamSearch { platform, query, .. } if waxlab_stream::parse_link(&query).is_some() => {
            let (target, kind, id) = waxlab_stream::parse_link(&query).unwrap();
            let result = tokio::task::block_in_place(|| -> Result<Value, Error> {
                let provider = waxlab_stream::provider(target)?;
                Ok(match kind {
                    LinkKind::Track => match provider.track(&id)? {
                        Some(track) => json!({ "track": track }),
                        // Short links (SoundCloud) can also be sets or users
                        None if id.starts_with("http") => {
                            json!({ "collection": provider.collection(CollectionKind::Playlist, &id)? })
                        }
                        None => return Err(anyhow!("{} didn't find this track", target.name())),
                    },
                    LinkKind::Collection(kind) => json!({ "collection": provider.collection(kind, &id)? }),
                })
            });
            send_socket(
                websocket,
                match result {
                    Ok(mut link) => {
                        link["action"] = json!("streamLink");
                        link["platform"] = json!(platform);
                        link["target"] = json!(target);
                        link
                    }
                    Err(e) => stream_error(platform, "search", e),
                },
            )
            .await?;
        }
        Action::StreamSearch {
            platform,
            query,
            cursor,
        } => {
            let result = tokio::task::block_in_place(|| {
                let provider = waxlab_stream::provider(platform)?;
                match &cursor {
                    Some(c) => provider.search_more(&query, Some(c)),
                    None => provider.search(&query),
                }
            });
            send_socket(websocket, match result {
                Ok(results) => json!({ "action": "streamSearch", "platform": platform, "query": query, "append": cursor.is_some(), "results": results }),
                Err(e) => stream_error(platform, "search", e),
            }).await?;
        }
        Action::StreamMatch { track, targets } => {
            // Results per target platform, errors don't stop the others. Always answers, the UI queue waits for it.
            let source = tokio::task::block_in_place(|| waxlab_stream::complete_track(&track));
            let mut results = serde_json::Map::new();
            let mut needs_login = vec![];
            for target in targets.into_iter().filter(|t| *t != track.platform) {
                let result = tokio::task::block_in_place(|| {
                    waxlab_stream::provider(target).and_then(|p| waxlab_stream::find_matches(&source, p.as_ref()))
                });
                results.insert(
                    target.id().to_string(),
                    match result {
                        Ok(matches) => json!({ "matches": matches }),
                        Err(e) => {
                            if !waxlab_stream::is_connected(target) {
                                needs_login.push(target);
                            }
                            json!({ "error": e.to_string() })
                        }
                    },
                );
            }
            send_socket(websocket, json!({ "action": "streamMatch", "platform": track.platform, "id": track.id, "isrc": source.isrc, "results": results })).await?;
            if !needs_login.is_empty() {
                send_socket(
                    websocket,
                    json!({ "action": "streamStatus", "platforms": waxlab_stream::status() }),
                )
                .await?;
            }
        }
        Action::StreamPlayer { player } => {
            let result = tokio::task::block_in_place(|| {
                waxlab_stream::Session::new(Platform::Spotify)
                    .and_then(|session| waxlab_stream::spotify::Spotify { session }.player(player))
            });
            send_socket(
                websocket,
                match result {
                    Ok(state) => json!({ "action": "streamPlayer", "platform": Platform::Spotify, "state": state }),
                    Err(e) => stream_error(Platform::Spotify, "player", e),
                },
            )
            .await?;
        }
        Action::StreamTidalPlay {
            track_id,
            audio_quality,
        } => {
            let quality = audio_quality.unwrap_or_else(|| "LOSSLESS".to_string());
            let result = tokio::task::block_in_place(|| {
                waxlab_stream::Session::new(Platform::Tidal)
                    .and_then(|session| waxlab_stream::tidal::Tidal { session }.playback_info(&track_id, &quality))
            });
            send_socket(websocket, match result {
                Ok(playback) => json!({ "action": "streamTidalPlay", "platform": Platform::Tidal, "trackId": track_id, "playback": playback }),
                Err(e) => stream_error(Platform::Tidal, "player", e),
            }).await?;
        }
        Action::StreamAudioPlay {
            platform,
            track_id,
            url,
        } => {
            let target = if url.is_empty() { &track_id } else { &url };
            let result = tokio::task::block_in_place(|| {
                let session = waxlab_stream::Session::new(platform)?;
                match platform {
                    Platform::Bandcamp => waxlab_stream::bandcamp::Bandcamp { session }.resolve_stream_url(target),
                    _ => Err(anyhow!("Direct audio playback is not supported on {}", platform.name())),
                }
            });
            send_socket(websocket, match result {
                Ok(stream_url) => json!({ "action": "streamAudioPlay", "platform": platform, "trackId": track_id, "url": stream_url }),
                Err(e) => stream_error(platform, "player", e),
            }).await?;
        }
        Action::StreamDownload {
            track,
            output_dir,
            template,
            tidal_quality,
            convert_format,
        } => {
            let platform = track.platform;
            let track_id = track.id.clone();
            let result = tokio::task::block_in_place(|| -> Result<PathBuf, Error> {
                let path =
                    waxlab_stream::download::download_track(&track, &output_dir, &template, tidal_quality.as_deref())?;
                if let Some(fmt) = convert_format.as_deref().filter(|s| !s.trim().is_empty()) {
                    return converter::convert_audio(&context.app, &path, fmt, Some(false));
                }
                Ok(path)
            });
            send_socket(
                websocket,
                match result {
                    Ok(path) => {
                        let path_str = path.to_string_lossy().to_string();
                        let plat_str = format!("{platform:?}").to_lowercase();
                        let tid = track_id.clone();
                        let p_clone = path_str.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            let _ = waxlab_app::similarity::db::with_db(|db| {
                                db.record_stream_download(&plat_str, &tid, &p_clone);
                                Ok(())
                            });
                        })
                        .await;
                        json!({
                            "action": "streamDownload",
                            "platform": platform,
                            "trackId": track_id,
                            "path": path_str,
                            "dir": path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
                        })
                    }
                    Err(e) => {
                        let mut err = stream_error(platform, "download", e);
                        err["trackId"] = json!(track_id);
                        err
                    }
                },
            )
            .await?;
        }
        Action::StreamDownloadedKeys => {
            let keys = tokio::task::spawn_blocking(|| {
                waxlab_app::similarity::db::with_db(|db| Ok(db.list_stream_downloaded_keys())).unwrap_or_default()
            })
            .await
            .unwrap_or_default();
            send_socket(
                websocket,
                json!({
                    "action": "streamDownloadedKeys",
                    "keys": keys,
                }),
            )
            .await?;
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
            let source = AudioSources::from_path(&path)?;
            let (waveform_rx, cancel_tx) = source.generate_waveform(180)?;
            // Streamed
            for wave in waveform_rx {
                send_socket(
                    websocket,
                    json!({
                        "action": "waveformWave",
                        "wave": wave
                    }),
                )
                .await
                .ok();
                // Check reply
                if websocket.recv().await.is_none() {
                    cancel_tx.send(true).ok();
                }
            }
            // Done
            send_socket(
                websocket,
                json!({
                    "action": "waveformDone",
                }),
            )
            .await
            .ok();
        }
        // Load player file
        Action::PlayerLoad { path } => {
            let source = AudioSources::from_path(&path)?;
            // Meta
            let tag = Tag::load_file(&path, false)?;
            let title = tag
                .tag()
                .get_field(Field::Title)
                .map(|i| i.first().map(String::from))
                .flatten();
            let artists = tag.tag().get_field(Field::Artist).unwrap_or(vec![]);
            // Send to UI
            send_socket(
                websocket,
                json!({
                    "action": "playerLoad",
                    "title": title,
                    "artists": artists,
                    "duration": source.duration() as u64
                }),
            )
            .await
            .ok();
            // Load
            context.player.load_file(source);
        }
        //  Controls
        Action::PlayerPlay => context.player.play(),
        Action::PlayerPause => context.player.pause(),
        Action::PlayerSeek { pos } => {
            send_socket(
                websocket,
                json!({
                    "action": "playerSync",
                    "playing": context.player.seek(pos)
                }),
            )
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
            // Authorize cached
            if let Some(spotify) = Spotify::try_cached_token(&client_id, &client_secret) {
                context.spotify = Some(spotify);
            // Authorize new
            } else {
                let (auth_url, client) = Spotify::generate_auth_url(&client_id, &client_secret)?;
                webbrowser::open(&auth_url)?;
                let spotify = tokio::task::spawn_blocking(move || Spotify::auth_server(client)).await??;
                context.spotify = Some(spotify);
            }
            send_socket(
                websocket,
                json!({
                    "action": "spotifyAuthorized",
                    "value": true
                }),
            )
            .await
            .ok();
            debug!("Spotify Authorized!");
        }
        // Check if authorized
        Action::SpotifyAuthorized => {
            send_socket(
                websocket,
                json!({
                    "action": "spotifyAuthorized",
                    "value": context.spotify.is_some()
                }),
            )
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
            // Windows root dir override
            let path = if cfg!(windows) && path.to_string_lossy() == "/" {
                if child.is_empty() {
                    PathBuf::from("/".to_string())
                } else {
                    PathBuf::from(format!("{}\\", child))
                }
            } else {
                canonicalize(PathBuf::from(path).join(child))?
            };

            let e = match base {
                true => FolderBrowser::generate_base(&path)?,
                false => FolderBrowser::list_dir(&path)?,
            };

            send_socket(
                websocket,
                json!({
                    "action": "folderBrowser",
                    "entry": e,
                    "base": base,
                    "path": path
                }),
            )
            .await
            .ok();
        }
        Action::ExternalStorages => {
            let storages = tokio::task::spawn_blocking(|| {
                let list = list_external_storages();
                let _ = waxlab_app::similarity::db::with_db(|db| {
                    if db.sync_mounted_roots(None) > 0 {
                        waxlab_app::similarity::search::invalidate_vector_cache();
                    }
                    Ok(())
                });
                list
            })
            .await
            .unwrap_or_default();
            send_socket(
                websocket,
                json!({
                    "action": "externalStorages",
                    "storages": storages
                }),
            )
            .await
            .ok();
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
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().submit_job(req).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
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
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().submit_job(req).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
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
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().submit_job(req).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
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
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().submit_job(req).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferList => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                match tokio::task::spawn_blocking(|| transfer_bridge().list_jobs())
                    .await
                    .unwrap_or(Err(anyhow!("Task join error")))
                {
                    Ok(jobs) => {
                        let _ = tx.send(json!({
                            "action": "transferSnapshot",
                            "jobs": jobs,
                        }));
                    }
                    Err(e) => {
                        let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                    }
                }
            });
        }
        Action::TransferPause { job_id } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().pause_job(&job_id).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferResume { job_id } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().resume_job(&job_id).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferPrioritize { job_id } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().prioritize_job(&job_id).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferCancel {
            job_id,
            cleanup_partial,
        } => {
            let clean = cleanup_partial.unwrap_or(false);
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().cancel_job(&job_id, clean).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferRetryFailed { job_id } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().retry_failed(&job_id).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferDismiss { job_id } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().dismiss_job(&job_id).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferClearFinished => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().clear_finished().await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::TransferMarkUiSynced { job_id } => {
            tokio::spawn(async move {
                let _ = transfer_bridge().mark_ui_synced(&job_id).await;
            });
        }

        // Manually tag a file
        Action::ManualTag { config, path } => tags::manual_tag(&context.app, config, path),
        // Apply the tags from manual tagger (writes files: keep it off the socket loop)
        Action::ManualTagApply { matches, path, config } => tags::manual_tag_apply(&context.app, matches, path, config),

        Action::RepoManifest => {
            send_socket(
                websocket,
                json!({
                    "action": "repoManifest",
                    "manifest": waxlab_autotag::repo::fetch_manifest_async().await?
                }),
            )
            .await
            .ok();
        }
        Action::InstallPlatform { id, version, is_native } => {
            match waxlab_autotag::repo::install_platform(&id, &version, is_native) {
                Ok(_) => send_socket(
                    websocket,
                    json!({
                        "action": "installPlatform",
                        "status": "ok"
                    }),
                )
                .await
                .ok(),
                Err(e) => {
                    error!("Failed installing platform {id}@{version}: {e}");
                    send_socket(
                        websocket,
                        json!({
                            "action": "installPlatform",
                            "status": "error",
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok()
                }
            };
        }
    }

    Ok(())
}

/// Read an image file as a data URL for the tag editor's cover art (max 30 MB).
fn read_image_data_url(path: &Path) -> Result<String, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "heic" => "image/heic",
        _ => return Err("Formato de imagem não suportado".to_string()),
    };
    let len = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if len > 30 * 1024 * 1024 {
        return Err("Imagem muito grande (máx. 30 MB)".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    use base64::Engine;
    Ok(format!(
        "data:{};base64,{}",
        mime,
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// fs-exempt: works only inside its own folder in the system temp dir, then hands over to a
/// shell script that swaps the app bundle/executable after the app exits
#[allow(clippy::disallowed_methods)]
fn perform_self_update(url: &str) -> anyhow::Result<()> {
    let tmp_dir = std::env::temp_dir().join("waxlab_dj_update");
    if tmp_dir.exists() {
        std::fs::remove_dir_all(&tmp_dir).ok();
    }
    std::fs::create_dir_all(&tmp_dir)?;

    let client = reqwest::blocking::Client::builder()
        .user_agent("WaxLab-DJ-Updater")
        .timeout(std::time::Duration::from_secs(300))
        .build()?;
    let mut resp = client.get(url).send()?.error_for_status()?;

    #[cfg(target_os = "macos")]
    {
        let zip_path = tmp_dir.join("WaxLabDJ-mac.zip");
        let mut file = std::fs::File::create(&zip_path)?;
        std::io::copy(&mut resp, &mut file)?;
        drop(file);

        let extract_dir = tmp_dir.join("extracted");
        std::fs::create_dir_all(&extract_dir)?;
        let status = waxlab_media::command("/usr/bin/unzip")
            .args(["-o", "-q"])
            .arg(&zip_path)
            .arg("-d")
            .arg(&extract_dir)
            .status()?;
        if !status.success() {
            return Err(anyhow!("Failed to extract update archive"));
        }

        let new_app = std::fs::read_dir(&extract_dir)?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
            .ok_or_else(|| anyhow!("No .app bundle found in update archive"))?;

        let exe = std::env::current_exe()?;
        let target_app = exe
            .ancestors()
            .find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
            .ok_or_else(|| anyhow!("App is not running from a .app bundle (use GitHub download)"))?
            .to_path_buf();

        let script = format!(
            "sleep 1 && rm -rf \"{dst}\" && mv \"{src}\" \"{dst}\" && xattr -cr \"{dst}\" 2>/dev/null || true; open -n \"{dst}\"",
            src = new_app.display(),
            dst = target_app.display()
        );
        waxlab_media::command("/bin/sh").args(["-c", &script]).spawn()?;
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        let new_exe = tmp_dir.join("waxlab-dj-new.exe");
        let mut file = std::fs::File::create(&new_exe)?;
        std::io::copy(&mut resp, &mut file)?;
        drop(file);

        let current_exe = std::env::current_exe()?;
        let cmd = format!(
            "ping 127.0.0.1 -n 2 > nul & move /Y \"{src}\" \"{dst}\" & start \"\" \"{dst}\"",
            src = new_exe.display(),
            dst = current_exe.display()
        );
        waxlab_media::command("cmd").args(["/C", &cmd]).spawn()?;
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        let tgz_path = tmp_dir.join("WaxLabDJ-linux.tar.gz");
        let mut file = std::fs::File::create(&tgz_path)?;
        std::io::copy(&mut resp, &mut file)?;
        drop(file);

        let extract_dir = tmp_dir.join("extracted");
        std::fs::create_dir_all(&extract_dir)?;
        let status = waxlab_media::command("tar")
            .args(["zxf"])
            .arg(&tgz_path)
            .arg("-C")
            .arg(&extract_dir)
            .status()?;
        if !status.success() {
            return Err(anyhow!("Failed to extract update archive"));
        }
        let new_bin = [extract_dir.join("waxlab-dj"), extract_dir.join("WaxLabDJ")]
            .into_iter()
            .find(|p| p.exists())
            .ok_or_else(|| anyhow!("Updated binary not found in archive"))?;
        let current_exe = std::env::current_exe()?;
        let script = format!(
            "sleep 1 && chmod +x \"{src}\" && mv -f \"{src}\" \"{dst}\" && \"{dst}\" &",
            src = new_bin.display(),
            dst = current_exe.display()
        );
        waxlab_media::command("/bin/sh").args(["-c", &script]).spawn()?;
        return Ok(());
    }

    #[allow(unreachable_code)]
    Err(anyhow!("Unsupported OS for self-update"))
}

/// List external / removable storage volumes (USB drives, external HDDs) per OS
fn list_external_storages() -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    #[cfg(target_os = "macos")]
    {
        // Read mount flags (fs type + read-only) once for all /Volumes entries
        let mut mount_info: std::collections::HashMap<String, (String, bool)> = std::collections::HashMap::new();
        if let Ok(m_out) = waxlab_media::command("mount").output() {
            let text = String::from_utf8_lossy(&m_out.stdout);
            for line in text.lines() {
                if let Some(on_idx) = line.find(" on ") {
                    let rest = &line[on_idx + 4..];
                    if let Some(paren_idx) = rest.rfind(" (") {
                        let mpath = rest[..paren_idx].trim().to_string();
                        let flags = &rest[paren_idx + 2..rest.len().saturating_sub(1)];
                        let mut parts = flags.split(',').map(|s| s.trim());
                        let fs = parts.next().unwrap_or("").to_uppercase();
                        let ro = flags.split(',').any(|s| s.trim() == "read-only");
                        mount_info.insert(mpath, (fs, ro));
                    }
                }
            }
        }

        if let Ok(entries) = std::fs::read_dir("/Volumes") {
            for entry in entries.flatten() {
                let p = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.')
                    || name == "Macintosh HD"
                    || name == "Recovery"
                    || name == "Preboot"
                    || name == "VM"
                {
                    continue;
                }
                if let Ok(meta) = std::fs::symlink_metadata(&p) {
                    if !meta.file_type().is_symlink() && p.is_dir() {
                        let p_str = p.to_string_lossy().to_string();
                        let (fs_type, read_only) = mount_info
                            .get(&p_str)
                            .cloned()
                            .unwrap_or_else(|| (String::new(), false));
                        let (total_bytes, free_bytes) = df_space_bytes(&p_str);
                        out.push(json!({
                            "name": name,
                            "path": p_str,
                            "fsType": fs_type,
                            "readOnly": read_only,
                            "totalBytes": total_bytes,
                            "freeBytes": free_bytes,
                        }));
                    }
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        let mut ro_mounts: std::collections::HashSet<String> = std::collections::HashSet::new();
        if let Ok(mounts) = std::fs::read_to_string("/proc/mounts") {
            for line in mounts.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4 && cols[3].split(',').any(|o| o == "ro") {
                    ro_mounts.insert(cols[1].to_string());
                }
            }
        }
        let mut roots = vec![PathBuf::from("/mnt")];
        if let Ok(user) = std::env::var("USER") {
            roots.push(PathBuf::from(format!("/media/{user}")));
            roots.push(PathBuf::from(format!("/run/media/{user}")));
        }
        for root in roots {
            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        let p_str = p.to_string_lossy().to_string();
                        let (fs_type, total_bytes, free_bytes) = linux_df_info(&p_str);
                        let read_only = ro_mounts.contains(&p_str);
                        out.push(json!({
                            "name": name,
                            "path": p_str,
                            "fsType": fs_type,
                            "readOnly": read_only,
                            "totalBytes": total_bytes,
                            "freeBytes": free_bytes,
                        }));
                    }
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();
        for d in disks.list() {
            let mp = d.mount_point().to_string_lossy().to_string();
            if mp.eq_ignore_ascii_case("C:\\") {
                continue;
            }
            let label = d.name().to_string_lossy().trim().to_string();
            let drive_letter = mp.trim_end_matches('\\');
            let display = if label.is_empty() {
                format!("Drive ({drive_letter})")
            } else {
                format!("{label} ({drive_letter})")
            };
            out.push(json!({
                "name": display,
                "path": mp,
                "fsType": d.file_system().to_string_lossy().to_uppercase(),
                "readOnly": d.is_read_only(),
                "totalBytes": d.total_space(),
                "freeBytes": d.available_space(),
            }));
        }
    }
    out.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or("")
            .to_lowercase()
            .cmp(&b["name"].as_str().unwrap_or("").to_lowercase())
    });
    out
}

#[cfg(target_os = "linux")]
fn linux_df_info(path: &str) -> (String, u64, u64) {
    if let Ok(out) = waxlab_media::command("df").args(["-kT", path]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = text.lines().nth(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 5 {
                let fs = cols[1].to_uppercase();
                let total = cols[2].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                let free = cols[4].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                return (fs, total, free);
            }
        }
    }
    (String::new(), 0, 0)
}

#[cfg(target_os = "macos")]
fn df_space_bytes(path: &str) -> (u64, u64) {
    if let Ok(out) = waxlab_media::command("df").args(["-k", path]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = text.lines().nth(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            // Filesystem 1024-blocks Used Available Capacity ...
            if cols.len() >= 4 {
                let total = cols[1].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                let free = cols[3].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                return (total, free);
            }
        }
    }
    (0, 0)
}

static LIBRARY_SCAN_CANCELLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LIBRARY_SCAN_NOTIFY: std::sync::OnceLock<tokio::sync::Notify> = std::sync::OnceLock::new();

fn library_scan_notify() -> &'static tokio::sync::Notify {
    LIBRARY_SCAN_NOTIFY.get_or_init(tokio::sync::Notify::new)
}

fn sync_library_scope_from_ui(ui: &Value) {
    let has_roots_field = ui.get("libraryRoots").and_then(|v| v.as_array()).is_some();
    let roots: Vec<String> = if has_roots_field {
        ui["libraryRoots"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect()
    } else if let Some(p) = ui.get("path").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        vec![p.to_string()]
    } else {
        Vec::new()
    };
    let excluded: Vec<String> = ui
        .get("libraryExcluded")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    waxlab_app::similarity::set_library_scope(roots, excluded);
}
