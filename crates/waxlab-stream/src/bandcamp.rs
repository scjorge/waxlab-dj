//! Bandcamp public extractor (based on yt-dlp `BandcampIE`, `BandcampAlbumIE`, `BandcampUserIE`, `BandcampWeeklyIE`).
//! Extracts embedded `data-tralbum`, `data-embed`, `data-blob` JSON from HTML, handles `Client Challenge`,
//! free download `statdownload` retry URLs, Bandcamp Weekly `player_data_web`, and public search.

use anyhow::Error;
use rand::Rng;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::{s, CollectionKind, Platform, Provider, SearchResults, Session, StreamCollection, StreamTrack, TrackPage};

const SEARCH_API: &str = "https://bandcamp.com/api/bcsearch_public_api/1/autocomplete_elastic";
const WEEKLY_API: &str = "https://bandcamp.com/api/player/2/player_data_web";
const UA_PRIMARY: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:85.0) Gecko/20100101 Firefox/85.0";
const UA_FALLBACK: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15";

lazy_static::lazy_static! {
    static ref TITLE_RE: Regex = waxlab_shared::literal_regex(r"(?is)<title[^>]*>(.*?)</title>");
    static ref OG_IMAGE_RE: Regex = waxlab_shared::literal_regex(r#"(?is)<meta[^>]+property=["']og:image["'][^>]+content=["']([^"']+)["']"#);
    static ref TAG_LINK_RE: Regex = waxlab_shared::literal_regex(r#"(?is)<a[^>]+class=["'][^"']*\btag\b[^"']*["'][^>]*>([^<]+)</a>"#);
    static ref MUSIC_GRID_RE: Regex = waxlab_shared::literal_regex(r#"(?is)<a[^>]+href=["'](/(?:album|track)/[^"']+)["'][^>]*>(.*?)</a>"#);
    static ref HTML_TAG_RE: Regex = waxlab_shared::literal_regex(r"(?s)<[^>]+>");
}

fn client(ua: &str) -> Result<reqwest::blocking::Client, Error> {
    reqwest::blocking::Client::builder()
        .user_agent(ua)
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(Into::into)
}

fn is_client_challenge(html: &str) -> bool {
    TITLE_RE
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().eq_ignore_ascii_case("Client Challenge"))
        .unwrap_or(false)
}

/// Fetch Bandcamp HTML with `Client Challenge` retry (spec section 2.3)
fn fetch_html(url: &str) -> Result<String, Error> {
    for (i, ua) in [UA_PRIMARY, UA_FALLBACK].iter().enumerate() {
        let resp = client(ua)?
            .get(url)
            .header(
                "Accept",
                "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
            )
            .header("Accept-Language", "en-US,en;q=0.9")
            .send()
            .map_err(|e| anyhow!("Can't reach Bandcamp: {}", crate::network_error(&e)))?;
        let status = resp.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(anyhow!("Bandcamp returned HTTP {status}"));
        }
        let html = resp
            .text()
            .map_err(|e| anyhow!("Invalid response from Bandcamp: {e}"))?;
        if !is_client_challenge(&html) {
            return Ok(html);
        }
        if i == 1 {
            return Err(anyhow!("Bandcamp returned a Client Challenge page"));
        }
    }
    Err(anyhow!("Bandcamp returned a Client Challenge page"))
}

fn unescape_html(input: &str) -> String {
    input
        .replace("&quot;", "\"")
        .replace("&#34;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn strip_html(input: &str) -> String {
    unescape_html(&HTML_TAG_RE.replace_all(input, "")).trim().to_string()
}

/// Extract an embedded JSON attribute like `data-tralbum="{...}"` or `data-embed="{...}"`
pub fn extract_data_attr(html: &str, attr_name: &str) -> Option<Value> {
    for quote in ['"', '\''] {
        let pattern = format!(r#"(?s){attr_name}={quote}(\{{.+?\}}){quote}"#);
        if let Ok(re) = Regex::new(&pattern) {
            if let Some(raw) = re.captures(html).and_then(|c| c.get(1)).map(|m| m.as_str()) {
                let decoded = unescape_html(raw);
                if let Ok(val) = serde_json::from_str(&decoded) {
                    return Some(val);
                }
            }
        }
    }
    None
}

fn og_image(html: &str) -> Option<String> {
    OG_IMAGE_RE
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| unescape_html(m.as_str()))
}

fn subdomain_from_url(url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(url).ok()?;
    let host = parsed.host_str()?;
    host.strip_suffix(".bandcamp.com").map(String::from)
}

fn resolve_url(base: &str, path_or_url: &str) -> String {
    if path_or_url.starts_with("http://") || path_or_url.starts_with("https://") {
        return path_or_url.to_string();
    }
    if path_or_url.starts_with("//") {
        return format!("https:{path_or_url}");
    }
    if let Ok(base_url) = reqwest::Url::parse(base) {
        if let Ok(joined) = base_url.join(path_or_url) {
            return joined.to_string();
        }
    }
    path_or_url.to_string()
}

/// Pick best streaming URL from `trackinfo[0].file` (preferring mp3-128 / playable HTTP URLs)
pub fn select_stream_from_file(file: &Value) -> Option<String> {
    let map = file.as_object()?;
    let mut candidates: Vec<(&str, String)> = map
        .iter()
        .filter_map(|(k, v)| {
            v.as_str()
                .filter(|u| u.starts_with("http"))
                .map(|u| (k.as_str(), u.to_string()))
        })
        .collect();
    if candidates.is_empty() {
        return None;
    }
    candidates.sort_by_key(|(k, _)| {
        if k.starts_with("mp3") {
            0
        } else if k.starts_with("aac") || k.starts_with("m4a") {
            1
        } else if k.starts_with("opus") || k.starts_with("vorbis") {
            2
        } else if k.starts_with("flac") {
            3
        } else {
            4
        }
    });
    Some(candidates.remove(0).1)
}

/// Follow `tralbum.freeDownloadPage` -> `data-blob` -> `/statdownload/` + `.rand` -> `retry_url` (spec section 2.6)
fn resolve_free_download_url(free_download_page: &str) -> Option<String> {
    let html = fetch_html(free_download_page).ok()?;
    let blob = extract_data_attr(&html, "data-blob")?;
    let item = blob["digital_items"]
        .as_array()
        .and_then(|a| a.first())
        .or_else(|| blob["download_items"].as_array().and_then(|a| a.first()))?;
    let downloads = item["downloads"].as_object()?;

    let format_url = ["mp3-320", "mp3-v0", "mp3-128", "flac", "aac-hi", "vorbis"]
        .iter()
        .find_map(|fmt| downloads.get(*fmt).and_then(|d| s(&d["url"])))
        .or_else(|| downloads.values().find_map(|d| s(&d["url"])))?;

    let stat_url = format_url.replace("/download/", "/statdownload/");
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let rand_val: u64 = rand::thread_rng().gen_range(100..999);
    let sep = if stat_url.contains('?') { '&' } else { '?' };
    let full_stat_url = format!("{stat_url}{sep}.rand={ms}.{rand_val}");

    let resp = client(UA_PRIMARY)
        .ok()?
        .get(&full_stat_url)
        .header("Accept", "application/json")
        .send()
        .ok()?;
    let json: Value = resp.json().ok()?;
    s(&json["retry_url"])
}

pub struct Bandcamp {
    pub session: Session,
}

impl Bandcamp {
    /// Parse a single track page (`BandcampIE`)
    fn parse_track_page(url: &str, html: &str) -> Result<StreamTrack, Error> {
        let tralbum =
            extract_data_attr(html, "data-tralbum").ok_or_else(|| anyhow!("Bandcamp page missing data-tralbum"))?;
        let embed = extract_data_attr(html, "data-embed");
        let trackinfo = tralbum["trackinfo"]
            .as_array()
            .and_then(|a| a.first())
            .ok_or_else(|| anyhow!("Bandcamp page missing trackinfo"))?;

        let id = trackinfo["track_id"]
            .as_u64()
            .or_else(|| trackinfo["id"].as_u64())
            .or_else(|| tralbum["id"].as_u64())
            .map(|i| i.to_string())
            .ok_or_else(|| anyhow!("Bandcamp track missing id"))?;
        let title = s(&trackinfo["title"])
            .or_else(|| s(&tralbum["current"]["title"]))
            .unwrap_or_else(|| "Untitled".to_string());
        let artist = s(&trackinfo["artist"])
            .or_else(|| s(&tralbum["artist"]))
            .or_else(|| subdomain_from_url(url))
            .unwrap_or_default();
        let album = embed
            .as_ref()
            .and_then(|e| s(&e["album_title"]))
            .or_else(|| s(&tralbum["album_title"]));
        let duration = trackinfo["duration"].as_f64().map(|d| (d * 1000.0).round() as u64);
        let track_url = s(&tralbum["url"]).unwrap_or_else(|| url.to_string());

        Ok(StreamTrack {
            platform: Platform::Bandcamp,
            id,
            title,
            artists: if artist.is_empty() { vec![] } else { vec![artist] },
            album,
            album_id: None,
            duration,
            isrc: None,
            url: track_url,
            art: og_image(html),
            explicit: false,
        })
    }

    /// Parse Bandcamp Weekly episode via `player_data_web` (`BandcampWeeklyIE`)
    fn fetch_weekly_show(show_id: u64, original_url: &str) -> Result<StreamTrack, Error> {
        let resp = client(UA_PRIMARY)?
            .post(WEEKLY_API)
            .header("Content-Type", "application/json")
            .json(&json!({ "item_id": show_id, "item_type": "radio" }))
            .send()
            .map_err(|e| anyhow!("Can't reach Bandcamp Weekly API: {}", crate::network_error(&e)))?;
        if !resp.status().is_success() {
            return Err(anyhow!("Bandcamp Weekly API returned HTTP {}", resp.status()));
        }
        let json: Value = resp.json().map_err(|e| anyhow!("Invalid Bandcamp Weekly JSON: {e}"))?;
        let compiled = &json["tracklist"]["compiledTrack"];
        let title = s(&compiled["title"])
            .or_else(|| s(&json["title"]))
            .unwrap_or_else(|| format!("Bandcamp Weekly #{show_id}"));
        let subtitle = s(&compiled["subtitle"]).unwrap_or_else(|| "Bandcamp Weekly".to_string());
        let duration = compiled["duration"].as_f64().map(|d| (d * 1000.0).round() as u64);
        let art = compiled["imageId"]
            .as_u64()
            .or_else(|| json["imageId"].as_u64())
            .map(|img| format!("https://f4.bcbits.com/img/{img}_0.jpg"));

        Ok(StreamTrack {
            platform: Platform::Bandcamp,
            id: format!("weekly:{show_id}"),
            title,
            artists: vec![subtitle],
            album: Some("Bandcamp Weekly".to_string()),
            album_id: None,
            duration,
            isrc: None,
            url: original_url.to_string(),
            art,
            explicit: false,
        })
    }

    /// Resolve playable audio URL for a Bandcamp track or Weekly show
    pub fn resolve_stream_url(&self, id_or_url: &str) -> Result<String, Error> {
        if let Some(rest) = id_or_url.strip_prefix("weekly:") {
            let show_id: u64 = rest.parse()?;
            let resp = client(UA_PRIMARY)?
                .post(WEEKLY_API)
                .header("Content-Type", "application/json")
                .json(&json!({ "item_id": show_id, "item_type": "radio" }))
                .send()?;
            let json: Value = resp.json()?;
            return s(&json["tracklist"]["compiledTrack"]["streamUrl"])
                .ok_or_else(|| anyhow!("Bandcamp Weekly streamUrl not found"));
        }
        if id_or_url.contains("/radio") && id_or_url.contains("show=") {
            if let Ok(parsed) = reqwest::Url::parse(id_or_url) {
                if let Some((_, show)) = parsed.query_pairs().find(|(k, _)| k == "show") {
                    if let Ok(show_id) = show.parse::<u64>() {
                        return self.resolve_stream_url(&format!("weekly:{show_id}"));
                    }
                }
            }
        }

        let html = fetch_html(id_or_url)?;
        let tralbum =
            extract_data_attr(&html, "data-tralbum").ok_or_else(|| anyhow!("Bandcamp page missing data-tralbum"))?;
        if let Some(trackinfo) = tralbum["trackinfo"].as_array().and_then(|a| a.first()) {
            if let Some(stream) = select_stream_from_file(&trackinfo["file"]) {
                return Ok(stream);
            }
        }
        if let Some(free_page) = s(&tralbum["freeDownloadPage"]) {
            if let Some(url) = resolve_free_download_url(&free_page) {
                return Ok(url);
            }
        }
        Err(anyhow!("No playable audio stream found on this Bandcamp page"))
    }
}

fn search_api(query: &str, filter: &str) -> Result<Vec<Value>, Error> {
    let http = client(UA_PRIMARY)?;
    for attempt in 0..2 {
        let resp = http
            .post(SEARCH_API)
            .header("Content-Type", "application/json")
            .json(&json!({
                "fan_id": null,
                "full_page": false,
                "search_filter": filter,
                "search_text": query
            }))
            .send()
            .map_err(|e| anyhow!("Can't reach Bandcamp search: {}", crate::network_error(&e)))?;
        if resp.status().is_success() {
            let json: Value = resp.json().map_err(|e| anyhow!("Invalid Bandcamp search JSON: {e}"))?;
            return Ok(json["auto"]["results"].as_array().cloned().unwrap_or_default());
        }
        if resp.status().as_u16() == 429 && attempt == 0 {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        return Err(anyhow!("Bandcamp search returned HTTP {}", resp.status()));
    }
    Ok(vec![])
}

impl Provider for Bandcamp {
    fn user(&self) -> Result<String, Error> {
        Ok("Bandcamp".to_string())
    }

    fn library(&self) -> Result<Vec<StreamCollection>, Error> {
        Ok(vec![])
    }

    /// Album tracks (`BandcampAlbumIE`: `data-tralbum.trackinfo[]` filtered by `duration`)
    fn tracks(&self, kind: CollectionKind, id: &str, _cursor: Option<&str>) -> Result<TrackPage, Error> {
        if !matches!(kind, CollectionKind::Album | CollectionKind::Playlist) {
            return Err(anyhow!("Use artist albums"));
        }
        let html = fetch_html(id)?;
        let tralbum =
            extract_data_attr(&html, "data-tralbum").ok_or_else(|| anyhow!("Bandcamp album missing data-tralbum"))?;
        let album_title = s(&tralbum["current"]["title"]);
        let default_artist = s(&tralbum["artist"])
            .or_else(|| subdomain_from_url(id))
            .unwrap_or_default();
        let art = og_image(&html);

        let tracks: Vec<StreamTrack> = tralbum["trackinfo"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter(|t| t["duration"].as_f64().is_some())
                    .filter_map(|t| {
                        let tid = t["track_id"]
                            .as_u64()
                            .or_else(|| t["id"].as_u64())
                            .map(|n| n.to_string())?;
                        let title = s(&t["title"])?;
                        let title_link = s(&t["title_link"]).unwrap_or_default();
                        let track_url = if title_link.is_empty() {
                            id.to_string()
                        } else {
                            resolve_url(id, &title_link)
                        };
                        let artist = s(&t["artist"]).unwrap_or_else(|| default_artist.clone());
                        Some(StreamTrack {
                            platform: Platform::Bandcamp,
                            id: tid,
                            title,
                            artists: if artist.is_empty() { vec![] } else { vec![artist] },
                            album: album_title.clone(),
                            album_id: Some(id.to_string()),
                            duration: t["duration"].as_f64().map(|d| (d * 1000.0).round() as u64),
                            isrc: None,
                            url: track_url,
                            art: art.clone(),
                            explicit: false,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(TrackPage {
            tracks,
            next: None,
            total: None,
        })
    }

    /// Discography (`BandcampUserIE`: `/music` page releases)
    fn artist_albums(&self, id: &str) -> Result<Vec<StreamCollection>, Error> {
        let music_url = if id.ends_with("/music") {
            id.to_string()
        } else {
            format!("{}/music", id.trim_end_matches('/'))
        };
        let html = fetch_html(&music_url)?;
        let mut seen = HashMap::new();
        let mut out = Vec::new();
        for cap in MUSIC_GRID_RE.captures_iter(&html) {
            let href = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let full_url = resolve_url(&music_url, href);
            if seen.contains_key(&full_url) {
                continue;
            }
            let title = strip_html(cap.get(2).map(|m| m.as_str()).unwrap_or(""));
            if title.is_empty() {
                continue;
            }
            let kind = if href.starts_with("/album/") {
                CollectionKind::Album
            } else {
                CollectionKind::Playlist
            };
            seen.insert(full_url.clone(), ());
            out.push(StreamCollection {
                platform: Platform::Bandcamp,
                kind,
                id: full_url.clone(),
                name: title,
                subtitle: subdomain_from_url(&full_url),
                art: None,
                count: None,
                url: Some(full_url),
                locked: false,
            });
        }
        Ok(out)
    }

    fn search(&self, query: &str) -> Result<SearchResults, Error> {
        let mut results = SearchResults::default();

        for item in search_api(query, "t")? {
            let Some(item_url) = s(&item["item_url_path"]) else {
                continue;
            };
            let Some(name) = s(&item["name"]) else { continue };
            let artist = s(&item["band_name"]).unwrap_or_default();
            results.tracks.push(StreamTrack {
                platform: Platform::Bandcamp,
                id: item_url.clone(),
                title: name,
                artists: if artist.is_empty() { vec![] } else { vec![artist] },
                album: s(&item["album_name"]),
                album_id: None,
                duration: None,
                isrc: None,
                url: item_url,
                art: s(&item["img"]),
                explicit: false,
            });
        }

        if let Ok(albums) = search_api(query, "a") {
            for item in albums.into_iter().take(15) {
                let Some(item_url) = s(&item["item_url_path"]) else {
                    continue;
                };
                let Some(name) = s(&item["name"]) else { continue };
                results.albums.push(StreamCollection {
                    platform: Platform::Bandcamp,
                    kind: CollectionKind::Album,
                    id: item_url.clone(),
                    name,
                    subtitle: s(&item["band_name"]),
                    art: s(&item["img"]),
                    count: None,
                    url: Some(item_url),
                    locked: false,
                });
            }
        }

        if let Ok(bands) = search_api(query, "b") {
            for item in bands.into_iter().take(10) {
                let Some(item_url) = s(&item["item_url_root"]) else {
                    continue;
                };
                let Some(name) = s(&item["name"]) else { continue };
                results.artists.push(StreamCollection {
                    platform: Platform::Bandcamp,
                    kind: CollectionKind::Artist,
                    id: item_url.clone(),
                    name,
                    subtitle: s(&item["genre_name"]).or_else(|| s(&item["location"])),
                    art: s(&item["img"]),
                    count: None,
                    url: Some(item_url),
                    locked: false,
                });
            }
        }

        Ok(results)
    }

    fn search_more(&self, query: &str, _cursor: Option<&str>) -> Result<SearchResults, Error> {
        self.search(query)
    }

    fn search_tracks(&self, query: &str) -> Result<Vec<StreamTrack>, Error> {
        Ok(self.search(query)?.tracks.into_iter().take(10).collect())
    }

    fn by_isrc(&self, _isrc: &str) -> Result<Vec<StreamTrack>, Error> {
        Ok(vec![])
    }

    fn track(&self, id: &str) -> Result<Option<StreamTrack>, Error> {
        if id.contains("/radio") && id.contains("show=") {
            let parsed = reqwest::Url::parse(id)?;
            if let Some((_, show)) = parsed.query_pairs().find(|(k, _)| k == "show") {
                if let Ok(show_id) = show.parse::<u64>() {
                    return Ok(Some(Self::fetch_weekly_show(show_id, id)?));
                }
            }
        }
        let html = fetch_html(id)?;
        Ok(Some(Self::parse_track_page(id, &html)?))
    }

    fn collection(&self, kind: CollectionKind, id: &str) -> Result<StreamCollection, Error> {
        match kind {
            CollectionKind::Album | CollectionKind::Playlist => {
                let html = fetch_html(id)?;
                let tralbum = extract_data_attr(&html, "data-tralbum")
                    .ok_or_else(|| anyhow!("Bandcamp album missing data-tralbum"))?;
                let title = s(&tralbum["current"]["title"]).unwrap_or_else(|| "Bandcamp Album".to_string());
                let artist = s(&tralbum["artist"]).or_else(|| subdomain_from_url(id));
                let count = tralbum["trackinfo"].as_array().map(|a| a.len() as u64);
                Ok(StreamCollection {
                    platform: Platform::Bandcamp,
                    kind: CollectionKind::Album,
                    id: id.to_string(),
                    name: title,
                    subtitle: artist,
                    art: og_image(&html),
                    count,
                    url: Some(id.to_string()),
                    locked: false,
                })
            }
            CollectionKind::Artist => {
                let sub = subdomain_from_url(id).unwrap_or_else(|| "Bandcamp Artist".to_string());
                Ok(StreamCollection {
                    platform: Platform::Bandcamp,
                    kind: CollectionKind::Artist,
                    id: id.to_string(),
                    name: format!("Discography of {sub}"),
                    subtitle: Some(id.to_string()),
                    art: None,
                    count: None,
                    url: Some(id.to_string()),
                    locked: false,
                })
            }
            CollectionKind::Liked => Err(anyhow!("Not a link")),
        }
    }

    fn platform(&self) -> Platform {
        Platform::Bandcamp
    }
}

/// Parse Bandcamp URL path segments into `LinkKind`
pub fn link_kind(host: &str, segments: &[&str], has_show_query: bool) -> Option<crate::LinkKind> {
    use crate::LinkKind;
    if host == "bandcamp.com" {
        return match segments {
            ["radio", ..] if has_show_query => Some(LinkKind::Track),
            _ => None,
        };
    }
    if host.ends_with(".bandcamp.com") {
        return match segments {
            ["track", _, ..] => Some(LinkKind::Track),
            ["album", _, ..] => Some(LinkKind::Collection(CollectionKind::Album)),
            [] | ["music"] => Some(LinkKind::Collection(CollectionKind::Artist)),
            _ => None,
        };
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tralbum_and_stream() {
        let html = r#"
        <html><head>
        <title>Some Track | Artist</title>
        <meta property="og:image" content="https://f4.bcbits.com/img/a12345_10.jpg" />
        </head><body>
        <div data-tralbum="{&quot;id&quot;:999,&quot;artist&quot;:&quot;Artist&quot;,&quot;url&quot;:&quot;https://artist.bandcamp.com/track/some-track&quot;,&quot;trackinfo&quot;:[{&quot;track_id&quot;:999,&quot;title&quot;:&quot;Some Track&quot;,&quot;duration&quot;:215.5,&quot;file&quot;:{&quot;mp3-128&quot;:&quot;https://t4.bcbits.com/stream/abc/mp3-128/999?p=0&quot;}}]}" data-embed="{&quot;album_title&quot;:&quot;Some Album&quot;}"></div>
        </body></html>"#;

        assert!(!is_client_challenge(html));
        let track = Bandcamp::parse_track_page("https://artist.bandcamp.com/track/some-track", html).unwrap();
        assert_eq!(track.id, "999");
        assert_eq!(track.title, "Some Track");
        assert_eq!(track.artists, vec!["Artist"]);
        assert_eq!(track.album.as_deref(), Some("Some Album"));
        assert_eq!(track.duration, Some(215_500));
        assert_eq!(track.art.as_deref(), Some("https://f4.bcbits.com/img/a12345_10.jpg"));

        let tralbum = extract_data_attr(html, "data-tralbum").unwrap();
        assert_eq!(
            select_stream_from_file(&tralbum["trackinfo"][0]["file"]).as_deref(),
            Some("https://t4.bcbits.com/stream/abc/mp3-128/999?p=0")
        );
    }

    #[test]
    fn client_challenge_detection() {
        assert!(is_client_challenge(
            "<html><head><title>Client Challenge</title></head></html>"
        ));
        assert!(!is_client_challenge(
            "<html><head><title>Bandcamp</title></head></html>"
        ));
    }
}
