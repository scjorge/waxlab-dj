// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
//! Browse Spotify, TIDAL, YouTube and SoundCloud with their official APIs and find tracks across platforms (ISRC / name)

#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;

use anyhow::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use waxlab_shared::Settings;
use waxlab_tagger::MatchingUtils;

pub mod bandcamp;
pub mod config;
pub mod download;
pub mod oauth;
pub mod soundcloud;
pub mod spotify;
pub mod tidal;
pub mod youtube;
pub mod ytdlp;

use oauth::OAuthConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum Platform {
    Spotify,
    Tidal,
    Youtube,
    Soundcloud,
    Bandcamp,
}

impl Platform {
    pub const ALL: [Platform; 5] = [
        Platform::Spotify,
        Platform::Tidal,
        Platform::Soundcloud,
        Platform::Bandcamp,
        Platform::Youtube,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            Platform::Spotify => "spotify",
            Platform::Tidal => "tidal",
            Platform::Youtube => "youtube",
            Platform::Soundcloud => "soundcloud",
            Platform::Bandcamp => "bandcamp",
        }
    }

    /// Display name
    pub fn name(&self) -> &'static str {
        match self {
            Platform::Spotify => "Spotify",
            Platform::Tidal => "TIDAL",
            Platform::Youtube => "YouTube",
            Platform::Soundcloud => "SoundCloud",
            Platform::Bandcamp => "Bandcamp",
        }
    }

    pub fn from_id(id: &str) -> Option<Platform> {
        Platform::ALL.into_iter().find(|p| p.id() == id)
    }

    fn oauth(&self) -> Option<&'static OAuthConfig> {
        match self {
            Platform::Spotify => Some(&spotify::OAUTH),
            Platform::Tidal | Platform::Soundcloud | Platform::Bandcamp => None,
            Platform::Youtube => Some(&youtube::OAUTH),
        }
    }
}

/// Unix timestamp in seconds
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: u64,
}

/// Credentials and token of a platform
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PlatformAuth {
    pub client_id: String,
    pub client_secret: String,
    /// YouTube API key (search without login)
    pub api_key: String,
    pub token: Option<Token>,
    pub user: Option<String>,
    /// TIDAL user ID and country code from Device Auth token response
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub country_code: Option<String>,
    /// Why the platform got disconnected (expired / revoked session)
    pub last_error: Option<String>,
}

/// Login running in background
#[derive(Debug, Clone)]
struct LoginState {
    pending: bool,
    error: Option<String>,
    user_code: Option<String>,
    cancel: Arc<AtomicBool>,
}

lazy_static::lazy_static! {
    /// Serializes access to the store file
    static ref STORE_LOCK: Mutex<()> = Mutex::new(());
    static ref LOGINS: Mutex<HashMap<Platform, LoginState>> = Mutex::new(HashMap::new());
}

/// Readable reqwest error
pub fn network_error(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        return "the request timed out".to_string();
    }
    if e.is_connect() {
        return "no connection, check your internet".to_string();
    }
    e.to_string()
}

/// Credentials of all platforms, saved in `stream.json` in the settings folder
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub platforms: HashMap<Platform, PlatformAuth>,
}

impl Store {
    fn path() -> Result<std::path::PathBuf, Error> {
        Settings::migrate_legacy_config_file("stream.json")
    }

    pub fn load() -> Store {
        let _lock = STORE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        Self::path()
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|d| serde_json::from_str(&d).ok())
            .unwrap_or_default()
    }

    pub fn get(platform: Platform) -> PlatformAuth {
        Self::load().platforms.get(&platform).cloned().unwrap_or_default()
    }

    /// Modify platform auth and save
    pub fn update(platform: Platform, f: impl FnOnce(&mut PlatformAuth)) -> Result<(), Error> {
        let mut store = Self::load();
        f(store.platforms.entry(platform).or_default());
        let _lock = STORE_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        waxlab_shared::write_json_atomic(&Self::path()?, &store)?;
        Ok(())
    }
}

/// Authorized HTTP access to a platform API, refreshes token when needed
pub struct Session {
    pub platform: Platform,
    client: reqwest::blocking::Client,
    /// Use API key instead of token (YouTube without login)
    api_key: Option<String>,
    /// No token or API key (YouTube public search)
    pub anonymous: bool,
}

impl Session {
    pub fn new(platform: Platform) -> Result<Session, Error> {
        let auth = Store::get(platform);
        let mut anonymous = false;
        let api_key = match (&auth.token, auth.api_key.trim().is_empty()) {
            (None, false) => Some(auth.api_key.trim().to_string()),
            (None, true) if matches!(platform, Platform::Youtube | Platform::Soundcloud | Platform::Bandcamp) => {
                anonymous = true;
                None
            }
            (None, true) => return Err(anyhow!("{} is not connected", platform.name())),
            _ => None,
        };
        Ok(Session {
            platform,
            client: reqwest::blocking::Client::builder()
                .user_agent("OneTagger/1.7")
                .timeout(Duration::from_secs(30))
                .build()?,
            api_key,
            anonymous,
        })
    }

    /// Logged in with user account (not only API key)
    pub fn has_user(&self) -> bool {
        self.api_key.is_none() && !self.anonymous
    }

    /// Valid access token
    fn token(&self, force_refresh: bool) -> Result<String, Error> {
        let auth = Store::get(self.platform);
        let token = auth
            .token
            .clone()
            .ok_or(anyhow!("{} is not connected", self.platform.name()))?;
        if !force_refresh && token.expires_at > now() + 60 {
            return Ok(token.access_token);
        }
        let Some(refresh) = token.refresh_token.clone() else {
            return Err(self.disconnect("The session expired, connect again"));
        };
        let new = match self.platform {
            Platform::Tidal => tidal::refresh(&auth, &refresh),
            _ => oauth::refresh(
                self.platform.oauth().ok_or(anyhow!("Missing OAuth config"))?,
                &auth,
                &refresh,
            ),
        };
        let new = match new {
            Ok(t) => t,
            // Network problem, keep the session
            Err(e) if e.to_string().starts_with("Can't reach") => return Err(e),
            Err(e) => return Err(self.disconnect(&format!("The session expired or was revoked, connect again ({e})"))),
        };
        let access = new.access_token.clone();
        Store::update(self.platform, |a| a.token = Some(new))?;
        Ok(access)
    }

    /// Forget the token and remember why, UI shows the connect screen
    fn disconnect(&self, reason: &str) -> Error {
        warn!("Disconnecting {}: {reason}", self.platform.id());
        Store::update(self.platform, |a| {
            a.token = None;
            a.last_error = Some(reason.to_string());
        })
        .ok();
        anyhow!("{reason}")
    }

    /// Readable message for HTTP error status
    fn status_message(&self, status: u16, body: &str) -> String {
        let detail = Self::error_message(body);
        let name = self.platform.name();
        match (self.platform, status) {
            (Platform::Youtube, 403) if body.contains("quotaExceeded") || body.contains("dailyLimitExceeded") =>
                "YouTube daily quota is used up (10 000 units, a search costs 100). It resets at midnight Pacific time.".to_string(),
            (Platform::Youtube, 403) if body.contains("accessNotConfigured") || body.contains("SERVICE_DISABLED") =>
                "YouTube Data API v3 is not enabled in your Google Cloud project.".to_string(),
            (Platform::Spotify, 403) =>
                format!("Spotify denied access (403): in Development Mode your account must be added in Dashboard → User Management and the app owner needs Premium. {detail}"),
            (_, 403) => format!("{name} denied access (403): {detail}"),
            (_, 404) => format!("{name}: not found (404) {detail}"),
            (_, 500..=599) => format!("{name} service error ({status}), try again later"),
            _ => format!("{name} error {status}: {detail}"),
        }
    }

    /// GET JSON, `url` can be absolute or relative to `base`
    pub fn get(&self, base: &str, url: &str, query: &[(&str, String)], accept: Option<&str>) -> Result<Value, Error> {
        self.request(reqwest::Method::GET, base, url, query, accept, None)
    }

    /// Request returning JSON (`Null` for empty body)
    pub fn request(
        &self,
        method: reqwest::Method,
        base: &str,
        url: &str,
        query: &[(&str, String)],
        accept: Option<&str>,
        body: Option<&Value>,
    ) -> Result<Value, Error> {
        let url = if url.starts_with("http") {
            url.to_string()
        } else {
            format!("{base}{url}")
        };
        for attempt in 0..3 {
            let mut request = self.client.request(method.clone(), &url).query(query);
            if let Some(accept) = accept {
                request = request.header("Accept", accept);
            }
            request = match body {
                Some(body) => request.json(body),
                // Spotify player commands require Content-Length
                None if method != reqwest::Method::GET => request.header("Content-Length", "0"),
                None => request,
            };
            request = match &self.api_key {
                Some(key) => request.query(&[("key", key)]),
                // SoundCloud uses its own scheme name
                None if self.platform == Platform::Soundcloud => {
                    request.header("Authorization", format!("OAuth {}", self.token(attempt > 0)?))
                }
                None => request.bearer_auth(self.token(attempt > 0)?),
            };
            let response = request
                .send()
                .map_err(|e| anyhow!("Can't reach {}: {}", self.platform.id(), network_error(&e)))?;
            let status = response.status().as_u16();
            match status {
                200..=299 => {
                    let text = response
                        .text()
                        .map_err(|e| anyhow!("Invalid response from {}: {e}", self.platform.id()))?;
                    // Commands may answer with an empty or non-JSON body (Spotify player)
                    if text.trim().is_empty()
                        || (method != reqwest::Method::GET && serde_json::from_str::<Value>(&text).is_err())
                    {
                        return Ok(Value::Null);
                    }
                    return Ok(serde_json::from_str(&text)
                        .map_err(|e| anyhow!("Invalid response from {}: {e}", self.platform.id()))?);
                }
                401 if self.api_key.is_none() => {
                    let body = response.text().unwrap_or_default();
                    // Token is valid but was granted without a scope added later
                    if body.contains("Permissions missing") || body.contains("insufficient_scope") {
                        return Err(anyhow!(
                            "{} needs a new permission for this, connect again to allow it",
                            self.platform.name()
                        ));
                    }
                    // Expired token, refresh and retry
                    if attempt == 0 {
                        continue;
                    }
                    // Still unauthorized with fresh token
                    return Err(self.disconnect(&format!(
                        "Access was revoked or the login is no longer valid, connect again ({})",
                        Self::error_message(&body)
                    )));
                }
                429 => {
                    let delay = response
                        .headers()
                        .get("Retry-After")
                        .and_then(|v| v.to_str().ok()?.parse().ok())
                        .unwrap_or(2u64);
                    if delay > 30 {
                        return Err(anyhow!("{} rate limit, try again in {delay}s", self.platform.id()));
                    }
                    warn!("{} rate limit, waiting {delay}s", self.platform.id());
                    std::thread::sleep(Duration::from_secs(delay));
                }
                _ => {
                    let body = response.text().unwrap_or_default();
                    warn!(
                        "{} {method} {url} -> {status}: {}",
                        self.platform.id(),
                        body.chars().take(500).collect::<String>()
                    );
                    return Err(anyhow!("{}", self.status_message(status, &body)));
                }
            }
        }
        Err(anyhow!("{} API request failed", self.platform.id()))
    }

    /// Extract readable message from API error body
    pub fn error_message(body: &str) -> String {
        let json: Value = serde_json::from_str(body).unwrap_or(Value::Null);
        json["error"]["message"]
            .as_str()
            .or(json["error_description"].as_str())
            .or(json["errors"][0]["detail"].as_str())
            .or(json["error"].as_str())
            .map(String::from)
            .unwrap_or_else(|| body.chars().take(200).collect())
    }
}

/// Track from any platform
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct StreamTrack {
    pub platform: Platform,
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    /// To open the album the track is on
    #[serde(default)]
    pub album_id: Option<String>,
    /// ms
    pub duration: Option<u64>,
    pub isrc: Option<String>,
    pub url: String,
    pub art: Option<String>,
    pub explicit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum CollectionKind {
    Liked,
    Playlist,
    Album,
    Artist,
}

/// Playlist, album, artist or liked tracks
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct StreamCollection {
    pub platform: Platform,
    pub kind: CollectionKind,
    pub id: String,
    pub name: String,
    pub subtitle: Option<String>,
    pub art: Option<String>,
    pub count: Option<u64>,
    pub url: Option<String>,
    /// Tracks can't be read (eg. Spotify playlists of other users)
    #[serde(default)]
    pub locked: bool,
}

/// Page of tracks, `next` is an opaque cursor
#[derive(Debug, Clone, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackPage {
    pub tracks: Vec<StreamTrack>,
    pub next: Option<String>,
    pub total: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub tracks: Vec<StreamTrack>,
    pub albums: Vec<StreamCollection>,
    pub artists: Vec<StreamCollection>,
    pub playlists: Vec<StreamCollection>,
    /// Cursor for more tracks (`search_more`)
    #[serde(default)]
    pub next: Option<String>,
}

/// Platform API
pub trait Provider {
    /// Display name of the logged in user
    fn user(&self) -> Result<String, Error>;
    /// Liked tracks + user's playlists
    fn library(&self) -> Result<Vec<StreamCollection>, Error>;
    /// Tracks of liked / playlist / album
    fn tracks(&self, kind: CollectionKind, id: &str, cursor: Option<&str>) -> Result<TrackPage, Error>;
    /// Albums of an artist
    fn artist_albums(&self, id: &str) -> Result<Vec<StreamCollection>, Error>;
    fn search(&self, query: &str) -> Result<SearchResults, Error>;
    /// More search tracks, cursor from `SearchResults.next`
    fn search_more(&self, _query: &str, _cursor: Option<&str>) -> Result<SearchResults, Error> {
        Ok(SearchResults::default())
    }
    fn search_tracks(&self, query: &str) -> Result<Vec<StreamTrack>, Error>;
    /// Tracks with ISRC (empty if not supported)
    fn by_isrc(&self, isrc: &str) -> Result<Vec<StreamTrack>, Error>;
    /// Full track info (eg. ISRC missing in album track lists)
    fn track(&self, _id: &str) -> Result<Option<StreamTrack>, Error> {
        Ok(None)
    }
    /// Album / playlist / artist info for a pasted link
    fn collection(&self, _kind: CollectionKind, _id: &str) -> Result<StreamCollection, Error> {
        Err(anyhow!("This link type is not supported on {}", self.platform().name()))
    }
    fn platform(&self) -> Platform;
}

pub fn provider(platform: Platform) -> Result<Box<dyn Provider>, Error> {
    let session = Session::new(platform)?;
    Ok(match platform {
        Platform::Spotify => Box::new(spotify::Spotify { session }),
        Platform::Tidal => Box::new(tidal::Tidal { session }),
        Platform::Youtube => Box::new(youtube::YouTube { session }),
        Platform::Soundcloud => Box::new(soundcloud::SoundCloud { session }),
        Platform::Bandcamp => Box::new(bandcamp::Bandcamp { session }),
    })
}

/// Connection status for UI
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PlatformStatus {
    pub platform: Platform,
    pub client_id: String,
    pub has_secret: bool,
    pub has_api_key: bool,
    pub connected: bool,
    pub user: Option<String>,
    pub redirect_uri: String,
    pub login_pending: bool,
    pub user_code: Option<String>,
    /// Error of the last login attempt
    pub login_error: Option<String>,
    /// Why the platform got disconnected
    pub last_error: Option<String>,
}

pub fn status() -> Vec<PlatformStatus> {
    let store = Store::load();
    let logins = LOGINS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    Platform::ALL
        .into_iter()
        .map(|platform| {
            let auth = store.platforms.get(&platform).cloned().unwrap_or_default();
            let login = logins.get(&platform);
            let (client_id, has_secret) = if platform == Platform::Tidal {
                let (id, secret) = tidal::effective_credentials(&auth);
                (id, !secret.is_empty())
            } else {
                (auth.client_id, !auth.client_secret.is_empty())
            };
            PlatformStatus {
                login_pending: login.map(|l| l.pending).unwrap_or(false),
                user_code: login.filter(|l| l.pending).and_then(|l| l.user_code.clone()),
                login_error: login.and_then(|l| l.error.clone()),
                last_error: auth.last_error,
                platform,
                client_id,
                has_secret,
                has_api_key: !auth.api_key.is_empty(),
                connected: auth.token.is_some(),
                user: auth.user,
                redirect_uri: oauth::redirect_uri(platform),
            }
        })
        .collect()
}

/// Save credentials, empty secret / key keeps the existing one. YouTube API key is validated first.
pub fn configure(
    platform: Platform,
    client_id: &str,
    client_secret: Option<&str>,
    api_key: Option<&str>,
) -> Result<(), Error> {
    if let Some(key) = api_key.map(|k| k.trim()).filter(|k| !k.is_empty()) {
        youtube::validate_api_key(key)?;
    }
    Store::update(platform, |auth| {
        let trimmed_id = client_id.trim();
        let effective_id = if platform == Platform::Tidal {
            tidal::effective_credentials(auth).0
        } else {
            auth.client_id.clone()
        };
        if effective_id != trimmed_id {
            auth.token = None;
            auth.user = None;
            auth.user_id = None;
            auth.country_code = None;
        }
        if platform == Platform::Tidal && (trimmed_id.is_empty() || trimmed_id == config::TIDAL_CLIENT_ID) {
            auth.client_id.clear();
        } else {
            auth.client_id = trimmed_id.to_string();
        }
        if let Some(secret) = client_secret.map(|s| s.trim()).filter(|s| !s.is_empty()) {
            if platform == Platform::Tidal && secret == config::TIDAL_CLIENT_SECRET {
                auth.client_secret.clear();
            } else {
                auth.client_secret = secret.to_string();
            }
        }
        if let Some(key) = api_key {
            auth.api_key = key.trim().to_string();
        }
    })
}

/// Result of starting a login flow
#[derive(Debug, Clone)]
pub struct LoginStart {
    pub url: String,
    pub user_code: Option<String>,
}

/// Start login: returns URL to open in browser, waits for completion in background (see `status`)
pub fn login_start(platform: Platform) -> Result<LoginStart, Error> {
    login_cancel(platform);
    let auth = Store::get(platform);
    let cancel = Arc::new(AtomicBool::new(false));

    if platform == Platform::Tidal {
        let pending = tidal::start_device_auth(&auth)?;
        let url = pending.verification_uri.clone();
        let user_code = Some(pending.user_code.clone()).filter(|c| !c.is_empty());
        LOGINS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(
            platform,
            LoginState {
                pending: true,
                error: None,
                user_code: user_code.clone(),
                cancel: cancel.clone(),
            },
        );

        std::thread::spawn(move || {
            let result = tidal_login_finish(&auth, &pending, cancel.clone());
            if cancel.load(Ordering::SeqCst) {
                return;
            }
            let error = result.err().map(|e| {
                warn!("tidal login failed: {e}");
                e.to_string()
            });
            LOGINS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(
                platform,
                LoginState {
                    pending: false,
                    error,
                    user_code: None,
                    cancel,
                },
            );
        });
        return Ok(LoginStart { url, user_code });
    }

    let oauth_cfg = platform
        .oauth()
        .ok_or(anyhow!("{} doesn't use OAuth PKCE", platform.name()))?;
    let pending = oauth::start(platform, oauth_cfg, &auth)?;
    let url = pending.url.clone();
    LOGINS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(
        platform,
        LoginState {
            pending: true,
            error: None,
            user_code: None,
            cancel: cancel.clone(),
        },
    );

    std::thread::spawn(move || {
        let result = login_finish(platform, &auth, pending, cancel.clone());
        // A newer login replaced this one
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        let error = result.err().map(|e| {
            warn!("{} login failed: {e}", platform.id());
            e.to_string()
        });
        LOGINS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(
            platform,
            LoginState {
                pending: false,
                error,
                user_code: None,
                cancel,
            },
        );
    });
    Ok(LoginStart { url, user_code: None })
}

fn tidal_login_finish(
    auth: &PlatformAuth,
    pending: &tidal::PendingDeviceAuth,
    cancel: Arc<AtomicBool>,
) -> Result<(), Error> {
    let res = tidal::poll_device_token(auth, pending, cancel)?;
    Store::update(Platform::Tidal, |a| {
        a.token = Some(res.token);
        a.user_id = res.user_id;
        a.country_code = res.country_code;
        a.user = res.user.clone();
        a.last_error = None;
    })?;
    if res.user.is_none() {
        match provider(Platform::Tidal).and_then(|p| p.user()) {
            Ok(user) => Store::update(Platform::Tidal, |a| a.user = Some(user))?,
            Err(e) => warn!("Failed getting tidal user: {e}"),
        }
    }
    info!("tidal connected");
    Ok(())
}

fn login_finish(
    platform: Platform,
    auth: &PlatformAuth,
    pending: oauth::PendingLogin,
    cancel: Arc<AtomicBool>,
) -> Result<(), Error> {
    let oauth_cfg = platform
        .oauth()
        .ok_or(anyhow!("{} doesn't use OAuth PKCE", platform.name()))?;
    let token = oauth::finish(platform, oauth_cfg, auth, pending, Duration::from_secs(300), cancel)?;
    Store::update(platform, |a| {
        a.token = Some(token);
        a.last_error = None;
    })?;
    // Name is optional, login is valid without it
    match provider(platform).and_then(|p| p.user()) {
        Ok(user) => Store::update(platform, |a| a.user = Some(user))?,
        Err(e) => warn!("Failed getting {} user: {e}", platform.id()),
    }
    info!("{} connected", platform.id());
    Ok(())
}

/// Stop waiting for the browser
pub fn login_cancel(platform: Platform) {
    if let Some(login) = LOGINS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(&platform)
    {
        login.cancel.store(true, Ordering::SeqCst);
    }
}

/// Connected after an error (token was removed) = needs login. YouTube, SoundCloud and Bandcamp work without login.
pub fn is_connected(platform: Platform) -> bool {
    matches!(platform, Platform::Youtube | Platform::Soundcloud | Platform::Bandcamp)
        || Store::get(platform).token.is_some()
}

pub fn logout(platform: Platform) -> Result<(), Error> {
    login_cancel(platform);
    Store::update(platform, |a| {
        a.token = None;
        a.user = None;
        a.user_id = None;
        a.country_code = None;
        a.last_error = None;
    })
}

/// Why a track matched
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "StreamMatchReason")]
pub enum MatchReason {
    Isrc,
    Name,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "StreamTrackMatch")]
pub struct TrackMatch {
    pub track: StreamTrack,
    pub reason: MatchReason,
    /// 0.0 - 1.0
    pub score: f64,
}

/// Minimal score for name matches
const MIN_SCORE: f64 = 0.65;

/// Find track on another platform, by ISRC first, then by title / artist / duration
pub fn find_matches(source: &StreamTrack, target: &dyn Provider) -> Result<Vec<TrackMatch>, Error> {
    // Spotify sometimes returns lowercase ISRC
    if let Some(isrc) = source
        .isrc
        .as_deref()
        .map(|i| i.trim().to_uppercase())
        .filter(|i| !i.is_empty())
    {
        match target.by_isrc(&isrc) {
            Ok(tracks) if !tracks.is_empty() => {
                // Same recording is often on many compilations, prefer the same album and duration
                let mut matches: Vec<(f64, TrackMatch)> = tracks
                    .into_iter()
                    .map(|track| {
                        let album = match (&source.album, &track.album) {
                            (Some(a), Some(b)) => strsim::normalized_levenshtein(&a.to_lowercase(), &b.to_lowercase()),
                            _ => 0.0,
                        };
                        (
                            album + score(source, &track),
                            TrackMatch {
                                track,
                                reason: MatchReason::Isrc,
                                score: 1.0,
                            },
                        )
                    })
                    .collect();
                matches.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
                return Ok(matches.into_iter().map(|m| m.1).collect());
            }
            Ok(_) => {}
            Err(e) => warn!(
                "ISRC lookup failed on {}, falling back to name search: {e}",
                target.platform().id()
            ),
        }
    }
    let artist = source.artists.first().map(|a| a.as_str()).unwrap_or_default();
    let query = format!("{} {}", artist, MatchingUtils::clean_title(&source.title));
    let mut matches: Vec<TrackMatch> = target
        .search_tracks(query.trim())?
        .into_iter()
        .map(|track| TrackMatch {
            score: score(source, &track),
            track,
            reason: MatchReason::Name,
        })
        .filter(|m| m.score >= MIN_SCORE)
        .collect();
    matches.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    matches.truncate(5);
    Ok(matches)
}

/// Words marking video specific parts of a title, eg. "(Official Video)"
const VIDEO_WORDS: [&str; 10] = [
    "official",
    "video",
    "audio",
    "lyric",
    "visualizer",
    "visualiser",
    "hd",
    "4k",
    "hq",
    "clip",
];

/// Normalize title for comparison, drops video specific brackets
fn clean_title(title: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    let mut group = String::new();
    for c in title.chars() {
        match c {
            '(' | '[' => {
                depth += 1;
                group.push(c);
            }
            ')' | ']' if depth > 0 => {
                depth -= 1;
                group.push(c);
                if depth == 0 {
                    let lower = group.to_lowercase();
                    if !VIDEO_WORDS
                        .iter()
                        .any(|w| lower.split(|c: char| !c.is_alphanumeric()).any(|x| x == *w))
                    {
                        out.push_str(&group);
                    }
                    group.clear();
                }
            }
            _ if depth > 0 => group.push(c),
            _ => out.push(c),
        }
    }
    MatchingUtils::clean_title_matching(&out)
}

/// Similarity of two tracks: title 60%, artists 30%, duration 10%
pub fn score(a: &StreamTrack, b: &StreamTrack) -> f64 {
    let ta = clean_title(&a.title);
    // "Artist - Title" left in title
    let title = [
        b.title.as_str(),
        b.title.split_once(" - ").map(|t| t.1).unwrap_or(&b.title),
    ]
    .iter()
    .map(|t| strsim::normalized_levenshtein(&ta, &clean_title(t)))
    .fold(0.0, f64::max);
    // YouTube often has "Artist - Title" in title and channel as artist
    let all_a = a.artists.join(" ").to_lowercase();
    let all_b = format!("{} {}", b.artists.join(" "), b.title).to_lowercase();
    let artists = match a.artists.is_empty() || b.artists.is_empty() {
        true => 0.5,
        false => {
            let found = a
                .artists
                .iter()
                .filter(|x| {
                    all_b.contains(&MatchingUtils::remove_special(&x.to_lowercase()).trim().to_string())
                        || all_b.contains(&x.to_lowercase())
                })
                .count();
            let reverse = b.artists.iter().filter(|x| all_a.contains(&x.to_lowercase())).count();
            (found as f64 / a.artists.len() as f64).max(reverse as f64 / b.artists.len() as f64)
        }
    };
    let duration = match (a.duration, b.duration) {
        (Some(x), Some(y)) => {
            let diff = (x as i64 - y as i64).unsigned_abs() as f64 / 1000.0;
            if diff <= 3.0 {
                1.0
            } else if diff <= 15.0 {
                1.0 - (diff - 3.0) / 12.0
            } else {
                0.0
            }
        }
        _ => 0.5,
    };
    title * 0.6 + artists * 0.3 + duration * 0.1
}

/// Fill missing ISRC (eg. album tracks on Spotify) before matching
pub fn complete_track(track: &StreamTrack) -> StreamTrack {
    // YouTube, SoundCloud and Bandcamp have no ISRC lookup
    if track.isrc.is_some()
        || matches!(
            track.platform,
            Platform::Youtube | Platform::Soundcloud | Platform::Bandcamp
        )
    {
        return track.clone();
    }
    provider(track.platform)
        .ok()
        .and_then(|p| p.track(&track.id).ok().flatten())
        .unwrap_or_else(|| track.clone())
}

/// Item a link points to
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    Track,
    Collection(CollectionKind),
}

/// Spotify / TIDAL / YouTube link or Spotify URI to (platform, kind, id)
pub fn parse_link(input: &str) -> Option<(Platform, LinkKind, String)> {
    let input = input.trim();
    // spotify:track:id
    if let Some(rest) = input.strip_prefix("spotify:") {
        let (kind, id) = rest.split_once(':')?;
        return Some((Platform::Spotify, link_kind(kind)?, id.to_string()));
    }
    let with_scheme = match input.contains("://") {
        true => input.to_string(),
        false => format!("https://{input}"),
    };
    let url = reqwest::Url::parse(&with_scheme).ok()?;
    let host = url
        .host_str()?
        .trim_start_matches("www.")
        .trim_start_matches("m.")
        .to_lowercase();
    let segments: Vec<&str> = url
        .path_segments()
        .map(|s| s.filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    let query = |key: &str| {
        url.query_pairs()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.to_string())
            .filter(|v| !v.is_empty())
    };

    match host.as_str() {
        "open.spotify.com" | "play.spotify.com" => {
            // /intl-pt/track/id, /embed/album/id
            segments
                .windows(2)
                .find_map(|w| Some((Platform::Spotify, link_kind(w[0])?, w[1].to_string())))
        }
        "tidal.com" | "listen.tidal.com" | "embed.tidal.com" => {
            // /browse/album/1/track/2 is the track
            segments
                .windows(2)
                .filter_map(|w| Some((Platform::Tidal, link_kind(w[0])?, w[1].to_string())))
                .last()
        }
        "youtu.be" => Some((Platform::Youtube, LinkKind::Track, segments.first()?.to_string())),
        // Resolved by the API from the URL, short links can be tracks or sets (tried as track first)
        "soundcloud.com" | "on.soundcloud.com" => {
            let kind = match host.as_str() {
                "on.soundcloud.com" => LinkKind::Track,
                _ => soundcloud::link_kind(&segments)?,
            };
            // User pages (/user/tracks) resolve as the user
            let path = match kind {
                LinkKind::Collection(CollectionKind::Artist) => segments[..1].join("/"),
                _ => segments.join("/"),
            };
            Some((Platform::Soundcloud, kind, format!("https://{host}/{path}")))
        }
        "youtube.com" | "music.youtube.com" | "youtube-nocookie.com" => {
            if let Some(id) = query("v") {
                return Some((Platform::Youtube, LinkKind::Track, id));
            }
            match segments.as_slice() {
                ["shorts" | "embed" | "live" | "v", id, ..] => {
                    Some((Platform::Youtube, LinkKind::Track, id.to_string()))
                }
                ["playlist", ..] => Some((
                    Platform::Youtube,
                    LinkKind::Collection(CollectionKind::Playlist),
                    query("list")?,
                )),
                _ => None,
            }
        }
        h if h == "bandcamp.com" || h.ends_with(".bandcamp.com") => {
            let show = query("show");
            let kind = bandcamp::link_kind(&host, &segments, show.is_some())?;
            let clean = if let Some(show) = show {
                format!("https://{host}/{}?show={}", segments.join("/"), show)
            } else if segments.is_empty() {
                format!("https://{host}")
            } else {
                format!("https://{host}/{}", segments.join("/"))
            };
            Some((Platform::Bandcamp, kind, clean))
        }
        _ => None,
    }
}

fn link_kind(segment: &str) -> Option<LinkKind> {
    Some(match segment.trim_end_matches('s') {
        "track" | "video" => LinkKind::Track,
        "album" => LinkKind::Collection(CollectionKind::Album),
        "playlist" => LinkKind::Collection(CollectionKind::Playlist),
        "artist" => LinkKind::Collection(CollectionKind::Artist),
        _ => return None,
    })
}

/// Parse ISO 8601 duration (PT1H2M3.5S) into ms
pub fn parse_iso_duration(input: &str) -> Option<u64> {
    let time = input
        .strip_prefix("PT")
        .or_else(|| input.split_once('T').map(|t| t.1))?;
    let mut ms = 0f64;
    let mut number = String::new();
    for c in time.chars() {
        match c {
            '0'..='9' | '.' => number.push(c),
            'H' => {
                ms += number.parse::<f64>().ok()? * 3_600_000.0;
                number.clear();
            }
            'M' => {
                ms += number.parse::<f64>().ok()? * 60_000.0;
                number.clear();
            }
            'S' => {
                ms += number.parse::<f64>().ok()? * 1000.0;
                number.clear();
            }
            _ => return None,
        }
    }
    Some(ms.round() as u64)
}

/// JSON value as owned string
fn s(v: &Value) -> Option<String> {
    v.as_str().filter(|s| !s.is_empty()).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(title: &str, artists: &[&str], duration: u64) -> StreamTrack {
        StreamTrack {
            platform: Platform::Spotify,
            id: String::new(),
            title: title.to_string(),
            artists: artists.iter().map(|a| a.to_string()).collect(),
            album: None,
            album_id: None,
            duration: Some(duration),
            isrc: None,
            url: String::new(),
            art: None,
            explicit: false,
        }
    }

    #[test]
    fn links() {
        let p = |i: &str| parse_link(i).map(|(p, k, id)| (p, k, id));
        let album = LinkKind::Collection(CollectionKind::Album);
        let playlist = LinkKind::Collection(CollectionKind::Playlist);
        assert_eq!(
            p("https://open.spotify.com/intl-pt/track/4uLU6hMCjMI75M1A2tKUQC?si=abc"),
            Some((Platform::Spotify, LinkKind::Track, "4uLU6hMCjMI75M1A2tKUQC".into()))
        );
        assert_eq!(
            p("spotify:album:2noRn2Aes5aoNVsU6iWThc"),
            Some((Platform::Spotify, album, "2noRn2Aes5aoNVsU6iWThc".into()))
        );
        assert_eq!(
            p("open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M"),
            Some((Platform::Spotify, playlist, "37i9dQZF1DXcBWIGoYBM5M".into()))
        );
        assert_eq!(
            p("https://tidal.com/browse/album/77646150/track/77646168"),
            Some((Platform::Tidal, LinkKind::Track, "77646168".into()))
        );
        assert_eq!(
            p("https://listen.tidal.com/album/77646150"),
            Some((Platform::Tidal, album, "77646150".into()))
        );
        assert_eq!(
            p("https://tidal.com/playlist/0d5165ab-1a5b-4b3e-9a8b-3f0b8f4b5c6d?u"),
            Some((Platform::Tidal, playlist, "0d5165ab-1a5b-4b3e-9a8b-3f0b8f4b5c6d".into()))
        );
        assert_eq!(
            p("https://www.youtube.com/watch?v=FGBhQbmPwH8&list=RD"),
            Some((Platform::Youtube, LinkKind::Track, "FGBhQbmPwH8".into()))
        );
        assert_eq!(
            p("https://youtu.be/FGBhQbmPwH8?t=10"),
            Some((Platform::Youtube, LinkKind::Track, "FGBhQbmPwH8".into()))
        );
        assert_eq!(
            p("https://music.youtube.com/watch?v=FGBhQbmPwH8"),
            Some((Platform::Youtube, LinkKind::Track, "FGBhQbmPwH8".into()))
        );
        assert_eq!(
            p("https://www.youtube.com/playlist?list=PLx"),
            Some((Platform::Youtube, playlist, "PLx".into()))
        );
        assert_eq!(
            p("https://soundcloud.com/daftpunkofficial/one-more-time?si=x"),
            Some((
                Platform::Soundcloud,
                LinkKind::Track,
                "https://soundcloud.com/daftpunkofficial/one-more-time".into()
            ))
        );
        assert_eq!(
            p("https://m.soundcloud.com/daftpunkofficial/sets/discovery"),
            Some((
                Platform::Soundcloud,
                playlist,
                "https://soundcloud.com/daftpunkofficial/sets/discovery".into()
            ))
        );
        assert_eq!(
            p("soundcloud.com/daftpunkofficial"),
            Some((
                Platform::Soundcloud,
                LinkKind::Collection(CollectionKind::Artist),
                "https://soundcloud.com/daftpunkofficial".into()
            ))
        );
        assert_eq!(
            p("https://soundcloud.com/daftpunkofficial/tracks"),
            Some((
                Platform::Soundcloud,
                LinkKind::Collection(CollectionKind::Artist),
                "https://soundcloud.com/daftpunkofficial".into()
            ))
        );
        assert_eq!(p("https://soundcloud.com/discover"), None);
        assert_eq!(
            p("https://artist.bandcamp.com/track/my-track"),
            Some((
                Platform::Bandcamp,
                LinkKind::Track,
                "https://artist.bandcamp.com/track/my-track".into()
            ))
        );
        assert_eq!(
            p("https://artist.bandcamp.com/album/my-album"),
            Some((
                Platform::Bandcamp,
                album,
                "https://artist.bandcamp.com/album/my-album".into()
            ))
        );
        assert_eq!(
            p("https://bandcamp.com/radio?show=224"),
            Some((
                Platform::Bandcamp,
                LinkKind::Track,
                "https://bandcamp.com/radio?show=224".into()
            ))
        );
        assert_eq!(p("daft punk one more time"), None);
        assert_eq!(p("https://example.com/track/1"), None);
    }

    #[test]
    fn iso_duration() {
        assert_eq!(parse_iso_duration("PT3M20S"), Some(200_000));
        assert_eq!(parse_iso_duration("PT1H2M3.5S"), Some(3_723_500));
        assert_eq!(parse_iso_duration("P0DT4M"), Some(240_000));
    }

    #[test]
    fn scoring() {
        let a = track("Tadow", &["Masego", "FKJ"], 301_000);
        assert!(score(&a, &track("Tadow", &["Masego", "FKJ"], 302_000)) > 0.95);
        // YouTube style
        assert!(
            score(
                &a,
                &track("Masego & FKJ - Tadow (Official Video)", &["Masego"], 305_000)
            ) >= MIN_SCORE
        );
        assert!(
            score(
                &a,
                &track("Tadow (Official Music Video) [HD]", &["Masego & FKJ"], 305_000)
            ) > 0.9
        );
        // Remix / version brackets are kept
        assert!(score(&a, &track("Tadow (Kaytranada Remix)", &["Masego", "FKJ"], 301_000)) < 0.9);
        assert!(score(&a, &track("Lady Lady", &["Masego"], 200_000)) < MIN_SCORE);
    }
}
