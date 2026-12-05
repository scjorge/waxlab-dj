//! Autotag and platforms (task 3.15): the Auto Tagger (metadata from the online platforms) and
//! Audio Features (Spotify), the platform list / config callbacks, and the custom-platform
//! repository.
//!
//! A tagging run answers `startTagging {files, type}` right away, then `taggingProgress {status}`
//! per file and platform, and `taggingDone {path, data}` at the end. Every file written with
//! success is reported to the library (`LibraryRepo::tags_updated`) so Library / Playlists /
//! Quick Tag don't show stale tags.
//!
//! One run at a time per process: a new run stops the previous one (`TaggingStop`, in the
//! context's state); `stop` stops the current run.

use crate::context::AppContext;
use crate::events::Status;
use crate::scan::{is_m3u_file, m3u_audio_files};
use anyhow::Error;
use crossbeam_channel::Receiver;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use waxlab_autotag::audiofeatures::{AudioFeatures, AudioFeaturesConfig};
use waxlab_autotag::{
    AudioFileInfoImpl, Tagger, TaggerFinishedData, TaggingState, TaggingStatusWrap, AUTOTAGGER_PLATFORMS,
};
use waxlab_platforms::spotify::Spotify;
use waxlab_playlist::UIPlaylist;
use waxlab_tagger::{AudioFileInfo, TaggerConfig};

/// The stop switch of the tagging runs
#[derive(Default)]
struct TaggingStop(waxlab_tag::StopSignal);

/// Which tagger to run, with its settings
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum TaggerConfigs {
    AutoTagger(TaggerConfig),
    AudioFeatures(AudioFeaturesConfig),
}

impl TaggerConfigs {
    /// Log the settings for later debugging, without the platform secrets
    pub fn debug_print(&self) {
        match self {
            TaggerConfigs::AutoTagger(c) => {
                let mut c = c.clone();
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

fn platforms_lock() -> std::sync::MutexGuard<'static, waxlab_autotag::AutotaggerPlatforms> {
    AUTOTAGGER_PLATFORMS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Reload the platforms: `loadPlatforms {platforms}`
pub fn platforms() -> Value {
    let mut platforms = platforms_lock();
    platforms.load_all();
    let list: Vec<_> = platforms.platforms.iter().map(|p| p.info.clone()).collect();
    AutotagEvent::LoadPlatforms { platforms: list }.into()
}

/// A platform's settings callback (e.g. a login check): `configCallback {platform, response}`;
/// None for an unknown platform
pub fn config_callback(platform: &str, id: &str, config: Value) -> Option<Value> {
    let response = platforms_lock().get_builder(platform)?.config_callback(id, config);
    Some(
        AutotagEvent::ConfigCallback {
            platform: platform.to_string(),
            response,
        }
        .into(),
    )
}

/// The files of a folder (or of an M3U playlist file)
fn files_at(path: &Path, subfolders: bool) -> Vec<PathBuf> {
    if is_m3u_file(path) {
        m3u_audio_files(path)
    } else {
        AudioFileInfo::get_file_list(path, subfolders)
    }
}

/// Start tagging the playlist's files, or else the configured folder. Audio Features needs a
/// Spotify session (`spotify`). Returns once the run has started; it goes on in the background.
pub fn start(
    ctx: &AppContext,
    config: TaggerConfigs,
    playlist: Option<UIPlaylist>,
    spotify: Option<Spotify>,
) -> Result<std::thread::JoinHandle<()>, Error> {
    config.debug_print();
    let mut files = match playlist {
        Some(p) => p.get_files()?,
        None => vec![],
    };
    let mut folder = None;
    let finished = Arc::new(Mutex::new(None));
    let (kind, rx) = match config {
        TaggerConfigs::AutoTagger(c) => {
            if files.is_empty() {
                let path = c.path.clone().unwrap_or_default();
                files = files_at(&path, c.include_subfolders);
                folder = Some(path);
            }
            let count = files.len();
            (
                ("autoTagger", count),
                Tagger::tag_files(&c, files, finished.clone(), ctx.state::<TaggingStop>().0.begin()),
            )
        }
        TaggerConfigs::AudioFeatures(c) => {
            let spotify = spotify.ok_or(anyhow!("Spotify unauthorized!"))?;
            if files.is_empty() {
                let path = c.path.clone().unwrap_or_default();
                files = files_at(&path, c.include_subfolders);
                folder = Some(path);
            }
            let count = files.len();
            (
                ("audioFeatures", count),
                AudioFeatures::start_tagging(c, spotify, files, ctx.state::<TaggingStop>().0.begin()),
            )
        }
    };
    Ok(report(ctx, kind.0, kind.1, folder, rx, finished))
}

/// Forward a tagging run's statuses as events (`startTagging`, `taggingProgress`, `taggingDone`)
/// and tell the library about every file tagged with success
pub fn report(
    ctx: &AppContext,
    kind: &str,
    file_count: usize,
    folder: Option<PathBuf>,
    rx: Receiver<TaggingStatusWrap>,
    finished: Arc<Mutex<Option<TaggerFinishedData>>>,
) -> std::thread::JoinHandle<()> {
    ctx.events.emit(
        AutotagEvent::StartTagging {
            files: file_count,
            kind: kind.to_string(),
        }
        .into(),
    );
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let start = std::time::Instant::now();
        for status in rx {
            if matches!(status.status.status, TaggingState::Ok) {
                ctx.library.tags_updated(&status.status.path);
            }
            ctx.events.emit(AutotagEvent::TaggingProgress { status }.into());
        }
        info!("Tagging finished, took: {} seconds.", start.elapsed().as_secs());
        let data = finished.lock().unwrap_or_else(|e| e.into_inner()).clone();
        ctx.events.emit(AutotagEvent::TaggingDone { path: folder, data }.into());
    })
}

/// Stop the running tagging (no-op when none runs)
pub fn stop(ctx: &AppContext) {
    ctx.state::<TaggingStop>().0.stop();
}

/// Sign in to Spotify: a cached token, or else the browser login (`open_url`) and the local
/// callback server (blocks until the user finishes)
pub fn spotify_authorize(
    client_id: &str,
    client_secret: &str,
    open_url: impl FnOnce(&str) -> Result<(), Error>,
) -> Result<Spotify, Error> {
    if let Some(spotify) = Spotify::try_cached_token(client_id, client_secret) {
        return Ok(spotify);
    }
    let (auth_url, client) = Spotify::generate_auth_url(client_id, client_secret)?;
    open_url(&auth_url)?;
    Spotify::auth_server(client)
}

/// `spotifyAuthorized {value}`
pub fn spotify_authorized_reply(authorized: bool) -> Value {
    AutotagEvent::SpotifyAuthorized { value: authorized }.into()
}

/// The custom-platform repository manifest: `repoManifest {manifest}`
pub async fn manifest() -> Result<Value, Error> {
    let manifest = waxlab_autotag::repo::fetch_manifest_async().await?;
    Ok(AutotagEvent::RepoManifest { manifest }.into())
}

/// Install a custom platform: `installPlatform {status: ok | error, error?}`
pub fn install_platform(id: &str, version: &str, is_native: bool) -> Value {
    match waxlab_autotag::repo::install_platform(id, version, is_native) {
        Ok(_) => AutotagEvent::InstallPlatform {
            status: Status::Ok,
            error: None,
        }
        .into(),
        Err(e) => {
            error!("Failed installing platform {id}@{version}: {e}");
            AutotagEvent::InstallPlatform {
                status: Status::Error,
                error: Some(e.to_string()),
            }
            .into()
        }
    }
}

/// Events of the auto tagger
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum AutotagEvent {
    LoadPlatforms {
        platforms: Vec<waxlab_autotag::platforms::AutotaggerPlatformInfo>,
    },
    ConfigCallback {
        platform: String,
        response: waxlab_tagger::ConfigCallbackResponse,
    },
    StartTagging {
        files: usize,
        /// `autoTagger` or `audioFeatures`
        #[serde(rename = "type")]
        #[ts(type = "\"autoTagger\" | \"audioFeatures\"")]
        kind: String,
    },
    TaggingProgress {
        status: TaggingStatusWrap,
    },
    TaggingDone {
        path: Option<PathBuf>,
        data: Option<TaggerFinishedData>,
    },
    SpotifyAuthorized {
        value: bool,
    },
    RepoManifest {
        manifest: Value,
    },
    InstallPlatform {
        status: Status,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
}
crate::event_value!(AutotagEvent);
