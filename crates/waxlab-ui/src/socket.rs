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
use waxlab_loudness::{Loudness, LoudnessConfig};
use waxlab_platforms::spotify::Spotify;
use waxlab_player::{AudioPlayer, AudioSources};
use waxlab_playlist::{get_files_from_playlist_file, UIPlaylist, PLAYLIST_EXTENSIONS};
use waxlab_renamer::ac::Autocomplete;
use waxlab_renamer::docs::FullDocs;
use waxlab_renamer::{Renamer, RenamerConfig, TemplateParser};
use waxlab_shared::{Settings, COMMIT};
use waxlab_stream::spotify::PlayerCommand;
use waxlab_stream::{CollectionKind, LinkKind, Platform, StreamTrack};
use waxlab_tag::{Field, Tag, TagChanges, TagSeparators};
use waxlab_tagger::{AudioFileInfo, TaggerConfig, TrackMatch};

use crate::browser::{ExplorerOps, FileBrowser, FolderBrowser};
use crate::quicktag::{QuickTag, QuickTagFile};
use crate::tageditor::TagEditor;
use crate::StartContext;

fn deserialize_double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Ok(Some(Option::<T>::deserialize(deserializer)?))
}

static CONVERTER_STOP: waxlab_tag::StopSignal = waxlab_tag::StopSignal::new();
static MANUAL_TAG_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static RENAMER_STOP: waxlab_tag::StopSignal = waxlab_tag::StopSignal::new();
static ANALYZER_CANCEL_TX: std::sync::OnceLock<tokio::sync::watch::Sender<u64>> = std::sync::OnceLock::new();
static REPAIR_STOP: waxlab_tag::StopSignal = waxlab_tag::StopSignal::new();
static REPAIR_RUN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static LOUDNESS_RUN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static CONVERTER_RUN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static ANALYZER_RUN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static REPAIR_CANCEL_TX: std::sync::OnceLock<tokio::sync::watch::Sender<u64>> = std::sync::OnceLock::new();
static LOUDNESS_CANCEL_TX: std::sync::OnceLock<tokio::sync::watch::Sender<u64>> = std::sync::OnceLock::new();

fn analyzer_cancel_tx() -> &'static tokio::sync::watch::Sender<u64> {
    ANALYZER_CANCEL_TX.get_or_init(|| tokio::sync::watch::channel(0u64).0)
}

fn repair_cancel_tx() -> &'static tokio::sync::watch::Sender<u64> {
    REPAIR_CANCEL_TX.get_or_init(|| tokio::sync::watch::channel(0u64).0)
}

fn loudness_cancel_tx() -> &'static tokio::sync::watch::Sender<u64> {
    LOUDNESS_CANCEL_TX.get_or_init(|| tokio::sync::watch::channel(0u64).0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairConfig {
    pub path: Option<PathBuf>,
    #[serde(default = "default_true_repair")]
    pub subfolders: bool,
    #[serde(default = "default_true_repair")]
    pub dry_run: bool,
}

fn default_true_repair() -> bool {
    true
}
static TRACK_CUES_WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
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

fn is_m3u_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| PLAYLIST_EXTENSIONS.iter().any(|ext| e.eq_ignore_ascii_case(ext)))
            .unwrap_or(false)
}

fn resolve_m3u_audio_files(path: &Path) -> Vec<PathBuf> {
    match get_files_from_playlist_file(path) {
        Ok(list) => list
            .into_iter()
            .filter(|f| f.is_file() && waxlab_tag::is_supported_audio_path(f))
            .collect(),
        Err(e) => {
            warn!("Failed reading M3U playlist {}: {e}", path.display());
            Vec::new()
        }
    }
}

struct QtLoadJobHandle {
    path: String,
    is_limited: bool,
    recursive: bool,
    paused: std::sync::Arc<std::sync::atomic::AtomicBool>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
static QT_LOAD_JOBS: std::sync::OnceLock<std::sync::Mutex<HashMap<String, QtLoadJobHandle>>> =
    std::sync::OnceLock::new();

fn qt_load_jobs() -> &'static std::sync::Mutex<HashMap<String, QtLoadJobHandle>> {
    QT_LOAD_JOBS.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MixdownClip {
    path: PathBuf,
    timeline_start: f64,
    trim_start: f64,
    trim_end: f64,
    fade_in: f64,
    fade_out: f64,
    gain_db: f64,
    pan: f64,
    #[serde(default)]
    normalize: bool,
    #[serde(default = "default_loudness_lufs")]
    loudness_lufs: f64,
    #[serde(default)]
    comp: bool,
    #[serde(default)]
    hpf_hz: f64,
    #[serde(default = "default_lpf_hz")]
    lpf_hz: f64,
    #[serde(default)]
    eq_low_db: f64,
    #[serde(default)]
    eq_mid_db: f64,
    #[serde(default)]
    eq_high_db: f64,
    #[serde(default)]
    delay_mix: f64,
    #[serde(default = "default_delay_ms")]
    delay_ms: f64,
    #[serde(default)]
    reverb_mix: f64,
    #[serde(default = "default_tempo_ratio")]
    tempo_ratio: f64,
    #[serde(default = "default_preserve_pitch")]
    preserve_pitch: bool,
    #[serde(default)]
    pitch_semitones: i32,
}

fn default_lpf_hz() -> f64 {
    20000.0
}
fn default_loudness_lufs() -> f64 {
    -14.0
}
fn default_delay_ms() -> f64 {
    250.0
}
fn default_tempo_ratio() -> f64 {
    1.0
}
fn default_preserve_pitch() -> bool {
    true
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
    #[serde(rename_all = "camelCase")]
    EditExport {
        path: PathBuf,
        start_sec: f64,
        end_sec: f64,
        fade_in_sec: f64,
        fade_out_sec: f64,
        gain_db: f64,
        normalize: bool,
        format: String,
        overwrite: bool,
    },
    #[serde(rename_all = "camelCase")]
    EditMixdown {
        clips: Vec<MixdownClip>,
        format: String,
        normalize: bool,
        #[serde(default)]
        output_dir: Option<String>,
        #[serde(default)]
        output_name: Option<String>,
    },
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
        config: crate::ConverterConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    ConverterStop,
    RenamerStop,

    AnalyzerStart {
        config: crate::analyzer::AnalyzerConfig,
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
        query: crate::similarity::search::SimilarityQuery,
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
        query: crate::similarity::discovery::DiscoverySeedQuery,
    },
    DiscoveryJourney {
        query: crate::similarity::discovery::DiscoveryJourneyQuery,
    },
    DiscoveryJourneyAlternatives {
        query: crate::similarity::discovery::DiscoveryJourneyAlternativesQuery,
    },
    DiscoveryGalaxyMap {
        query: crate::similarity::discovery::DiscoveryMapQuery,
    },
    DiscoveryClusters {
        query: crate::similarity::discovery::DiscoveryClustersQuery,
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
}

impl SocketContext {
    pub fn new(start_context: StartContext, bg_tx: tokio::sync::mpsc::UnboundedSender<Value>) -> SocketContext {
        SocketContext {
            player: AudioPlayer::new(),
            spotify: None,
            start_context,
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
                            crate::similarity::search::invalidate_vector_cache();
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
        Action::OpenFolder { path } => {
            opener::open(&path).ok();
        }
        Action::OpenFile { path } => {
            opener::open(&path).ok();
        }
        Action::RevealFile { path } => {
            #[cfg(target_os = "macos")]
            {
                std::process::Command::new("open").arg("-R").arg(&path).spawn().ok();
            }
            #[cfg(target_os = "windows")]
            {
                crate::reveal_in_explorer(&path);
            }
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            {
                if let Some(parent) = path.parent() {
                    opener::open(parent).ok();
                }
            }
        }
        Action::ConvertAudio {
            path,
            format,
            delete_original,
        } => {
            // Runs in the background: a long ffmpeg job must not freeze the socket loop
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                let orig_path = path.clone();
                let result = tokio::task::spawn_blocking(move || {
                    let out =
                        crate::convert_audio_file(&path, &format, if delete_original { Some(true) } else { None })?;
                    let _ = crate::similarity::db::with_db(|db| {
                        db.on_file_moved_or_converted(&orig_path, &out, !delete_original);
                        Ok(())
                    });
                    Ok::<_, Error>(out)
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
            let p = path.clone();
            let info = tokio::task::spawn_blocking(move || QuickTagFile::from_path(&p, &TagSeparators::default()).ok())
                .await
                .unwrap_or(None);
            send_socket(
                websocket,
                json!({
                    "action": "editLoaded",
                    "path": path,
                    "meta": info
                }),
            )
            .await
            .ok();
        }
        Action::EditAnalyzeKey { path, clip_id } => {
            let res = tokio::task::spawn_blocking(move || {
                let cfg = crate::analyzer::AnalyzerConfig {
                    path: None,
                    subfolders: false,
                    analyze_bpm: false,
                    analyze_key: true,
                    key_format: "camelot".to_string(),
                    overwrite_bpm: false,
                    overwrite_key: false,
                    dry_run: true,
                    round_bpm: true,
                    analyze_similarity: false,
                    force_reanalyze_similarity: false,
                    use_discogs_effnet: false,
                    save_genre_from_model: false,
                    overwrite_genre: false,
                };
                crate::analyzer::analyze_file(&path, &cfg)
            })
            .await
            .unwrap_or_else(|e| crate::analyzer::AnalyzerFileResult {
                path: PathBuf::new(),
                state: "failed".to_string(),
                bpm: None,
                key: None,
                camelot: None,
                open_key: None,
                standard_key: None,
                confidence: None,
                detected_genre: None,
                similarity_status: None,
                track_id: None,
                error: Some(e.to_string()),
            });
            send_socket(
                websocket,
                json!({
                    "action": "editKeyAnalyzed",
                    "clipId": clip_id,
                    "camelot": res.camelot,
                    "openKey": res.open_key,
                    "standardKey": res.standard_key,
                    "confidence": res.confidence,
                    "error": res.error,
                }),
            )
            .await
            .ok();
        }
        Action::EditExport {
            path,
            start_sec,
            end_sec,
            fade_in_sec,
            fade_out_sec,
            gain_db,
            normalize,
            format,
            overwrite,
        } => {
            let result = tokio::task::spawn_blocking(move || -> Result<PathBuf, Error> {
                let ffmpeg = crate::find_ffmpeg().ok_or_else(|| anyhow!("ffmpeg not found"))?;
                let src_ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("wav")
                    .to_lowercase();
                let target_fmt = if format == "same" {
                    match src_ext.as_str() {
                        "mp3" => "mp3_320",
                        "flac" => "flac",
                        "wav" => "wav",
                        "aiff" | "aif" => "aiff",
                        "m4a" | "mp4" => "m4a_256",
                        "ogg" => "ogg",
                        _ => "wav",
                    }
                } else {
                    format.as_str()
                };
                let (ext, codec_args): (&str, Vec<&str>) = match target_fmt {
                    "mp3_320" => (
                        "mp3",
                        vec!["-vn", "-c:a", "libmp3lame", "-b:a", "320k", "-id3v2_version", "3"],
                    ),
                    "mp3_v0" => (
                        "mp3",
                        vec!["-vn", "-c:a", "libmp3lame", "-q:a", "0", "-id3v2_version", "3"],
                    ),
                    "flac" => ("flac", vec!["-vn", "-c:a", "flac"]),
                    "m4a_256" => ("m4a", vec!["-vn", "-c:a", "aac", "-b:a", "256k"]),
                    "wav" => ("wav", vec!["-vn", "-c:a", "pcm_s16le"]),
                    "aiff" => ("aiff", vec!["-vn", "-c:a", "pcm_s16be"]),
                    "ogg" => ("ogg", vec!["-vn", "-c:a", "libvorbis", "-q:a", "8"]),
                    other => return Err(anyhow!("Unsupported format: {other}")),
                };

                let parent = path.parent().ok_or_else(|| anyhow!("Invalid file path"))?;
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or_else(|| anyhow!("Invalid file name"))?;

                // Every output goes through a temp swapped in atomically (waxlab-fs, R-017): a
                // failed ffmpeg never leaves a half file nor destroys the one being replaced
                let final_out = if overwrite && src_ext == ext {
                    path.clone()
                } else {
                    let mut out = parent.join(format!("{stem} (edit).{ext}"));
                    if out.exists() && !overwrite {
                        for i in 2..1000 {
                            let cand = parent.join(format!("{stem} (edit {i}).{ext}"));
                            if !cand.exists() {
                                out = cand;
                                break;
                            }
                        }
                    }
                    out
                };

                let clip_dur = (end_sec - start_sec).max(0.05);
                let mut filters: Vec<String> = Vec::new();
                if gain_db.abs() > 0.05 {
                    filters.push(format!("volume={:.2}dB", gain_db));
                }
                if fade_in_sec > 0.01 {
                    let d = fade_in_sec.min(clip_dur);
                    filters.push(format!("afade=t=in:st=0:d={:.3}", d));
                }
                if fade_out_sec > 0.01 && clip_dur > fade_out_sec {
                    let st = (clip_dur - fade_out_sec).max(0.0);
                    filters.push(format!("afade=t=out:st={:.3}:d={:.3}", st, fade_out_sec));
                }
                if normalize {
                    filters.push("loudnorm=I=-14:TP=-1.0:LRA=11".to_string());
                }

                waxlab_fs::write_via_temp(waxlab_fs::real(), &final_out, |write_target| -> Result<(), Error> {
                    let mut cmd = waxlab_shared::sys::command(ffmpeg);
                    cmd.arg("-y")
                        .arg("-v")
                        .arg("error")
                        .arg("-ss")
                        .arg(format!("{:.4}", start_sec.max(0.0)))
                        .arg("-to")
                        .arg(format!("{:.4}", end_sec.max(0.05)))
                        .arg("-i")
                        .arg(&path)
                        .arg("-map_metadata")
                        .arg("0");
                    if !filters.is_empty() {
                        cmd.arg("-af").arg(filters.join(","));
                    }
                    for a in codec_args {
                        cmd.arg(a);
                    }
                    cmd.arg(write_target);

                    let out = cmd.output()?;
                    if !out.status.success() {
                        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        return Err(anyhow!(if err.is_empty() {
                            "ffmpeg export failed".to_string()
                        } else {
                            err
                        }));
                    }

                    if let Err(e) = crate::copy_tags_and_art(&path, write_target) {
                        warn!("Failed copying tags/art on edit export: {e}");
                    }
                    Ok(())
                })?;
                Ok(final_out)
            })
            .await
            .unwrap();

            match result {
                Ok(output_path) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "editExportDone",
                            "status": "ok",
                            "outputPath": output_path
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "editExportDone",
                            "status": "error",
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::EditMixdown {
            clips,
            format,
            normalize,
            output_dir,
            output_name,
        } => {
            if clips.is_empty() {
                send_socket(
                    websocket,
                    json!({
                        "action": "editMixdownDone",
                        "status": "error",
                        "error": "No active clips to export"
                    }),
                )
                .await
                .ok();
                return Ok(());
            }

            let (ext, codec_args): (&str, Vec<&str>) = match format.as_str() {
                "mp3_320" => (
                    "mp3",
                    vec!["-vn", "-c:a", "libmp3lame", "-b:a", "320k", "-id3v2_version", "3"],
                ),
                "mp3_v0" => (
                    "mp3",
                    vec!["-vn", "-c:a", "libmp3lame", "-q:a", "0", "-id3v2_version", "3"],
                ),
                "flac" => ("flac", vec!["-vn", "-c:a", "flac"]),
                "m4a_256" => ("m4a", vec!["-vn", "-c:a", "aac", "-b:a", "256k"]),
                "wav" => ("wav", vec!["-vn", "-c:a", "pcm_s16le"]),
                "aiff" => ("aiff", vec!["-vn", "-c:a", "pcm_s16be"]),
                _ => ("wav", vec!["-vn", "-c:a", "pcm_s16le"]),
            };

            let resolved_dir = output_dir
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .or_else(|| {
                    directories::UserDirs::new()
                        .and_then(|d| d.audio_dir().map(|p| p.to_path_buf()))
                        .or_else(|| {
                            std::env::var_os("HOME")
                                .or_else(|| std::env::var_os("USERPROFILE"))
                                .map(|h| PathBuf::from(h).join("Music"))
                        })
                        .map(|m| m.join("waxlab").join("edits"))
                })
                .unwrap_or_else(|| clips[0].path.parent().map(|p| p.to_path_buf()).unwrap_or_default());

            if let Err(e) = waxlab_fs::create_dir_all(waxlab_fs::real(), &resolved_dir) {
                send_socket(
                    websocket,
                    json!({
                        "action": "editMixdownDone",
                        "status": "error",
                        "error": format!("Failed to create output directory: {}", e)
                    }),
                )
                .await
                .ok();
                return Ok(());
            }

            let raw_name = output_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("mixdown");
            let clean_name: String = raw_name
                .chars()
                .map(|c| {
                    if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                        '_'
                    } else {
                        c
                    }
                })
                .collect();
            let clean_name = clean_name.trim_end_matches(&format!(".{ext}")).trim();
            let final_stem = if clean_name.is_empty() { "mixdown" } else { clean_name };
            // Never overwrite an existing file (R-018): a taken name gets " (copy)", " (copy 2)"…
            let out_path =
                waxlab_fs::unique_dest_path(waxlab_fs::real(), &resolved_dir, &format!("{final_stem}.{ext}"), false);

            let result = tokio::task::spawn_blocking(move || -> Result<PathBuf, Error> {
                let ffmpeg = crate::find_ffmpeg().ok_or_else(|| anyhow!("ffmpeg not found"))?;
                waxlab_fs::write_via_temp(waxlab_fs::real(), &out_path, |write_target| -> Result<(), Error> {
                    let mut cmd = waxlab_shared::sys::command(ffmpeg);
                    cmd.arg("-y").arg("-v").arg("error");

                    let mut filter_parts = Vec::new();
                    let mut mix_inputs = String::new();

                    for (i, c) in clips.iter().enumerate() {
                        cmd.arg("-i").arg(&c.path);
                        let ratio = c.tempo_ratio.clamp(0.25, 4.0);
                        let dur = ((c.trim_end - c.trim_start) / ratio).max(0.05);
                        let mut chain = format!(
                            "[{i}:a]atrim=start={:.4}:end={:.4},asetpts=PTS-STARTPTS",
                            c.trim_start.max(0.0),
                            c.trim_end.max(0.05)
                        );
                        let st = c.pitch_semitones.clamp(-12, 12);
                        if st != 0 {
                            let p = 2.0f64.powf(st as f64 / 12.0);
                            let rate_mult = if c.preserve_pitch { p } else { ratio * p };
                            let tempo_comp = if c.preserve_pitch { ratio / p } else { 1.0 / p };
                            chain.push_str(&format!(
                                ",aresample=44100,asetrate=44100*{rate_mult:.6},aresample=44100"
                            ));
                            crate::append_atempo_chain(&mut chain, tempo_comp);
                        } else if (ratio - 1.0).abs() > 0.002 {
                            if c.preserve_pitch {
                                crate::append_atempo_chain(&mut chain, ratio);
                            } else {
                                chain.push_str(&format!(",aresample=44100,asetrate=44100*{ratio:.5},aresample=44100"));
                            }
                        }
                        if c.hpf_hz > 25.0 {
                            chain.push_str(&format!(",highpass=f={:.1}", c.hpf_hz.clamp(20.0, 4000.0)));
                        }
                        if c.lpf_hz > 100.0 && c.lpf_hz < 19500.0 {
                            chain.push_str(&format!(",lowpass=f={:.1}", c.lpf_hz.clamp(200.0, 20000.0)));
                        }
                        if c.eq_low_db.abs() > 0.1 {
                            chain.push_str(&format!(",bass=g={:.2}:f=200", c.eq_low_db.clamp(-12.0, 12.0)));
                        }
                        if c.eq_mid_db.abs() > 0.1 {
                            chain.push_str(&format!(
                                ",equalizer=f=1000:t=q:w=0.9:g={:.2}",
                                c.eq_mid_db.clamp(-12.0, 12.0)
                            ));
                        }
                        if c.eq_high_db.abs() > 0.1 {
                            chain.push_str(&format!(",treble=g={:.2}:f=3500", c.eq_high_db.clamp(-12.0, 12.0)));
                        }
                        if c.comp {
                            chain.push_str(",acompressor=threshold=-18dB:ratio=4:attack=5:release=80");
                        }
                        if c.delay_mix > 0.02 {
                            let d_ms = c.delay_ms.clamp(60.0, 900.0);
                            let decay = (0.35 * c.delay_mix.clamp(0.0, 0.9)).clamp(0.05, 0.7);
                            chain.push_str(&format!(",aecho=0.85:0.8:{d_ms:.0}:{decay:.2}"));
                        }
                        if c.reverb_mix > 0.02 {
                            let d1 = (0.42 * c.reverb_mix.clamp(0.0, 0.9)).clamp(0.05, 0.6);
                            let d2 = (0.30 * c.reverb_mix.clamp(0.0, 0.9)).clamp(0.04, 0.5);
                            let d3 = (0.20 * c.reverb_mix.clamp(0.0, 0.9)).clamp(0.03, 0.4);
                            chain.push_str(&format!(",aecho=0.85:0.88:55|115|205:{d1:.2}|{d2:.2}|{d3:.2}"));
                        }
                        if c.normalize {
                            let target_i = c.loudness_lufs.clamp(-30.0, -5.0);
                            chain.push_str(&format!(",loudnorm=I={target_i:.1}:TP=-1.0:LRA=11"));
                        }
                        if c.gain_db.abs() > 0.05 {
                            chain.push_str(&format!(",volume={:.2}dB", c.gain_db));
                        }
                        if c.pan.abs() > 0.02 {
                            let p = c.pan.clamp(-1.0, 1.0);
                            let l = ((1.0 - p) * 0.5).clamp(0.0, 1.0) * 2.0_f64.min(2.0);
                            let r = ((1.0 + p) * 0.5).clamp(0.0, 1.0) * 2.0_f64.min(2.0);
                            chain.push_str(&format!(",pan=stereo|c0={l:.3}*c0|c1={r:.3}*c1"));
                        }
                        if c.fade_in > 0.01 {
                            let d = c.fade_in.min(dur);
                            chain.push_str(&format!(",afade=t=in:st=0:d={d:.3}"));
                        }
                        if c.fade_out > 0.01 && dur > c.fade_out {
                            let st = (dur - c.fade_out).max(0.0);
                            chain.push_str(&format!(",afade=t=out:st={st:.3}:d={:.3}", c.fade_out));
                        }
                        let delay_ms = (c.timeline_start.max(0.0) * 1000.0).round() as u64;
                        if delay_ms > 0 {
                            chain.push_str(&format!(",adelay={delay_ms}|{delay_ms}"));
                        }
                        chain.push_str(&format!("[c{i}]"));
                        filter_parts.push(chain);
                        mix_inputs.push_str(&format!("[c{i}]"));
                    }

                    let mut mix_chain = if clips.len() == 1 {
                        if normalize {
                            "[c0]loudnorm=I=-14:TP=-1.0:LRA=11[out]".to_string()
                        } else {
                            "[c0]anull[out]".to_string()
                        }
                    } else {
                        let mut m = format!("{mix_inputs}amix=inputs={}:duration=longest:normalize=0", clips.len());
                        if normalize {
                            m.push_str(",loudnorm=I=-14:TP=-1.0:LRA=11");
                        }
                        m.push_str("[out]");
                        m
                    };
                    filter_parts.push(std::mem::take(&mut mix_chain));

                    cmd.arg("-filter_complex")
                        .arg(filter_parts.join(";"))
                        .arg("-map")
                        .arg("[out]");
                    for a in codec_args {
                        cmd.arg(a);
                    }
                    cmd.arg(write_target);

                    let out = cmd.output()?;
                    if !out.status.success() {
                        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        return Err(anyhow!(if err.is_empty() {
                            "ffmpeg mixdown failed".to_string()
                        } else {
                            err
                        }));
                    }
                    Ok(())
                })?;
                Ok(out_path)
            })
            .await
            .unwrap();

            match result {
                Ok(output_path) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "editMixdownDone",
                            "status": "ok",
                            "outputPath": output_path
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "editMixdownDone",
                            "status": "error",
                            "error": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        Action::EditListProjects => {
            let projects = list_edit_projects()?;
            send_socket(
                websocket,
                json!({
                    "action": "editProjectsList",
                    "projects": projects
                }),
            )
            .await
            .ok();
        }
        Action::EditCreateProject { name, copy_audio } => {
            let root = edit_projects_root()?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let slug: String = name
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '_'
                    }
                })
                .collect::<String>()
                .trim_matches('_')
                .to_string();
            let id = if slug.is_empty() {
                format!("project_{now}")
            } else {
                format!("{}_{now}", &slug[..slug.len().min(28)])
            };
            let proj_dir = root.join(&id);
            waxlab_fs::create_dir_all(waxlab_fs::real(), &proj_dir)?;
            if copy_audio {
                waxlab_fs::create_dir_all(waxlab_fs::real(), &proj_dir.join("audio"))?;
            }
            let project = json!({
                "id": id,
                "name": if name.trim().is_empty() { "Untitled Project" } else { name.trim() },
                "copyAudio": copy_audio,
                "createdAt": now,
                "updatedAt": now,
                "bpm": 120,
                "gridDiv": 1,
                "snapToGrid": true,
                "loopEnabled": false,
                "tracks": [
                    { "id": format!("tr_{now}_1"), "name": "Audio 1", "color": "#ff9d00", "muted": false, "solo": false, "volumeDb": 0, "pan": 0 },
                    { "id": format!("tr_{now}_2"), "name": "Audio 2", "color": "#00d2ff", "muted": false, "solo": false, "volumeDb": 0, "pan": 0 }
                ],
                "clips": []
            });
            waxlab_shared::write_json_atomic(&proj_dir.join("project.json"), &project)?;
            let _ = upsert_edit_project_index(&project);
            send_socket(
                websocket,
                json!({
                    "action": "editProjectLoaded",
                    "project": project
                }),
            )
            .await
            .ok();
        }
        Action::EditLoadProject { id } => {
            let file = edit_projects_root()?.join(&id).join("project.json");
            let raw = std::fs::read_to_string(&file)?;
            let project: Value = serde_json::from_str(&raw)?;
            send_socket(
                websocket,
                json!({
                    "action": "editProjectLoaded",
                    "project": project
                }),
            )
            .await
            .ok();
        }
        Action::EditSaveProject { mut project } => {
            let id = project
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow!("Missing project id"))?
                .to_string();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            if let Some(obj) = project.as_object_mut() {
                obj.insert("updatedAt".to_string(), json!(now));
            }
            let proj_dir = edit_projects_root()?.join(&id);
            waxlab_fs::create_dir_all(waxlab_fs::real(), &proj_dir)?;
            waxlab_shared::write_json_atomic(&proj_dir.join("project.json"), &project)?;
            let _ = upsert_edit_project_index(&project);
            send_socket(
                websocket,
                json!({
                    "action": "editProjectSaved",
                    "id": id,
                    "updatedAt": now
                }),
            )
            .await
            .ok();
        }
        Action::EditRenameProject { id, name } => {
            let clean = name.trim();
            if !clean.is_empty() {
                let file = edit_projects_root()?.join(&id).join("project.json");
                if file.exists() {
                    let raw = std::fs::read_to_string(&file)?;
                    let mut project: Value = serde_json::from_str(&raw)?;
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    if let Some(obj) = project.as_object_mut() {
                        obj.insert("name".to_string(), json!(clean));
                        obj.insert("updatedAt".to_string(), json!(now));
                    }
                    waxlab_shared::write_json_atomic(&file, &project)?;
                    let _ = upsert_edit_project_index(&project);
                }
            }
            let projects = list_edit_projects()?;
            send_socket(
                websocket,
                json!({
                    "action": "editProjectsList",
                    "projects": projects
                }),
            )
            .await
            .ok();
        }
        Action::EditDeleteProject { id } => {
            let proj_dir = edit_projects_root()?.join(&id);
            if proj_dir.exists() {
                waxlab_fs::delete_permanently(waxlab_fs::real(), &proj_dir)?;
            }
            let _ = delete_edit_project_index(&id);
            let projects = list_edit_projects()?;
            send_socket(
                websocket,
                json!({
                    "action": "editProjectsList",
                    "projects": projects
                }),
            )
            .await
            .ok();
        }
        Action::EditImportAudio {
            project_id,
            path,
            copy_audio,
        } => {
            let original = path.to_string_lossy().to_string();
            let final_path = if copy_audio {
                let audio_dir = edit_projects_root()?.join(&project_id).join("audio");
                waxlab_fs::create_dir_all(waxlab_fs::real(), &audio_dir)?;
                if path.starts_with(&audio_dir) {
                    path.clone()
                } else {
                    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("audio");
                    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("audio");
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    let mut dest = audio_dir.join(fname);
                    let src_len = std::fs::metadata(&path).map(|m| m.len()).ok();
                    if dest.exists() {
                        let dst_len = std::fs::metadata(&dest).map(|m| m.len()).ok();
                        if src_len != dst_len {
                            let mut idx = 1usize;
                            loop {
                                let candidate = if ext.is_empty() {
                                    format!("{stem}_{idx}")
                                } else {
                                    format!("{stem}_{idx}.{ext}")
                                };
                                dest = audio_dir.join(candidate);
                                if !dest.exists() {
                                    break;
                                }
                                idx += 1;
                            }
                        }
                    }
                    if !dest.exists() {
                        waxlab_fs::copy(waxlab_fs::real(), &path, &dest, waxlab_fs::Conflict::Skip)?;
                    }
                    dest
                }
            } else {
                path.clone()
            };
            send_socket(
                websocket,
                json!({
                    "action": "editAudioImported",
                    "originalPath": original,
                    "path": final_path
                }),
            )
            .await
            .ok();
        }
        Action::DeleteFiles { paths } => {
            let to_trash: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
            waxlab_fs::trash(waxlab_fs::real(), &to_trash)?;
            let del_paths = paths.clone();
            let _ = tokio::task::spawn_blocking(move || {
                let _ = crate::similarity::db::with_db(|db| {
                    db.on_files_deleted(&del_paths);
                    Ok(())
                });
                crate::similarity::search::invalidate_vector_cache();
            })
            .await;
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
                            let _ = crate::similarity::db::with_db(|db| {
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
            let path = config.path.clone();
            let tx = context.bg_tx.clone();
            // Own token per run, taken before collecting files so a Stop during the scan counts
            let stop = waxlab_loudness::STOP_LOUDNESS.begin();
            let run_stop = stop.clone();

            tokio::spawn(async move {
                // Previous run (stopped by begin) finishes its in-flight files first
                let _run = LOUDNESS_RUN.lock().await;
                let (rx, total) = tokio::task::spawn_blocking(move || {
                    let list = match files {
                        Some(list) => list,
                        None if is_m3u_file(&config.path) => resolve_m3u_audio_files(&config.path),
                        None => Loudness::get_file_list(&config.path, config.subfolders),
                    };
                    Loudness::start_files_with_stop(config, list, run_stop)
                })
                .await
                .unwrap_or_else(|_| {
                    let (_, rx) = std::sync::mpsc::channel();
                    (rx, 0)
                });

                if stop.is_stopped() {
                    let _ = tx.send(json!({
                        "action": "loudnessDone",
                        "path": path
                    }));
                    return;
                }

                let _ = tx.send(json!({
                    "action": "loudnessStart",
                    "files": total
                }));

                let (async_tx, mut async_rx) = tokio::sync::mpsc::unbounded_channel();
                std::thread::spawn(move || {
                    while let Ok(status) = rx.recv() {
                        if async_tx.send(status).is_err() {
                            break;
                        }
                    }
                });

                // Forward until the worker ends. On Stop it ends right after the files in flight
                // (a volume change can't be cut halfway), so "done" really means nothing is writing
                // any more and those last results still reach the UI.
                while let Some(status) = async_rx.recv().await {
                    let _ = tx.send(json!({
                        "action": "loudnessProgress",
                        "status": status
                    }));
                }

                let _ = tx.send(json!({
                    "action": "loudnessDone",
                    "path": path
                }));
            });
        }
        Action::LoudnessStop => {
            info!("LoudnessStop requested");
            Loudness::stop();
            let tx = loudness_cancel_tx();
            let next = tx.borrow().wrapping_add(1);
            let _ = tx.send(next);
        }

        Action::ConverterStart { config, files } => {
            let stop = CONVERTER_STOP.begin();
            let tx = context.bg_tx.clone();

            tokio::spawn(async move {
                // Previous run (stopped by begin) must finish cleaning up first
                let _run = CONVERTER_RUN.lock().await;
                // Folder walk can take long on big/external drives: keep it off the socket loop
                let cfg_scan = config.clone();
                let (list, base_dir) = tokio::task::spawn_blocking(move || {
                    let mut base_dir = cfg_scan.path.clone();
                    let list = match files {
                        Some(f) => f,
                        None => match cfg_scan.path.as_ref() {
                            Some(p) if is_m3u_file(p) => {
                                base_dir = p.parent().map(|d| d.to_path_buf());
                                resolve_m3u_audio_files(p)
                            }
                            Some(p) => crate::collect_converter_files(p, cfg_scan.subfolders),
                            None => Vec::new(),
                        },
                    };
                    (list, base_dir)
                })
                .await
                .unwrap_or_default();
                let _ = tx.send(json!({
                    "action": "converterStart",
                    "files": list.len()
                }));

                // A few files at a time: ffmpeg encoders are mostly single threaded. Output names
                // are claimed inside the converter so parallel workers never collide.
                let workers = std::thread::available_parallelism()
                    .map(|n| n.get() / 2)
                    .unwrap_or(2)
                    .clamp(1, 4);
                let mut iter = list.into_iter();
                let mut set = tokio::task::JoinSet::new();
                let spawn_next = |set: &mut tokio::task::JoinSet<(PathBuf, Result<(PathBuf, bool), Error>)>,
                                  file: PathBuf| {
                    let cfg = config.clone();
                    let base = base_dir.clone();
                    let file_stop = stop.clone();
                    set.spawn_blocking(move || {
                        let res = crate::convert_audio_with_config(&file, &cfg, base.as_deref(), Some(&file_stop));
                        let res = match res {
                            Ok((out, false)) => {
                                let keep_old = cfg.original_action == "keep";
                                let _ = crate::similarity::db::with_db(|db| {
                                    db.on_file_moved_or_converted(&file, &out, keep_old);
                                    Ok(())
                                });
                                Ok((out, false))
                            }
                            other => other,
                        };
                        (file, res)
                    });
                };
                for _ in 0..workers {
                    match iter.next() {
                        Some(file) => spawn_next(&mut set, file),
                        None => break,
                    }
                }
                while let Some(joined) = set.join_next().await {
                    let (file, res) = match joined {
                        Ok(v) => v,
                        Err(e) => {
                            error!("Converter worker failed: {e}");
                            continue;
                        }
                    };
                    // Killed by Stop: not a failure
                    if !(res.is_err() && stop.is_stopped()) {
                        let status = match res {
                            Ok((out, true)) => json!({ "path": file, "outputPath": out, "state": "skipped" }),
                            Ok((out, false)) => json!({ "path": file, "outputPath": out, "state": "done" }),
                            Err(e) => json!({ "path": file, "state": "failed", "error": e.to_string() }),
                        };
                        let _ = tx.send(json!({
                            "action": "converterProgress",
                            "status": status
                        }));
                    }
                    if !stop.is_stopped() {
                        if let Some(file) = iter.next() {
                            spawn_next(&mut set, file);
                        }
                    }
                }

                let _ = tx.send(json!({
                    "action": "converterDone",
                    "stopped": stop.is_stopped()
                }));
            });
        }
        Action::ConverterStop => {
            CONVERTER_STOP.stop();
        }

        Action::StemsListModels => {
            send_socket(
                websocket,
                json!({
                    "action": "stemsModels",
                    "models": crate::stems::list_models()
                }),
            )
            .await
            .ok();
        }
        Action::StemsCheckCache { path, model_id } => {
            let stems = crate::stems::check_cache(&path, &model_id).ok().flatten();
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
            crate::stems::cancel_job(&job_id);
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
            let cancel = crate::stems::register_cancel(&job_id);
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
                let mut sleep_guard = std::process::Command::new("caffeinate")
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
                    crate::stems::separate_track(&path_work, &model_work, force, &cancel_work, |p| {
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

                crate::stems::finish_job_cancel(&job_id);
                crate::stems::release_cached_session();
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
            // New token per run: also stops a previous run, which can never be revived
            let stop = crate::analyzer::ANALYZER_STOP.begin();
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                // One run at a time: wait until the previous (already stopped) run has drained,
                // so it can't release the model sessions while this one uses them
                let _run = ANALYZER_RUN.lock().await;
                let scan_stop = stop.clone();
                let list = match files {
                    Some(f) => f,
                    None => {
                        let cfg_clone = config.clone();
                        let tx_scan = tx.clone();
                        if let Some(ref p) = cfg_clone.path {
                            let _ = tx_scan.send(json!({
                                "action": "analyzerScanning",
                                "filesFound": 0,
                                "currentDir": p.file_name().and_then(|s| s.to_str()).unwrap_or("")
                            }));
                        }
                        tokio::task::spawn_blocking(move || match cfg_clone.path.as_ref() {
                            Some(p) if is_m3u_file(p) => resolve_m3u_audio_files(p),
                            Some(p) => crate::collect_converter_files_with_progress(
                                p,
                                cfg_clone.subfolders,
                                scan_stop.flag(),
                                |count, dir| {
                                    let _ = tx_scan.send(json!({
                                        "action": "analyzerScanning",
                                        "filesFound": count,
                                        "currentDir": dir.file_name().and_then(|s| s.to_str()).unwrap_or("")
                                    }));
                                },
                            ),
                            None => Vec::new(),
                        })
                        .await
                        .unwrap_or_default()
                    }
                };
                if stop.is_stopped() {
                    let _ = tx.send(json!({
                        "action": "analyzerDone",
                        "stopped": true,
                        "disconnected": false,
                    }));
                    return;
                }
                let total = list.len();
                info!(
                    "AnalyzerStart: files={}, analyze_sim={}, effnet={}, save_genre={}, overwrite_genre={}, dry_run={}",
                    total,
                    config.analyze_similarity,
                    config.use_discogs_effnet,
                    config.save_genre_from_model,
                    config.overwrite_genre,
                    config.dry_run
                );
                let _ = tx.send(json!({
                    "action": "analyzerStart",
                    "files": total
                }));
                // Prevent macOS idle sleep during long batch analysis (400GB+ HDDs)
                #[cfg(target_os = "macos")]
                let mut sleep_guard = std::process::Command::new("caffeinate")
                    .args(["-i", "-w", &std::process::id().to_string()])
                    .spawn()
                    .ok();

                let workers = 2usize;
                let mut iter = list.into_iter();
                let mut set = tokio::task::JoinSet::new();

                for _ in 0..workers {
                    if stop.is_stopped() {
                        break;
                    }
                    if let Some(file) = iter.next() {
                        let cfg = config.clone();
                        let st = stop.clone();
                        set.spawn_blocking(move || crate::analyzer::analyze_file_stop(&file, &cfg, &st));
                    }
                }

                let mut disconnected = false;
                let mut cancel_rx = analyzer_cancel_tx().subscribe();
                loop {
                    if stop.is_stopped() {
                        break;
                    }
                    let res = tokio::select! {
                        biased;
                        _ = cancel_rx.changed() => {
                                                        break;
                        }
                        r = set.join_next() => {
                            match r {
                                Some(res) => res,
                                None => break,
                            }
                        }
                    };
                    if let Ok(status) = res {
                        let _ = tx.send(json!({
                            "action": "analyzerProgress",
                            "status": status
                        }));
                    }
                    if let Some(ref root) = config.path {
                        if !root.exists() {
                            disconnected = true;
                            stop.stop();
                        }
                    }
                    if stop.is_stopped() {
                        break;
                    }
                    if let Some(file) = iter.next() {
                        let cfg = config.clone();
                        let st = stop.clone();
                        set.spawn_blocking(move || crate::analyzer::analyze_file_stop(&file, &cfg, &st));
                    }
                }

                // Files still in flight see the stop flag at their next checkpoint (ffmpeg is killed);
                // wait for them so nothing keeps writing after "done" and their results are counted
                while let Some(res) = set.join_next().await {
                    if let Ok(status) = res {
                        if status.state != "cancelled" {
                            let _ = tx.send(json!({
                                "action": "analyzerProgress",
                                "status": status
                            }));
                        }
                    }
                }

                let was_stopped = stop.is_stopped();
                if config.analyze_similarity && !was_stopped {
                    let _ = tokio::task::spawn_blocking(crate::similarity::search::rebuild_index).await;
                }

                #[cfg(target_os = "macos")]
                if let Some(ref mut child) = sleep_guard {
                    let _ = child.kill();
                    let _ = child.wait();
                }

                crate::analyzer::release_skey_session();
                crate::similarity::effnet::release_effnet_session();

                let _ = tx.send(json!({
                    "action": "analyzerDone",
                    "stopped": was_stopped,
                    "disconnected": disconnected,
                }));
            });
        }
        Action::AnalyzerStop => {
            info!("AnalyzerStop requested");
            crate::analyzer::ANALYZER_STOP.stop();
            let tx = analyzer_cancel_tx();
            let next = tx.borrow().wrapping_add(1);
            let _ = tx.send(next);
        }

        Action::RepairStart { config, files } => {
            let stop = REPAIR_STOP.begin();

            let fix = !config.dry_run;
            let ffmpeg = crate::find_ffmpeg();
            let tx = context.bg_tx.clone();

            tokio::spawn(async move {
                let _run = REPAIR_RUN.lock().await;
                let scan_stop = stop.clone();
                let list = match files {
                    Some(f) => f,
                    None => {
                        let cfg_clone = config.clone();
                        let tx_scan = tx.clone();
                        if let Some(ref p) = cfg_clone.path {
                            let _ = tx_scan.send(json!({
                                "action": "repairScanning",
                                "filesFound": 0,
                                "currentDir": p.file_name().and_then(|s| s.to_str()).unwrap_or("")
                            }));
                        }
                        tokio::task::spawn_blocking(move || match cfg_clone.path.as_ref() {
                            Some(p) if is_m3u_file(p) => resolve_m3u_audio_files(p),
                            Some(p) => crate::collect_converter_files_with_progress(
                                p,
                                cfg_clone.subfolders,
                                scan_stop.flag(),
                                |count, dir| {
                                    let _ = tx_scan.send(json!({
                                        "action": "repairScanning",
                                        "filesFound": count,
                                        "currentDir": dir.file_name().and_then(|s| s.to_str()).unwrap_or("")
                                    }));
                                },
                            ),
                            None => Vec::new(),
                        })
                        .await
                        .unwrap_or_default()
                    }
                };
                if stop.is_stopped() {
                    let _ = tx.send(json!({
                        "action": "repairDone",
                        "stopped": true,
                        "fixedCount": 0,
                    }));
                    return;
                }
                let total = list.len();
                let _ = tx.send(json!({
                    "action": "repairStart",
                    "files": total,
                    "dryRun": config.dry_run,
                }));

                let workers = 2usize;
                let mut iter = list.into_iter();
                let mut set = tokio::task::JoinSet::new();

                for _ in 0..workers {
                    if stop.is_stopped() {
                        break;
                    }
                    if let Some(file) = iter.next() {
                        let ff = ffmpeg.clone();
                        set.spawn_blocking(move || {
                            waxlab_tag::repair::probe_and_repair_file(&file, fix, ff.as_deref().map(Path::new))
                        });
                    }
                }

                let mut fixed_paths: Vec<PathBuf> = Vec::new();
                let mut cancel_rx = repair_cancel_tx().subscribe();
                let mut pending_items: Vec<waxlab_tag::repair::RepairFileResult> = Vec::new();
                let mut pending_ok: usize = 0;
                let mut sent_ok_samples: usize = 0;
                let mut last_flush = std::time::Instant::now();

                loop {
                    if stop.is_stopped() {
                        break;
                    }
                    let res = tokio::select! {
                        biased;
                        _ = cancel_rx.changed() => {
                                                        break;
                        }
                        r = set.join_next() => {
                            match r {
                                Some(res) => res,
                                None => break,
                            }
                        }
                    };
                    if let Ok(status) = res {
                        if status.state == "fixed" {
                            fixed_paths.push(status.path.clone());
                        }
                        if status.state == "ok" {
                            pending_ok += 1;
                            if sent_ok_samples < 100 {
                                sent_ok_samples += 1;
                                pending_items.push(status);
                            }
                        } else {
                            pending_items.push(status);
                        }
                    }
                    if last_flush.elapsed() >= std::time::Duration::from_millis(120) || pending_items.len() >= 40 {
                        let _ = tx.send(json!({
                            "action": "repairProgressBatch",
                            "okDelta": pending_ok,
                            "items": std::mem::take(&mut pending_items),
                        }));
                        pending_ok = 0;
                        last_flush = std::time::Instant::now();
                    }
                    if stop.is_stopped() {
                        break;
                    }
                    if let Some(file) = iter.next() {
                        let ff = ffmpeg.clone();
                        set.spawn_blocking(move || {
                            waxlab_tag::repair::probe_and_repair_file(&file, fix, ff.as_deref().map(Path::new))
                        });
                    }
                }

                // A repair in flight can't be interrupted halfway (it rewrites via a temp file):
                // let it finish and record it, otherwise a fixed file would miss its DB update
                while let Some(res) = set.join_next().await {
                    if let Ok(status) = res {
                        if status.state == "fixed" {
                            fixed_paths.push(status.path.clone());
                        }
                        if status.state == "ok" {
                            pending_ok += 1;
                        } else {
                            pending_items.push(status);
                        }
                    }
                }

                if pending_ok > 0 || !pending_items.is_empty() {
                    let _ = tx.send(json!({
                        "action": "repairProgressBatch",
                        "okDelta": pending_ok,
                        "items": pending_items,
                    }));
                }

                let fixed_count = fixed_paths.len();
                if !fixed_paths.is_empty() {
                    let _ = tokio::task::spawn_blocking(move || {
                        let _ = crate::similarity::db::with_db(|db| {
                            for p in &fixed_paths {
                                db.on_track_tags_updated(p);
                            }
                            let _ = db.save_atomic();
                            Ok(())
                        });
                    })
                    .await;
                }

                let _ = tx.send(json!({
                    "action": "repairDone",
                    "stopped": stop.is_stopped(),
                    "fixedCount": fixed_count,
                }));
            });
        }
        Action::RepairStop => {
            info!("RepairStop requested");
            REPAIR_STOP.stop();
            let tx = repair_cancel_tx();
            let next = tx.borrow().wrapping_add(1);
            let _ = tx.send(next);
        }

        Action::SimilarityFind { query } => {
            let res = tokio::task::spawn_blocking(move || crate::similarity::search::find_similar(query)).await?;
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
                crate::similarity::search::score_tracks(crate::similarity::search::TrackScoreQuery {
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
            let res =
                tokio::task::spawn_blocking(move || crate::similarity::discovery::discover_by_seeds(query)).await?;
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
                tokio::task::spawn_blocking(move || crate::similarity::discovery::discover_journey(query)).await?;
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
                tokio::task::spawn_blocking(move || crate::similarity::discovery::discover_galaxy_map(query)).await?;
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
            let res =
                tokio::task::spawn_blocking(move || crate::similarity::discovery::discover_journey_alternatives(query))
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
            let res =
                tokio::task::spawn_blocking(move || crate::similarity::discovery::discover_clusters(query)).await?;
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
                crate::similarity::discovery::search_tracks_for_discovery(&query, limit.unwrap_or(25))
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
            crate::similarity::set_library_scope(roots, excluded);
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
            let res =
                tokio::task::spawn_blocking(move || crate::similarity::db::with_db(|db| Ok(db.list_analyzed_paths())))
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
                crate::similarity::db::with_db(|db| {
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
                                crate::similarity::db::with_db(|db| Ok(db.list_tracks_missing_duration()))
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
                                        let _ = crate::similarity::db::with_db(|db| {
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
                crate::similarity::db::with_db(|db| Ok(db.library_dashboard_stats()))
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
                crate::similarity::db::with_db(|db| Ok(db.library_duplicate_paths()))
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
            crate::similarity::set_library_scope(roots.clone(), excluded);
            LIBRARY_SCAN_CANCELLED.store(false, std::sync::atomic::Ordering::Relaxed);
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                let existing_paths = std::sync::Arc::new(
                    crate::similarity::db::with_db(|db| Ok(db.list_all_indexed_paths())).unwrap_or_default(),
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
                            if !crate::similarity::is_path_in_library(&dir_str) {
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
                                    if crate::similarity::is_path_in_library(&p_str) {
                                        stack.push(p);
                                    }
                                    continue;
                                }
                                let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                                if crate::similarity::db::is_library_audio_ext(ext) {
                                    let p_str = p.to_string_lossy().to_string();
                                    match existing_paths.get(&p_str) {
                                        None => files.push((fi, root_str.clone(), p)),
                                        Some(&(size, mtime)) => {
                                            // Already indexed: re-read only if it changed on disk
                                            if crate::similarity::identity::get_file_stat(&p) != (size, mtime) {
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
                                parsed.push(crate::similarity::db::read_scanned_track(&p));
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
                                let (added_now, updated_now) = crate::similarity::db::with_db(|db| {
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

                let list_res = crate::similarity::db::with_db(|db| Ok(db.list_library_tracks("", false, 1_000_000)));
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
            let res = tokio::task::spawn_blocking(crate::similarity::search::get_stats).await?;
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
            let res = tokio::task::spawn_blocking(crate::similarity::search::rebuild_index).await?;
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
            let res = tokio::task::spawn_blocking(crate::similarity::search::purge_missing).await?;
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
                crate::similarity::db::with_db(|db| {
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
                        crate::similarity::search::invalidate_vector_cache();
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
                crate::similarity::db::with_db(|db| {
                    let updated = db.relink_root(&root_id, &new_path);
                    let roots = db.list_library_roots();
                    let missing = db.list_missing_files(20);
                    Ok((updated, roots, missing))
                })
            })
            .await?;
            match res {
                Ok((updated, roots, missing)) => {
                    crate::similarity::search::invalidate_vector_cache();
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
                crate::similarity::db::with_db(|db| {
                    let updated = db.relocate_missing_prefix(&old_path, &new_path);
                    let roots = db.list_library_roots();
                    let missing = db.list_missing_files(20);
                    Ok((updated, roots, missing))
                })
            })
            .await?;
            match res {
                Ok((updated, roots, missing)) => {
                    crate::similarity::search::invalidate_vector_cache();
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
            let res = tokio::task::spawn_blocking(crate::similarity::playlists::list_nodes).await?;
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
                let node = crate::similarity::playlists::create_node(
                    parent_id,
                    &kind,
                    &name,
                    &color,
                    &smart_rules_json,
                    smart_limit,
                    &smart_sort,
                )?;
                let nodes = crate::similarity::playlists::list_nodes()?;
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
                let node = crate::similarity::playlists::update_node(
                    &node_id,
                    name,
                    parent_id,
                    color,
                    smart_rules_json,
                    smart_limit,
                    smart_sort,
                )?;
                let nodes = crate::similarity::playlists::list_nodes()?;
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
                crate::similarity::playlists::delete_node(&node_id)?;
                let nodes = crate::similarity::playlists::list_nodes()?;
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
                crate::similarity::playlists::reorder_nodes(parent_id, &ordered_node_ids)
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
            let res = tokio::task::spawn_blocking(move || crate::similarity::playlists::get_tracks(&nid)).await?;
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
                let added = crate::similarity::playlists::add_tracks(&pid, &paths)?;
                let nodes = crate::similarity::playlists::list_nodes()?;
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
                let removed = crate::similarity::playlists::remove_items(&pid, &item_ids)?;
                let tracks = crate::similarity::playlists::get_tracks(&pid)?;
                let nodes = crate::similarity::playlists::list_nodes()?;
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
                let new_ids = crate::similarity::playlists::duplicate_items(&pid, &item_ids)?;
                let tracks = crate::similarity::playlists::get_tracks(&pid)?;
                let nodes = crate::similarity::playlists::list_nodes()?;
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
                crate::similarity::playlists::reorder_items(&pid, &ordered_item_ids)?;
                crate::similarity::playlists::get_tracks(&pid)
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
            let res =
                tokio::task::spawn_blocking(move || crate::similarity::playlists::export_m3u(&node_id, &dest_path))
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
                let (node, count) = crate::similarity::playlists::import_m3u(&m3u_path, parent_id, name)?;
                let nodes = crate::similarity::playlists::list_nodes()?;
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
                    return crate::convert_audio_file(&path, fmt, Some(false));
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
                            let _ = crate::similarity::db::with_db(|db| {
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
                crate::similarity::db::with_db(|db| Ok(db.list_stream_downloaded_keys())).unwrap_or_default()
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
        Action::TrackCuesLoad { path } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                let p_clone = path.clone();
                let res = tokio::task::spawn_blocking(move || waxlab_tag::serato::read_track_cues(&p_clone)).await;
                match res {
                    Ok(Ok(data)) => {
                        let _ = tx.send(json!({
                            "action": "trackCuesLoaded",
                            "path": path,
                            "ok": true,
                            "data": data,
                        }));
                    }
                    Ok(Err(e)) => {
                        let _ = tx.send(json!({
                            "action": "trackCuesLoaded",
                            "path": path,
                            "ok": false,
                            "error": e.to_string(),
                        }));
                    }
                    Err(e) => {
                        let _ = tx.send(json!({
                            "action": "trackCuesLoaded",
                            "path": path,
                            "ok": false,
                            "error": e.to_string(),
                        }));
                    }
                }
            });
        }
        Action::TrackCuesSave {
            path,
            main_cue_ms,
            hot_cues,
            saved_loops,
            track_color,
            bpm_lock,
            beatgrid,
            autotags,
        } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                let p_clone = path.clone();
                let data = waxlab_tag::serato::TrackCueData {
                    main_cue_ms,
                    hot_cues,
                    has_embedded: true,
                    has_cue_tags: true,
                    saved_loops,
                    track_color,
                    bpm_lock,
                    beatgrid,
                    autotags,
                };
                let res = tokio::task::spawn_blocking(move || {
                    let _guard = TRACK_CUES_WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                    waxlab_tag::serato::write_track_cues(&p_clone, &data)
                })
                .await;
                match res {
                    Ok(Ok(())) => {
                        let _ = tx.send(json!({
                            "action": "trackCuesSaved",
                            "path": path,
                            "ok": true,
                        }));
                    }
                    Ok(Err(e)) => {
                        let _ = tx.send(json!({
                            "action": "trackCuesSaved",
                            "path": path,
                            "ok": false,
                            "error": e.to_string(),
                        }));
                    }
                    Err(e) => {
                        let _ = tx.send(json!({
                            "action": "trackCuesSaved",
                            "path": path,
                            "ok": false,
                            "error": e.to_string(),
                        }));
                    }
                }
            });
        }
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
        } => {
            use std::sync::atomic::{AtomicBool, Ordering};
            use std::sync::Arc;

            let job_id = uuid::Uuid::new_v4().to_string();
            let job_path = path.clone().unwrap_or_else(|| "Playlist".to_string());
            let is_recursive = recursive.unwrap_or(false);
            let is_limited = limit == Some(true);
            let paused_flag = Arc::new(AtomicBool::new(false));
            let cancel_flag = Arc::new(AtomicBool::new(false));
            let mut covered_by_parent: Option<String> = None;
            if let Ok(mut map) = qt_load_jobs().lock() {
                // Cancel duplicate job on the same path (unless an active full job is already running
                // and the user just returned to browse the initial 300), or cancel covered child jobs.
                let new_p = Path::new(&job_path);
                for existing in map.values() {
                    let same_path = existing.path == job_path;
                    let keep_existing_full = same_path && is_limited && !existing.is_limited;
                    let covered_child = !is_limited && is_recursive && Path::new(&existing.path).starts_with(new_p);
                    if !same_path
                        && !existing.is_limited
                        && existing.recursive
                        && new_p.starts_with(Path::new(&existing.path))
                    {
                        covered_by_parent = Some(existing.path.clone());
                    }
                    if (same_path && !keep_existing_full) || covered_child {
                        existing.cancel.store(true, Ordering::SeqCst);
                        existing.paused.store(false, Ordering::SeqCst);
                    }
                }
                map.insert(
                    job_id.clone(),
                    QtLoadJobHandle {
                        path: job_path.clone(),
                        is_limited,
                        recursive: is_recursive,
                        paused: paused_flag.clone(),
                        cancel: cancel_flag.clone(),
                    },
                );
            }

            let tx = context.bg_tx.clone();
            if let Some(parent_path) = covered_by_parent {
                let _ = tx.send(json!({
                    "action": "quickTagCoveredByParent",
                    "parentPath": parent_path,
                    "childPath": job_path,
                }));
                if !is_limited {
                    if let Ok(mut map) = qt_load_jobs().lock() {
                        map.remove(&job_id);
                    }
                    return Ok(());
                }
            }
            tokio::spawn(async move {
                let is_folder = playlist.is_none()
                    && path
                        .as_ref()
                        .map(|p| !PLAYLIST_EXTENSIONS.iter().any(|e| p.to_lowercase().ends_with(e)))
                        .unwrap_or(false);

                // Phase 1: Serve already-cached tracks from SQLite qt_cache immediately (< 50ms)
                let mut already_sent_paths = std::collections::HashSet::<String>::new();
                if is_folder {
                    if let Some(ref p_str) = path {
                        let p_clone = p_str.clone();
                        let max_cached = if is_limited { Some(300) } else { None };
                        let cached_rows = tokio::task::spawn_blocking(move || {
                            crate::similarity::db::with_db(|db| {
                                Ok(db.qt_cache_list_by_folder(&p_clone, is_recursive, max_cached))
                            })
                            .unwrap_or_default()
                        })
                        .await
                        .unwrap_or_default();

                        if is_limited && cached_rows.len() >= 300 {
                            let seps = separators.clone();
                            let files_out = tokio::task::spawn_blocking(move || {
                                let mut out: Vec<QuickTagFile> = Vec::with_capacity(cached_rows.len());
                                let mut refreshed: Vec<(String, i64, u64, String)> = Vec::new();
                                for (_, j) in cached_rows {
                                    let Ok(qt) = serde_json::from_str::<QuickTagFile>(&j) else {
                                        continue;
                                    };
                                    let p = qt.path.as_path();
                                    let (disk_size, disk_mtime) = crate::similarity::identity::get_file_stat(p);
                                    let stale =
                                        qt.file_size != Some(disk_size) || qt.modified_at != Some(disk_mtime as u64);
                                    if stale && disk_size > 0 {
                                        if let Ok(fresh) = QuickTagFile::from_path(p, &seps) {
                                            if let Ok(fj) = serde_json::to_string(&fresh) {
                                                refreshed.push((
                                                    qt.path.to_string_lossy().to_string(),
                                                    disk_mtime,
                                                    disk_size,
                                                    fj,
                                                ));
                                            }
                                            out.push(fresh);
                                            continue;
                                        }
                                    }
                                    out.push(qt);
                                }
                                if !refreshed.is_empty() {
                                    let _ = crate::similarity::db::with_db(|db| {
                                        db.qt_cache_put_many(&refreshed);
                                        Ok(())
                                    });
                                }
                                out
                            })
                            .await
                            .unwrap_or_default();
                            if let Ok(mut map) = qt_load_jobs().lock() {
                                map.remove(&job_id);
                            }
                            let _ = tx.send(json!({
                                "action": "quickTagLoad",
                                "path": job_path,
                                "data": { "files": files_out, "failed": [] }
                            }));
                            return;
                        }

                        if !is_limited && !cached_rows.is_empty() {
                            let cached_total = cached_rows.len();
                            let _ = tx.send(json!({
                                "action": "quickTagLoadStart",
                                "jobId": job_id,
                                "path": job_path,
                                "total": cached_total
                            }));
                            let mut sent = 0usize;
                            for chunk in cached_rows.chunks(500) {
                                while paused_flag.load(Ordering::SeqCst) && !cancel_flag.load(Ordering::SeqCst) {
                                    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                                }
                                if cancel_flag.load(Ordering::SeqCst) {
                                    if let Ok(mut map) = qt_load_jobs().lock() {
                                        map.remove(&job_id);
                                    }
                                    let _ = tx.send(json!({
                                        "action": "quickTagLoadDone",
                                        "jobId": job_id,
                                        "path": job_path,
                                        "total": sent,
                                        "cancelled": true,
                                    }));
                                    return;
                                }
                                let mut files_out = Vec::with_capacity(chunk.len());
                                for (cp, cj) in chunk {
                                    already_sent_paths.insert(cp.clone());
                                    if let Ok(qt) = serde_json::from_str::<QuickTagFile>(cj) {
                                        files_out.push(qt);
                                    }
                                }
                                sent += files_out.len();
                                let _ = tx.send(json!({
                                    "action": "quickTagLoadChunk",
                                    "jobId": job_id,
                                    "path": job_path,
                                    "data": { "files": files_out, "failed": [] },
                                    "loaded": sent,
                                    "total": cached_total,
                                }));
                            }
                        }
                    }
                }

                // Phase 2: Walk disk for uncached / newly added files
                if !already_sent_paths.is_empty() {
                    let _ = tx.send(json!({
                        "action": "quickTagLoadScanning",
                        "jobId": job_id,
                        "path": job_path,
                    }));
                }
                let path_for_collect = path.clone();
                let collected = tokio::task::spawn_blocking(move || -> Result<Vec<PathBuf>, Error> {
                    if let Some(playlist) = playlist {
                        return playlist.get_files();
                    }
                    if let Some(path) = path_for_collect {
                        if PLAYLIST_EXTENSIONS.iter().any(|e| path.to_lowercase().ends_with(e)) {
                            return get_files_from_playlist_file(&path);
                        }
                        let max_files = if limit == Some(true) { Some(300) } else { None };
                        let files = QuickTag::collect_folder_files(&path, recursive.unwrap_or(false), max_files)?;
                        return Ok(files);
                    }
                    Ok(Vec::new())
                })
                .await;

                let mut files = match collected {
                    Ok(Ok(f)) => f,
                    Ok(Err(e)) => {
                        if let Ok(mut map) = qt_load_jobs().lock() {
                            map.remove(&job_id);
                        }
                        let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                        return;
                    }
                    Err(e) => {
                        if let Ok(mut map) = qt_load_jobs().lock() {
                            map.remove(&job_id);
                        }
                        let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                        return;
                    }
                };

                let had_cached_stream = !already_sent_paths.is_empty();
                if had_cached_stream {
                    files.retain(|p| !already_sent_paths.contains(&p.to_string_lossy().to_string()));
                    if files.is_empty() {
                        if let Ok(mut map) = qt_load_jobs().lock() {
                            map.remove(&job_id);
                        }
                        let _ = tx.send(json!({
                            "action": "quickTagLoadDone",
                            "jobId": job_id,
                            "path": job_path,
                            "total": already_sent_paths.len(),
                            "cancelled": false
                        }));
                        return;
                    }
                }

                let total = already_sent_paths.len() + files.len();
                if !had_cached_stream && total <= 300 {
                    let res = tokio::task::spawn_blocking(move || QuickTag::load_files(files, &separators)).await;
                    if let Ok(mut map) = qt_load_jobs().lock() {
                        map.remove(&job_id);
                    }
                    match res {
                        Ok(Ok(data)) => {
                            let _ = tx.send(json!({
                                "action": "quickTagLoad",
                                "path": job_path,
                                "data": data
                            }));
                        }
                        Ok(Err(e)) => {
                            let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                        }
                        Err(e) => {
                            let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                        }
                    }
                    return;
                }

                if !had_cached_stream {
                    let _ = tx.send(json!({
                        "action": "quickTagLoadStart",
                        "jobId": job_id,
                        "path": job_path,
                        "total": total
                    }));
                }
                let mut loaded = already_sent_paths.len();
                let mut chunk_iter: Vec<&[PathBuf]> = Vec::new();
                if had_cached_stream {
                    chunk_iter.extend(files.chunks(500));
                } else {
                    let (first_chunk, rest) = files.split_at(300.min(files.len()));
                    chunk_iter.push(first_chunk);
                    chunk_iter.extend(rest.chunks(500));
                }

                for chunk in chunk_iter {
                    while paused_flag.load(Ordering::SeqCst) && !cancel_flag.load(Ordering::SeqCst) {
                        tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                    }
                    if job_path != "Playlist" && !Path::new(&job_path).exists() {
                        if let Ok(mut map) = qt_load_jobs().lock() {
                            map.remove(&job_id);
                        }
                        let _ = tx.send(json!({
                            "action": "quickTagLoadDone",
                            "jobId": job_id,
                            "path": job_path,
                            "total": loaded,
                            "cancelled": true,
                            "disconnected": true,
                        }));
                        return;
                    }
                    if cancel_flag.load(Ordering::SeqCst) {
                        if let Ok(mut map) = qt_load_jobs().lock() {
                            map.remove(&job_id);
                        }
                        let _ = tx.send(json!({
                            "action": "quickTagLoadDone",
                            "jobId": job_id,
                            "path": job_path,
                            "total": loaded,
                            "cancelled": true,
                        }));
                        return;
                    }

                    let chunk_vec = chunk.to_vec();
                    let sep = separators.clone();
                    let chunk_len = chunk_vec.len();
                    if let Ok(Ok(data)) =
                        tokio::task::spawn_blocking(move || QuickTag::load_files(chunk_vec, &sep)).await
                    {
                        loaded += chunk_len;
                        let _ = tx.send(json!({
                            "action": "quickTagLoadChunk",
                            "jobId": job_id,
                            "path": job_path,
                            "data": data,
                            "loaded": loaded,
                            "total": total,
                        }));
                    }
                }
                if let Ok(mut map) = qt_load_jobs().lock() {
                    map.remove(&job_id);
                }
                let _ = tx.send(json!({
                    "action": "quickTagLoadDone",
                    "jobId": job_id,
                    "path": job_path,
                    "total": total,
                    "cancelled": false
                }));
            });
        }
        Action::QuickTagLoadFiles {
            paths,
            separators,
            path,
        } => {
            use std::sync::atomic::{AtomicBool, Ordering};
            use std::sync::Arc;

            let job_path = path.unwrap_or_else(|| "__saved__".to_string());
            let job_id = uuid::Uuid::new_v4().to_string();
            let paused_flag = Arc::new(AtomicBool::new(false));
            let cancel_flag = Arc::new(AtomicBool::new(false));
            if let Ok(mut map) = qt_load_jobs().lock() {
                for existing in map.values() {
                    if existing.path == job_path {
                        existing.cancel.store(true, Ordering::SeqCst);
                        existing.paused.store(false, Ordering::SeqCst);
                    }
                }
                map.insert(
                    job_id.clone(),
                    QtLoadJobHandle {
                        path: job_path.clone(),
                        is_limited: false,
                        recursive: false,
                        paused: paused_flag.clone(),
                        cancel: cancel_flag.clone(),
                    },
                );
            }

            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if paths.is_empty() {
                    if let Ok(mut map) = qt_load_jobs().lock() {
                        map.remove(&job_id);
                    }
                    let _ = tx.send(json!({
                        "action": "quickTagLoad",
                        "path": job_path,
                        "data": { "files": [], "failed": [] }
                    }));
                    return;
                }
                let total = paths.len();
                if total <= 300 {
                    if let Ok(mut map) = qt_load_jobs().lock() {
                        map.remove(&job_id);
                    }
                    match tokio::task::spawn_blocking(move || {
                        let existing: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists()).collect();
                        QuickTag::load_files_no_relink(existing, &separators)
                    })
                    .await
                    {
                        Ok(Ok(data)) => {
                            let _ = tx.send(json!({
                                "action": "quickTagLoad",
                                "path": job_path,
                                "data": data
                            }));
                        }
                        Ok(Err(e)) => {
                            let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                        }
                        Err(e) => {
                            let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                        }
                    }
                    return;
                }

                let _ = tx.send(json!({
                    "action": "quickTagLoadStart",
                    "jobId": job_id,
                    "path": job_path,
                    "total": total
                }));

                // Phase 1: Serve already-cached tracks from SQLite qt_cache immediately (< 50ms)
                let paths_for_cache = paths.clone();
                let (cached_files, remaining_paths) = tokio::task::spawn_blocking(move || {
                    let wanted: std::collections::HashSet<String> = paths_for_cache
                        .iter()
                        .map(|p| p.to_string_lossy().to_string())
                        .collect();
                    let rows =
                        crate::similarity::db::with_db(|db| Ok(db.qt_cache_list_by_paths(&wanted))).unwrap_or_default();
                    let mut cached_map: std::collections::HashMap<String, QuickTagFile> =
                        std::collections::HashMap::with_capacity(rows.len());
                    for (cp, cj) in rows {
                        if let Ok(qt) = serde_json::from_str::<QuickTagFile>(&cj) {
                            cached_map.insert(cp, qt);
                        }
                    }
                    let mut hit_files = Vec::with_capacity(cached_map.len());
                    let mut misses = Vec::new();
                    for p in paths_for_cache {
                        let p_str = p.to_string_lossy().to_string();
                        if let Some(qt) = cached_map.remove(&p_str) {
                            hit_files.push(qt);
                        } else {
                            misses.push(p);
                        }
                    }
                    (hit_files, misses)
                })
                .await
                .unwrap_or_else(|_| (Vec::new(), paths));

                let mut loaded = 0usize;
                let mut sent_initial = false;

                if !cached_files.is_empty() {
                    let first_len = 300.min(cached_files.len());
                    let (first_cached, rest_cached) = cached_files.split_at(first_len);
                    loaded += first_cached.len();
                    sent_initial = true;
                    let _ = tx.send(json!({
                        "action": "quickTagLoad",
                        "jobId": job_id,
                        "path": job_path,
                        "loaded": loaded,
                        "total": total,
                        "data": { "files": first_cached, "failed": [] }
                    }));
                    for chunk in rest_cached.chunks(500) {
                        if cancel_flag.load(Ordering::SeqCst) {
                            if let Ok(mut map) = qt_load_jobs().lock() {
                                map.remove(&job_id);
                            }
                            let _ = tx.send(json!({
                                "action": "quickTagLoadDone",
                                "jobId": job_id,
                                "path": job_path,
                                "total": loaded,
                                "cancelled": true
                            }));
                            return;
                        }
                        loaded += chunk.len();
                        let _ = tx.send(json!({
                            "action": "quickTagLoadChunk",
                            "jobId": job_id,
                            "path": job_path,
                            "loaded": loaded,
                            "total": total,
                            "data": { "files": chunk, "failed": [] }
                        }));
                    }
                }

                // Phase 2: Parse only uncached files in chunks (skipping expensive relink table scans)
                if !remaining_paths.is_empty() {
                    let first_size = if sent_initial {
                        500.min(remaining_paths.len())
                    } else {
                        300.min(remaining_paths.len())
                    };
                    let (first_rem, rest_rem) = remaining_paths.split_at(first_size);
                    let mut chunks: Vec<Vec<PathBuf>> = vec![first_rem.to_vec()];
                    for c in rest_rem.chunks(500) {
                        chunks.push(c.to_vec());
                    }
                    for chunk_vec in chunks {
                        while paused_flag.load(Ordering::SeqCst) && !cancel_flag.load(Ordering::SeqCst) {
                            tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                        }
                        if cancel_flag.load(Ordering::SeqCst) {
                            if let Ok(mut map) = qt_load_jobs().lock() {
                                map.remove(&job_id);
                            }
                            let _ = tx.send(json!({
                                "action": "quickTagLoadDone",
                                "jobId": job_id,
                                "path": job_path,
                                "total": loaded,
                                "cancelled": true
                            }));
                            return;
                        }
                        let sep = separators.clone();
                        let chunk_len = chunk_vec.len();
                        if let Ok(Ok(data)) = tokio::task::spawn_blocking(move || {
                            let existing: Vec<PathBuf> = chunk_vec.into_iter().filter(|p| p.exists()).collect();
                            QuickTag::load_files_no_relink(existing, &sep)
                        })
                        .await
                        {
                            loaded += chunk_len;
                            let action_name = if !sent_initial {
                                sent_initial = true;
                                "quickTagLoad"
                            } else {
                                "quickTagLoadChunk"
                            };
                            let _ = tx.send(json!({
                                "action": action_name,
                                "jobId": job_id,
                                "path": job_path,
                                "loaded": loaded,
                                "total": total,
                                "data": data
                            }));
                        }
                    }
                }

                if let Ok(mut map) = qt_load_jobs().lock() {
                    map.remove(&job_id);
                }
                let _ = tx.send(json!({
                    "action": "quickTagLoadDone",
                    "jobId": job_id,
                    "path": job_path,
                    "total": total,
                    "cancelled": false
                }));
            });
        }
        Action::QuickTagLoadTrack { path, separators } => {
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Ok(Ok(data)) =
                    tokio::task::spawn_blocking(move || QuickTag::load_files_no_relink(vec![path], &separators)).await
                {
                    if let Some(file) = data.files.into_iter().next() {
                        let _ = tx.send(json!({
                            "action": "quickTagTrackLoaded",
                            "file": file,
                        }));
                    }
                }
            });
        }
        Action::QuickTagLoadPause { job_id, paused } => {
            if let Ok(map) = qt_load_jobs().lock() {
                if let Some(handle) = map.get(&job_id) {
                    handle.paused.store(paused, std::sync::atomic::Ordering::SeqCst);
                }
            }
        }
        Action::QuickTagLoadCancel { job_id } => {
            if let Ok(map) = qt_load_jobs().lock() {
                if let Some(handle) = map.get(&job_id) {
                    handle.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
                    handle.paused.store(false, std::sync::atomic::Ordering::SeqCst);
                }
            }
        }
        // Save quicktag changes
        Action::QuickTagSave { changes } => {
            let path = changes.path.clone();
            match (|| -> Result<QuickTagFile, Error> {
                let tag = changes.commit()?;
                let qt_file = QuickTagFile::from_tag(&changes.path, &tag)?;
                Ok(qt_file)
            })() {
                Ok(qt_file) => {
                    let p_sync = path.clone();
                    let _ = tokio::task::spawn_blocking(move || {
                        let _ = crate::similarity::db::with_db(|db| {
                            db.on_track_tags_updated(&p_sync);
                            Ok(())
                        });
                    })
                    .await;
                    send_socket(
                        websocket,
                        json!({
                            "action": "quickTagSaved",
                            "path": &path,
                            "file": qt_file
                        }),
                    )
                    .await
                    .ok();
                }
                Err(e) => {
                    send_socket(
                        websocket,
                        json!({
                            "action": "quickTagSaveError",
                            "path": &path,
                            "message": e.to_string()
                        }),
                    )
                    .await
                    .ok();
                }
            }
        }
        // List dir
        Action::QuickTagFolder { path, subdir } => {
            let (new_path, files) =
                FileBrowser::list_dir_or_default(path.clone().map(|p| PathBuf::from(p)), subdir, true, false, false)?;
            send_socket(
                websocket,
                json!({
                    "action": "quickTagFolder",
                    "files": files,
                    "path": new_path,
                }),
            )
            .await
            .ok();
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
            let recursive = recursive.unwrap_or(false);
            let (new_path, files) = FileBrowser::list_dir_or_default(
                path.clone().map(|p| PathBuf::from(p)),
                subdir,
                true,
                true,
                recursive,
            )?;
            send_socket(
                websocket,
                json!({
                    "action": "tagEditorFolder",
                    "files": files,
                    "path": new_path,
                    // Stateless
                    "recursive": recursive
                }),
            )
            .await
            .ok();
        }
        // Load tags of file
        Action::TagEditorLoad { path } => {
            let data = TagEditor::load_file(&path)?;
            send_socket(
                websocket,
                json!({
                    "action": "tagEditorLoad",
                    "data": data
                }),
            )
            .await
            .ok();
        }
        // Save changes
        Action::TagEditorSave { changes } => {
            let path = changes.path.clone();
            let tag = changes.commit()?;
            let qt_file = QuickTagFile::from_tag(&path, &tag).ok();
            let p_sync = path.clone();
            let _ = tokio::task::spawn_blocking(move || {
                let _ = crate::similarity::db::with_db(|db| {
                    db.on_track_tags_updated(&p_sync);
                    Ok(())
                });
            })
            .await;
            if let Some(file) = qt_file {
                send_socket(
                    websocket,
                    json!({
                        "action": "trackMetadataUpdated",
                        "path": &path,
                        "file": file
                    }),
                )
                .await
                .ok();
            }
            send_socket(
                websocket,
                json!({
                    "action": "tagEditorSave"
                }),
            )
            .await
            .ok();
        }
        // Syntax highlight for renamer
        Action::RenamerSyntaxHighlight { template } => {
            let renamer = Renamer::new(TemplateParser::parse(&template));
            let html = renamer.generate_html(&template);
            send_socket(
                websocket,
                json!({
                    "action": "renamerSyntaxHighlight",
                    "html": html
                }),
            )
            .await
            .ok();
        }
        // Autocomplete data
        Action::RenamerAutocomplete { template } => {
            let ac = Autocomplete::parse(&template);
            let suggestions = ac.suggest_html();
            send_socket(
                websocket,
                json!({
                    "action": "renamerAutocomplete",
                    "suggestions": suggestions,
                    "offset": ac.suggestion_offset()
                }),
            )
            .await
            .ok();
        }
        // Generate new names but don't rename
        Action::RenamerPreview { config, files } => {
            let mut renamer = Renamer::new(TemplateParser::parse(&config.template));
            let resolved_m3u = if files.is_none() && is_m3u_file(&config.path) {
                Some(resolve_m3u_audio_files(&config.path))
            } else {
                None
            };
            let files = match files.or(resolved_m3u) {
                Some(list) => {
                    let iter = list
                        .into_iter()
                        .take(3)
                        .map(|p| AudioFileInfo::load_file(&p, None, None));
                    renamer.generate(iter, &config).unwrap_or(vec![])
                }
                None => {
                    let iter = AudioFileInfo::load_files_iter(&config.path, config.subfolders, None, None);
                    renamer.generate(iter.take(3), &config).unwrap_or(vec![])
                }
            };
            send_socket(
                websocket,
                json!({
                    "action": "renamerPreview",
                    "files": files,
                }),
            )
            .await
            .ok();
        }
        // Start renamer
        Action::RenamerStart { config, files } => {
            // Reading tags + moving thousands of files takes long: run in the background so the
            // socket stays responsive, report progress and allow Stop between files.
            let stop = RENAMER_STOP.begin();
            let tx = context.bg_tx.clone();
            tokio::task::spawn_blocking(move || {
                let mut renamer = Renamer::new(TemplateParser::parse(&config.template));
                let mut last_emit = std::time::Instant::now();
                let mut loaded = 0usize;
                let mut on_loaded = |r: Result<AudioFileInfo, anyhow::Error>| {
                    loaded += 1;
                    if last_emit.elapsed() >= std::time::Duration::from_millis(200) {
                        last_emit = std::time::Instant::now();
                        let _ = tx.send(json!({ "action": "renamerLoading", "loaded": loaded }));
                    }
                    r
                };
                let stop_scan = stop.clone();
                let generated =
                    match files.or_else(|| is_m3u_file(&config.path).then(|| resolve_m3u_audio_files(&config.path))) {
                        Some(list) => {
                            let iter = list
                                .into_iter()
                                .take_while(|_| !stop_scan.is_stopped())
                                .map(|p| AudioFileInfo::load_file(&p, None, None))
                                .map(&mut on_loaded);
                            renamer.generate(iter, &config)
                        }
                        None => {
                            let iter = AudioFileInfo::load_files_iter(&config.path, config.subfolders, None, None)
                                .take_while(|_| !stop_scan.is_stopped())
                                .map(&mut on_loaded);
                            renamer.generate(iter, &config)
                        }
                    };
                let pairs = match generated {
                    Ok(p) => p,
                    Err(e) => {
                        let _ = tx.send(json!({ "action": "renamerDone", "error": e.to_string(), "results": [] }));
                        return;
                    }
                };
                if stop.is_stopped() {
                    let _ = tx.send(json!({ "action": "renamerDone", "stopped": true, "results": [] }));
                    return;
                }
                let total = pairs.len();
                let _ = tx.send(json!({ "action": "renamerStart", "files": total }));

                let mut processed = 0usize;
                let mut last_emit = std::time::Instant::now();
                let results = renamer.rename_with(
                    &pairs,
                    &config,
                    || stop.is_stopped(),
                    |o| {
                        processed += 1;
                        if o.state == waxlab_renamer::RenameState::Failed
                            || last_emit.elapsed() >= std::time::Duration::from_millis(150)
                        {
                            last_emit = std::time::Instant::now();
                            let _ = tx.send(
                                json!({ "action": "renamerProgress", "done": processed, "total": total, "outcome": o }),
                            );
                        }
                    },
                );

                // Library DB follows only files that were really renamed/copied (not skipped ones)
                let copied = config.copy;
                let _ = crate::similarity::db::with_db(|db| {
                    for o in results.iter().filter(|o| o.state == waxlab_renamer::RenameState::Done) {
                        db.on_file_moved_or_converted(&o.from, &o.to, copied);
                    }
                    Ok(())
                });

                let _ = tx.send(json!({
                    "action": "renamerDone",
                    "stopped": stop.is_stopped(),
                    "results": results,
                }));
            });
        }
        Action::RenamerStop => {
            RENAMER_STOP.stop();
        }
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
                let _ = crate::similarity::db::with_db(|db| {
                    if db.sync_mounted_roots(None) > 0 {
                        crate::similarity::search::invalidate_vector_cache();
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
            tokio::spawn(async move {
                let res = tokio::task::spawn_blocking(move || ExplorerOps::list_dir(target, show)).await;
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
            let policy = conflict_policy.unwrap_or_else(|| {
                if overwrite.unwrap_or(false) {
                    waxlab_transfer::ConflictPolicy::Overwrite
                } else {
                    waxlab_transfer::ConflictPolicy::Rename
                }
            });
            let req = waxlab_transfer::CreateJobRequest {
                op: waxlab_transfer::TransferOp::Copy,
                sources,
                dest_dir: Some(dest_dir),
                pane_id,
                options: waxlab_transfer::TransferJobOptions {
                    conflict_policy: policy,
                    verify_checksum: verify_checksum.unwrap_or(false),
                    sanitize_fat_names: sanitize_fat_names.unwrap_or(true),
                },
            };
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
            let policy = conflict_policy.unwrap_or_else(|| {
                if overwrite.unwrap_or(false) {
                    waxlab_transfer::ConflictPolicy::Overwrite
                } else {
                    waxlab_transfer::ConflictPolicy::Rename
                }
            });
            let req = waxlab_transfer::CreateJobRequest {
                op: waxlab_transfer::TransferOp::Move,
                sources,
                dest_dir: Some(dest_dir),
                pane_id,
                options: waxlab_transfer::TransferJobOptions {
                    conflict_policy: policy,
                    verify_checksum: verify_checksum.unwrap_or(false),
                    sanitize_fat_names: sanitize_fat_names.unwrap_or(true),
                },
            };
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
            let req = waxlab_transfer::CreateJobRequest {
                op,
                sources: paths,
                dest_dir: None,
                pane_id,
                options: waxlab_transfer::TransferJobOptions::default(),
            };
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
            let res = tokio::task::spawn_blocking(move || -> anyhow::Result<(String, String)> {
                let pair = ExplorerOps::rename_entry(&path, &new_name)?;
                let pairs = vec![pair.clone()];
                let _ = crate::similarity::db::with_db(|db| {
                    db.sync_paths_moved(&pairs);
                    Ok(())
                });
                crate::similarity::search::invalidate_vector_cache();
                Ok(pair)
            })
            .await?;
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
            let res = tokio::task::spawn_blocking(move || ExplorerOps::create_dir(&parent, &name)).await?;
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
            let req = waxlab_transfer::CreateJobRequest {
                op: waxlab_transfer::TransferOp::Duplicate,
                sources,
                dest_dir: None,
                pane_id,
                options: waxlab_transfer::TransferJobOptions {
                    conflict_policy: conflict_policy.unwrap_or(waxlab_transfer::ConflictPolicy::Rename),
                    verify_checksum: verify_checksum.unwrap_or(false),
                    sanitize_fat_names: sanitize_fat_names.unwrap_or(true),
                },
            };
            let tx = context.bg_tx.clone();
            tokio::spawn(async move {
                if let Err(e) = transfer_bridge().submit_job(req).await {
                    let _ = tx.send(json!({ "action": "error", "message": e.to_string() }));
                }
            });
        }
        Action::ExplorerReveal { path } => {
            #[cfg(target_os = "macos")]
            {
                let _ = std::process::Command::new("open").arg("-R").arg(&path).spawn();
            }
            #[cfg(target_os = "windows")]
            {
                crate::reveal_in_explorer(&path);
            }
            #[cfg(target_os = "linux")]
            {
                let target = if path.is_dir() {
                    path.as_path()
                } else {
                    path.parent().unwrap_or(path.as_path())
                };
                let _ = opener::open(target);
            }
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
        Action::ManualTag { config, path } => {
            info!("Manual tag starting for path: {path:?}");
            TaggerConfigs::AutoTagger(config.clone()).debug_print();
            // Runs in the background (network lookups can take a long time); a newer
            // request supersedes an older one so stale results never reach the UI.
            let generation = MANUAL_TAG_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            let tx = context.bg_tx.clone();
            tokio::task::spawn_blocking(move || {
                let current = || MANUAL_TAG_GEN.load(std::sync::atomic::Ordering::SeqCst) == generation;
                let send = |v: Value| {
                    if current() {
                        let _ = tx.send(v);
                    }
                };
                let shazam_enabled = config.enable_shazam;
                let force_shazam = config.force_shazam;
                match waxlab_autotag::manual_tagger(path, &config) {
                    Ok(res) => {
                        send(json!({
                            "action": "manualTagInfo",
                            "usedShazam": res.used_shazam,
                            "shazamEnabled": shazam_enabled,
                            "forceShazam": force_shazam,
                            "shazamError": res.shazam_error,
                            "title": res.info.title,
                            "artists": res.info.artists
                        }));
                        if let Some(shazam_match) = res.shazam_match {
                            send(json!({
                                "action": "manualTag",
                                "platform": "shazam",
                                "status": "ok",
                                "matches": [shazam_match]
                            }));
                        }
                        for (platform, r) in res.receiver {
                            if !current() {
                                break;
                            }
                            send(match r {
                                Ok(matches) => json!({
                                    "action": "manualTag",
                                    "platform": platform,
                                    "status": "ok",
                                    "matches": matches
                                }),
                                Err(e) => json!({
                                    "action": "manualTag",
                                    "platform": platform,
                                    "status": "error",
                                    "error": e.to_string()
                                }),
                            });
                        }
                    }
                    Err(e) => send(json!({
                        "action": "manualTag",
                        "platform": if shazam_enabled { "shazam" } else { "file" },
                        "status": "error",
                        "error": e.to_string()
                    })),
                }
                send(json!({ "action": "manualTagDone" }));
            });
        }
        // Apply the tags from manual tagger (writes files: keep it off the socket loop)
        Action::ManualTagApply { matches, path, config } => {
            let tx = context.bg_tx.clone();
            tokio::task::spawn_blocking(move || {
                let sync_path = path.clone();
                let _ = tx.send(match waxlab_autotag::manual_tagger_apply(matches, path, &config) {
                    Ok(_) => {
                        let _ = crate::similarity::db::with_db(|db| {
                            db.on_track_tags_updated(&sync_path);
                            Ok(())
                        });
                        json!({ "action": "manualTagApplied", "status": "ok" })
                    }
                    Err(e) => {
                        error!("Failed applying manual tag: {e}");
                        json!({ "action": "manualTagApplied", "status": "error", "error": e.to_string() })
                    }
                });
            });
        }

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

fn edit_projects_root() -> Result<PathBuf, Error> {
    let dir = Settings::get_folder()?.join("edit_projects");
    waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
    Ok(dir)
}

fn open_edit_projects_index() -> Result<rusqlite::Connection, Error> {
    let db_path = edit_projects_root()?.join("index.db");
    let conn = rusqlite::Connection::open(db_path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE IF NOT EXISTS edit_projects_index (
             id TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             copy_audio INTEGER NOT NULL,
             created_at INTEGER NOT NULL,
             updated_at INTEGER NOT NULL,
             track_count INTEGER NOT NULL,
             clip_count INTEGER NOT NULL
         );",
    )?;
    Ok(conn)
}

fn upsert_edit_project_index(v: &Value) -> Result<(), Error> {
    let id = v.get("id").and_then(|x| x.as_str()).unwrap_or_default();
    if id.is_empty() {
        return Ok(());
    }
    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("Untitled");
    let copy_audio = i64::from(v.get("copyAudio").and_then(|x| x.as_bool()).unwrap_or(true));
    let created_at = v.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(0);
    let updated_at = v.get("updatedAt").and_then(|x| x.as_i64()).unwrap_or(0);
    let track_count = v
        .get("tracks")
        .and_then(|x| x.as_array())
        .map(|a| a.len() as i64)
        .unwrap_or(0);
    let clip_count = v
        .get("clips")
        .and_then(|x| x.as_array())
        .map(|a| a.len() as i64)
        .unwrap_or(0);
    let conn = open_edit_projects_index()?;
    conn.execute(
        "INSERT INTO edit_projects_index (id, name, copy_audio, created_at, updated_at, track_count, clip_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
             name = excluded.name,
             copy_audio = excluded.copy_audio,
             created_at = excluded.created_at,
             updated_at = excluded.updated_at,
             track_count = excluded.track_count,
             clip_count = excluded.clip_count",
        rusqlite::params![id, name, copy_audio, created_at, updated_at, track_count, clip_count],
    )?;
    Ok(())
}

fn delete_edit_project_index(id: &str) -> Result<(), Error> {
    let conn = open_edit_projects_index()?;
    conn.execute("DELETE FROM edit_projects_index WHERE id = ?1", rusqlite::params![id])?;
    Ok(())
}

fn list_edit_projects() -> Result<Vec<Value>, Error> {
    let root = edit_projects_root()?;
    let conn = open_edit_projects_index()?;

    // Collect existing folder IDs on disk without opening/parsing project.json
    let mut disk_ids = std::collections::HashSet::new();
    for entry in std::fs::read_dir(&root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() && path.join("project.json").exists() {
            if let Some(id) = path.file_name().and_then(|n| n.to_str()) {
                disk_ids.insert(id.to_string());
            }
        }
    }

    let mut indexed_ids = std::collections::HashSet::new();
    {
        let mut stmt = conn.prepare("SELECT id FROM edit_projects_index")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        for id in rows.flatten() {
            indexed_ids.insert(id);
        }
    }

    // Backfill only projects missing from the index
    for id in disk_ids.difference(&indexed_ids) {
        let p = root.join(id).join("project.json");
        if let Ok(raw) = std::fs::read_to_string(&p) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                let _ = upsert_edit_project_index(&v);
            }
        }
    }

    // Prune deleted folders from the index
    for id in indexed_ids.difference(&disk_ids) {
        let _ = conn.execute("DELETE FROM edit_projects_index WHERE id = ?1", rusqlite::params![id]);
    }

    let mut stmt = conn.prepare(
        "SELECT id, name, copy_audio, created_at, updated_at, track_count, clip_count
         FROM edit_projects_index
         ORDER BY updated_at DESC",
    )?;
    let out = stmt
        .query_map([], |row| {
            Ok(json!({
                "id": row.get::<_, String>(0)?,
                "name": row.get::<_, String>(1)?,
                "copyAudio": row.get::<_, i64>(2)? != 0,
                "createdAt": row.get::<_, i64>(3)? as u64,
                "updatedAt": row.get::<_, i64>(4)? as u64,
                "trackCount": row.get::<_, i64>(5)? as usize,
                "clipCount": row.get::<_, i64>(6)? as usize,
            }))
        })?
        .filter_map(|r| r.ok())
        .collect();
    Ok(out)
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
        let status = std::process::Command::new("/usr/bin/unzip")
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
        std::process::Command::new("/bin/sh").args(["-c", &script]).spawn()?;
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
        waxlab_shared::sys::command("cmd").args(["/C", &cmd]).spawn()?;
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
        let status = std::process::Command::new("tar")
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
        std::process::Command::new("/bin/sh").args(["-c", &script]).spawn()?;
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
        if let Ok(m_out) = std::process::Command::new("mount").output() {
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
    if let Ok(out) = std::process::Command::new("df").args(["-kT", path]).output() {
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
    if let Ok(out) = std::process::Command::new("df").args(["-k", path]).output() {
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
    crate::similarity::set_library_scope(roots, excluded);
}
