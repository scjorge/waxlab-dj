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
    let client = waxlab_shared::http::blocking()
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
/// Longest stem a template renders: room is left for " (999)", the extension and yt-dlp's
/// ".part" under the 255-byte limit of file names
pub const MAX_STEM_BYTES: usize = 200;

pub fn sanitize_filename(name: &str) -> String {
    // No leading dots/spaces either: a download must never become a hidden file
    let name = name.trim().trim_start_matches('.');
    waxlab_fs::sanitize_component(name, "track")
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

    let mut stem = sanitize_filename(if collapsed.is_empty() { &rendered } else { &collapsed });
    if stem.len() > MAX_STEM_BYTES {
        let mut cut = MAX_STEM_BYTES;
        while !stem.is_char_boundary(cut) {
            cut -= 1;
        }
        stem.truncate(cut);
        stem.truncate(stem.trim_end_matches([' ', '.']).len());
    }
    stem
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

/// A stem being written by a download of this process: no other download gets it until it is
/// dropped (by then the file exists). Keys are lowercase: case-insensitive disks see one name.
pub(crate) struct Reserved {
    path: PathBuf,
    key: PathBuf,
}

impl AsRef<Path> for Reserved {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for Reserved {
    fn drop(&mut self) {
        reserved_stems()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.key);
    }
}

fn reserved_stems() -> &'static std::sync::Mutex<std::collections::HashSet<PathBuf>> {
    static SET: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> = std::sync::OnceLock::new();
    SET.get_or_init(Default::default)
}

fn stem_key(dir: &Path, stem: &str) -> PathBuf {
    dir.join(stem.to_lowercase())
}

/// Reserve the first free stem among `stem`, `stem (1)`, `stem (2)`…, where `exists` says
/// whether a file already takes a candidate. `path` builds the path handed out.
fn reserve_stem(dir: &Path, stem: &str, exists: impl Fn(&str) -> bool, path: impl Fn(&str) -> PathBuf) -> Reserved {
    let mut set = reserved_stems()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let candidates = std::iter::once(stem.to_string())
        .chain((1..1000).map(|i| format!("{stem} ({i})")))
        .chain(std::iter::once(format!("{stem}-{}", crate::now())));
    for candidate in candidates {
        let key = stem_key(dir, &candidate);
        if !set.contains(&key) && !exists(&candidate) {
            set.insert(key.clone());
            return Reserved {
                path: path(&candidate),
                key,
            };
        }
    }
    // Unreachable in practice (the timestamped name is free); stay unique anyway
    let candidate = format!("{stem}-{}-{}", crate::now(), set.len());
    let key = stem_key(dir, &candidate);
    set.insert(key.clone());
    Reserved {
        path: path(&candidate),
        key,
    }
}

/// A free `<stem>.<ext>` in `dir` (`<stem> (1).<ext>`… when taken), reserved while it is written
pub(crate) fn unique_path(dir: &Path, stem: &str, ext: &str) -> Reserved {
    let file = |c: &str| dir.join(format!("{c}.{ext}"));
    reserve_stem(dir, stem, |c| file(c).exists(), file)
}

/// Download `url` to a free `<stem>.<ext>` in `dir`, reserved until the file is complete
pub(crate) fn download_http_unique(url: &str, dir: &Path, stem: &str, ext: &str) -> Result<PathBuf, Error> {
    let slot = unique_path(dir, stem, ext);
    download_http_file(url, slot.as_ref(), None)?;
    Ok(slot.as_ref().to_path_buf())
}

/// Whether a file in `dir` has the stem `stem`, whatever its extension
fn stem_taken(dir: &Path, stem: &str) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            let p = e.path();
            p.file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.to_lowercase() == stem.to_lowercase())
        })
    })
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
    let mut builder = waxlab_shared::http::blocking().timeout(Duration::from_secs(120));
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
    let client = waxlab_shared::http::blocking()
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

/// A free stem for yt-dlp, which picks the extension itself: taken by a file of any extension.
/// The reservation's path is `dir/<stem>`.
fn next_unique_stem(dir: &Path, stem: &str) -> Reserved {
    reserve_stem(dir, stem, |c| stem_taken(dir, c), |c| dir.join(c))
}

/// One track through yt-dlp: a long mix on a slow connection still fits
const YTDLP_DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

fn download_with_ytdlp(target: &str, dir: &Path, stem: &str) -> Result<PathBuf, Error> {
    let ytdlp_bin = ytdlp::ensure_ytdlp()?;
    // Held until yt-dlp is done: no other download takes this stem meanwhile
    let slot = next_unique_stem(dir, stem);
    let unique_stem = slot
        .as_ref()
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| stem.to_string());
    let out_tpl = dir.join(format!("{unique_stem}.%(ext)s"));
    let out = waxlab_media::output_with_timeout(
        waxlab_media::command(&ytdlp_bin)
            .args([
                "--no-playlist",
                "--no-warnings",
                "--no-overwrites",
                "--print",
                "after_move:filepath",
                "-f",
                "bestaudio[ext=m4a]/bestaudio",
                "-o",
            ])
            .arg(&out_tpl)
            .arg(target),
        YTDLP_DOWNLOAD_TIMEOUT,
    )?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(anyhow!(
            "yt-dlp download failed: {}",
            err.chars().take(250).collect::<String>()
        ));
    }
    downloaded_file(dir, &unique_stem, &out.stdout)
}

/// The file yt-dlp wrote: the path it printed, else the one with our stem (whatever extension
/// it chose). Never a path that does not exist.
fn downloaded_file(dir: &Path, stem: &str, stdout: &[u8]) -> Result<PathBuf, Error> {
    let printed = String::from_utf8_lossy(stdout)
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .map(PathBuf::from);
    if let Some(p) = printed.filter(|p| p.is_file()) {
        return Ok(p);
    }
    std::fs::read_dir(dir)
        .ok()
        .and_then(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .find(|p| p.is_file() && p.file_stem().and_then(|s| s.to_str()) == Some(stem))
        })
        .ok_or_else(|| anyhow!("yt-dlp finished but the downloaded file was not found"))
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
            (
                download_http_unique(&url, &dir, &stem, &ext)?,
                DownloadMetadata::default(),
            )
        }
        Platform::Soundcloud => {
            let target = if track.url.is_empty() { &track.id } else { &track.url };
            let (url, is_hls, meta) =
                soundcloud::SoundCloud { session }.resolve_track_stream_with_meta(target, &track.id)?;
            if !is_hls {
                let ext = ext_from_mime_or_url(None, &url, "mp3");
                (download_http_unique(&url, &dir, &stem, &ext)?, meta)
            } else {
                if waxlab_media::ffmpeg().is_none() {
                    return Err(anyhow!(
                        "SoundCloud track only provides HLS stream and ffmpeg was not found"
                    ));
                }
                let ext = if url.contains("opus") {
                    "opus"
                } else if url.contains("aac") {
                    "m4a"
                } else {
                    "mp3"
                };
                let slot = unique_path(&dir, &stem, ext);
                let job = waxlab_media::FfmpegJob::new().input(&url).args(["-c", "copy"]);
                use waxlab_media::Transcoder;
                waxlab_media::FfmpegTranscoder::default()
                    .transcode(&job, slot.as_ref(), &waxlab_media::Control::default())
                    .map_err(|e| anyhow!("ffmpeg failed downloading SoundCloud HLS: {e}"))?;
                (slot.as_ref().to_path_buf(), meta)
            }
        }
        Platform::Youtube => {
            let mut downloaded = None;
            if let Ok(Some((url, ext, ua))) = youtube::resolve_audio_url(&track.id) {
                let slot = unique_path(&dir, &stem, &ext);
                // A failed attempt leaves nothing behind (temp removed by waxlab-fs)
                if download_http_file(&url, slot.as_ref(), Some(ua)).is_ok() {
                    downloaded = Some(slot.as_ref().to_path_buf());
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

    fn path_of(p: &impl AsRef<Path>) -> PathBuf {
        p.as_ref().to_path_buf()
    }

    #[test]
    fn a_name_being_downloaded_is_never_handed_out_twice() {
        // Bug: two downloads at once got the same name; the second replaced the first file
        let d = tempfile::tempdir().unwrap();
        let first = unique_path(d.path(), "Song", "mp3");
        let second = unique_path(d.path(), "Song", "mp3");
        assert_eq!(path_of(&first), d.path().join("Song.mp3"));
        assert_eq!(path_of(&second), d.path().join("Song (1).mp3"));
        // yt-dlp picks a stem for any extension: the reserved ones are taken too
        let stem = next_unique_stem(d.path(), "song");
        assert_eq!(path_of(&stem), d.path().join("song (2)"));
        drop(first);
        assert_eq!(
            path_of(&unique_path(d.path(), "Song", "mp3")),
            d.path().join("Song.mp3")
        );
    }

    #[test]
    fn a_stem_is_taken_by_a_file_of_any_extension() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("Song.flac"), b"mine").unwrap();
        std::fs::write(d.path().join("Song (1).webm"), b"mine").unwrap();
        assert_eq!(path_of(&next_unique_stem(d.path(), "Song")), d.path().join("Song (2)"));
    }

    #[test]
    fn the_ytdlp_result_is_a_file_that_exists() {
        // Bug: a success with an extension outside a fixed list reported a ".m4a" that didn't exist
        let d = tempfile::tempdir().unwrap();
        assert!(downloaded_file(d.path(), "Song", b"").is_err());
        let webm = d.path().join("Song.webm");
        std::fs::write(&webm, b"x").unwrap();
        assert_eq!(downloaded_file(d.path(), "Song", b"\n").unwrap(), webm);
        let printed = d.path().join("Other.opus");
        std::fs::write(&printed, b"x").unwrap();
        let out = format!("{}\n", printed.display());
        assert_eq!(downloaded_file(d.path(), "Song", out.as_bytes()).unwrap(), printed);
    }

    #[test]
    fn long_titles_leave_room_for_the_counter_and_the_extension() {
        // Bug: a 255-byte name plus " (1).flac" was too long to create
        let track = StreamTrack {
            platform: Platform::Youtube,
            id: "1".to_string(),
            title: "ação ".repeat(80),
            artists: vec!["A".repeat(100)],
            album: None,
            album_id: None,
            duration: None,
            isrc: None,
            url: String::new(),
            art: None,
            explicit: false,
        };
        let stem = render_template("${artists} - ${title}", &track);
        assert!(stem.len() <= MAX_STEM_BYTES, "{} bytes", stem.len());
        let d = tempfile::tempdir().unwrap();
        let dest = unique_path(d.path(), &stem, "flac");
        std::fs::write(path_of(&dest), b"x").unwrap();
        let next = unique_path(d.path(), &stem, "flac");
        std::fs::write(path_of(&next), b"x").expect("the counted name can be created");
    }
}
