//! Spotify Web API (Development Mode rules since February 2026: `/playlists/{id}/items`, search limit 10, no batch lookups)

use anyhow::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::oauth::OAuthConfig;
use crate::{s, CollectionKind, Platform, Provider, SearchResults, Session, StreamCollection, StreamTrack, TrackPage};

const API: &str = "https://api.spotify.com/v1";
const PAGE: usize = 50;

pub static OAUTH: OAuthConfig = OAuthConfig {
    auth_url: "https://accounts.spotify.com/authorize",
    token_url: "https://accounts.spotify.com/api/token",
    scopes: "user-read-private playlist-read-private playlist-read-collaborative user-library-read user-read-playback-state user-modify-playback-state",
    extra: &[],
    send_secret: false,
};

pub struct Spotify {
    pub session: Session,
}

impl Spotify {
    fn get(&self, url: &str, query: &[(&str, String)]) -> Result<Value, Error> {
        self.session.get(API, url, query, None)
    }

    fn image(v: &Value) -> Option<String> {
        s(&v["images"][0]["url"])
    }

    fn parse_track(v: &Value, album_art: Option<&str>) -> Option<StreamTrack> {
        // Local files and episodes don't have ids
        let id = s(&v["id"])?;
        if v["type"].as_str().map(|t| t != "track").unwrap_or(false) {
            return None;
        }
        Some(StreamTrack {
            platform: Platform::Spotify,
            title: s(&v["name"]).unwrap_or_default(),
            artists: v["artists"]
                .as_array()
                .map(|a| a.iter().filter_map(|a| s(&a["name"])).collect())
                .unwrap_or_default(),
            album: s(&v["album"]["name"]),
            album_id: s(&v["album"]["id"]),
            duration: v["duration_ms"].as_u64(),
            isrc: s(&v["external_ids"]["isrc"]),
            url: s(&v["external_urls"]["spotify"]).unwrap_or_else(|| format!("https://open.spotify.com/track/{id}")),
            art: Self::image(&v["album"]).or(album_art.map(String::from)),
            explicit: v["explicit"].as_bool().unwrap_or(false),
            id,
        })
    }

    fn parse_collection(v: &Value, kind: CollectionKind) -> Option<StreamCollection> {
        let id = s(&v["id"])?;
        let subtitle = match kind {
            CollectionKind::Playlist => s(&v["owner"]["display_name"]),
            CollectionKind::Album => v["artists"]
                .as_array()
                .map(|a| a.iter().filter_map(|a| s(&a["name"])).collect::<Vec<_>>().join(", ")),
            _ => None,
        };
        Some(StreamCollection {
            platform: Platform::Spotify,
            kind,
            name: s(&v["name"]).unwrap_or_default(),
            subtitle,
            art: Self::image(v),
            // Playlist `tracks` was renamed to `items` in 2026
            count: v["items"]["total"]
                .as_u64()
                .or(v["tracks"]["total"].as_u64())
                .or(v["total_tracks"].as_u64()),
            url: s(&v["external_urls"]["spotify"]),
            locked: false,
            id,
        })
    }

    fn offset(cursor: Option<&str>) -> usize {
        cursor.and_then(|c| c.parse().ok()).unwrap_or(0)
    }

    fn next(json: &Value, offset: usize, count: usize) -> Option<String> {
        (!json["next"].is_null()).then(|| (offset + count).to_string())
    }
}

/// Playback on the user's Spotify app (Connect), requires Premium
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", tag = "command")]
pub enum PlayerCommand {
    State,
    /// List devices (in `PlayerState.devices`)
    Devices,
    /// `device`: play there, otherwise the active / first device
    Play {
        uri: String,
        device: Option<String>,
    },
    /// Move playback to a device
    Transfer {
        device: String,
        play: bool,
    },
    Resume,
    Pause,
    Next,
    Previous,
    Seek {
        position: u64,
    },
    Volume {
        volume: u8,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub playing: bool,
    /// ms
    pub position: u64,
    pub track: Option<StreamTrack>,
    pub device: Option<String>,
    pub device_id: Option<String>,
    pub volume: Option<u64>,
    pub devices: Option<Vec<Device>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    /// Computer, Smartphone, Speaker, ...
    pub kind: String,
    pub active: bool,
}

impl Spotify {
    fn player_request(
        &self,
        method: reqwest::Method,
        url: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
    ) -> Result<Value, Error> {
        self.session.request(method, API, url, query, None, body).map_err(|e| {
            let msg = e.to_string();
            if msg.contains("PREMIUM_REQUIRED") || msg.contains("Premium required") {
                anyhow!("Playing in the Spotify app requires Spotify Premium, use the embedded player instead")
            } else if msg.contains("NO_ACTIVE_DEVICE") || msg.contains("(404)") {
                anyhow!("No Spotify app found, open Spotify on this computer or your phone and try again")
            } else {
                e
            }
        })
    }

    /// Devices that can be controlled
    pub fn devices(&self) -> Result<Vec<Device>, Error> {
        let json = self.player_request(reqwest::Method::GET, "/me/player/devices", &[], None)?;
        Ok(json["devices"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|d| !d["is_restricted"].as_bool().unwrap_or(false))
            .filter_map(|d| {
                Some(Device {
                    id: s(&d["id"])?,
                    name: s(&d["name"]).unwrap_or_default(),
                    kind: s(&d["type"]).unwrap_or_default(),
                    active: d["is_active"].as_bool().unwrap_or(false),
                })
            })
            .collect())
    }

    /// Device to play on: the wanted one if available, else the active one, else the first
    fn device(&self, wanted: Option<&str>) -> Result<String, Error> {
        let devices = self.devices()?;
        let device = devices
            .iter()
            .find(|d| Some(d.id.as_str()) == wanted)
            .or(devices.iter().find(|d| d.active))
            .or(devices.first())
            .ok_or(anyhow!(
                "No Spotify app found, open Spotify on this computer or your phone and try again"
            ))?;
        Ok(device.id.clone())
    }

    pub fn player(&self, command: PlayerCommand) -> Result<PlayerState, Error> {
        use reqwest::Method;
        match &command {
            PlayerCommand::State | PlayerCommand::Devices => {}
            PlayerCommand::Play { uri, device } => {
                let device = self.device(device.as_deref())?;
                self.player_request(
                    Method::PUT,
                    "/me/player/play",
                    &[("device_id", device)],
                    Some(&serde_json::json!({ "uris": [uri] })),
                )?;
            }
            PlayerCommand::Transfer { device, play } => {
                self.player_request(
                    Method::PUT,
                    "/me/player",
                    &[],
                    Some(&serde_json::json!({ "device_ids": [device], "play": play })),
                )?;
            }
            PlayerCommand::Resume => {
                self.player_request(Method::PUT, "/me/player/play", &[], None)?;
            }
            PlayerCommand::Pause => {
                self.player_request(Method::PUT, "/me/player/pause", &[], None)?;
            }
            PlayerCommand::Next => {
                self.player_request(Method::POST, "/me/player/next", &[], None)?;
            }
            PlayerCommand::Previous => {
                self.player_request(Method::POST, "/me/player/previous", &[], None)?;
            }
            PlayerCommand::Seek { position } => {
                self.player_request(
                    Method::PUT,
                    "/me/player/seek",
                    &[("position_ms", position.to_string())],
                    None,
                )?;
            }
            PlayerCommand::Volume { volume } => {
                self.player_request(
                    Method::PUT,
                    "/me/player/volume",
                    &[("volume_percent", volume.min(&100).to_string())],
                    None,
                )?;
            }
        }
        // Commands are applied asynchronously by the device
        let devices = match command {
            PlayerCommand::Devices => Some(self.devices()?),
            _ => None,
        };
        if !matches!(command, PlayerCommand::State | PlayerCommand::Devices) {
            std::thread::sleep(std::time::Duration::from_millis(350));
        }
        // 204 = nothing playing
        let json = self.player_request(Method::GET, "/me/player", &[], None)?;
        if json.is_null() {
            return Ok(PlayerState {
                devices,
                ..Default::default()
            });
        }
        Ok(PlayerState {
            playing: json["is_playing"].as_bool().unwrap_or(false),
            position: json["progress_ms"].as_u64().unwrap_or(0),
            track: Self::parse_track(&json["item"], None),
            device: s(&json["device"]["name"]),
            device_id: s(&json["device"]["id"]),
            volume: json["device"]["volume_percent"].as_u64(),
            devices,
        })
    }
}

impl Provider for Spotify {
    fn user(&self) -> Result<String, Error> {
        let me = self.get("/me", &[])?;
        Ok(s(&me["display_name"])
            .or(s(&me["id"]))
            .unwrap_or_else(|| "Spotify user".to_string()))
    }

    fn library(&self) -> Result<Vec<StreamCollection>, Error> {
        let mut out = vec![StreamCollection {
            platform: Platform::Spotify,
            kind: CollectionKind::Liked,
            id: "liked".to_string(),
            name: "Liked Songs".to_string(),
            subtitle: None,
            art: None,
            count: None,
            url: Some("https://open.spotify.com/collection/tracks".to_string()),
            locked: false,
        }];
        // Since 2026 only items of own / collaborative playlists can be read
        let me = s(&self.get("/me", &[])?["id"]).unwrap_or_default();
        let mut offset = 0;
        loop {
            let json = self.get(
                "/me/playlists",
                &[("limit", PAGE.to_string()), ("offset", offset.to_string())],
            )?;
            let items = json["items"].as_array().cloned().unwrap_or_default();
            out.extend(items.iter().filter_map(|p| {
                Self::parse_collection(p, CollectionKind::Playlist).map(|mut c| {
                    c.locked = s(&p["owner"]["id"]).as_deref() != Some(me.as_str())
                        && !p["collaborative"].as_bool().unwrap_or(false);
                    c
                })
            }));
            if json["next"].is_null() || items.is_empty() || offset > 2000 {
                break;
            }
            offset += items.len();
        }
        Ok(out)
    }

    fn tracks(&self, kind: CollectionKind, id: &str, cursor: Option<&str>) -> Result<TrackPage, Error> {
        let offset = Self::offset(cursor);
        let query = [("limit", PAGE.to_string()), ("offset", offset.to_string())];
        match kind {
            CollectionKind::Liked | CollectionKind::Playlist => {
                let url = match kind {
                    CollectionKind::Liked => "/me/tracks".to_string(),
                    _ => format!("/playlists/{id}/items"),
                };
                let json = self.get(&url, &query).map_err(|e| match kind == CollectionKind::Playlist && e.to_string().contains("(403)") {
                    true => anyhow!("Spotify only allows reading the tracks of playlists you own or collaborate on (Development Mode rule since 2026). Open it in Spotify or copy it to your own playlist."),
                    false => e,
                })?;
                let items = json["items"].as_array().cloned().unwrap_or_default();
                // Playlist items moved from `track` to `item` in 2026
                let tracks = items
                    .iter()
                    .filter_map(|i| {
                        Self::parse_track(if i["item"].is_object() { &i["item"] } else { &i["track"] }, None)
                    })
                    .collect();
                Ok(TrackPage {
                    tracks,
                    next: Self::next(&json, offset, items.len()),
                    total: json["total"].as_u64(),
                })
            }
            CollectionKind::Album => {
                // Album track list has no album / ISRC, take art from album
                let album = self.get(&format!("/albums/{id}"), &[])?;
                let art = Self::image(&album);
                let json = self.get(&format!("/albums/{id}/tracks"), &query)?;
                let items = json["items"].as_array().cloned().unwrap_or_default();
                let tracks = items
                    .iter()
                    .filter_map(|t| {
                        Self::parse_track(t, art.as_deref()).map(|mut t| {
                            t.album = s(&album["name"]);
                            t.album_id = Some(id.to_string());
                            t
                        })
                    })
                    .collect();
                Ok(TrackPage {
                    tracks,
                    next: Self::next(&json, offset, items.len()),
                    total: json["total"].as_u64(),
                })
            }
            CollectionKind::Artist => Err(anyhow!("Use artist albums")),
        }
    }

    /// Development Mode allows at most 10 per page
    fn artist_albums(&self, id: &str) -> Result<Vec<StreamCollection>, Error> {
        let mut out = vec![];
        for page in 0..10 {
            let json = self.get(
                &format!("/artists/{id}/albums"),
                &[
                    ("limit", "10".to_string()),
                    ("offset", (page * 10).to_string()),
                    ("include_groups", "album,single,compilation".to_string()),
                ],
            )?;
            out.extend(
                json["items"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|a| Self::parse_collection(a, CollectionKind::Album))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default(),
            );
            if json["next"].is_null() {
                break;
            }
        }
        Ok(out)
    }

    fn search(&self, query: &str) -> Result<SearchResults, Error> {
        let json = self.get(
            "/search",
            &[
                ("q", query.to_string()),
                ("type", "track,album,artist,playlist".to_string()),
                ("limit", "10".to_string()),
            ],
        )?;
        let list = |key: &str| json[key]["items"].as_array().cloned().unwrap_or_default();
        Ok(SearchResults {
            tracks: list("tracks")
                .iter()
                .filter_map(|t| Self::parse_track(t, None))
                .collect(),
            albums: list("albums")
                .iter()
                .filter_map(|a| Self::parse_collection(a, CollectionKind::Album))
                .collect(),
            artists: list("artists")
                .iter()
                .filter_map(|a| Self::parse_collection(a, CollectionKind::Artist))
                .collect(),
            playlists: list("playlists")
                .iter()
                .filter_map(|p| Self::parse_collection(p, CollectionKind::Playlist))
                .collect(),
            next: None,
        })
    }

    fn search_tracks(&self, query: &str) -> Result<Vec<StreamTrack>, Error> {
        let json = self.get(
            "/search",
            &[
                ("q", query.to_string()),
                ("type", "track".to_string()),
                ("limit", "10".to_string()),
            ],
        )?;
        Ok(json["tracks"]["items"]
            .as_array()
            .map(|a| a.iter().filter_map(|t| Self::parse_track(t, None)).collect())
            .unwrap_or_default())
    }

    fn by_isrc(&self, isrc: &str) -> Result<Vec<StreamTrack>, Error> {
        let tracks = self.search_tracks(&format!("isrc:{isrc}"))?;
        Ok(tracks
            .into_iter()
            .filter(|t| t.isrc.as_deref().map(|i| i.eq_ignore_ascii_case(isrc)).unwrap_or(true))
            .collect())
    }

    fn track(&self, id: &str) -> Result<Option<StreamTrack>, Error> {
        Ok(Self::parse_track(&self.get(&format!("/tracks/{id}"), &[])?, None))
    }

    fn collection(&self, kind: CollectionKind, id: &str) -> Result<StreamCollection, Error> {
        let url = match kind {
            CollectionKind::Album => format!("/albums/{id}"),
            CollectionKind::Playlist => format!("/playlists/{id}"),
            CollectionKind::Artist => format!("/artists/{id}"),
            CollectionKind::Liked => return Err(anyhow!("Not a link")),
        };
        Self::parse_collection(&self.get(&url, &[])?, kind).ok_or(anyhow!("Spotify didn't return this item"))
    }

    fn platform(&self) -> Platform {
        Platform::Spotify
    }
}
