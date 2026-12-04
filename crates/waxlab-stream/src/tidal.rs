//! TIDAL Device Authorization, API v1 + ISRC v2 lookup, and stream playback info

use anyhow::Error;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::config;
use crate::{
    now, s, CollectionKind, Platform, PlatformAuth, Provider, SearchResults, Session, Store, StreamCollection,
    StreamTrack, Token, TrackPage,
};

const ACCEPT_JSON: &str = "application/json";
const ACCEPT_V2: &str = "application/vnd.api+json";
const ACCEPT_PLAYBACK: &str = "application/vnd.tidal.v1+json";
const PAGE: usize = 50;
const TRACK_PAGE: usize = 100;

/// Effective `(client_id, client_secret)` for TIDAL, falling back to `config.rs` defaults
pub fn effective_credentials(auth: &PlatformAuth) -> (String, String) {
    let client_id = if auth.client_id.trim().is_empty() {
        config::TIDAL_CLIENT_ID.to_string()
    } else {
        auth.client_id.trim().to_string()
    };
    let client_secret = if auth.client_secret.trim().is_empty() {
        config::TIDAL_CLIENT_SECRET.to_string()
    } else {
        auth.client_secret.trim().to_string()
    };
    (client_id, client_secret)
}

/// Pending OAuth 2.0 Device Authorization state
pub struct PendingDeviceAuth {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub interval: u64,
    pub expires_in: u64,
}

/// Result of completing Device Authorization polling
pub struct DeviceAuthResult {
    pub token: Token,
    pub user_id: Option<String>,
    pub country_code: Option<String>,
    pub user: Option<String>,
}

/// Playback stream manifest info returned to the UI player
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackInfo {
    pub track_id: String,
    pub audio_quality: String,
    pub mime_type: Option<String>,
    pub codecs: Option<String>,
    pub encryption_type: Option<String>,
    pub urls: Vec<String>,
}

/// Start TIDAL Device Authorization flow
pub fn start_device_auth(auth: &PlatformAuth) -> Result<PendingDeviceAuth, Error> {
    let (client_id, client_secret) = effective_credentials(auth);
    if client_id.is_empty() || client_secret.is_empty() {
        return Err(anyhow!("Missing TIDAL Client ID / Client Secret"));
    }

    let url = format!("{}/device_authorization", config::TIDAL_AUTH_BASE);
    let response = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?
        .post(&url)
        .form(&[("client_id", client_id.as_str()), ("scope", config::TIDAL_AUTH_SCOPE)])
        .send()
        .map_err(|e| anyhow!("Can't reach TIDAL auth server: {}", crate::network_error(&e)))?;

    let status = response.status();
    let body = response.text().unwrap_or_default();
    if !status.is_success() {
        return Err(anyhow!(
            "Failed to start TIDAL device auth ({status}): {}",
            Session::error_message(&body)
        ));
    }

    let json: Value = serde_json::from_str(&body).map_err(|e| anyhow!("Invalid TIDAL device auth response: {e}"))?;

    let device_code = s(&json["deviceCode"])
        .or_else(|| s(&json["device_code"]))
        .ok_or(anyhow!("TIDAL device auth response missing deviceCode"))?;
    let user_code = s(&json["userCode"])
        .or_else(|| s(&json["user_code"]))
        .unwrap_or_default();
    let mut verification_uri = s(&json["verificationUriComplete"])
        .or_else(|| s(&json["verification_uri_complete"]))
        .or_else(|| s(&json["verificationUri"]))
        .or_else(|| s(&json["verification_uri"]))
        .ok_or(anyhow!("TIDAL device auth response missing verificationUri"))?;

    if !verification_uri.starts_with("http://") && !verification_uri.starts_with("https://") {
        verification_uri = format!("https://{verification_uri}");
    }

    let interval = json["interval"].as_u64().unwrap_or(5).max(1);
    let expires_in = json["expiresIn"]
        .as_u64()
        .or_else(|| json["expires_in"].as_u64())
        .unwrap_or(300);

    Ok(PendingDeviceAuth {
        device_code,
        user_code,
        verification_uri,
        interval,
        expires_in,
    })
}

/// Poll TIDAL token endpoint until the user authorizes or cancels/times out
pub fn poll_device_token(
    auth: &PlatformAuth,
    pending: &PendingDeviceAuth,
    cancel: Arc<AtomicBool>,
) -> Result<DeviceAuthResult, Error> {
    let (client_id, client_secret) = effective_credentials(auth);
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;
    let token_url = format!("{}/token", config::TIDAL_AUTH_BASE);
    let timeout = Duration::from_secs(pending.expires_in.clamp(30, 300));
    let mut interval_sec = pending.interval.max(2);
    let start = Instant::now();

    while start.elapsed() < timeout {
        // Sleep in small slices so cancellation responds immediately
        let wait = Duration::from_secs(interval_sec);
        let slept = Instant::now();
        while slept.elapsed() < wait {
            if cancel.load(Ordering::SeqCst) {
                return Err(anyhow!("Login cancelled"));
            }
            if start.elapsed() >= timeout {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }

        if cancel.load(Ordering::SeqCst) {
            return Err(anyhow!("Login cancelled"));
        }
        if start.elapsed() >= timeout {
            break;
        }

        let response = client
            .post(&token_url)
            .basic_auth(&client_id, Some(&client_secret))
            .form(&[
                ("client_id", client_id.as_str()),
                ("device_code", pending.device_code.as_str()),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("scope", config::TIDAL_AUTH_SCOPE),
            ])
            .send()
            .map_err(|e| anyhow!("Can't reach TIDAL login server: {}", crate::network_error(&e)))?;

        let status = response.status();
        let body = response.text().unwrap_or_default();
        let json: Value = serde_json::from_str(&body).unwrap_or(Value::Null);

        if status.is_success() {
            let access_token = s(&json["access_token"]).ok_or(anyhow!("TIDAL token response missing access_token"))?;
            let refresh_token = s(&json["refresh_token"]);
            let expires_in = json["expires_in"].as_u64().unwrap_or(3600);

            let user_id = json["user"]["userId"]
                .as_u64()
                .map(|n| n.to_string())
                .or_else(|| s(&json["user"]["userId"]));
            let country_code = s(&json["user"]["countryCode"]);
            let user = s(&json["user"]["username"])
                .or_else(|| s(&json["user"]["firstName"]))
                .or_else(|| s(&json["user"]["email"]));

            return Ok(DeviceAuthResult {
                token: Token {
                    access_token,
                    refresh_token,
                    expires_at: now() + expires_in,
                },
                user_id,
                country_code,
                user,
            });
        }

        match json["error"].as_str() {
            Some("authorization_pending") => continue,
            Some("slow_down") => {
                interval_sec += 5;
                continue;
            }
            Some("expired_token") => {
                return Err(anyhow!("TIDAL authorization expired, try again"));
            }
            Some("access_denied") => {
                return Err(anyhow!("TIDAL authorization was denied"));
            }
            _ => {
                return Err(anyhow!(
                    "TIDAL token exchange failed ({status}): {}",
                    Session::error_message(&body)
                ));
            }
        }
    }

    Err(anyhow!("Timed out waiting for TIDAL device authorization"))
}

/// Refresh TIDAL access token using Basic Auth and `refresh_token`
pub fn refresh(auth: &PlatformAuth, refresh_token: &str) -> Result<Token, Error> {
    let (client_id, client_secret) = effective_credentials(auth);
    if client_id.is_empty() || client_secret.is_empty() {
        return Err(anyhow!("Missing TIDAL Client ID / Client Secret"));
    }

    let url = format!("{}/token", config::TIDAL_AUTH_BASE);
    let response = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?
        .post(&url)
        .basic_auth(&client_id, Some(&client_secret))
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", client_id.as_str()),
        ])
        .send()
        .map_err(|e| anyhow!("Can't reach TIDAL login server: {}", crate::network_error(&e)))?;

    let status = response.status();
    let body = response.text().unwrap_or_default();
    if !status.is_success() {
        return Err(anyhow!(
            "Token refresh failed ({status}): {}",
            Session::error_message(&body)
        ));
    }

    let json: Value = serde_json::from_str(&body).map_err(|e| anyhow!("Invalid TIDAL refresh response: {e}"))?;
    let access_token = s(&json["access_token"]).ok_or(anyhow!("TIDAL refresh response missing access_token"))?;
    let new_refresh = s(&json["refresh_token"]).or_else(|| Some(refresh_token.to_string()));
    let expires_in = json["expires_in"].as_u64().unwrap_or(3600);

    Ok(Token {
        access_token,
        refresh_token: new_refresh,
        expires_at: now() + expires_in,
    })
}

pub struct Tidal {
    pub session: Session,
}

impl Tidal {
    fn get_v1(&self, url: &str, query: &[(&str, String)]) -> Result<Value, Error> {
        self.session
            .get(config::TIDAL_API_BASE_V1, url, query, Some(ACCEPT_JSON))
    }

    fn get_v2(&self, url: &str, query: &[(&str, String)]) -> Result<Value, Error> {
        self.session.get(config::TIDAL_API_BASE_V2, url, query, Some(ACCEPT_V2))
    }

    /// Return `(user_id, country_code)`, querying `/v1/sessions` if missing
    fn ensure_meta(&self) -> Result<(String, String), Error> {
        let auth = Store::get(Platform::Tidal);
        if let (Some(uid), Some(cc)) = (
            auth.user_id.filter(|v| !v.is_empty()),
            auth.country_code.filter(|v| !v.is_empty()),
        ) {
            return Ok((uid, cc));
        }

        let json = self.get_v1("/sessions", &[])?;
        let uid = json["userId"]
            .as_u64()
            .map(|n| n.to_string())
            .or_else(|| s(&json["userId"]))
            .ok_or(anyhow!("TIDAL session missing userId, reconnect TIDAL"))?;
        let cc = s(&json["countryCode"]).unwrap_or_else(|| "US".to_string());

        Store::update(Platform::Tidal, |a| {
            a.user_id = Some(uid.clone());
            a.country_code = Some(cc.clone());
        })?;
        Ok((uid, cc))
    }

    fn country_code(&self) -> String {
        Store::get(Platform::Tidal)
            .country_code
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| "US".to_string())
    }

    fn image_url(id_or_url: &str, size: &str) -> String {
        if id_or_url.starts_with("http://") || id_or_url.starts_with("https://") {
            return id_or_url.to_string();
        }
        format!(
            "{}/images/{}/{size}.jpg",
            config::TIDAL_API_BASE_RESOURCES,
            id_or_url.replace('-', "/")
        )
    }

    fn id_str(v: &Value) -> Option<String> {
        v.as_u64().map(|n| n.to_string()).or_else(|| s(v))
    }

    fn parse_artists(v: &Value) -> Vec<String> {
        let mut names: Vec<String> = v["artists"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|a| s(&a["name"])).collect())
            .unwrap_or_default();
        if names.is_empty() {
            if let Some(name) = s(&v["artist"]["name"]).or_else(|| s(&v["artistName"])) {
                names.push(name);
            }
        }
        names
    }

    fn parse_track(raw: &Value) -> Option<StreamTrack> {
        let v = if raw["item"].is_object() {
            &raw["item"]
        } else if raw["track"].is_object() {
            &raw["track"]
        } else {
            raw
        };
        if raw["type"].as_str() == Some("video") || v["type"].as_str() == Some("video") {
            return None;
        }
        let id = Self::id_str(&v["id"]).or_else(|| Self::id_str(&v["trackId"]))?;
        let mut title = s(&v["title"]).or_else(|| s(&v["name"])).unwrap_or_default();
        if let Some(version) = s(&v["version"]) {
            let suffix = format!("({version})");
            if !title.contains(&suffix) {
                title = format!("{title} {suffix}");
            }
        }
        let album = s(&v["album"]["title"])
            .or_else(|| s(&v["album"]["name"]))
            .or_else(|| s(&v["albumName"]));
        let album_id = Self::id_str(&v["album"]["id"]);
        let art = s(&v["album"]["cover"])
            .or_else(|| s(&v["image"]))
            .map(|c| Self::image_url(&c, "640x640"));
        let duration = v["duration"].as_u64().map(|sec| sec * 1000);
        let url = s(&v["url"])
            .or_else(|| s(&v["playUrl"]))
            .unwrap_or_else(|| format!("https://tidal.com/browse/track/{id}"));

        Some(StreamTrack {
            platform: Platform::Tidal,
            id,
            title,
            artists: Self::parse_artists(v),
            album,
            album_id,
            duration,
            isrc: s(&v["isrc"]),
            url,
            art,
            explicit: v["explicit"].as_bool().unwrap_or(false),
        })
    }

    fn parse_playlist(raw: &Value) -> Option<StreamCollection> {
        let p = if raw["playlist"].is_object() {
            &raw["playlist"]
        } else {
            raw
        };
        let id = s(&p["uuid"]).or_else(|| Self::id_str(&p["id"]))?;
        let name = s(&p["title"]).or_else(|| s(&p["name"])).unwrap_or_default();
        let subtitle = s(&p["creator"]["name"]).or_else(|| s(&p["description"]));
        let art = s(&p["squareImage"])
            .map(|u| Self::image_url(&u, "640x640"))
            .or_else(|| s(&p["image"]).map(|u| Self::image_url(&u, "480x320")));
        let count = p["numberOfTracks"].as_u64().or_else(|| p["numberOfItems"].as_u64());
        let url = s(&p["url"]).unwrap_or_else(|| format!("https://tidal.com/browse/playlist/{id}"));

        Some(StreamCollection {
            platform: Platform::Tidal,
            kind: CollectionKind::Playlist,
            id,
            name,
            subtitle,
            art,
            count,
            url: Some(url),
            locked: false,
        })
    }

    fn parse_album(raw: &Value) -> Option<StreamCollection> {
        let a = if raw["item"].is_object() { &raw["item"] } else { raw };
        let id = Self::id_str(&a["id"])?;
        let name = s(&a["title"]).or_else(|| s(&a["name"])).unwrap_or_default();
        let artists = Self::parse_artists(a).join(", ");
        let subtitle = (!artists.is_empty()).then_some(artists);
        let art = s(&a["cover"]).map(|u| Self::image_url(&u, "640x640"));
        let count = a["numberOfTracks"].as_u64();
        let url = s(&a["url"]).unwrap_or_else(|| format!("https://tidal.com/browse/album/{id}"));

        Some(StreamCollection {
            platform: Platform::Tidal,
            kind: CollectionKind::Album,
            id,
            name,
            subtitle,
            art,
            count,
            url: Some(url),
            locked: false,
        })
    }

    fn parse_artist(a: &Value) -> Option<StreamCollection> {
        let id = Self::id_str(&a["id"])?;
        let name = s(&a["name"]).unwrap_or_default();
        let art = s(&a["picture"]).map(|u| Self::image_url(&u, "480x480"));
        let url = s(&a["url"]).unwrap_or_else(|| format!("https://tidal.com/browse/artist/{id}"));

        Some(StreamCollection {
            platform: Platform::Tidal,
            kind: CollectionKind::Artist,
            id,
            name,
            subtitle: None,
            art,
            count: None,
            url: Some(url),
            locked: false,
        })
    }

    fn offset(cursor: Option<&str>) -> usize {
        cursor.and_then(|c| c.parse().ok()).unwrap_or(0)
    }

    fn next_offset(offset: usize, count: usize, total: Option<u64>) -> Option<String> {
        if count == 0 {
            return None;
        }
        let next = offset + count;
        match total {
            Some(t) if (next as u64) < t => Some(next.to_string()),
            _ => None,
        }
    }

    /// Fetch playback manifest for `track_id` at `audio_quality` (`LOSSLESS`, `HIGH`, etc.)
    pub fn playback_info(&self, track_id: &str, audio_quality: &str) -> Result<PlaybackInfo, Error> {
        let cc = self.country_code();
        let info = self.fetch_playback_info(track_id, audio_quality, &cc)?;
        if is_playable_info(&info) {
            return Ok(info);
        }
        // Fallback to HIGH (direct AAC BTS manifest) if LOSSLESS returned DASH without direct URLs or encryption
        if audio_quality != "HIGH" {
            let fallback = self.fetch_playback_info(track_id, "HIGH", &cc)?;
            if is_playable_info(&fallback) {
                return Ok(fallback);
            }
        }
        Err(anyhow!("TIDAL didn't return a playable audio stream for this track"))
    }

    fn fetch_raw_manifest(
        &self,
        track_id: &str,
        audio_quality: &str,
        country_code: &str,
    ) -> Result<(String, String, String, String), Error> {
        let data = self.session.get(
            config::TIDAL_API_BASE_V1,
            &format!("/tracks/{track_id}/playbackinfopostpaywall"),
            &[
                ("playbackmode", "STREAM".to_string()),
                ("assetpresentation", "FULL".to_string()),
                ("audioquality", audio_quality.to_string()),
                ("countryCode", country_code.to_string()),
            ],
            Some(ACCEPT_PLAYBACK),
        )?;

        let manifest_b64 = s(&data["manifest"]).ok_or(anyhow!("TIDAL playback info missing manifest"))?;
        let manifest_bytes = STANDARD
            .decode(manifest_b64.trim())
            .or_else(|_| STANDARD_NO_PAD.decode(manifest_b64.trim()))
            .map_err(|e| anyhow!("Invalid TIDAL manifest base64: {e}"))?;
        let manifest_text =
            String::from_utf8(manifest_bytes).map_err(|e| anyhow!("Invalid TIDAL manifest UTF-8: {e}"))?;

        let manifest_mime = s(&data["manifestMimeType"]).unwrap_or_default();
        let resolved_track_id = Self::id_str(&data["trackId"]).unwrap_or_else(|| track_id.to_string());
        let resolved_quality = s(&data["audioQuality"]).unwrap_or_else(|| audio_quality.to_string());
        Ok((manifest_mime, manifest_text, resolved_track_id, resolved_quality))
    }

    fn fetch_playback_info(
        &self,
        track_id: &str,
        audio_quality: &str,
        country_code: &str,
    ) -> Result<PlaybackInfo, Error> {
        let (manifest_mime, manifest_text, resolved_track_id, resolved_quality) =
            self.fetch_raw_manifest(track_id, audio_quality, country_code)?;

        match manifest_mime.as_str() {
            "application/vnd.tidal.bts" => parse_bts_manifest(&manifest_text, resolved_track_id, resolved_quality),
            "application/dash+xml" => Ok(parse_dash_manifest(&manifest_text, resolved_track_id, resolved_quality)),
            other => Err(anyhow!("Unsupported TIDAL manifest type: {other}")),
        }
    }

    /// Download TIDAL track in requested quality (supports both BTS and segmented DASH LOSSLESS FLAC)
    pub(crate) fn fetch_track_metadata(&self, track_id: &str) -> Option<crate::download::DownloadMetadata> {
        let cc = self.country_code();
        let v = self
            .get_v1(
                &format!("https://api.tidal.com/v1/tracks/{track_id}"),
                &[("countryCode", cc)],
            )
            .ok()?;
        let base_title = s(&v["title"]);
        let version = s(&v["version"]);
        let title = match (base_title, version) {
            (Some(t), Some(ver)) if !ver.is_empty() && !t.to_lowercase().contains(&ver.to_lowercase()) => {
                Some(format!("{t} ({ver})"))
            }
            (t, _) => t,
        };
        let artists = Self::parse_artists(&v);
        let album = s(&v["album"]["title"]);
        let release_date = s(&v["album"]["releaseDate"]).or_else(|| s(&v["streamStartDate"]));
        let track_number = v["trackNumber"].as_u64().map(|n| n as u16);
        let disc_number = v["volumeNumber"].as_u64().map(|n| n as u16);
        let bpm = v["bpm"].as_f64().filter(|b| *b > 0.0).map(|b| b.round().to_string());
        let key = s(&v["key"]).map(|k| {
            let scale = s(&v["keyScale"]).unwrap_or_default();
            if scale.eq_ignore_ascii_case("MINOR") && !k.ends_with('m') {
                format!("{k}m")
            } else {
                k
            }
        });
        let label = s(&v["copyright"]);
        let isrc = s(&v["isrc"]);
        let art_url = s(&v["album"]["cover"]).map(|c| Self::image_url(&c, "1280x1280"));

        Some(crate::download::DownloadMetadata {
            title,
            artists,
            album,
            album_artists: vec![],
            genre: None,
            label,
            bpm,
            key,
            isrc,
            release_date,
            track_number,
            track_total: None,
            disc_number,
            art_url,
        })
    }

    pub fn download_audio(
        &self,
        track_id: &str,
        audio_quality: &str,
        dest_dir: &std::path::Path,
        stem: &str,
    ) -> Result<std::path::PathBuf, Error> {
        let cc = self.country_code();
        let (manifest_mime, manifest_text, resolved_id, resolved_quality) =
            self.fetch_raw_manifest(track_id, audio_quality, &cc)?;
        info!("TIDAL download track={track_id} requested={audio_quality} resolved={resolved_quality} mime={manifest_mime}");
        if audio_quality == "LOSSLESS" && resolved_quality != "LOSSLESS" && resolved_quality != "HI_RES_LOSSLESS" {
            warn!("TIDAL returned {resolved_quality} instead of LOSSLESS for track {track_id}");
        }

        if manifest_mime == "application/vnd.tidal.bts" {
            let info = parse_bts_manifest(&manifest_text, resolved_id, resolved_quality)?;
            info!("TIDAL BTS mime={:?} codecs={:?}", info.mime_type, info.codecs);
            if let Some(url) = info.urls.first() {
                let is_flac = info.mime_type.as_deref().map(|m| m.contains("flac")).unwrap_or(false)
                    || info.codecs.as_deref().map(|c| c.contains("flac")).unwrap_or(false);
                let ext = if is_flac { "flac" } else { "m4a" };
                let dest = crate::download::unique_path(dest_dir, stem, ext);
                crate::download::download_http_file(url, &dest, None)?;
                return Ok(dest);
            }
        } else if manifest_mime == "application/dash+xml" {
            let codecs = extract_xml_attr(&manifest_text, "Representation", "codecs").unwrap_or_default();
            let is_flac = codecs.to_lowercase().contains("flac");
            info!("TIDAL DASH codecs={codecs}");
            if let Some(segs) = parse_dash_segments(&manifest_text) {
                // Segments are joined into a recognizable waxlab-fs temporary (cleaned on error)
                let tmp_mp4 = waxlab_fs::ops::temp_path_keeping_ext(&dest_dir.join(format!("{stem}.mp4")))?;
                crate::download::download_http_segments(&segs, &tmp_mp4)?;
                if is_flac {
                    if let Some(ffmpeg) = crate::download::find_bin("ffmpeg") {
                        let dest = crate::download::unique_path(dest_dir, stem, "flac");
                        let res = waxlab_fs::write_via_temp(waxlab_fs::real(), &dest, |tmp| -> Result<(), Error> {
                            let out = waxlab_shared::sys::command(&ffmpeg)
                                .args(["-y", "-i"])
                                .arg(&tmp_mp4)
                                .args(["-vn", "-c:a", "flac"])
                                .arg(tmp)
                                .output()?;
                            if !out.status.success() {
                                return Err(anyhow!("{}", String::from_utf8_lossy(&out.stderr)));
                            }
                            Ok(())
                        });
                        match res {
                            Ok(()) => {
                                let _ = waxlab_fs::remove_temp_file(waxlab_fs::real(), &tmp_mp4);
                                return Ok(dest);
                            }
                            Err(e) => warn!("ffmpeg DASH->FLAC failed: {e}"),
                        }
                    } else {
                        warn!("ffmpeg not found for TIDAL DASH FLAC conversion");
                    }
                }
                let dest = crate::download::unique_path(dest_dir, stem, "m4a");
                if let Err(e) = waxlab_fs::move_(waxlab_fs::real(), &tmp_mp4, &dest, waxlab_fs::Conflict::KeepBoth) {
                    let _ = waxlab_fs::remove_temp_file(waxlab_fs::real(), &tmp_mp4);
                    return Err(e.into());
                }
                return Ok(dest);
            }
            let info = parse_dash_manifest(&manifest_text, resolved_id, resolved_quality);
            if let Some(url) = info.urls.first() {
                let ext = if is_flac { "flac" } else { "m4a" };
                let dest = crate::download::unique_path(dest_dir, stem, ext);
                crate::download::download_http_file(url, &dest, None)?;
                return Ok(dest);
            }
            warn!(
                "TIDAL DASH manifest could not be parsed: {}",
                manifest_text.chars().take(300).collect::<String>()
            );
        }

        if audio_quality != "HIGH" {
            warn!("TIDAL {audio_quality} unavailable for {track_id}, falling back to HIGH");
            return self.download_audio(track_id, "HIGH", dest_dir, stem);
        }
        Err(anyhow!("TIDAL didn't return a downloadable stream for this track"))
    }
}

fn is_playable_info(info: &PlaybackInfo) -> bool {
    if info.urls.is_empty() {
        return false;
    }
    match info.encryption_type.as_deref() {
        None | Some("NONE") | Some("") => true,
        // DASH BaseURLs only work directly in <audio> if they aren't segmented templates
        Some("DASH") => info.urls.iter().all(|u| u.starts_with("http")),
        _ => false,
    }
}

fn parse_bts_manifest(manifest_text: &str, track_id: String, audio_quality: String) -> Result<PlaybackInfo, Error> {
    let manifest: Value =
        serde_json::from_str(manifest_text).map_err(|e| anyhow!("Invalid TIDAL BTS manifest JSON: {e}"))?;
    let urls = manifest["urls"]
        .as_array()
        .map(|arr| arr.iter().filter_map(s).collect())
        .unwrap_or_default();

    Ok(PlaybackInfo {
        track_id,
        audio_quality,
        mime_type: s(&manifest["mimeType"]),
        codecs: s(&manifest["codecs"]),
        encryption_type: s(&manifest["encryptionType"]),
        urls,
    })
}

fn parse_dash_manifest(manifest_text: &str, track_id: String, audio_quality: String) -> PlaybackInfo {
    let mime_type = extract_xml_attr(manifest_text, "AdaptationSet", "mimeType");
    let codecs = extract_xml_attr(manifest_text, "Representation", "codecs");
    // Segmented MPD uses <SegmentTemplate>; direct <BaseURL> only applies when unsegmented
    let has_segment_template = manifest_text.contains("<SegmentTemplate");
    let urls = if has_segment_template {
        vec![]
    } else {
        extract_xml_tags(manifest_text, "BaseURL")
    };

    PlaybackInfo {
        track_id,
        audio_quality,
        mime_type,
        codecs,
        encryption_type: Some("DASH".to_string()),
        urls,
    }
}

fn extract_xml_attr(xml: &str, tag: &str, attr: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = xml.find(&open)?;
    let rest = &xml[start..];
    let end = rest.find('>')?;
    let element = &rest[..end];
    let needle = format!("{attr}=\"");
    let attr_start = element.find(&needle)? + needle.len();
    let attr_end = element[attr_start..].find('"')?;
    let val = element[attr_start..attr_start + attr_end].trim();
    (!val.is_empty()).then(|| val.to_string())
}

fn extract_xml_tags(xml: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = vec![];
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(&close) else {
            break;
        };
        let value = after[..end].trim();
        if !value.is_empty() {
            out.push(value.to_string());
        }
        rest = &after[end + close.len()..];
    }
    out
}

/// Expand `<SegmentTemplate>` + `<SegmentTimeline>` into ordered segment URLs (init + media)
pub fn parse_dash_segments(xml: &str) -> Option<Vec<String>> {
    let init = extract_xml_attr(xml, "SegmentTemplate", "initialization")?;
    let media = extract_xml_attr(xml, "SegmentTemplate", "media")?;
    let start_num: u64 = extract_xml_attr(xml, "SegmentTemplate", "startNumber")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);

    let mut urls = vec![init.replace("&amp;", "&")];
    let media_clean = media.replace("&amp;", "&");
    let uses_time = media_clean.contains("$Time$");

    let mut num = start_num;
    let mut time: u64 = 0;
    let mut seg_count: u64 = 0;
    let mut rest = xml;
    while let Some(pos) = rest.find("<S ") {
        let after = &rest[pos..];
        let end = after.find('>')?;
        let elem = &after[..end];
        let attr_u64 = |name: &str| -> Option<u64> {
            let needle = format!("{name}=\"");
            let p = elem.find(&needle)? + needle.len();
            let a = &elem[p..];
            a[..a.find('"')?].parse().ok()
        };
        if let Some(t) = attr_u64("t") {
            time = t;
        }
        let d = attr_u64("d").unwrap_or(0);
        let repeat = attr_u64("r").unwrap_or(0);
        for _ in 0..=repeat {
            let url = if uses_time {
                media_clean.replace("$Time$", &time.to_string())
            } else {
                media_clean.replace("$Number$", &num.to_string())
            };
            urls.push(url);
            num += 1;
            time += d;
            seg_count += 1;
        }
        rest = &after[end + 1..];
    }
    if seg_count == 0 {
        return None;
    }
    Some(urls)
}

impl Provider for Tidal {
    fn user(&self) -> Result<String, Error> {
        let (uid, cc) = self.ensure_meta()?;
        let json = self.get_v1(&format!("/users/{uid}"), &[("countryCode", cc)])?;
        Ok(s(&json["username"])
            .or_else(|| s(&json["firstName"]))
            .or_else(|| s(&json["email"]))
            .unwrap_or_else(|| "TIDAL user".to_string()))
    }

    fn library(&self) -> Result<Vec<StreamCollection>, Error> {
        let (uid, cc) = self.ensure_meta()?;
        let mut out = vec![StreamCollection {
            platform: Platform::Tidal,
            kind: CollectionKind::Liked,
            id: "me".to_string(),
            name: "My Tracks".to_string(),
            subtitle: None,
            art: None,
            count: None,
            url: Some("https://tidal.com/my-collection/tracks".to_string()),
            locked: false,
        }];
        let mut seen = HashSet::new();

        // Own playlists
        let mut offset = 0usize;
        for _ in 0..20 {
            let json = self.get_v1(
                &format!("/users/{uid}/playlists"),
                &[
                    ("limit", PAGE.to_string()),
                    ("offset", offset.to_string()),
                    ("countryCode", cc.clone()),
                ],
            )?;
            let items = json["items"].as_array().cloned().unwrap_or_default();
            for item in &items {
                if let Some(p) = Self::parse_playlist(item) {
                    if seen.insert(p.id.clone()) {
                        out.push(p);
                    }
                }
            }
            let total = json["totalNumberOfItems"].as_u64();
            offset += items.len();
            if items.is_empty() || total.map(|t| (offset as u64) >= t).unwrap_or(true) {
                break;
            }
        }

        // Favourite playlists of others
        match self.get_v1(
            &format!("/users/{uid}/favorites/playlists"),
            &[
                ("limit", PAGE.to_string()),
                ("offset", "0".to_string()),
                ("countryCode", cc),
            ],
        ) {
            Ok(json) => {
                for item in json["items"].as_array().into_iter().flatten() {
                    if let Some(p) = Self::parse_playlist(item) {
                        if seen.insert(p.id.clone()) {
                            out.push(p);
                        }
                    }
                }
            }
            Err(e) => warn!("Failed loading TIDAL favourite playlists: {e}"),
        }

        Ok(out)
    }

    fn tracks(&self, kind: CollectionKind, id: &str, cursor: Option<&str>) -> Result<TrackPage, Error> {
        let (uid, cc) = self.ensure_meta()?;
        let offset = Self::offset(cursor);
        let path = match kind {
            CollectionKind::Liked => format!("/users/{uid}/favorites/tracks"),
            CollectionKind::Playlist => format!("/playlists/{id}/items"),
            CollectionKind::Album => format!("/albums/{id}/items"),
            CollectionKind::Artist => return Err(anyhow!("Use artist albums")),
        };
        let json = self.get_v1(
            &path,
            &[
                ("limit", TRACK_PAGE.to_string()),
                ("offset", offset.to_string()),
                ("countryCode", cc),
            ],
        )?;
        let items = json["items"].as_array().cloned().unwrap_or_default();
        let total = json["totalNumberOfItems"].as_u64();
        let tracks = items.iter().filter_map(Self::parse_track).collect();
        Ok(TrackPage {
            tracks,
            next: Self::next_offset(offset, items.len(), total),
            total,
        })
    }

    fn artist_albums(&self, id: &str) -> Result<Vec<StreamCollection>, Error> {
        let cc = self.country_code();
        let mut out = vec![];
        let mut seen = HashSet::new();

        for filter in [None, Some("EPSANDSINGLES")] {
            let mut query = vec![
                ("limit", PAGE.to_string()),
                ("offset", "0".to_string()),
                ("countryCode", cc.clone()),
            ];
            if let Some(f) = filter {
                query.push(("filter", f.to_string()));
            }
            match self.get_v1(&format!("/artists/{id}/albums"), &query) {
                Ok(json) => {
                    for item in json["items"].as_array().into_iter().flatten() {
                        if let Some(album) = Self::parse_album(item) {
                            if seen.insert(album.id.clone()) {
                                out.push(album);
                            }
                        }
                    }
                }
                Err(e) if filter.is_some() => warn!("Failed loading TIDAL artist singles: {e}"),
                Err(e) => return Err(e),
            }
        }
        Ok(out)
    }

    fn search(&self, query: &str) -> Result<SearchResults, Error> {
        self.search_page(query, 0)
    }

    fn search_more(&self, query: &str, cursor: Option<&str>) -> Result<SearchResults, Error> {
        self.search_page(query, Self::offset(cursor))
    }

    fn search_tracks(&self, query: &str) -> Result<Vec<StreamTrack>, Error> {
        let cc = self.country_code();
        let json = self.get_v1(
            "/search",
            &[
                ("query", query.to_string()),
                ("limit", "25".to_string()),
                ("offset", "0".to_string()),
                ("types", "TRACKS".to_string()),
                ("countryCode", cc),
            ],
        )?;
        let items = json["tracks"]["items"]
            .as_array()
            .or_else(|| json["items"].as_array())
            .cloned()
            .unwrap_or_default();
        Ok(items.iter().filter_map(Self::parse_track).collect())
    }

    fn by_isrc(&self, isrc: &str) -> Result<Vec<StreamTrack>, Error> {
        let cc = self.country_code();
        let doc = self.get_v2(
            "/tracks",
            &[("filter[isrc]", isrc.to_string()), ("countryCode", cc.clone())],
        )?;
        let ids: Vec<String> = doc["data"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|r| Self::id_str(&r["id"])).take(5).collect())
            .unwrap_or_default();

        let mut tracks = vec![];
        for id in ids {
            if let Ok(json) = self.get_v1(&format!("/tracks/{id}"), &[("countryCode", cc.clone())]) {
                if let Some(t) = Self::parse_track(&json) {
                    tracks.push(t);
                }
            }
        }
        Ok(tracks)
    }

    fn track(&self, id: &str) -> Result<Option<StreamTrack>, Error> {
        let cc = self.country_code();
        let json = self.get_v1(&format!("/tracks/{id}"), &[("countryCode", cc)])?;
        Ok(Self::parse_track(&json))
    }

    fn collection(&self, kind: CollectionKind, id: &str) -> Result<StreamCollection, Error> {
        let cc = self.country_code();
        let (path, parse): (String, fn(&Value) -> Option<StreamCollection>) = match kind {
            CollectionKind::Album => (format!("/albums/{id}"), Self::parse_album),
            CollectionKind::Playlist => (format!("/playlists/{id}"), Self::parse_playlist),
            CollectionKind::Artist => (format!("/artists/{id}"), Self::parse_artist),
            CollectionKind::Liked => return Err(anyhow!("Not a link")),
        };
        let json = self.get_v1(&path, &[("countryCode", cc)])?;
        parse(&json).ok_or(anyhow!("TIDAL didn't return this item"))
    }

    fn platform(&self) -> Platform {
        Platform::Tidal
    }
}

impl Tidal {
    fn search_page(&self, query: &str, offset: usize) -> Result<SearchResults, Error> {
        let cc = self.country_code();
        let limit = 25usize;
        let types = if offset == 0 {
            "TRACKS,ALBUMS,ARTISTS,PLAYLISTS"
        } else {
            "TRACKS"
        };
        let json = self.get_v1(
            "/search",
            &[
                ("query", query.to_string()),
                ("limit", limit.to_string()),
                ("offset", offset.to_string()),
                ("types", types.to_string()),
                ("countryCode", cc),
            ],
        )?;

        let track_items = json["tracks"]["items"]
            .as_array()
            .or_else(|| json["items"].as_array())
            .cloned()
            .unwrap_or_default();
        let track_total = json["tracks"]["totalNumberOfItems"]
            .as_u64()
            .or_else(|| json["totalNumberOfItems"].as_u64());

        Ok(SearchResults {
            tracks: track_items.iter().filter_map(Self::parse_track).collect(),
            albums: json["albums"]["items"]
                .as_array()
                .map(|a| a.iter().filter_map(Self::parse_album).collect())
                .unwrap_or_default(),
            artists: json["artists"]["items"]
                .as_array()
                .map(|a| a.iter().filter_map(Self::parse_artist).collect())
                .unwrap_or_default(),
            playlists: json["playlists"]["items"]
                .as_array()
                .map(|a| a.iter().filter_map(Self::parse_playlist).collect())
                .unwrap_or_default(),
            next: Self::next_offset(offset, track_items.len(), track_total),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_v1_track() {
        let json: Value = serde_json::from_str(
            r#"{
            "item": {
                "id": 77646168,
                "title": "Tadow",
                "version": "Live",
                "duration": 301,
                "isrc": "QM24S1703810",
                "explicit": false,
                "url": "https://tidal.com/browse/track/77646168",
                "artists": [{"name": "Masego"}, {"name": "FKJ"}],
                "album": {
                    "id": 77646150,
                    "title": "Lady Lady",
                    "cover": "a1b2c3d4-e5f6-7890-abcd-ef1234567890"
                }
            }
        }"#,
        )
        .unwrap();

        let track = Tidal::parse_track(&json).unwrap();
        assert_eq!(track.id, "77646168");
        assert_eq!(track.title, "Tadow (Live)");
        assert_eq!(track.artists, vec!["Masego", "FKJ"]);
        assert_eq!(track.album.as_deref(), Some("Lady Lady"));
        assert_eq!(track.album_id.as_deref(), Some("77646150"));
        assert_eq!(track.duration, Some(301_000));
        assert_eq!(track.isrc.as_deref(), Some("QM24S1703810"));
        assert_eq!(
            track.art.as_deref(),
            Some("https://resources.tidal.com/images/a1b2c3d4/e5f6/7890/abcd/ef1234567890/640x640.jpg")
        );
    }

    #[test]
    fn parse_bts_and_dash() {
        let bts = r#"{"mimeType":"audio/flac","codecs":"flac","encryptionType":"NONE","urls":["https://audio.tidal.com/test.flac"]}"#;
        let info = parse_bts_manifest(bts, "123".into(), "LOSSLESS".into()).unwrap();
        assert!(is_playable_info(&info));
        assert_eq!(info.mime_type.as_deref(), Some("audio/flac"));
        assert_eq!(info.urls, vec!["https://audio.tidal.com/test.flac"]);

        let dash_segmented = r#"<MPD><Period><AdaptationSet mimeType="audio/mp4"><Representation codecs="mp4a.40.2"><SegmentTemplate media="seg_$Number$.m4s"/></Representation></AdaptationSet></Period></MPD>"#;
        let dash_info = parse_dash_manifest(dash_segmented, "123".into(), "HI_RES_LOSSLESS".into());
        assert!(!is_playable_info(&dash_info));
        assert_eq!(dash_info.mime_type.as_deref(), Some("audio/mp4"));
        assert_eq!(dash_info.codecs.as_deref(), Some("mp4a.40.2"));
    }

    #[test]
    fn default_credentials_fallback() {
        let auth = PlatformAuth::default();
        let (id, secret) = effective_credentials(&auth);
        assert_eq!(id, config::TIDAL_CLIENT_ID);
        assert_eq!(secret, config::TIDAL_CLIENT_SECRET);
    }
}
