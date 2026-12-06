//! The text of an exported M3U playlist.

use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "M3uFormat")]
pub enum Format {
    /// UTF-8, `.m3u8`
    #[default]
    M3u8,
    /// The same UTF-8 text with the `.m3u` extension, for players that only open that
    M3u,
}

impl Format {
    pub fn ext(self) -> &'static str {
        match self {
            Format::M3u8 => "m3u8",
            Format::M3u => "m3u",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "M3uPaths")]
pub enum PathStyle {
    #[default]
    Absolute,
    /// Relative to the playlist file (a drive that carries the music); a track that can't be
    /// reached that way (another drive) keeps its absolute path
    Relative,
}

/// A track as the playlist lists it
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub path: String,
    pub artist: String,
    pub title: String,
    pub duration_sec: f32,
}

/// The playlist text (`#EXTM3U`, then `#EXTINF:<seconds>,<artist> - <title>` and the path of each
/// track), and how many tracks kept an absolute path although relative ones were asked for
pub fn render(tracks: &[Track], style: PathStyle, playlist_dir: &Path) -> (String, usize) {
    let mut out = String::from("#EXTM3U\n");
    let mut kept_absolute = 0;
    for t in tracks {
        let label = match (t.artist.trim(), t.title.trim()) {
            ("", "") => file_stem(&t.path),
            ("", title) => title.to_string(),
            (artist, "") => format!("{artist} - {}", file_stem(&t.path)),
            (artist, title) => format!("{artist} - {title}"),
        };
        let path = match style {
            PathStyle::Absolute => t.path.clone(),
            PathStyle::Relative => match relative(Path::new(&t.path), playlist_dir) {
                Some(rel) => rel.to_string_lossy().into_owned(),
                None => {
                    kept_absolute += 1;
                    t.path.clone()
                }
            },
        };
        let secs = if t.duration_sec > 0.0 {
            t.duration_sec.round() as i64
        } else {
            -1
        };
        // A line break in a tag would start a new entry
        let label = label.replace(['\r', '\n'], " ");
        out.push_str(&format!("#EXTINF:{secs},{label}\n{path}\n"));
    }
    (out, kept_absolute)
}

fn file_stem(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// `path` relative to the folder `base`, when both are absolute and on the same drive
pub fn relative(path: &Path, base: &Path) -> Option<PathBuf> {
    if !path.is_absolute() || !base.is_absolute() {
        return None;
    }
    let same = |a: &Component, b: &Component| match (a, b) {
        // Drive letters and UNC shares: case-insensitive, as Windows treats them
        (Component::Prefix(x), Component::Prefix(y)) => x
            .as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&y.as_os_str().to_string_lossy()),
        _ => a == b,
    };
    let p: Vec<Component> = path.components().collect();
    let b: Vec<Component> = base.components().collect();
    match (p.first(), b.first()) {
        (Some(x @ Component::Prefix(_)), Some(y)) | (Some(x), Some(y @ Component::Prefix(_))) if !same(x, y) => {
            return None
        }
        _ => {}
    }
    let common = p.iter().zip(&b).take_while(|(x, y)| same(x, y)).count();
    if common == 0 {
        return None;
    }
    let mut out = PathBuf::new();
    for _ in common..b.len() {
        out.push("..");
    }
    for c in &p[common..] {
        out.push(c.as_os_str());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(path: &str, artist: &str, title: &str) -> Track {
        Track {
            path: path.into(),
            artist: artist.into(),
            title: title.into(),
            duration_sec: 61.6,
        }
    }

    #[cfg(unix)]
    #[test]
    fn absolute_and_relative_paths() {
        let tracks = [track("/m/house/a.flac", "Ann", "Song"), track("/m/b.mp3", "", "")];
        let (text, kept) = render(&tracks, PathStyle::Absolute, Path::new("/m/lists"));
        assert_eq!(
            text,
            "#EXTM3U\n#EXTINF:62,Ann - Song\n/m/house/a.flac\n#EXTINF:62,b\n/m/b.mp3\n"
        );
        assert_eq!(kept, 0);
        let (text, _) = render(&tracks, PathStyle::Relative, Path::new("/m/lists"));
        assert!(text.contains("\n../house/a.flac\n") && text.ends_with("\n../b.mp3\n"));
    }

    #[cfg(windows)]
    #[test]
    fn another_drive_keeps_its_absolute_path() {
        let tracks = [track(r"D:\m\a.flac", "A", "B"), track(r"c:\m\b.mp3", "A", "B")];
        let (text, kept) = render(&tracks, PathStyle::Relative, Path::new(r"C:\lists"));
        assert_eq!(kept, 1);
        assert!(text.contains(r"D:\m\a.flac") && text.contains(r"..\m\b.mp3"));
    }

    #[test]
    fn a_line_break_in_a_tag_stays_on_its_line() {
        let (text, _) = render(&[track("/x.mp3", "A\nB", "C")], PathStyle::Absolute, Path::new("/"));
        assert_eq!(text.lines().nth(1), Some("#EXTINF:62,A B - C"));
    }
}
