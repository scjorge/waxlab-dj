// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;

use anyhow::Error;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::prelude::*;
use std::path::{Path, PathBuf};

pub const PLAYLIST_EXTENSIONS: [&str; 2] = ["m3u", "m3u8"];

// Playlist info from UI
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[ts(optional_fields = nullable)]
pub struct UIPlaylist {
    // base64
    pub data: String,
    pub filename: String,
    pub format: PlaylistFormat,
}

impl UIPlaylist {
    pub fn get_files(&self) -> Result<Vec<PathBuf>, Error> {
        let files = match self.format {
            PlaylistFormat::M3U => {
                // Decode base64 from JS
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(self.data[self.data.find(';').ok_or(anyhow!("Invalid data!"))? + 8..].trim())?;
                get_files_from_m3u(&decode_text(&bytes), None)
            }
        };
        // Filter extensions
        let out = files
            .iter()
            .filter(|f| waxlab_media::formats::by_path(f).is_some())
            .map(PathBuf::from)
            .collect();
        Ok(out)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum PlaylistFormat {
    M3U,
}

/// Get files from any playlist format
pub fn get_files_from_playlist_file(path: impl AsRef<Path>) -> Result<Vec<PathBuf>, Error> {
    // Validate extension
    if !PLAYLIST_EXTENSIONS.iter().any(|e| {
        &&path
            .as_ref()
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            == e
    }) {
        return Err(anyhow!("Unsupported playlist!").into());
    };

    // Load file
    let mut file = File::open(&path)?;
    let mut buf = vec![];
    file.read_to_end(&mut buf)?;

    // TODO: Check format if multiple

    // M3U
    Ok(get_files_from_m3u(
        &decode_text(&buf),
        path.as_ref().parent().map(Path::to_path_buf),
    ))
}

/// The text of a playlist file: UTF-8 (with or without a BOM), UTF-16 with a BOM, or else
/// Windows-1252, which Windows apps use for `.m3u` (accented names failed as "invalid utf-8")
fn decode_text(bytes: &[u8]) -> String {
    let no_bom = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(no_bom) {
        Ok(text) => text.to_string(),
        // Decoding sniffs a UTF-16 BOM, and falls back to Windows-1252 without one
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

/// `file:///music/a%20b.mp3` (also `file://localhost/…` and `file:///C:/…`) as a path
fn file_uri_path(entry: &str) -> Option<String> {
    let rest = entry
        .get(..7)
        .filter(|s| s.eq_ignore_ascii_case("file://"))
        .map(|_| &entry[7..])?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let decoded = urlencoding::decode(rest)
        .map(|d| d.into_owned())
        .unwrap_or_else(|_| rest.to_string());
    // "/C:/Music/a.mp3": the drive letter comes first on Windows
    let bytes = decoded.as_bytes();
    if bytes.len() > 2 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
        return Some(decoded[1..].to_string());
    }
    Some(decoded)
}

/// Get file list from M3U playlist
pub fn get_files_from_m3u(m3u: &str, base_path: Option<PathBuf>) -> Vec<PathBuf> {
    let clean = m3u.replace("\r", "\n").replace("\n\n", "\n");
    let entries = clean.split("\n");
    let mut out = vec![];
    for raw in entries {
        let entry = raw.trim().trim_start_matches('\u{feff}');
        if !entry.is_empty()
            && !entry.starts_with('#')
            && !entry.starts_with("http://")
            && !entry.starts_with("https://")
        {
            if let Some(path) = file_uri_path(entry) {
                out.push(PathBuf::from(path));
                continue;
            }
            // Decode
            let decoded = match urlencoding::decode(entry) {
                Ok(e) => e.trim().to_string(),
                Err(e) => {
                    warn!("Failed URLDecode: {e}");
                    entry.to_string()
                }
            };
            if decoded.is_empty() {
                continue;
            }
            if let Some(ref base) = base_path {
                let p = Path::new(&decoded);
                if p.is_absolute() {
                    out.push(p.to_path_buf());
                } else {
                    out.push(base.join(p));
                }
            } else {
                out.push(PathBuf::from(decoded));
            }
        }
    }
    out
}

/// Generate m3u playlist from paths
pub fn create_m3u_playlist(paths: &Vec<PathBuf>) -> String {
    let mut playlist = "#EXTM3U\r\n".to_string();
    for path in paths {
        playlist = format!("{playlist}{}\r\n", path.to_string_lossy());
    }
    playlist
}
