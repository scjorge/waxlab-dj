//! YouTube Data API v3. Search costs 100 quota units (10 000 per day by default), lists cost 1.
//! Without login only search works: with an API key through the Data API, without one through
//! the search youtube.com itself uses (no key or quota, but unofficial and can't filter out
//! videos that don't allow embedding).

use anyhow::Error;
use serde_json::{json, Value};

use crate::oauth::OAuthConfig;
use crate::{
    parse_iso_duration, s, CollectionKind, Platform, Provider, SearchResults, Session, StreamCollection, StreamTrack,
    TrackPage,
};

const API: &str = "https://www.googleapis.com/youtube/v3";
const WEB_SEARCH: &str = "https://www.youtube.com/youtubei/v1/search?prettyPrint=false";
const WEB_PLAYER: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
/// youtube.com web client
const WEB_CLIENT_VERSION: &str = "2.20250101.00.00";

pub static OAUTH: OAuthConfig = OAuthConfig {
    auth_url: "https://accounts.google.com/o/oauth2/v2/auth",
    token_url: "https://oauth2.googleapis.com/token",
    scopes: "https://www.googleapis.com/auth/youtube.readonly",
    // Refresh token is only returned with offline access
    extra: &[("access_type", "offline"), ("prompt", "consent")],
    send_secret: true,
};

const IOS_UA: &str = "com.google.ios.youtube/20.10.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)";
const ANDROID_VR_UA: &str = "com.google.android.apps.youtube.vr.oculus/1.57.29 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip";

fn fetch_visitor_data() -> Option<String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .ok()?;
    let text = client
        .get("https://www.youtube.com/sw.js_data")
        .send()
        .ok()?
        .text()
        .ok()?;
    let trimmed = text.strip_prefix(")]}'").unwrap_or(&text).trim();
    let json: Value = serde_json::from_str(trimmed).ok()?;
    json[0][2][0][0][13].as_str().map(String::from)
}

fn try_player_audio(
    video_id: &str,
    client_ctx: Value,
    ua: &'static str,
    client_name_id: &str,
    client_version: &str,
    visitor_data: Option<&str>,
) -> Result<Option<(String, String, &'static str)>, Error> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(ua)
        .timeout(std::time::Duration::from_secs(20))
        .build()?;
    let mut req = client
        .post(WEB_PLAYER)
        .header("X-YouTube-Client-Name", client_name_id)
        .header("X-YouTube-Client-Version", client_version);
    if let Some(vd) = visitor_data {
        req = req.header("X-Goog-Visitor-Id", vd);
    }
    let resp = req
        .json(&json!({
            "context": { "client": client_ctx },
            "videoId": video_id,
            "contentCheckOk": true,
            "racyCheckOk": true
        }))
        .send()
        .map_err(|e| anyhow!("Can't reach YouTube: {}", crate::network_error(&e)))?;

    if !resp.status().is_success() {
        return Err(anyhow!("YouTube player returned HTTP {}", resp.status()));
    }
    let json: Value = resp.json()?;
    let Some(formats) = json["streamingData"]["adaptiveFormats"].as_array() else {
        if let Some(reason) = s(&json["playabilityStatus"]["reason"]) {
            return Err(anyhow!("YouTube: {reason}"));
        }
        return Ok(None);
    };
    let mut audio: Vec<&Value> = formats
        .iter()
        .filter(|f| {
            f["mimeType"]
                .as_str()
                .map(|m| m.starts_with("audio/") && f["url"].as_str().is_some())
                .unwrap_or(false)
        })
        .collect();
    // Prefer audio/mp4 (.m4a, natively taggable in QuickTag) then highest bitrate
    audio.sort_by_key(|f| {
        let is_mp4 = f["mimeType"].as_str().map(|m| m.contains("audio/mp4")).unwrap_or(false);
        let br = f["bitrate"].as_u64().unwrap_or(0);
        (std::cmp::Reverse(is_mp4), std::cmp::Reverse(br))
    });
    let Some(best) = audio.first() else {
        return Ok(None);
    };
    let Some(url) = best["url"].as_str().map(String::from) else {
        return Ok(None);
    };
    let mime = best["mimeType"].as_str().unwrap_or("");
    let ext = if mime.contains("audio/mp4") { "m4a" } else { "webm" }.to_string();
    Ok(Some((url, ext, ua)))
}

/// Extract a direct audio-only stream `(url, ext, user_agent)` via YouTube IOS / ANDROID_VR innertube player (yt-dlp pattern)
pub fn resolve_audio_url(video_id: &str) -> Result<Option<(String, String, &'static str)>, Error> {
    let visitor = fetch_visitor_data();
    let mut ios_ctx = json!({
        "clientName": "IOS",
        "clientVersion": "20.10.4",
        "deviceMake": "Apple",
        "deviceModel": "iPhone16,2",
        "osName": "iPhone",
        "osVersion": "18.3.2.22D82"
    });
    if let Some(ref vd) = visitor {
        ios_ctx["visitorData"] = json!(vd);
    }
    match try_player_audio(video_id, ios_ctx, IOS_UA, "5", "20.10.4", visitor.as_deref()) {
        Ok(Some(res)) => return Ok(Some(res)),
        Ok(None) | Err(_) => {}
    }

    let mut vr_ctx = json!({
        "clientName": "ANDROID_VR",
        "clientVersion": "1.57.29",
        "deviceMake": "Oculus",
        "deviceModel": "Quest 3",
        "osName": "Android",
        "osVersion": "12L",
        "androidSdkVersion": 32
    });
    if let Some(ref vd) = visitor {
        vr_ctx["visitorData"] = json!(vd);
    }
    try_player_audio(video_id, vr_ctx, ANDROID_VR_UA, "28", "1.57.29", visitor.as_deref())
}

pub struct YouTube {
    pub session: Session,
}

/// Check API key with a cheap request (1 quota unit)
pub fn validate_api_key(key: &str) -> Result<(), Error> {
    let response = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()?
        .get(format!("{API}/videos"))
        .query(&[("part", "id"), ("id", "dQw4w9WgXcQ"), ("key", key)])
        .send()
        .map_err(|e| anyhow!("Can't reach YouTube: {}", crate::network_error(&e)))?;
    let status = response.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(());
    }
    let body = response.text().unwrap_or_default();
    Err(match status {
        _ if body.contains("API_KEY_INVALID") || body.contains("keyInvalid") => anyhow!("Invalid API key, copy it again from Google Cloud Console → Credentials"),
        _ if body.contains("accessNotConfigured") || body.contains("SERVICE_DISABLED") => anyhow!("YouTube Data API v3 is not enabled in the Google Cloud project of this key"),
        _ if body.contains("API_KEY_HTTP_REFERRER_BLOCKED") || body.contains("REFERRER") => anyhow!("The key is restricted to websites (HTTP referrers), OneTagger calls the API from the desktop. Remove the application restriction or use \"None\""),
        _ if body.contains("API_KEY_SERVICE_BLOCKED") => anyhow!("The key's API restrictions don't allow YouTube Data API v3"),
        _ if body.contains("quotaExceeded") => anyhow!("The daily quota of this key is used up, try again tomorrow"),
        _ => anyhow!("YouTube rejected the key ({status}): {}", Session::error_message(&body)),
    })
}

impl YouTube {
    fn get(&self, url: &str, query: &[(&str, String)]) -> Result<Value, Error> {
        self.session.get(API, url, query, None)
    }

    fn require_user(&self) -> Result<(), Error> {
        match self.session.has_user() {
            true => Ok(()),
            false => Err(anyhow!("YouTube without login only allows search")),
        }
    }

    fn thumbnail(snippet: &Value) -> Option<String> {
        s(&snippet["thumbnails"]["medium"]["url"]).or(s(&snippet["thumbnails"]["default"]["url"]))
    }

    fn parse_playlist(p: &Value) -> Option<StreamCollection> {
        let id = s(&p["id"])?;
        Some(StreamCollection {
            platform: Platform::Youtube,
            kind: CollectionKind::Playlist,
            name: s(&p["snippet"]["title"]).unwrap_or_default(),
            subtitle: s(&p["snippet"]["channelTitle"]),
            art: Self::thumbnail(&p["snippet"]),
            count: p["contentDetails"]["itemCount"].as_u64(),
            url: Some(format!("https://www.youtube.com/playlist?list={id}")),
            locked: false,
            id,
        })
    }

    /// Video resource to track
    fn parse_video(v: &Value) -> Option<StreamTrack> {
        let id = s(&v["id"]).or(s(&v["id"]["videoId"]))?;
        let snippet = &v["snippet"];
        Some(Self::video_track(
            id,
            &s(&snippet["title"]).unwrap_or_default(),
            &s(&snippet["channelTitle"]).unwrap_or_default(),
            v["contentDetails"]["duration"].as_str().and_then(parse_iso_duration),
            Self::thumbnail(snippet),
        ))
    }

    /// "Artist - Topic" channels (YouTube Music) have clean titles, otherwise try "Artist - Title" format
    fn video_track(id: String, raw: &str, channel: &str, duration: Option<u64>, art: Option<String>) -> StreamTrack {
        let (artists, title) = match channel.strip_suffix(" - Topic") {
            Some(artist) => (vec![artist.to_string()], raw.to_string()),
            None => match raw.split_once(" - ") {
                Some((artist, title)) => (vec![artist.trim().to_string()], title.trim().to_string()),
                None => (vec![channel.to_string()], raw.to_string()),
            },
        };
        StreamTrack {
            platform: Platform::Youtube,
            title,
            artists,
            album: None,
            album_id: None,
            duration,
            isrc: None,
            url: format!("https://www.youtube.com/watch?v={id}"),
            art: Some(art.unwrap_or_else(|| format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"))),
            explicit: false,
            id,
        }
    }

    /// videoRenderer of youtube.com search results
    fn parse_web_video(v: &Value) -> Option<StreamTrack> {
        let id = s(&v["videoId"])?;
        let text = |v: &Value| {
            s(&v["simpleText"]).or_else(|| {
                v["runs"]
                    .as_array()
                    .map(|r| r.iter().filter_map(|r| s(&r["text"])).collect())
            })
        };
        Some(Self::video_track(
            id,
            &text(&v["title"]).unwrap_or_default(),
            &text(&v["ownerText"]).or(text(&v["longBylineText"])).unwrap_or_default(),
            text(&v["lengthText"]).as_deref().and_then(parse_clock),
            None,
        ))
    }

    /// Request to youtube.com's own API (web client)
    fn web_request(url: &str, mut body: Value) -> Result<Value, Error> {
        // No language / region: YouTube picks them like for the user's browser (by IP)
        body["context"] = json!({ "client": { "clientName": "WEB", "clientVersion": WEB_CLIENT_VERSION } });
        let response = reqwest::blocking::Client::builder()
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36")
            .timeout(std::time::Duration::from_secs(30))
            .build()?
            .post(url)
            .json(&body)
            .send()
            .map_err(|e| anyhow!("Can't reach YouTube: {}", crate::network_error(&e)))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(anyhow!(
                "YouTube request failed ({status}), try again later or add an API key in Connection settings"
            ));
        }
        response
            .json()
            .map_err(|_| anyhow!("YouTube returned something unexpected, add an API key in Connection settings"))
    }

    /// Video by id without API key
    fn web_video(id: &str) -> Result<Option<StreamTrack>, Error> {
        let json = Self::web_request(WEB_PLAYER, json!({ "videoId": id }))?;
        let v = &json["videoDetails"];
        let Some(id) = s(&v["videoId"]) else { return Ok(None) };
        Ok(Some(Self::video_track(
            id,
            &s(&v["title"]).unwrap_or_default(),
            &s(&v["author"]).unwrap_or_default(),
            v["lengthSeconds"]
                .as_str()
                .and_then(|l| l.parse::<u64>().ok())
                .map(|l| l * 1000),
            None,
        )))
    }

    /// Search like youtube.com (videos of the page, without shorts / channels / playlists).
    /// `videos_only` filter for matching. Next page with the continuation token.
    fn web_search(
        &self,
        query: &str,
        videos_only: bool,
        cursor: Option<&str>,
    ) -> Result<(Vec<StreamTrack>, Option<String>), Error> {
        let body = match cursor {
            Some(token) => json!({ "continuation": token }),
            None if videos_only => json!({ "query": query, "params": "EgIQAQ==" }),
            None => json!({ "query": query }),
        };
        let json = Self::web_request(WEB_SEARCH, body)?;
        let mut renderers = vec![];
        collect_renderers(&json, "videoRenderer", &mut renderers);
        let mut continuations = vec![];
        collect_renderers(&json, "continuationItemRenderer", &mut continuations);
        let next = continuations
            .iter()
            .filter_map(|c| s(&c["continuationEndpoint"]["continuationCommand"]["token"]))
            .last();
        Ok((renderers.into_iter().filter_map(Self::parse_web_video).collect(), next))
    }

    /// Full video resources (with duration) for ids, keeps order
    fn videos(&self, ids: &[String]) -> Result<Vec<StreamTrack>, Error> {
        let mut out = vec![];
        for chunk in ids.chunks(50) {
            let json = self.get(
                "/videos",
                &[("part", "snippet,contentDetails".to_string()), ("id", chunk.join(","))],
            )?;
            let items = json["items"].as_array().cloned().unwrap_or_default();
            for id in chunk {
                if let Some(t) = items
                    .iter()
                    .find(|v| v["id"].as_str() == Some(id))
                    .and_then(Self::parse_video)
                {
                    out.push(t);
                }
            }
        }
        Ok(out)
    }

    /// `browse`: search shown in the app, all of YouTube like youtube.com, paged (with an API key
    /// only videos that play outside YouTube). Otherwise matching: music videos, first page.
    fn search_videos(
        &self,
        query: &str,
        browse: bool,
        cursor: Option<&str>,
    ) -> Result<(Vec<StreamTrack>, Option<String>), Error> {
        if self.session.anonymous {
            let (tracks, next) = self.web_search(query, !browse, cursor)?;
            return Ok(match browse {
                true => (tracks, next),
                false => (tracks.into_iter().take(10).collect(), None),
            });
        }
        let mut params = vec![
            ("part", "snippet".to_string()),
            ("type", "video".to_string()),
            ("maxResults", if browse { "20" } else { "10" }.to_string()),
            ("q", query.to_string()),
        ];
        match browse {
            true => params.extend([
                ("videoEmbeddable", "true".to_string()),
                ("videoSyndicated", "true".to_string()),
            ]),
            false => params.push(("videoCategoryId", "10".to_string())),
        }
        if let Some(token) = cursor {
            params.push(("pageToken", token.to_string()));
        }
        let json = self.get("/search", &params)?;
        let ids: Vec<String> = json["items"]
            .as_array()
            .map(|a| a.iter().filter_map(|i| s(&i["id"]["videoId"])).collect())
            .unwrap_or_default();
        Ok((self.videos(&ids)?, s(&json["nextPageToken"]).filter(|_| browse)))
    }
}

/// Find objects under `key` anywhere in the tree
fn collect_renderers<'a>(v: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            for (k, child) in map {
                if k == key {
                    out.push(child);
                } else {
                    collect_renderers(child, key, out);
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|i| collect_renderers(i, key, out)),
        _ => {}
    }
}

/// "3:45" / "1:02:03" to ms
fn parse_clock(input: &str) -> Option<u64> {
    input
        .trim()
        .split(':')
        .try_fold(0u64, |acc, part| part.parse::<u64>().ok().map(|n| acc * 60 + n))
        .map(|s| s * 1000)
}

impl Provider for YouTube {
    fn user(&self) -> Result<String, Error> {
        let json = self.get(
            "/channels",
            &[("part", "snippet".to_string()), ("mine", "true".to_string())],
        )?;
        Ok(s(&json["items"][0]["snippet"]["title"]).unwrap_or_else(|| "YouTube user".to_string()))
    }

    fn library(&self) -> Result<Vec<StreamCollection>, Error> {
        self.require_user()?;
        let mut out = vec![StreamCollection {
            platform: Platform::Youtube,
            kind: CollectionKind::Liked,
            id: "liked".to_string(),
            name: "Liked videos".to_string(),
            subtitle: None,
            art: None,
            count: None,
            url: Some("https://www.youtube.com/playlist?list=LL".to_string()),
            locked: false,
        }];
        let mut page: Option<String> = None;
        for _ in 0..10 {
            let mut query = vec![
                ("part", "snippet,contentDetails".to_string()),
                ("mine", "true".to_string()),
                ("maxResults", "50".to_string()),
            ];
            if let Some(p) = &page {
                query.push(("pageToken", p.clone()));
            }
            let json = self.get("/playlists", &query)?;
            out.extend(
                json["items"]
                    .as_array()
                    .map(|a| a.iter().filter_map(Self::parse_playlist).collect::<Vec<_>>())
                    .unwrap_or_default(),
            );
            page = s(&json["nextPageToken"]);
            if page.is_none() {
                break;
            }
        }
        Ok(out)
    }

    fn tracks(&self, kind: CollectionKind, id: &str, cursor: Option<&str>) -> Result<TrackPage, Error> {
        let mut query = vec![("maxResults", "50".to_string())];
        if let Some(c) = cursor {
            query.push(("pageToken", c.to_string()));
        }
        match kind {
            CollectionKind::Liked => {
                self.require_user()?;
                query.extend([
                    ("part", "snippet,contentDetails".to_string()),
                    ("myRating", "like".to_string()),
                ]);
                let json = self.get("/videos", &query)?;
                Ok(TrackPage {
                    tracks: json["items"]
                        .as_array()
                        .map(|a| a.iter().filter_map(Self::parse_video).collect())
                        .unwrap_or_default(),
                    next: s(&json["nextPageToken"]),
                    total: json["pageInfo"]["totalResults"].as_u64(),
                })
            }
            CollectionKind::Playlist => {
                query.extend([("part", "contentDetails".to_string()), ("playlistId", id.to_string())]);
                let json = self.get("/playlistItems", &query)?;
                let ids: Vec<String> = json["items"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|i| s(&i["contentDetails"]["videoId"])).collect())
                    .unwrap_or_default();
                Ok(TrackPage {
                    tracks: self.videos(&ids)?,
                    next: s(&json["nextPageToken"]),
                    total: json["pageInfo"]["totalResults"].as_u64(),
                })
            }
            _ => Err(anyhow!("Not supported on YouTube")),
        }
    }

    fn artist_albums(&self, _id: &str) -> Result<Vec<StreamCollection>, Error> {
        Ok(vec![])
    }

    fn search(&self, query: &str) -> Result<SearchResults, Error> {
        self.search_more(query, None)
    }

    fn search_more(&self, query: &str, cursor: Option<&str>) -> Result<SearchResults, Error> {
        let (tracks, next) = self.search_videos(query, true, cursor)?;
        Ok(SearchResults {
            tracks,
            next,
            ..Default::default()
        })
    }

    /// Matching looks at all videos
    fn search_tracks(&self, query: &str) -> Result<Vec<StreamTrack>, Error> {
        Ok(self.search_videos(query, false, None)?.0)
    }

    /// YouTube has no ISRC
    fn by_isrc(&self, _isrc: &str) -> Result<Vec<StreamTrack>, Error> {
        Ok(vec![])
    }

    fn track(&self, id: &str) -> Result<Option<StreamTrack>, Error> {
        if self.session.anonymous {
            return Self::web_video(id);
        }
        Ok(self.videos(&[id.to_string()])?.into_iter().next())
    }

    fn collection(&self, kind: CollectionKind, id: &str) -> Result<StreamCollection, Error> {
        if kind != CollectionKind::Playlist {
            return Err(anyhow!("Only video and playlist links work on YouTube"));
        }
        if self.session.anonymous {
            return Err(anyhow!(
                "Opening YouTube playlists needs an API key (Connection settings), video links work without"
            ));
        }
        let json = self.get(
            "/playlists",
            &[("part", "snippet,contentDetails".to_string()), ("id", id.to_string())],
        )?;
        json["items"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(Self::parse_playlist)
            .ok_or(anyhow!("Playlist not found or private"))
    }

    fn platform(&self) -> Platform {
        Platform::Youtube
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_titles() {
        let topic: Value = serde_json::from_str(r#"{"id": "x", "snippet": {"title": "Tadow", "channelTitle": "Masego - Topic"}, "contentDetails": {"duration": "PT5M1S"}}"#).unwrap();
        let t = YouTube::parse_video(&topic).unwrap();
        assert_eq!(
            (t.artists, t.title.as_str(), t.duration),
            (vec!["Masego".to_string()], "Tadow", Some(301_000))
        );

        let dash: Value = serde_json::from_str(r#"{"id": "y", "snippet": {"title": "Masego & FKJ - Tadow (Official Video)", "channelTitle": "MasegoVEVO"}}"#).unwrap();
        let t = YouTube::parse_video(&dash).unwrap();
        assert_eq!(
            (t.artists[0].as_str(), t.title.as_str()),
            ("Masego & FKJ", "Tadow (Official Video)")
        );
    }

    #[test]
    fn parse_web_results() {
        let json: Value = serde_json::from_str(r#"{"contents": {"list": [{"itemSectionRenderer": {"contents": [
            {"videoRenderer": {"videoId": "a", "title": {"runs": [{"text": "Daft Punk - One More Time (Official Video)"}]},
                "ownerText": {"runs": [{"text": "Daft Punk"}]}, "lengthText": {"simpleText": "5:22"}}},
            {"videoRenderer": {"videoId": "b", "title": {"runs": [{"text": "Mix"}]}, "ownerText": {"runs": [{"text": "DJ"}]}, "lengthText": {"simpleText": "1:02:03"}}}
        ]}}]}}"#).unwrap();
        let mut found = vec![];
        collect_renderers(&json, "videoRenderer", &mut found);
        let tracks: Vec<StreamTrack> = found.into_iter().filter_map(YouTube::parse_web_video).collect();
        assert_eq!(
            (
                tracks[0].artists[0].as_str(),
                tracks[0].title.as_str(),
                tracks[0].duration
            ),
            ("Daft Punk", "One More Time (Official Video)", Some(322_000))
        );
        assert_eq!(tracks[1].duration, Some(3_723_000));
        assert_eq!(tracks[1].art.as_deref(), Some("https://i.ytimg.com/vi/b/mqdefault.jpg"));
    }

    /// Hits youtube.com: cargo test -p onetagger-stream -- --ignored
    #[test]
    #[ignore]
    fn live_web_search() {
        let session = Session {
            platform: Platform::Youtube,
            client: reqwest::blocking::Client::new(),
            api_key: None,
            anonymous: true,
        };
        let youtube = YouTube { session };
        let first = youtube.search("daft punk one more time").unwrap();
        assert!(!first.tracks.is_empty());
        for t in &first.tracks {
            println!("{} | {} | {:?} | {}", t.artists.join(", "), t.title, t.duration, t.url);
        }
        let second = youtube
            .search_more("daft punk one more time", first.next.as_deref())
            .unwrap();
        println!("page 1: {}, page 2: {}", first.tracks.len(), second.tracks.len());
        assert!(!second.tracks.is_empty());
    }
}
