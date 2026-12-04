//! Download stream tracks (TIDAL, SoundCloud, Bandcamp, YouTube) to disk using a tag-based filename template.

use anyhow::Error;
use chrono::{Datelike, NaiveDate};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use waxlab_tag::{CoverType, Field, Tag, TagDate};

use crate::{bandcamp, soundcloud, tidal, youtube, ytdlp, Platform, Session, StreamTrack};

#[derive(Debug, Default, Clone)]
pub(crate) struct DownloadMetadata {
    pub title: Option<String>,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub album_artists: Vec<String>,
    pub genre: Option<String>,
    pub label: Option<String>,
    pub bpm: Option<String>,
    pub key: Option<String>,
    pub isrc: Option<String>,
    pub release_date: Option<String>,
    pub track_number: Option<u16>,
    pub track_total: Option<u16>,
    pub disc_number: Option<u16>,
    pub art_url: Option<String>,
}

fn parse_tag_date(raw: &str) -> Option<TagDate> {
    let s = raw.trim();
    if s.len() >= 10 {
        if let Ok(d) = NaiveDate::parse_from_str(&s[..10], "%Y-%m-%d") {
            return Some(TagDate {
                year: d.year(),
                month: Some(d.month() as u8),
                day: Some(d.day() as u8),
            });
        }
    }
    if s.len() >= 4 {
        if let Ok(year) = s[..4].parse::<i32>() {
            return Some(TagDate {
                year,
                month: None,
                day: None,
            });
        }
    }
    None
}

fn download_art_bytes(urls: &[&str]) -> Option<(Vec<u8>, &'static str)> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .ok()?;
    for url in urls {
        if url.trim().is_empty() {
            continue;
        }
        if let Ok(resp) = client.get(*url).send() {
            if resp.status().is_success() {
                let mime = resp
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_lowercase())
                    .unwrap_or_default();
                if let Ok(bytes) = resp.bytes() {
                    if !bytes.is_empty() {
                        let detected = if mime.contains("png") || bytes.starts_with(b"\x89PNG") {
                            "image/png"
                        } else {
                            "image/jpeg"
                        };
                        return Some((bytes.to_vec(), detected));
                    }
                }
            }
        }
    }
    None
}

fn tag_downloaded_file(dest: &Path, track: &StreamTrack, meta: DownloadMetadata) {
    let mut tag_wrap = match Tag::load_file(dest, true) {
        Ok(t) => t,
        Err(e) => {
            log::warn!("Skipping metadata tagging for {:?}: {e}", dest);
            return;
        }
    };

    let tag = tag_wrap.tag_mut();
    let title = meta
        .title
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| track.title.clone());
    if !title.trim().is_empty() {
        tag.set_field(Field::Title, vec![title], true);
    }
    let artists = if meta.artists.is_empty() {
        track.artists.clone()
    } else {
        meta.artists
    };
    if !artists.is_empty() {
        tag.set_field(Field::Artist, artists, true);
    }
    if let Some(album) = meta
        .album
        .or_else(|| track.album.clone())
        .filter(|s| !s.trim().is_empty())
    {
        tag.set_field(Field::Album, vec![album], true);
    }
    if !meta.album_artists.is_empty() {
        tag.set_field(Field::AlbumArtist, meta.album_artists, true);
    }
    if let Some(genre) = meta.genre.filter(|s| !s.trim().is_empty()) {
        tag.set_field(Field::Genre, vec![genre], true);
    }
    if let Some(label) = meta.label.filter(|s| !s.trim().is_empty()) {
        tag.set_field(Field::Label, vec![label], true);
    }
    if let Some(bpm) = meta.bpm.filter(|s| !s.trim().is_empty()) {
        tag.set_field(Field::BPM, vec![bpm], true);
    }
    if let Some(key) = meta.key.filter(|s| !s.trim().is_empty()) {
        tag.set_field(Field::Key, vec![key], true);
    }
    if let Some(isrc) = meta
        .isrc
        .or_else(|| track.isrc.clone())
        .filter(|s| !s.trim().is_empty())
    {
        tag.set_field(Field::ISRC, vec![isrc], true);
    }
    if let Some(date_str) = meta.release_date.as_deref() {
        if let Some(date) = parse_tag_date(date_str) {
            tag.set_date(&date, true);
        }
    }
    if let Some(n) = meta.track_number {
        tag.set_track_number(&n.to_string(), meta.track_total, true);
    }
    if let Some(d) = meta.disc_number {
        tag.set_field(Field::DiscNumber, vec![d.to_string()], true);
    }
    if track.explicit {
        tag.set_explicit(true);
    }

    let mut art_candidates: Vec<String> = Vec::new();
    if let Some(u) = meta.art_url {
        art_candidates.push(u);
    }
    if let Some(u) = &track.art {
        if !art_candidates.contains(u) {
            art_candidates.push(u.clone());
        }
    }
    let refs: Vec<&str> = art_candidates.iter().map(|s| s.as_str()).collect();
    if let Some((bytes, mime)) = download_art_bytes(&refs) {
        tag.set_art(CoverType::CoverFront, mime, Some("Cover"), bytes);
    }

    if let Err(e) = tag.save_file(dest) {
        log::warn!("Failed writing tags to {:?}: {e}", dest);
    }
}

const DEFAULT_TEMPLATE: &str = "${artists} - ${title}";

/// Sanitize a filename (without directory separators) for macOS / Windows / Linux
pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'..='\x1f' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "track".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Render a filename template like `"${title} - ${album}"` using `StreamTrack` metadata
pub fn render_template(template: &str, track: &StreamTrack) -> String {
    let tmpl = if template.trim().is_empty() {
        DEFAULT_TEMPLATE
    } else {
        template.trim()
    };
    let artists = track.artists.join(", ");
    let first_artist = track.artists.first().cloned().unwrap_or_default();
    let album = track.album.clone().unwrap_or_default();
    let isrc = track.isrc.clone().unwrap_or_default();

    let rendered = tmpl
        .replace("${artists}", &artists)
        .replace("${artist}", &first_artist)
        .replace("${title}", &track.title)
        .replace("${album}", &album)
        .replace("${isrc}", &isrc)
        .replace("${platform}", track.platform.name())
        .replace("${id}", &track.id);

    // Clean up dangling separators when an optional tag (e.g. album) is empty
    let collapsed = rendered
        .split(" - ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" - ");

    sanitize_filename(if collapsed.is_empty() { &rendered } else { &collapsed })
}

fn default_download_dir() -> Result<PathBuf, Error> {
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let dl = PathBuf::from(home)
            .join("Music")
            .join("waxlab")
            .join("stream_downloads");
        let _ = waxlab_fs::create_dir_all(waxlab_fs::real(), &dl);
        return Ok(dl);
    }
    waxlab_shared::Settings::get_folder()
}

pub(crate) fn unique_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let candidate = dir.join(format!("{stem}.{ext}"));
    if !candidate.exists() {
        return candidate;
    }
    for i in 1..1000 {
        let next = dir.join(format!("{stem} ({i}).{ext}"));
        if !next.exists() {
            return next;
        }
    }
    dir.join(format!("{stem}-{}.{}", crate::now(), ext))
}

fn ext_from_mime_or_url(mime: Option<&str>, url: &str, fallback: &str) -> String {
    if let Some(m) = mime {
        let lower = m.to_lowercase();
        if lower.contains("flac") {
            return "flac".to_string();
        }
        if lower.contains("mp4") || lower.contains("aac") || lower.contains("m4a") {
            return "m4a".to_string();
        }
        if lower.contains("mpeg") || lower.contains("mp3") {
            return "mp3".to_string();
        }
        if lower.contains("opus") {
            return "opus".to_string();
        }
        if lower.contains("ogg") || lower.contains("vorbis") {
            return "ogg".to_string();
        }
        if lower.contains("webm") {
            return "webm".to_string();
        }
    }
    let path_part = url.split('?').next().unwrap_or(url);
    if let Some((_, ext)) = path_part.rsplit_once('.') {
        let ext = ext.to_lowercase();
        if matches!(
            ext.as_str(),
            "flac" | "mp3" | "m4a" | "mp4" | "ogg" | "opus" | "wav" | "webm"
        ) {
            return if ext == "mp4" { "m4a".to_string() } else { ext };
        }
    }
    fallback.to_string()
}

pub(crate) fn download_http_file(url: &str, dest: &Path, user_agent: Option<&str>) -> Result<(), Error> {
    let mut builder = reqwest::blocking::Client::builder().timeout(Duration::from_secs(120));
    if let Some(ua) = user_agent {
        builder = builder.user_agent(ua);
    }
    let client = builder.build()?;
    let mut resp = client
        .get(url)
        .send()
        .map_err(|e| anyhow!("Download failed: {}", crate::network_error(&e)))?;
    if !resp.status().is_success() {
        return Err(anyhow!("Download server returned HTTP {}", resp.status()));
    }
    // Downloaded into a temp: a dropped connection never leaves a truncated track under the
    // final name (R-020)
    waxlab_fs::write_via_temp(waxlab_fs::real(), dest, |tmp| -> Result<(), Error> {
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(tmp)?;
        std::io::copy(&mut resp, &mut file)?;
        file.flush()?;
        Ok(())
    })
}

pub(crate) fn download_http_segments(urls: &[String], dest: &Path) -> Result<(), Error> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()?;
    waxlab_fs::write_via_temp(waxlab_fs::real(), dest, |tmp| -> Result<(), Error> {
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(tmp)?;
        for url in urls {
            let mut resp = client
                .get(url)
                .send()
                .map_err(|e| anyhow!("Segment download failed: {}", crate::network_error(&e)))?;
            if !resp.status().is_success() {
                return Err(anyhow!("Segment server returned HTTP {}", resp.status()));
            }
            std::io::copy(&mut resp, &mut file)?;
        }
        file.flush()?;
        Ok(())
    })
}

pub(crate) fn find_bin(name: &str) -> Option<String> {
    waxlab_shared::sys::find_bin(name)
}

fn next_unique_stem(dir: &Path, stem: &str) -> String {
    let mut candidate = stem.to_string();
    for i in 1..1000 {
        let exists = ["m4a", "mp3", "webm", "opus", "ogg", "mp4"]
            .iter()
            .any(|ext| dir.join(format!("{candidate}.{ext}")).exists());
        if !exists {
            return candidate;
        }
        candidate = format!("{stem} ({i})");
    }
    format!("{stem}-{}", crate::now())
}

fn download_with_ytdlp(target: &str, dir: &Path, stem: &str) -> Result<PathBuf, Error> {
    let ytdlp_bin = ytdlp::ensure_ytdlp()?;
    let unique_stem = next_unique_stem(dir, stem);
    let out_tpl = dir.join(format!("{unique_stem}.%(ext)s"));
    let out = waxlab_shared::sys::command(&ytdlp_bin)
        .args([
            "--no-playlist",
            "--no-warnings",
            "-f",
            "bestaudio[ext=m4a]/bestaudio",
            "-o",
        ])
        .arg(&out_tpl)
        .arg(target)
        .output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(anyhow!(
            "yt-dlp download failed: {}",
            err.chars().take(250).collect::<String>()
        ));
    }
    for ext in ["m4a", "mp3", "webm", "opus", "ogg", "mp4"] {
        let p = dir.join(format!("{unique_stem}.{ext}"));
        if p.exists() {
            return Ok(p);
        }
    }
    Ok(dir.join(format!("{unique_stem}.m4a")))
}

/// Download a stream track to `output_dir` using `template`. Returns the saved file path.
pub fn download_track(
    track: &StreamTrack,
    output_dir: &str,
    template: &str,
    tidal_quality: Option<&str>,
) -> Result<PathBuf, Error> {
    let dir = if output_dir.trim().is_empty() {
        default_download_dir()?
    } else {
        PathBuf::from(output_dir.trim())
    };
    waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;

    let stem = render_template(template, track);
    let session = Session::new(track.platform)?;

    let (dest, meta) = match track.platform {
        Platform::Spotify => {
            // spotDL-style: match the Spotify track on YouTube (by title/artist/duration) and download via yt-dlp
            let yt_url = Session::new(Platform::Youtube)
                .ok()
                .map(|yt_session| youtube::YouTube { session: yt_session })
                .and_then(|yt| crate::find_matches(track, &yt).ok())
                .and_then(|matches| matches.into_iter().next())
                .map(|m| m.track.url);

            let dest = if let Some(url) = yt_url {
                download_with_ytdlp(&url, &dir, &stem)?
            } else {
                let query = format!("{} - {}", track.artists.join(" "), track.title);
                download_with_ytdlp(&format!("ytsearch1:{}", query.trim()), &dir, &stem)?
            };
            (dest, DownloadMetadata::default())
        }
        Platform::Tidal => {
            let quality = tidal_quality.unwrap_or("LOSSLESS");
            let t = tidal::Tidal { session };
            let meta = t.fetch_track_metadata(&track.id).unwrap_or_default();
            let dest = t.download_audio(&track.id, quality, &dir, &stem)?;
            (dest, meta)
        }
        Platform::Bandcamp => {
            let target = if track.url.is_empty() { &track.id } else { &track.url };
            let url = bandcamp::Bandcamp { session }.resolve_stream_url(target)?;
            let ext = ext_from_mime_or_url(None, &url, "mp3");
            let dest = unique_path(&dir, &stem, &ext);
            download_http_file(&url, &dest, None)?;
            (dest, DownloadMetadata::default())
        }
        Platform::Soundcloud => {
            let target = if track.url.is_empty() { &track.id } else { &track.url };
            let (url, is_hls, meta) =
                soundcloud::SoundCloud { session }.resolve_track_stream_with_meta(target, &track.id)?;
            if !is_hls {
                let ext = ext_from_mime_or_url(None, &url, "mp3");
                let dest = unique_path(&dir, &stem, &ext);
                download_http_file(&url, &dest, None)?;
                (dest, meta)
            } else {
                let ffmpeg = find_bin("ffmpeg")
                    .ok_or_else(|| anyhow!("SoundCloud track only provides HLS stream and ffmpeg was not found"))?;
                let ext = if url.contains("opus") {
                    "opus"
                } else if url.contains("aac") {
                    "m4a"
                } else {
                    "mp3"
                };
                let dest = unique_path(&dir, &stem, ext);
                waxlab_fs::write_via_temp(waxlab_fs::real(), &dest, |tmp| -> Result<(), Error> {
                    let out = waxlab_shared::sys::command(&ffmpeg)
                        .args(["-y", "-i", &url, "-c", "copy"])
                        .arg(tmp)
                        .output()?;
                    if !out.status.success() {
                        let err = String::from_utf8_lossy(&out.stderr);
                        return Err(anyhow!(
                            "ffmpeg failed downloading SoundCloud HLS: {}",
                            err.chars().take(200).collect::<String>()
                        ));
                    }
                    Ok(())
                })?;
                (dest, meta)
            }
        }
        Platform::Youtube => {
            let mut downloaded = None;
            if let Ok(Some((url, ext, ua))) = youtube::resolve_audio_url(&track.id) {
                let dest = unique_path(&dir, &stem, &ext);
                // A failed attempt leaves nothing behind (temp removed by waxlab-fs)
                if download_http_file(&url, &dest, Some(ua)).is_ok() {
                    downloaded = Some(dest);
                }
            }
            let dest = match downloaded {
                Some(d) => d,
                None => download_with_ytdlp(&track.url, &dir, &stem)?,
            };
            (dest, DownloadMetadata::default())
        }
    };

    tag_downloaded_file(&dest, track, meta);
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_rendering_and_sanitization() {
        let track = StreamTrack {
            platform: Platform::Tidal,
            id: "123".to_string(),
            title: "One More Time / Edit".to_string(),
            artists: vec!["Daft Punk".to_string()],
            album: Some("Discovery".to_string()),
            album_id: None,
            duration: Some(320_000),
            isrc: Some("GBDUW0000053".to_string()),
            url: "https://tidal.com/browse/track/123".to_string(),
            art: None,
            explicit: false,
        };
        assert_eq!(
            render_template("${title} - ${album}", &track),
            "One More Time _ Edit - Discovery"
        );
        assert_eq!(
            render_template("${artists} - ${title}", &track),
            "Daft Punk - One More Time _ Edit"
        );

        let no_album = StreamTrack { album: None, ..track };
        assert_eq!(
            render_template("${title} - ${album}", &no_album),
            "One More Time _ Edit"
        );
    }
}
