use anyhow::Error;
use reqwest::blocking::Client;
use serde::Deserialize;
use waxlab_tagger::{
    supported_tags, AudioFileInfo, AutotaggerSource, AutotaggerSourceBuilder, Lyrics, LyricsLine,
    PlatformCustomOptions, PlatformInfo, TaggerConfig, Track, TrackMatch,
};

#[derive(Debug, Clone)]
pub struct LrcLib {
    client: Client,
}

impl LrcLib {
    pub fn new() -> Result<Self, Error> {
        let client = waxlab_shared::http::blocking()
            .user_agent("WaxLabDJ/0.1 (https://github.com/waxlab-dj)")
            .timeout(std::time::Duration::from_secs(15))
            .build()?;
        Ok(Self { client })
    }

    /// Fetch exact match from `/api/get`
    fn fetch_exact(&self, title: &str, artist: &str, duration_secs: Option<u64>) -> Result<Option<LrcLibTrack>, Error> {
        let mut query = vec![("track_name", title.to_string()), ("artist_name", artist.to_string())];
        if let Some(d) = duration_secs {
            if d > 0 {
                query.push(("duration", d.to_string()));
            }
        }
        let resp = self.client.get("https://lrclib.net/api/get").query(&query).send()?;
        if resp.status().as_u16() == 404 {
            return Ok(None);
        }
        let track: LrcLibTrack = resp.error_for_status()?.json()?;
        Ok(Some(track))
    }

    /// Fallback search via `/api/search`
    fn search_tracks(&self, title: &str, artist: &str) -> Result<Vec<LrcLibTrack>, Error> {
        let resp = self
            .client
            .get("https://lrclib.net/api/search")
            .query(&[("track_name", title), ("artist_name", artist)])
            .send()?
            .error_for_status()?;
        let tracks: Vec<LrcLibTrack> = resp.json()?;
        Ok(tracks)
    }

    fn parse_synced_lrc(raw: &str) -> Vec<LyricsLine> {
        let mut out = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with('[') {
                continue;
            }
            let Some(end_bracket) = trimmed.find(']') else { continue };
            let ts_str = &trimmed[1..end_bracket];
            let Ok(ts) = Lyrics::parse_lrc_timestamp(ts_str) else {
                continue;
            };
            let text = trimmed[end_bracket + 1..].trim().to_string();
            out.push(LyricsLine {
                text,
                start: Some(ts.into()),
                end: None,
                parts: vec![],
            });
        }
        out
    }

    fn parse_plain_lyrics(raw: &str) -> Vec<Vec<LyricsLine>> {
        raw.split("\n\n")
            .map(|p| {
                p.lines()
                    .map(|l| LyricsLine {
                        text: l.to_string(),
                        start: None,
                        end: None,
                        parts: vec![],
                    })
                    .collect::<Vec<_>>()
            })
            .filter(|p| !p.is_empty())
            .collect()
    }

    fn to_track(item: LrcLibTrack) -> Option<Track> {
        let synced_lines = item
            .synced_lyrics
            .as_deref()
            .map(Self::parse_synced_lrc)
            .unwrap_or_default();
        let paragraphs = if !synced_lines.is_empty() {
            vec![synced_lines]
        } else {
            item.plain_lyrics
                .as_deref()
                .map(Self::parse_plain_lyrics)
                .unwrap_or_default()
        };

        if paragraphs.is_empty() {
            return None;
        }

        Some(Track {
            platform: "lrclib".to_string(),
            title: item.track_name.unwrap_or_default(),
            artists: item.artist_name.map(|a| vec![a]).unwrap_or_default(),
            album: item.album_name,
            track_id: Some(item.id.to_string()),
            url: format!("https://lrclib.net/api/get/{}", item.id),
            lyrics: Some(Lyrics {
                paragraphs,
                language: String::new(),
            }),
            ..Default::default()
        })
    }
}

impl AutotaggerSource for LrcLib {
    fn match_track(&mut self, info: &AudioFileInfo, config: &TaggerConfig) -> Result<Vec<TrackMatch>, Error> {
        if !config.any_tag_enabled(&supported_tags!(UnsyncedLyrics, SyncedLyrics)) {
            return Ok(vec![]);
        }
        let title = info.title()?;
        let artist = info.artist()?;
        let duration_secs = info.duration.map(|d| d.as_secs());

        if let Some(exact) = self.fetch_exact(title, artist, duration_secs)? {
            if let Some(track) = Self::to_track(exact) {
                return Ok(vec![TrackMatch::new(1.0, track)]);
            }
        }

        let results = self.search_tracks(title, &info.artists.join(" "))?;
        let matches = results
            .into_iter()
            .filter(|r| !r.instrumental.unwrap_or(false))
            .filter_map(Self::to_track)
            .take(5)
            .enumerate()
            .map(|(i, track)| TrackMatch::new((1.0 - (i as f64) * 0.05).max(0.5), track))
            .collect();
        Ok(matches)
    }

    fn extend_track(&mut self, _track: &mut Track, _config: &TaggerConfig) -> Result<(), Error> {
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrcLibTrack {
    id: i64,
    track_name: Option<String>,
    artist_name: Option<String>,
    album_name: Option<String>,
    instrumental: Option<bool>,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LrcLibBuilder {
    /// Created on first use: the HTTP client can fail to build
    lrclib: Option<LrcLib>,
}

impl AutotaggerSourceBuilder for LrcLibBuilder {
    fn new() -> Self {
        Self { lrclib: None }
    }

    fn get_source(&mut self, _config: &TaggerConfig) -> Result<Box<dyn AutotaggerSource>, Error> {
        let lrclib = match &self.lrclib {
            Some(lrclib) => lrclib.clone(),
            None => self.lrclib.insert(LrcLib::new()?).clone(),
        };
        Ok(Box::new(lrclib))
    }

    fn info(&self) -> PlatformInfo {
        PlatformInfo {
            id: "lrclib".to_string(),
            name: "LRCLIB".to_string(),
            description: "Free, open-source synced and unsynced lyrics database (lrclib.net)".to_string(),
            version: "1.0.0".to_string(),
            icon: include_bytes!("../assets/lrclib.png"),
            max_threads: 4,
            custom_options: PlatformCustomOptions::new(),
            supported_tags: supported_tags!(SyncedLyrics, UnsyncedLyrics),
            requires_auth: false,
        }
    }
}
