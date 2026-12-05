//! Finding the audio files a batch job works on (Converter, Analyzer, Repair, Loudness, Quick Tag):
//! a folder (optionally with subfolders) or an M3U playlist. Read-only.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use waxlab_playlist::{get_files_from_playlist_file, PLAYLIST_EXTENSIONS};

/// Hidden entries and the system folders of removable drives are never scanned
pub fn is_hidden_or_system_entry(entry: &walkdir::DirEntry) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    name.starts_with('.')
        || name.eq_ignore_ascii_case("$RECYCLE.BIN")
        || name.eq_ignore_ascii_case("System Volume Information")
}

/// Every supported audio file under `path`, sorted
pub fn audio_files(path: &Path, subfolders: bool) -> Vec<PathBuf> {
    audio_files_with_progress(path, subfolders, &AtomicBool::new(false), |_, _| {})
}

/// Like [`audio_files`], reporting `(files found, folder)` at most every 200 ms and stopping early
/// when `stop` is set
pub fn audio_files_with_progress<F>(
    path: &Path,
    subfolders: bool,
    stop: &AtomicBool,
    mut on_progress: F,
) -> Vec<PathBuf>
where
    F: FnMut(usize, &Path),
{
    let mut files = Vec::new();
    let walker = if subfolders {
        walkdir::WalkDir::new(path)
    } else {
        walkdir::WalkDir::new(path).max_depth(1)
    };
    let mut last_emit = Instant::now();
    let every = Duration::from_millis(200);
    for entry in walker
        .into_iter()
        .filter_entry(|e| !is_hidden_or_system_entry(e))
        .filter_map(|e| e.ok())
    {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        if entry.file_type().is_dir() {
            if last_emit.elapsed() >= every {
                on_progress(files.len(), entry.path());
                last_emit = Instant::now();
            }
        } else if entry.file_type().is_file() {
            let supported = entry
                .path()
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(waxlab_media::formats::is_supported);
            if supported {
                files.push(entry.path().to_path_buf());
                if last_emit.elapsed() >= every {
                    on_progress(files.len(), entry.path().parent().unwrap_or(path));
                    last_emit = Instant::now();
                }
            }
        }
    }
    files.sort();
    files
}

/// Which job a folder scan is for (its progress event)
#[derive(Debug, Clone, Copy)]
pub enum ScanJob {
    Analyzer,
    Repair,
}

/// Files found so far while scanning a job's folder
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum ScanEvent {
    #[serde(rename_all = "camelCase")]
    AnalyzerScanning { files_found: usize, current_dir: String },
    #[serde(rename_all = "camelCase")]
    RepairScanning { files_found: usize, current_dir: String },
}

crate::event_value!(ScanEvent);

impl ScanJob {
    fn event(self, files_found: usize, current_dir: String) -> serde_json::Value {
        match self {
            ScanJob::Analyzer => ScanEvent::AnalyzerScanning {
                files_found,
                current_dir,
            },
            ScanJob::Repair => ScanEvent::RepairScanning {
                files_found,
                current_dir,
            },
        }
        .into()
    }
}

/// The files of a batch job when the UI didn't send a list: the playlist or folder in the config,
/// reporting `{action, filesFound, currentDir}` while scanning (Analyzer, Repair). Stops early with
/// `stop`.
pub async fn scan_reporting(
    events: &crate::Events,
    job: ScanJob,
    path: Option<PathBuf>,
    subfolders: bool,
    stop: waxlab_tag::StopToken,
) -> Vec<PathBuf> {
    let Some(path) = path else {
        return Vec::new();
    };
    let dir_name = |p: &Path| p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
    events.emit(job.event(0, dir_name(&path)));
    let events = events.clone();
    tokio::task::spawn_blocking(move || {
        if is_m3u_file(&path) {
            return m3u_audio_files(&path);
        }
        audio_files_with_progress(&path, subfolders, stop.flag(), |count, dir| {
            events.emit(job.event(count, dir_name(dir)));
        })
    })
    .await
    .unwrap_or_default()
}

/// An existing M3U / M3U8 playlist file
pub fn is_m3u_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| PLAYLIST_EXTENSIONS.iter().any(|ext| e.eq_ignore_ascii_case(ext)))
}

/// The existing, taggable audio files a playlist lists (empty when it can't be read)
pub fn m3u_audio_files(path: &Path) -> Vec<PathBuf> {
    match get_files_from_playlist_file(path) {
        Ok(list) => list
            .into_iter()
            .filter(|f| f.is_file() && waxlab_tag::is_supported_audio_path(f))
            .collect(),
        Err(e) => {
            log::warn!("Failed reading M3U playlist {}: {e}", path.display());
            Vec::new()
        }
    }
}

/// The files of a batch: the explicit list if given, else the playlist or folder at `path`
pub fn batch_files(files: Option<Vec<PathBuf>>, path: Option<&Path>, subfolders: bool) -> Vec<PathBuf> {
    match (files, path) {
        (Some(list), _) => list,
        (None, Some(p)) if is_m3u_file(p) => m3u_audio_files(p),
        (None, Some(p)) => audio_files(p, subfolders),
        (None, None) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_audio_skips_hidden_and_system_folders_and_respects_depth() {
        let d = tempfile_dir();
        let root = d.path();
        for f in [
            "a.mp3",
            "b.FLAC",
            "notes.txt",
            ".hidden.mp3",
            "sub/c.wav",
            ".git/d.mp3",
            "$RECYCLE.BIN/e.mp3",
        ] {
            let p = root.join(f);
            std::fs::create_dir_all(p.parent().unwrap_or(root)).ok();
            std::fs::write(&p, b"x").ok();
        }
        let names = |v: Vec<PathBuf>| -> Vec<String> {
            v.iter()
                .map(|p| p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/"))
                .collect()
        };
        assert_eq!(names(audio_files(root, true)), ["a.mp3", "b.FLAC", "sub/c.wav"]);
        assert_eq!(names(audio_files(root, false)), ["a.mp3", "b.FLAC"]);
        let stop = AtomicBool::new(true);
        assert!(audio_files_with_progress(root, true, &stop, |_, _| {}).is_empty());
    }

    #[test]
    fn explicit_list_wins_then_playlist_then_folder() {
        let d = tempfile_dir();
        let root = d.path();
        std::fs::write(root.join("a.mp3"), b"x").ok();
        std::fs::write(root.join("b.mp3"), b"x").ok();
        std::fs::write(root.join("list.m3u"), "b.mp3\nmissing.mp3\n").ok();
        assert_eq!(
            batch_files(Some(vec!["/x.mp3".into()]), Some(root), true),
            [PathBuf::from("/x.mp3")]
        );
        assert!(is_m3u_file(&root.join("list.m3u")));
        let from_list = batch_files(None, Some(&root.join("list.m3u")), true);
        assert_eq!(from_list.len(), 1);
        assert!(from_list[0].ends_with("b.mp3"));
        assert_eq!(batch_files(None, Some(root), true).len(), 2);
        assert!(batch_files(None, None, true).is_empty());
    }

    fn tempfile_dir() -> waxlab_test_support::TestDir {
        waxlab_test_support::TestDir::new("scan")
    }
}
