//! SoundCloud public API v2 (credential-free, yt-dlp style dynamic `client_id` discovery).
//! Lists use `linked_partitioning` paging: the cursor is the `next_href` URL.

use anyhow::Error;
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use crate::config;
use crate::{s, CollectionKind, Platform, Provider, SearchResults, Session, StreamCollection, StreamTrack, TrackPage};

const API_V2: &str = config::SOUNDCLOUD_API_V2_BASE;
const ACCEPT: &str = "application/json; charset=utf-8";
const PAGE: &str = "50";
/// Artist "albums" view starts with all the user's tracks as a collection with this id prefix
const USER_TRACKS: &str = "user:";
/// Prefix for playlist id + secret_token encoded together (e.g. `12345|s-ABC`)
const SECRET_SEP: char = '|';

static CLIENT_ID_CACHE: Mutex<Option<String>> = Mutex::new(None);
static CLIENT_ID_DISCOVERY_LOCK: Mutex<()> = Mutex::new(());

lazy_static::lazy_static! {
    static ref SCRIPT_RE: Regex = waxlab_shared::literal_regex(r#"<script[^>]+src=["']([^"']+)["']"#);
    static ref CLIENT_ID_RE: Regex = waxlab_shared::literal_regex(r#"client_id\s*:\s*"([0-9a-zA-Z]{32})""#);
}

fn http_client() -> Result<reqwest::blocking::Client, Error> {
    reqwest::blocking::Client::builder()
        .user_agent(config::SOUNDCLOUD_USER_AGENT)
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(Into::into)
}

/// Extract `<script src="...">` URLs from SoundCloud HTML, normalized to absolute URLs
fn extract_script_urls(html: &str) -> Vec<String> {
    SCRIPT_RE
        .captures_iter(html)
        .filter_map(|c| c.get(1).map(|m| m.as_str().trim()))
        .filter_map(|src| {
            if src.starts_with("https://") || src.starts_with("http://") {
                Some(src.to_string())
            } else if src.starts_with("//") {
                Some(format!("https:{src}"))
            } else if src.starts_with('/') {
                Some(format!("{}{src}", config::SOUNDCLOUD_BASE_URL))
            } else {
                None
            }
        })
        .collect()
}

/// Extract a 32-char alphanumeric `client_id` from a JS asset body
fn extract_client_id_from_js(js: &str) -> Option<String> {
    CLIENT_ID_RE
        .captures(js)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

/// Discover a valid `client_id` from SoundCloud's public web frontend (reverse script order, like yt-dlp)
fn discover_client_id() -> Result<String, Error> {
    let client = http_client()?;
    let html = client
        .get(config::SOUNDCLOUD_BASE_URL)
        .send()
        .map_err(|e| anyhow!("Can't reach SoundCloud: {}", crate::network_error(&e)))?
        .text()
        .map_err(|e| anyhow!("Invalid response from SoundCloud: {e}"))?;

    let mut scripts = extract_script_urls(&html);
    scripts.reverse();

    for script_url in scripts {
        let Ok(resp) = client.get(&script_url).send() else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(body) = resp.text() else { continue };
        if let Some(id) = extract_client_id_from_js(&body) {
            debug!("Discovered SoundCloud client_id");
            return Ok(id);
        }
    }
    Err(anyhow!("Failed to discover SoundCloud client_id"))
}

/// Return cached `client_id` or discover a new one
pub fn get_client_id() -> Result<String, Error> {
    if let Some(id) = CLIENT_ID_CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
    {
        return Ok(id);
    }
    let _guard = CLIENT_ID_DISCOVERY_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(id) = CLIENT_ID_CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
    {
        return Ok(id);
    }
    let id = discover_client_id()?;
    *CLIENT_ID_CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(id.clone());
    Ok(id)
}

/// Invalidate cached `client_id` so the next request discovers a fresh one
pub fn invalidate_client_id() {
    *CLIENT_ID_CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// Extract `secret_token` from a shared SoundCloud URL (query param or trailing `s-...` segment)
pub fn extract_secret_token(input: &str) -> Option<String> {
    let url = reqwest::Url::parse(input).ok()?;
    if let Some((_, v)) = url
        .query_pairs()
        .find(|(k, _)| k == "secret_token" || k == "playlistSecretToken")
    {
        let v = v.trim();
        if !v.is_empty() {
            return Some(v.to_string());
        }
    }
    let segments: Vec<&str> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
    match segments.as_slice() {
        [_, "sets", _, token, ..] if token.starts_with("s-") => Some(token.to_string()),
        [_, seg, token, ..] if *seg != "sets" && !USER_PAGES.contains(seg) && token.starts_with("s-") => {
            Some(token.to_string())
        }
        _ => None,
    }
}

/// Encode playlist id + optional secret token for internal `Collection.id`
fn encode_playlist_id(id: &str, secret_token: Option<&str>) -> String {
    match secret_token.filter(|t| !t.is_empty()) {
        Some(tok) => format!("{id}{SECRET_SEP}{tok}"),
        None => id.to_string(),
    }
}

/// Split encoded playlist id back into `(id, Option<secret_token>)`
fn decode_playlist_id(encoded: &str) -> (&str, Option<&str>) {
    match encoded.split_once(SECRET_SEP) {
        Some((id, tok)) if !tok.is_empty() => (id, Some(tok)),
        _ => (encoded, None),
    }
}

pub struct SoundCloud {
    pub session: Session,
}

impl SoundCloud {
    /// Execute a GET request against SoundCloud API v2 with automatic `client_id` injection and 401/403 renewal
    fn get(&self, path_or_url: &str, query: &[(&str, String)]) -> Result<Value, Error> {
        let base_url = if path_or_url.starts_with("http") {
            path_or_url.to_string()
        } else {
            format!("{API_V2}{path_or_url}")
        };
        let client = http_client()?;

        for attempt in 0..2 {
            let client_id = get_client_id()?;
            let mut parsed =
                reqwest::Url::parse(&base_url).map_err(|e| anyhow!("Invalid SoundCloud URL {base_url}: {e}"))?;

            // Rebuild query pairs without any stale client_id so renewal updates it cleanly
            let mut pairs: Vec<(String, String)> = parsed
                .query_pairs()
                .filter(|(k, _)| k != "client_id")
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect();
            for (k, v) in query {
                if *k != "client_id" {
                    pairs.push(((*k).to_string(), v.clone()));
                }
            }
            pairs.push(("client_id".to_string(), client_id));
            {
                let mut qp = parsed.query_pairs_mut();
                qp.clear();
                for (k, v) in &pairs {
                    qp.append_pair(k, v);
                }
            }

            let resp = client
                .get(parsed)
                .header("Accept", ACCEPT)
                .send()
                .map_err(|e| anyhow!("Can't reach SoundCloud: {}", crate::network_error(&e)))?;

            let status = resp.status().as_u16();
            match status {
                200..=299 => {
                    let text = resp
                        .text()
                        .map_err(|e| anyhow!("Invalid response from SoundCloud: {e}"))?;
                    return serde_json::from_str(&text).map_err(|e| anyhow!("Invalid JSON from SoundCloud: {e}"));
                }
                401 | 403 if attempt == 0 => {
                    warn!("SoundCloud returned {status}, invalidating client_id and retrying once");
                    invalidate_client_id();
                    continue;
                }
                429 => {
                    let delay = resp
                        .headers()
                        .get("Retry-After")
                        .and_then(|v| v.to_str().ok()?.parse::<u64>().ok())
                        .unwrap_or(2);
                    if delay > 30 {
                        return Err(anyhow!("SoundCloud rate limit, try again in {delay}s"));
                    }
                    std::thread::sleep(Duration::from_secs(delay));
                    continue;
                }
                _ => {
                    let body = resp.text().unwrap_or_default();
                    return Err(anyhow!(
                        "SoundCloud error ({status}): {}",
                        Session::error_message(&body)
                    ));
                }
            }
        }
        Err(anyhow!("SoundCloud API request failed after renewing client_id"))
    }

    /// Bigger artwork than the default 100 px
    fn art(v: &Value) -> Option<String> {
        s(&v["artwork_url"])
            .or_else(|| s(&v["user"]["avatar_url"]))
            .map(|a| a.replace("-large.", "-t300x300."))
    }

    /// Uploads are often titled "Artist - Title", otherwise `publisher_metadata.artist` or uploader
    fn parse_track(v: &Value) -> Option<StreamTrack> {
        if v["kind"].as_str().map(|k| k != "track").unwrap_or(false) {
            return None;
        }
        let id = v["id"].as_u64().map(|i| i.to_string()).or_else(|| s(&v["id"]))?;
        let raw = s(&v["title"]).unwrap_or_default();
        if raw.is_empty() {
            return None;
        }
        let uploader = s(&v["user"]["username"]).unwrap_or_default();
        let meta_artist = s(&v["publisher_metadata"]["artist"]).or_else(|| s(&v["metadata_artist"]));
        let (artists, title) = match raw.split_once(" - ") {
            Some((artist, title)) => (vec![artist.trim().to_string()], title.trim().to_string()),
            None => (vec![meta_artist.unwrap_or(uploader)], raw),
        };
        let isrc = s(&v["publisher_metadata"]["isrc"]).or_else(|| s(&v["isrc"]));
        Some(StreamTrack {
            platform: Platform::Soundcloud,
            title,
            artists,
            album: s(&v["publisher_metadata"]["album_title"]),
            album_id: None,
            duration: v["duration"].as_u64(),
            isrc,
            url: s(&v["permalink_url"]).unwrap_or_else(|| format!("{API_V2}/tracks/{id}")),
            art: Self::art(v),
            explicit: v["publisher_metadata"]["explicit"].as_bool().unwrap_or(false),
            id,
        })
    }

    /// Playlist / album (set) or user
    fn parse_collection(v: &Value) -> Option<StreamCollection> {
        let id = v["id"].as_u64().map(|i| i.to_string()).or_else(|| s(&v["id"]))?;
        let (kind, name, subtitle, art, count, encoded_id) = match v["kind"].as_str()? {
            "playlist" => {
                let is_album = v["is_album"].as_bool().unwrap_or(false)
                    || v["set_type"].as_str() == Some("album")
                    || v["playlist_type"].as_str() == Some("album");
                let secret = s(&v["secret_token"]);
                (
                    if is_album {
                        CollectionKind::Album
                    } else {
                        CollectionKind::Playlist
                    },
                    s(&v["title"]),
                    s(&v["user"]["username"]),
                    Self::art(v),
                    v["track_count"].as_u64(),
                    encode_playlist_id(&id, secret.as_deref()),
                )
            }
            "user" => (
                CollectionKind::Artist,
                s(&v["username"]),
                s(&v["full_name"]),
                s(&v["avatar_url"]).map(|a| a.replace("-large.", "-t300x300.")),
                v["track_count"].as_u64(),
                id,
            ),
            _ => return None,
        };
        Some(StreamCollection {
            platform: Platform::Soundcloud,
            kind,
            name: name.unwrap_or_default(),
            subtitle,
            art,
            count,
            url: s(&v["permalink_url"]),
            locked: false,
            id: encoded_id,
        })
    }

    /// `collection` + `next_href` page, first request with the query, next ones with the cursor URL
    fn page(
        &self,
        url: &str,
        query: &[(&str, String)],
        cursor: Option<&str>,
    ) -> Result<(Vec<Value>, Option<String>), Error> {
        let json = match cursor {
            Some(next) => self.get(next, &[])?,
            None => {
                let mut query = query.to_vec();
                query.push(("linked_partitioning", "1".to_string()));
                self.get(url, &query)?
            }
        };
        let items = json["collection"]
            .as_array()
            .or_else(|| json.as_array())
            .cloned()
            .unwrap_or_default();
        Ok((items, s(&json["next_href"])))
    }

    /// Public or private URL (`soundcloud.com/...`) to API v2 resource. Short links (`on.soundcloud.com`) redirect first.
    fn resolve(&self, url: &str) -> Result<Value, Error> {
        let mut url = url.to_string();
        if url.contains("on.soundcloud.com") {
            let response = http_client()?
                .get(&url)
                .send()
                .map_err(|e| anyhow!("Can't reach SoundCloud: {}", crate::network_error(&e)))?;
            url = response.url().to_string();
        }
        let mut query = vec![("url", url.clone())];
        if let Some(tok) = extract_secret_token(&url) {
            query.push(("secret_token", tok));
        }
        self.get("/resolve", &query)
    }

    /// Hydrate stub track entries in a playlist using `/tracks?ids=...` (per yt-dlp spec section 17.1)
    fn hydrate_tracks(
        &self,
        raw_tracks: &[Value],
        playlist_id: &str,
        secret_token: Option<&str>,
    ) -> Result<Vec<StreamTrack>, Error> {
        let mut by_id: HashMap<String, StreamTrack> = HashMap::new();
        let mut missing_ids: Vec<String> = Vec::new();
        let mut ordered_ids: Vec<String> = Vec::new();

        for item in raw_tracks {
            let Some(id) = item["id"].as_u64().map(|i| i.to_string()).or_else(|| s(&item["id"])) else {
                continue;
            };
            ordered_ids.push(id.clone());
            if let Some(parsed) = Self::parse_track(item) {
                by_id.insert(id, parsed);
            } else {
                missing_ids.push(id);
            }
        }

        for chunk in missing_ids.chunks(50) {
            let mut query = vec![("ids", chunk.join(",")), ("playlistId", playlist_id.to_string())];
            if let Some(tok) = secret_token {
                query.push(("playlistSecretToken", tok.to_string()));
            }
            let json = self.get("/tracks", &query)?;
            if let Some(arr) = json.as_array() {
                for item in arr {
                    if let Some(parsed) = Self::parse_track(item) {
                        by_id.insert(parsed.id.clone(), parsed);
                    }
                }
            }
        }

        Ok(ordered_ids.into_iter().filter_map(|id| by_id.remove(&id)).collect())
    }

    fn user_tracks_collection(user: &Value) -> Option<StreamCollection> {
        let id = user["id"].as_u64()?;
        Some(StreamCollection {
            platform: Platform::Soundcloud,
            kind: CollectionKind::Playlist,
            id: format!("{USER_TRACKS}{id}"),
            name: format!("{} · Tracks", s(&user["username"]).unwrap_or_default()),
            subtitle: Some("All uploads".to_string()),
            art: s(&user["avatar_url"]).map(|a| a.replace("-large.", "-t300x300.")),
            count: user["track_count"].as_u64(),
            url: s(&user["permalink_url"]).map(|u| format!("{u}/tracks")),
            locked: false,
        })
    }

    /// Select best non-DRM transcoding URL from a track's `media.transcodings` (per spec sections 8-15)
    pub fn select_transcoding(track_json: &Value) -> Option<(&str, bool)> {
        let transcodings = track_json["media"]["transcodings"].as_array()?;
        let mut seen = HashSet::new();
        let mut candidates: Vec<(i32, &str, bool)> = Vec::new();

        for t in transcodings {
            let Some(url) = t["url"].as_str() else { continue };
            if !seen.insert(url) {
                continue;
            }
            let protocol = t["format"]["protocol"].as_str().unwrap_or("");
            // Ignore DRM streams
            if protocol.starts_with("ctr-") || protocol.starts_with("cbc-") {
                continue;
            }
            let preset = t["preset"].as_str().unwrap_or("");
            let is_preview = t["snipped"].as_bool().unwrap_or(false) || url.contains("/preview/");
            let is_progressive = protocol == "progressive" && !url.contains("/hls");
            let is_hq = t["quality"].as_str() == Some("hq");

            // Higher score = better: non-preview > preview, progressive > hls, hq > standard, aac/mp3 > opus
            let mut score = 0;
            if !is_preview {
                score += 100;
            }
            if is_progressive {
                score += 20;
            }
            if is_hq {
                score += 10;
            }
            if preset.starts_with("aac") {
                score += 3;
            } else if preset.starts_with("mp3") {
                score += 2;
            } else if preset.starts_with("opus") {
                score += 1;
            }

            candidates.push((score, url, is_preview));
        }

        candidates.sort_by(|a, b| b.0.cmp(&a.0));
        candidates.first().map(|&(_, url, preview)| (url, preview))
    }

    /// Resolve a playable stream URL from a track JSON using `media.transcodings`
    pub fn resolve_stream_url(&self, track_json: &Value, secret_token: Option<&str>) -> Result<Option<String>, Error> {
        let Some((transcoding_url, _is_preview)) = Self::select_transcoding(track_json) else {
            return Ok(None);
        };
        let mut query = Vec::new();
        if let Some(tok) = secret_token {
            query.push(("secret_token", tok.to_string()));
        }
        let json = self.get(transcoding_url, &query)?;
        Ok(s(&json["url"]))
    }

    /// Resolve `(stream_url, is_hls)` for downloading a SoundCloud track by URL or ID
    pub fn resolve_track_stream(&self, url: &str, id: &str) -> Result<(String, bool), Error> {
        let (final_url, is_hls, _) = self.resolve_track_stream_with_meta(url, id)?;
        Ok((final_url, is_hls))
    }

    pub(crate) fn resolve_track_stream_with_meta(
        &self,
        url: &str,
        id: &str,
    ) -> Result<(String, bool, crate::download::DownloadMetadata), Error> {
        let json = if url.starts_with("http") {
            self.resolve(url)?
        } else {
            self.get(&format!("/tracks/{id}"), &[])?
        };
        let secret = extract_secret_token(url);
        let Some((transcoding_url, _)) = Self::select_transcoding(&json) else {
            return Err(anyhow!("No playable SoundCloud stream found"));
        };
        let is_hls = transcoding_url.contains("/hls");
        let mut query = Vec::new();
        if let Some(tok) = secret {
            query.push(("secret_token", tok));
        }
        let media = self.get(transcoding_url, &query)?;
        let final_url = s(&media["url"]).ok_or_else(|| anyhow!("SoundCloud did not return media URL"))?;

        let art_url = s(&json["artwork_url"])
            .or_else(|| s(&json["user"]["avatar_url"]))
            .map(|a| a.replace("-large.", "-t500x500."));
        let release_date = s(&json["release_date"])
            .or_else(|| s(&json["display_date"]))
            .or_else(|| s(&json["created_at"]));
        let meta = crate::download::DownloadMetadata {
            title: None,
            artists: vec![],
            album: s(&json["publisher_metadata"]["album_title"]),
            album_artists: vec![],
            genre: s(&json["genre"]),
            label: s(&json["label_name"]).or_else(|| s(&json["publisher_metadata"]["publisher"])),
            bpm: json["bpm"].as_f64().filter(|b| *b > 0.0).map(|b| b.round().to_string()),
            key: None,
            isrc: s(&json["publisher_metadata"]["isrc"]),
            release_date,
            track_number: None,
            track_total: None,
            disc_number: None,
            art_url,
        };

        Ok((final_url, is_hls, meta))
    }
}

impl Provider for SoundCloud {
    fn user(&self) -> Result<String, Error> {
        Ok("SoundCloud".to_string())
    }

    /// Public API v2 without OAuth does not have a personal user library
    fn library(&self) -> Result<Vec<StreamCollection>, Error> {
        Ok(vec![])
    }

    fn tracks(&self, kind: CollectionKind, id: &str, cursor: Option<&str>) -> Result<TrackPage, Error> {
        match kind {
            CollectionKind::Liked => Err(anyhow!("SoundCloud liked tracks require an authenticated session")),
            _ if id.starts_with(USER_TRACKS) => {
                let user_id = &id[USER_TRACKS.len()..];
                let (items, next) = self.page(
                    &format!("/users/{user_id}/tracks"),
                    &[("limit", PAGE.to_string())],
                    cursor,
                )?;
                Ok(TrackPage {
                    tracks: items.iter().filter_map(Self::parse_track).collect(),
                    next,
                    total: None,
                })
            }
            CollectionKind::Playlist | CollectionKind::Album => {
                let (playlist_id, secret_token) = decode_playlist_id(id);
                let mut query = Vec::new();
                if let Some(tok) = secret_token {
                    query.push(("secret_token", tok.to_string()));
                }
                let playlist = self.get(&format!("/playlists/{playlist_id}"), &query)?;
                let raw_tracks = playlist["tracks"].as_array().cloned().unwrap_or_default();
                let tracks = self.hydrate_tracks(&raw_tracks, playlist_id, secret_token)?;
                let total = playlist["track_count"].as_u64();
                Ok(TrackPage {
                    tracks,
                    next: None,
                    total,
                })
            }
            CollectionKind::Artist => Err(anyhow!("Use artist albums")),
        }
    }

    /// Uploads of the user first, then their playlists and albums
    fn artist_albums(&self, id: &str) -> Result<Vec<StreamCollection>, Error> {
        let user = self.get(&format!("/users/{id}"), &[])?;
        let mut out: Vec<StreamCollection> = Self::user_tracks_collection(&user).into_iter().collect();
        let (items, _) = self.page(&format!("/users/{id}/playlists"), &[("limit", PAGE.to_string())], None)?;
        out.extend(items.iter().filter_map(Self::parse_collection));
        Ok(out)
    }

    fn search(&self, query: &str) -> Result<SearchResults, Error> {
        let mut results = self.search_more(query, None)?;
        let (sets, _) = self.page(
            "/search/playlists",
            &[("q", query.to_string()), ("limit", "10".to_string())],
            None,
        )?;
        let sets: Vec<StreamCollection> = sets.iter().filter_map(Self::parse_collection).collect();
        results.albums = sets
            .iter()
            .filter(|c| c.kind == CollectionKind::Album)
            .cloned()
            .collect();
        results.playlists = sets
            .into_iter()
            .filter(|c| c.kind == CollectionKind::Playlist)
            .collect();
        let (users, _) = self.page(
            "/search/users",
            &[("q", query.to_string()), ("limit", "10".to_string())],
            None,
        )?;
        results.artists = users.iter().filter_map(Self::parse_collection).collect();
        Ok(results)
    }

    /// Tracks of the search, paged
    fn search_more(&self, query: &str, cursor: Option<&str>) -> Result<SearchResults, Error> {
        let (items, next) = self.page(
            "/search/tracks",
            &[("q", query.to_string()), ("limit", "20".to_string())],
            cursor,
        )?;
        Ok(SearchResults {
            tracks: items.iter().filter_map(Self::parse_track).collect(),
            next,
            ..Default::default()
        })
    }

    fn search_tracks(&self, query: &str) -> Result<Vec<StreamTrack>, Error> {
        let (items, _) = self.page(
            "/search/tracks",
            &[("q", query.to_string()), ("limit", "10".to_string())],
            None,
        )?;
        Ok(items.iter().filter_map(Self::parse_track).collect())
    }

    /// The public API has no ISRC search
    fn by_isrc(&self, _isrc: &str) -> Result<Vec<StreamTrack>, Error> {
        Ok(vec![])
    }

    /// Track by id or public/private URL
    fn track(&self, id: &str) -> Result<Option<StreamTrack>, Error> {
        let json = if id.starts_with("http") {
            self.resolve(id)?
        } else {
            self.get(&format!("/tracks/{id}"), &[])?
        };
        Ok(Self::parse_track(&json))
    }

    /// Playlist / album / user by id or public/private URL
    fn collection(&self, kind: CollectionKind, id: &str) -> Result<StreamCollection, Error> {
        let json = match (id.starts_with("http"), kind) {
            (true, _) => self.resolve(id)?,
            (false, CollectionKind::Artist) => self.get(&format!("/users/{id}"), &[])?,
            (false, CollectionKind::Playlist | CollectionKind::Album) => {
                let (playlist_id, secret_token) = decode_playlist_id(id);
                let mut query = Vec::new();
                if let Some(tok) = secret_token {
                    query.push(("secret_token", tok.to_string()));
                }
                self.get(&format!("/playlists/{playlist_id}"), &query)?
            }
            (false, CollectionKind::Liked) => return Err(anyhow!("Not a link")),
        };
        Self::parse_collection(&json).ok_or(anyhow!("SoundCloud didn't return a playlist or artist for this link"))
    }

    fn platform(&self) -> Platform {
        Platform::Soundcloud
    }
}

/// Link path segments that aren't users
const RESERVED: &[&str] = &[
    "discover",
    "search",
    "stream",
    "you",
    "upload",
    "charts",
    "settings",
    "messages",
    "notifications",
    "feed",
    "pages",
    "jobs",
    "imprint",
    "terms-of-use",
    "mobile",
    "pro",
    "artists",
    "the-upload",
    "people",
    "tags",
    "popular",
];
/// Second segment that is a page of the user, not a track
const USER_PAGES: &[&str] = &[
    "tracks",
    "albums",
    "sets",
    "reposts",
    "likes",
    "popular-tracks",
    "followers",
    "following",
    "comments",
    "spotlight",
];

/// soundcloud.com path to the item kind, the id is the URL itself (resolved by the API)
pub fn link_kind(segments: &[&str]) -> Option<crate::LinkKind> {
    use crate::LinkKind;
    match segments {
        [user, ..] if RESERVED.contains(user) => None,
        [_] => Some(LinkKind::Collection(CollectionKind::Artist)),
        [_, "sets", _, ..] => Some(LinkKind::Collection(CollectionKind::Playlist)),
        [_, page, ..] if USER_PAGES.contains(page) => Some(LinkKind::Collection(CollectionKind::Artist)),
        [_, _, ..] => Some(LinkKind::Track),
        [] => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_items() {
        let track: Value = serde_json::from_str(r#"{"kind": "track", "id": 123, "title": "Daft Punk - One More Time (Edit)",
            "user": {"username": "someone"}, "duration": 321000, "artwork_url": "https://i1.sndcdn.com/artworks-x-large.jpg",
            "permalink_url": "https://soundcloud.com/someone/omt", "publisher_metadata": {"isrc": "US1234567890", "explicit": true}}"#).unwrap();
        let t = SoundCloud::parse_track(&track).unwrap();
        assert_eq!(
            (t.id.as_str(), t.artists[0].as_str(), t.title.as_str(), t.duration),
            ("123", "Daft Punk", "One More Time (Edit)", Some(321_000))
        );
        assert_eq!(t.art.as_deref(), Some("https://i1.sndcdn.com/artworks-x-t300x300.jpg"));
        assert_eq!(t.isrc.as_deref(), Some("US1234567890"));
        assert!(t.explicit);

        let pub_artist: Value = serde_json::from_str(
            r#"{"kind": "track", "id": 6, "title": "Sunset Mix",
            "user": {"username": "uploader"}, "publisher_metadata": {"artist": "Real Artist"}}"#,
        )
        .unwrap();
        assert_eq!(
            SoundCloud::parse_track(&pub_artist).unwrap().artists,
            vec!["Real Artist"]
        );

        let plain: Value =
            serde_json::from_str(r#"{"kind": "track", "id": 5, "title": "Sunset Mix", "user": {"username": "DJ X"}}"#)
                .unwrap();
        assert_eq!(SoundCloud::parse_track(&plain).unwrap().artists, vec!["DJ X"]);

        let album: Value = serde_json::from_str(r#"{"kind": "playlist", "id": 9, "title": "LP", "is_album": true, "user": {"username": "A"}, "track_count": 10}"#).unwrap();
        let c = SoundCloud::parse_collection(&album).unwrap();
        assert_eq!((c.kind, c.count), (CollectionKind::Album, Some(10)));
    }

    #[test]
    fn secret_token_extraction() {
        assert_eq!(extract_secret_token("https://soundcloud.com/artist/track"), None);
        assert_eq!(
            extract_secret_token("https://soundcloud.com/artist/track/s-ABC123"),
            Some("s-ABC123".to_string())
        );
        assert_eq!(
            extract_secret_token("https://soundcloud.com/artist/sets/my-set/s-XYZ987"),
            Some("s-XYZ987".to_string())
        );
        assert_eq!(
            extract_secret_token("https://api-v2.soundcloud.com/tracks/123?secret_token=s-TOK"),
            Some("s-TOK".to_string())
        );
    }

    #[test]
    fn client_id_discovery_helpers() {
        let html = r#"<html><body><script src="/assets/a.js"></script><script src="https://a-v2.sndcdn.com/assets/b.js"></script></body></html>"#;
        let scripts = extract_script_urls(html);
        assert_eq!(
            scripts,
            vec![
                "https://soundcloud.com/assets/a.js",
                "https://a-v2.sndcdn.com/assets/b.js"
            ]
        );
        let js = r#"var x={foo:"bar", client_id : "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6" ,z:1};"#;
        assert_eq!(
            extract_client_id_from_js(js).as_deref(),
            Some("a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6")
        );
    }

    #[test]
    fn transcoding_selection() {
        let track: Value = serde_json::from_str(r#"{
            "media": {
                "transcodings": [
                    {"url": "https://api-v2.soundcloud.com/media/drm", "preset": "aac_256k", "format": {"protocol": "ctr-encrypted-hls"}},
                    {"url": "https://api-v2.soundcloud.com/media/hls_mp3", "preset": "mp3_0_0", "format": {"protocol": "hls"}},
                    {"url": "https://api-v2.soundcloud.com/media/http_mp3", "preset": "mp3_0_0", "format": {"protocol": "progressive"}}
                ]
            }
        }"#).unwrap();
        assert_eq!(
            SoundCloud::select_transcoding(&track),
            Some(("https://api-v2.soundcloud.com/media/http_mp3", false))
        );
    }
}
