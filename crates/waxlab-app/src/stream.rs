//! Streaming platforms (task 3.16): sign-in and settings, browsing (library, collections,
//! artists, search, pasted links), matching a track across platforms, playback info (Spotify
//! Connect, TIDAL, Bandcamp), downloads (with optional conversion), and the yt-dlp helper.
//!
//! The calls block (network): run them off the async runtime. Failures answer `streamError
//! {platform, context, message, needsLogin}`; actions whose result changes the sign-in state
//! also answer the new `streamStatus`.

use crate::context::AppContext;
use anyhow::Error;
use serde_json::{json, Value};
use std::path::PathBuf;
use waxlab_stream::spotify::PlayerCommand;
use waxlab_stream::{CollectionKind, LinkKind, Platform, StreamTrack};

/// `streamError`; `needsLogin` when the platform is not signed in
pub fn error(platform: Platform, context: &str, error: Error) -> Value {
    warn!("Stream {} {context}: {error}", platform.id());
    json!({
        "action": "streamError",
        "platform": platform,
        "context": context,
        "message": error.to_string(),
        "needsLogin": !waxlab_stream::is_connected(platform),
    })
}

/// `streamStatus {platforms}`
pub fn status() -> Value {
    json!({ "action": "streamStatus", "platforms": waxlab_stream::status() })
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
            out.push(json!({ "action": "streamLoginUrl", "platform": platform, "url": login.url, "userCode": login.user_code }));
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
        Ok(collections) => json!({ "action": "streamLibrary", "platform": platform, "collections": collections }),
        Err(e) => error(platform, "library", e),
    }
}

/// A collection's tracks, one page (`cursor`: the next one): `streamTracks {…, append, page}`
pub fn tracks(platform: Platform, kind: CollectionKind, id: &str, cursor: Option<&str>) -> Value {
    match waxlab_stream::provider(platform).and_then(|p| p.tracks(kind, id, cursor)) {
        Ok(page) => json!({
            "action": "streamTracks",
            "platform": platform,
            "kind": kind,
            "id": id,
            "append": cursor.is_some(),
            "page": page
        }),
        Err(e) => error(platform, "tracks", e),
    }
}

/// `streamArtist {platform, id, albums}`
pub fn artist(platform: Platform, id: &str) -> Value {
    match waxlab_stream::provider(platform).and_then(|p| p.artist_albums(id)) {
        Ok(albums) => json!({ "action": "streamArtist", "platform": platform, "id": id, "albums": albums }),
        Err(e) => error(platform, "artist", e),
    }
}

/// Search, or open a pasted link on its own platform (`streamLink {target, track | collection}`)
pub fn search(platform: Platform, query: &str, cursor: Option<&str>) -> Value {
    if let Some((target, kind, id)) = waxlab_stream::parse_link(query) {
        return match open_link(target, kind, &id) {
            Ok(mut link) => {
                link["action"] = json!("streamLink");
                link["platform"] = json!(platform);
                link["target"] = json!(target);
                link
            }
            Err(e) => error(platform, "search", e),
        };
    }
    let result = waxlab_stream::provider(platform).and_then(|p| match cursor {
        Some(c) => p.search_more(query, Some(c)),
        None => p.search(query),
    });
    match result {
        Ok(results) => json!({
            "action": "streamSearch",
            "platform": platform,
            "query": query,
            "append": cursor.is_some(),
            "results": results
        }),
        Err(e) => error(platform, "search", e),
    }
}

fn open_link(target: Platform, kind: LinkKind, id: &str) -> Result<Value, Error> {
    let provider = waxlab_stream::provider(target)?;
    Ok(match kind {
        LinkKind::Track => match provider.track(id)? {
            Some(track) => json!({ "track": track }),
            // Short links (SoundCloud) can also be sets or users
            None if id.starts_with("http") => {
                json!({ "collection": provider.collection(CollectionKind::Playlist, id)? })
            }
            None => return Err(anyhow!("{} didn't find this track", target.name())),
        },
        LinkKind::Collection(kind) => json!({ "collection": provider.collection(kind, id)? }),
    })
}

/// The same track on other platforms. Always answers `streamMatch` (the UI queue waits for it);
/// one target's failure doesn't stop the others. When a target needs signing in, the status
/// follows.
pub fn match_track(track: &StreamTrack, targets: &[Platform]) -> Vec<Value> {
    let source = waxlab_stream::complete_track(track);
    let mut results = serde_json::Map::new();
    let mut needs_login = false;
    for &target in targets.iter().filter(|t| **t != track.platform) {
        let result = waxlab_stream::provider(target).and_then(|p| waxlab_stream::find_matches(&source, p.as_ref()));
        let value = match result {
            Ok(matches) => json!({ "matches": matches }),
            Err(e) => {
                needs_login |= !waxlab_stream::is_connected(target);
                json!({ "error": e.to_string() })
            }
        };
        results.insert(target.id().to_string(), value);
    }
    let mut out = vec![
        json!({ "action": "streamMatch", "platform": track.platform, "id": track.id, "isrc": source.isrc, "results": results }),
    ];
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
        Ok(state) => json!({ "action": "streamPlayer", "platform": Platform::Spotify, "state": state }),
        Err(e) => error(Platform::Spotify, "player", e),
    }
}

/// TIDAL playback manifest (`LOSSLESS` unless asked): `streamTidalPlay {trackId, playback}`
pub fn tidal_play(track_id: &str, audio_quality: Option<&str>) -> Value {
    let quality = audio_quality.unwrap_or("LOSSLESS");
    let result = waxlab_stream::Session::new(Platform::Tidal)
        .and_then(|session| waxlab_stream::tidal::Tidal { session }.playback_info(track_id, quality));
    match result {
        Ok(playback) => {
            json!({ "action": "streamTidalPlay", "platform": Platform::Tidal, "trackId": track_id, "playback": playback })
        }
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
        Ok(stream_url) => {
            json!({ "action": "streamAudioPlay", "platform": platform, "trackId": track_id, "url": stream_url })
        }
        Err(e) => error(platform, "player", e),
    }
}

/// A download request from the UI
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRequest {
    pub track: StreamTrack,
    pub output_dir: String,
    pub template: String,
    pub tidal_quality: Option<String>,
    pub convert_format: Option<String>,
}

/// Download a track (then convert it, if asked) and remember it as downloaded:
/// `streamDownload {trackId, path, dir}`, or `streamError` with the `trackId`
pub fn download(ctx: &AppContext, req: DownloadRequest) -> Value {
    download_with(ctx, req, |r| {
        waxlab_stream::download::download_track(&r.track, &r.output_dir, &r.template, r.tidal_quality.as_deref())
    })
}

/// `download` with the downloader injected (tests)
pub fn download_with(
    ctx: &AppContext,
    req: DownloadRequest,
    fetch: impl FnOnce(&DownloadRequest) -> Result<PathBuf, Error>,
) -> Value {
    let platform = req.track.platform;
    let track_id = req.track.id.clone();
    let result = fetch(&req).and_then(
        |path| match req.convert_format.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(fmt) => crate::converter::convert_audio(ctx, &path, fmt, Some(false)),
            None => Ok(path),
        },
    );
    match result {
        Ok(path) => {
            let path_str = path.to_string_lossy().to_string();
            let plat = format!("{platform:?}").to_lowercase();
            let _ = crate::similarity::db::with_db(|db| {
                db.record_stream_download(&plat, &track_id, &path_str);
                Ok(())
            });
            json!({
                "action": "streamDownload",
                "platform": platform,
                "trackId": track_id,
                "path": path_str,
                "dir": path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            })
        }
        Err(e) => {
            let mut err = error(platform, "download", e);
            err["trackId"] = json!(track_id);
            err
        }
    }
}

/// The tracks downloaded before (`platform:id`): `streamDownloadedKeys {keys}`
pub fn downloaded_keys() -> Value {
    let keys = crate::similarity::db::with_db(|db| Ok(db.list_stream_downloaded_keys())).unwrap_or_default();
    json!({ "action": "streamDownloadedKeys", "keys": keys })
}

/// `ytdlpVersion {version}` (null when not installed)
pub fn ytdlp_version() -> Value {
    let version = waxlab_stream::ytdlp::ytdlp_version().ok().flatten();
    json!({ "action": "ytdlpVersion", "version": version })
}

/// Update yt-dlp now: `ytdlpUpdateResult {ok, version | error}`
pub fn ytdlp_update() -> Value {
    match waxlab_stream::ytdlp::update_now() {
        Ok(version) => json!({ "action": "ytdlpUpdateResult", "ok": true, "version": version }),
        Err(e) => json!({ "action": "ytdlpUpdateResult", "ok": false, "error": e.to_string() }),
    }
}
