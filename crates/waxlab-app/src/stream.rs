//! Streaming platforms (task 3.16): sign-in and settings, browsing (library, collections,
//! artists, search, pasted links), matching a track across platforms, playback info (Spotify
//! Connect, TIDAL, Bandcamp), downloads (with optional conversion), and the yt-dlp helper.
//!
//! The calls block (network): run them off the async runtime. Failures answer `streamError
//! {platform, context, message, needsLogin}`; actions whose result changes the sign-in state
//! also answer the new `streamStatus`.

use crate::context::AppContext;
use anyhow::Error;
use serde_json::Value;
use std::path::PathBuf;
use waxlab_stream::spotify::PlayerCommand;
use waxlab_stream::{CollectionKind, LinkKind, Platform, StreamTrack};

/// `streamError`; `needsLogin` when the platform is not signed in
pub fn error(platform: Platform, context: &str, error: Error) -> Value {
    warn!("Stream {} {context}: {error}", platform.id());
    stream_error(platform, context, error, None).into()
}

fn stream_error(platform: Platform, context: &str, error: Error, track_id: Option<String>) -> StreamEvent {
    StreamEvent::StreamError {
        platform,
        context: context.to_string(),
        message: error.to_string(),
        needs_login: !waxlab_stream::is_connected(platform),
        track_id,
    }
}

/// `streamStatus {platforms}`
pub fn status() -> Value {
    StreamEvent::StreamStatus {
        platforms: waxlab_stream::status(),
    }
    .into()
}

/// Save a platform's app credentials (a YouTube API key is checked with a request)
pub fn configure(
    platform: Platform,
    client_id: &str,
    client_secret: Option<&str>,
    api_key: Option<&str>,
) -> Vec<Value> {
    let mut out = vec![];
    if let Err(e) = waxlab_stream::configure(platform, client_id, client_secret, api_key) {
        out.push(error(platform, "configure", e));
    }
    out.push(status());
    out
}

/// Start the browser sign-in (`open_url`); it finishes in the background and the UI polls
/// `streamStatus`. Answers `streamLoginUrl {url, userCode}` (or the error), then the status.
pub fn login(platform: Platform, open_url: impl FnOnce(&str)) -> Vec<Value> {
    let mut out = vec![];
    match waxlab_stream::login_start(platform) {
        Ok(login) => {
            open_url(&login.url);
            out.push(
                StreamEvent::StreamLoginUrl {
                    platform,
                    url: login.url,
                    user_code: login.user_code,
                }
                .into(),
            );
        }
        Err(e) => out.push(error(platform, "login", e)),
    }
    out.push(status());
    out
}

pub fn login_cancel(platform: Platform) -> Value {
    waxlab_stream::login_cancel(platform);
    status()
}

pub fn logout(platform: Platform) -> Vec<Value> {
    let mut out = vec![];
    if let Err(e) = waxlab_stream::logout(platform) {
        out.push(error(platform, "logout", e));
    }
    out.push(status());
    out
}

/// `streamLibrary {platform, collections}`
pub fn library(platform: Platform) -> Value {
    match waxlab_stream::provider(platform).and_then(|p| p.library()) {
        Ok(collections) => StreamEvent::StreamLibrary { platform, collections }.into(),
        Err(e) => error(platform, "library", e),
    }
}

/// A collection's tracks, one page (`cursor`: the next one): `streamTracks {…, append, page}`
pub fn tracks(platform: Platform, kind: CollectionKind, id: &str, cursor: Option<&str>) -> Value {
    match waxlab_stream::provider(platform).and_then(|p| p.tracks(kind, id, cursor)) {
        Ok(page) => StreamEvent::StreamTracks {
            platform,
            kind,
            id: id.to_string(),
            append: cursor.is_some(),
            page,
        }
        .into(),
        Err(e) => error(platform, "tracks", e),
    }
}

/// `streamArtist {platform, id, albums}`
pub fn artist(platform: Platform, id: &str) -> Value {
    match waxlab_stream::provider(platform).and_then(|p| p.artist_albums(id)) {
        Ok(albums) => StreamEvent::StreamArtist {
            platform,
            id: id.to_string(),
            albums,
        }
        .into(),
        Err(e) => error(platform, "artist", e),
    }
}

/// Search, or open a pasted link on its own platform (`streamLink {target, track | collection}`)
pub fn search(platform: Platform, query: &str, cursor: Option<&str>) -> Value {
    if let Some((target, kind, id)) = waxlab_stream::parse_link(query) {
        return match open_link(target, kind, &id) {
            Ok(item) => StreamEvent::StreamLink { platform, target, item }.into(),
            Err(e) => error(platform, "search", e),
        };
    }
    let result = waxlab_stream::provider(platform).and_then(|p| match cursor {
        Some(c) => p.search_more(query, Some(c)),
        None => p.search(query),
    });
    match result {
        Ok(results) => StreamEvent::StreamSearch {
            platform,
            query: query.to_string(),
            append: cursor.is_some(),
            results,
        }
        .into(),
        Err(e) => error(platform, "search", e),
    }
}

fn open_link(target: Platform, kind: LinkKind, id: &str) -> Result<LinkedItem, Error> {
    let provider = waxlab_stream::provider(target)?;
    Ok(match kind {
        LinkKind::Track => match provider.track(id)? {
            Some(track) => LinkedItem::Track { track },
            // Short links (SoundCloud) can also be sets or users
            None if id.starts_with("http") => LinkedItem::Collection {
                collection: provider.collection(CollectionKind::Playlist, id)?,
            },
            None => return Err(anyhow!("{} didn't find this track", target.name())),
        },
        LinkKind::Collection(kind) => LinkedItem::Collection {
            collection: provider.collection(kind, id)?,
        },
    })
}

/// The same track on other platforms. Always answers `streamMatch` (the UI queue waits for it);
/// one target's failure doesn't stop the others. When a target needs signing in, the status
/// follows.
pub fn match_track(track: &StreamTrack, targets: &[Platform]) -> Vec<Value> {
    let source = waxlab_stream::complete_track(track);
    let mut results = std::collections::BTreeMap::new();
    let mut needs_login = false;
    for &target in targets.iter().filter(|t| **t != track.platform) {
        let result = waxlab_stream::provider(target).and_then(|p| waxlab_stream::find_matches(&source, p.as_ref()));
        let value = match result {
            Ok(matches) => MatchOutcome::Found { matches },
            Err(e) => {
                needs_login |= !waxlab_stream::is_connected(target);
                MatchOutcome::Failed { error: e.to_string() }
            }
        };
        results.insert(target.id().to_string(), value);
    }
    let mut out = vec![StreamEvent::StreamMatch {
        platform: track.platform,
        id: track.id.clone(),
        isrc: source.isrc.clone(),
        results,
    }
    .into()];
    if needs_login {
        out.push(status());
    }
    out
}

/// Spotify Connect playback: `streamPlayer {state}`
pub fn player(command: PlayerCommand) -> Value {
    let result = waxlab_stream::Session::new(Platform::Spotify)
        .and_then(|session| waxlab_stream::spotify::Spotify { session }.player(command));
    match result {
        Ok(state) => StreamEvent::StreamPlayer {
            platform: Platform::Spotify,
            state,
        }
        .into(),
        Err(e) => error(Platform::Spotify, "player", e),
    }
}

/// TIDAL playback manifest (`LOSSLESS` unless asked): `streamTidalPlay {trackId, playback}`
pub fn tidal_play(track_id: &str, audio_quality: Option<&str>) -> Value {
    let quality = audio_quality.unwrap_or("LOSSLESS");
    let result = waxlab_stream::Session::new(Platform::Tidal)
        .and_then(|session| waxlab_stream::tidal::Tidal { session }.playback_info(track_id, quality));
    match result {
        Ok(playback) => StreamEvent::StreamTidalPlay {
            platform: Platform::Tidal,
            track_id: track_id.to_string(),
            playback,
        }
        .into(),
        Err(e) => error(Platform::Tidal, "player", e),
    }
}

/// A direct audio stream URL (Bandcamp only): `streamAudioPlay {trackId, url}`
pub fn audio_play(platform: Platform, track_id: &str, url: &str) -> Value {
    let target = if url.is_empty() { track_id } else { url };
    let result = match platform {
        Platform::Bandcamp => waxlab_stream::Session::new(platform)
            .and_then(|session| waxlab_stream::bandcamp::Bandcamp { session }.resolve_stream_url(target)),
        _ => Err(anyhow!("Direct audio playback is not supported on {}", platform.name())),
    };
    match result {
        Ok(stream_url) => StreamEvent::StreamAudioPlay {
            platform,
            track_id: track_id.to_string(),
            url: stream_url,
        }
        .into(),
        Err(e) => error(platform, "player", e),
    }
}

/// A download request from the UI
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct DownloadRequest {
    pub track: StreamTrack,
    pub output_dir: String,
    pub template: String,
    pub tidal_quality: Option<String>,
    pub convert_format: Option<String>,
}

/// How many downloads run at once; the others wait their turn
pub const PARALLEL_DOWNLOADS: usize = 3;

/// The download turns in use
#[derive(Default)]
struct DownloadSlots {
    busy: std::sync::Mutex<usize>,
    freed: std::sync::Condvar,
}

impl DownloadSlots {
    fn run<T>(&self, work: impl FnOnce() -> T) -> T {
        {
            let mut busy = self.busy.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            while *busy >= PARALLEL_DOWNLOADS {
                busy = self.freed.wait(busy).unwrap_or_else(std::sync::PoisonError::into_inner);
            }
            *busy += 1;
        }
        // Frees the turn even if the work panics
        struct Release<'a>(&'a DownloadSlots);
        impl Drop for Release<'_> {
            fn drop(&mut self) {
                let mut busy = self.0.busy.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                *busy = busy.saturating_sub(1);
                self.0.freed.notify_one();
            }
        }
        let _release = Release(self);
        work()
    }
}

/// Download a track in the background (then convert it, if asked) and remember it as
/// downloaded: `streamDownload {trackId, path, dir, convertError?}`, or `streamError` with the
/// `trackId`. Returns at once: the connection keeps answering while files download.
pub fn start_download(ctx: &AppContext, req: DownloadRequest) -> tokio::task::JoinHandle<()> {
    start_download_with(ctx, req, |r| {
        waxlab_stream::download::download_track(&r.track, &r.output_dir, &r.template, r.tidal_quality.as_deref())
    })
}

/// `start_download` with the downloader injected (tests)
pub fn start_download_with(
    ctx: &AppContext,
    req: DownloadRequest,
    fetch: impl FnOnce(&DownloadRequest) -> Result<PathBuf, Error> + Send + 'static,
) -> tokio::task::JoinHandle<()> {
    let ctx = ctx.clone();
    // A bug while downloading still frees the track's button
    let crashed = stream_error(
        req.track.platform,
        "download",
        anyhow!("internal error (see the log)"),
        Some(req.track.id.clone()),
    );
    crate::jobs::spawn_blocking_guarded(ctx.events.clone(), "The download", Some(crashed.into()), move || {
        let slots = ctx.state::<DownloadSlots>();
        let msg = slots.run(|| download_with(&ctx, req, fetch));
        ctx.events.emit(msg);
    })
}

/// One download, start to end, on this thread
pub fn download_with(
    ctx: &AppContext,
    req: DownloadRequest,
    fetch: impl FnOnce(&DownloadRequest) -> Result<PathBuf, Error>,
) -> Value {
    let platform = req.track.platform;
    let track_id = req.track.id.clone();
    let downloaded = match fetch(&req) {
        Ok(path) => path,
        Err(e) => {
            warn!("Stream {} download: {e}", platform.id());
            return stream_error(platform, "download", e, Some(track_id)).into();
        }
    };
    // A failed conversion keeps the download: the file is there and is reported as it is
    let (path, convert_error) = match req.convert_format.as_deref().filter(|s| !s.trim().is_empty()) {
        Some(fmt) => match crate::converter::convert_audio(ctx, &downloaded, fmt, Some(false)) {
            Ok(converted) => (converted, None),
            Err(e) => {
                warn!("Stream {} conversion after download: {e}", platform.id());
                (downloaded, Some(e.to_string()))
            }
        },
        None => (downloaded, None),
    };
    let path_str = path.to_string_lossy().to_string();
    let plat = format!("{platform:?}").to_lowercase();
    let _ = crate::similarity::db::with_db(|db| {
        db.record_stream_download(&plat, &track_id, &path_str);
        Ok(())
    });
    StreamEvent::StreamDownload {
        platform,
        track_id,
        path: path_str,
        dir: path
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        convert_error,
    }
    .into()
}

/// The tracks downloaded before (`platform:id`): `streamDownloadedKeys {keys}`
pub fn downloaded_keys() -> Value {
    let keys = crate::similarity::db::with_db(|db| Ok(db.list_stream_downloaded_keys())).unwrap_or_default();
    StreamEvent::StreamDownloadedKeys { keys }.into()
}

/// `ytdlpVersion {version}` (null when not installed)
pub fn ytdlp_version() -> Value {
    let version = waxlab_stream::ytdlp::ytdlp_version().ok().flatten();
    StreamEvent::YtdlpVersion { version }.into()
}

/// Update yt-dlp now: `ytdlpUpdateResult {ok, version | error}`
pub fn ytdlp_update() -> Value {
    match waxlab_stream::ytdlp::update_now() {
        Ok(version) => StreamEvent::YtdlpUpdateResult {
            ok: true,
            version,
            error: None,
        }
        .into(),
        Err(e) => StreamEvent::YtdlpUpdateResult {
            ok: false,
            version: None,
            error: Some(e.to_string()),
        }
        .into(),
    }
}

/// What a pasted link opened
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(untagged)]
pub enum LinkedItem {
    Track {
        track: StreamTrack,
    },
    Collection {
        collection: waxlab_stream::StreamCollection,
    },
}

/// A target platform's answer when matching a track
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(untagged)]
pub enum MatchOutcome {
    Found { matches: Vec<waxlab_stream::TrackMatch> },
    Failed { error: String },
}

/// Events of the streaming platforms
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum StreamEvent {
    /// `needsLogin` when the platform is not signed in; `trackId` for a failed download
    #[serde(rename_all = "camelCase")]
    StreamError {
        platform: Platform,
        context: String,
        message: String,
        needs_login: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        track_id: Option<String>,
    },
    StreamStatus {
        platforms: Vec<waxlab_stream::PlatformStatus>,
    },
    #[serde(rename_all = "camelCase")]
    StreamLoginUrl {
        platform: Platform,
        url: String,
        user_code: Option<String>,
    },
    StreamLibrary {
        platform: Platform,
        collections: Vec<waxlab_stream::StreamCollection>,
    },
    StreamTracks {
        platform: Platform,
        kind: CollectionKind,
        id: String,
        append: bool,
        page: waxlab_stream::TrackPage,
    },
    StreamArtist {
        platform: Platform,
        id: String,
        albums: Vec<waxlab_stream::StreamCollection>,
    },
    StreamLink {
        platform: Platform,
        target: Platform,
        #[serde(flatten)]
        item: LinkedItem,
    },
    StreamSearch {
        platform: Platform,
        query: String,
        append: bool,
        results: waxlab_stream::SearchResults,
    },
    /// `results` by target platform id
    StreamMatch {
        platform: Platform,
        id: String,
        isrc: Option<String>,
        results: std::collections::BTreeMap<String, MatchOutcome>,
    },
    StreamPlayer {
        platform: Platform,
        state: waxlab_stream::spotify::PlayerState,
    },
    #[serde(rename_all = "camelCase")]
    StreamTidalPlay {
        platform: Platform,
        track_id: String,
        playback: waxlab_stream::tidal::PlaybackInfo,
    },
    #[serde(rename_all = "camelCase")]
    StreamAudioPlay {
        platform: Platform,
        track_id: String,
        url: String,
    },
    #[serde(rename_all = "camelCase")]
    StreamDownload {
        platform: Platform,
        track_id: String,
        path: String,
        dir: String,
        /// The conversion asked for failed: `path` is the file as downloaded
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        convert_error: Option<String>,
    },
    StreamDownloadedKeys {
        keys: Vec<String>,
    },
    YtdlpVersion {
        version: Option<String>,
    },
    YtdlpUpdateResult {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        version: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
}
crate::event_value!(StreamEvent);
