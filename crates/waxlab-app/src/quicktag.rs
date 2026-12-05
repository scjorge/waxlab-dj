// Moved from waxlab-ui (refactor 3.8-3.12): legacy code, unwrap/expect cleanup is phase 5
#![allow(clippy::unwrap_used, clippy::expect_used)]

use anyhow::Error;
use image::{ImageFormat, ImageReader};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::read_dir;
use std::io::Cursor;
use std::path::Path;
use std::path::PathBuf;
use walkdir::WalkDir;
use waxlab_playlist::{get_files_from_playlist_file, UIPlaylist};
use waxlab_tag::{AudioFileFormat, Field, Tag, TagImpl, TagSeparators};

pub struct QuickTag {}

impl QuickTag {
    /// Collect audio file paths from folder or playlist without reading tags yet.
    /// When `max_files` is Some(n), stops walking immediately once `n` files are found.
    pub fn collect_folder_files(
        path: impl AsRef<Path>,
        recursive: bool,
        max_files: Option<usize>,
    ) -> Result<Vec<PathBuf>, Error> {
        if !path.as_ref().is_dir() {
            let mut list = get_files_from_playlist_file(path)?;
            if let Some(max) = max_files {
                list.truncate(max);
            }
            return Ok(list);
        }
        let mut files = vec![];
        let cap = max_files.unwrap_or(usize::MAX);
        if recursive {
            for e in WalkDir::new(path)
                .into_iter()
                .filter_entry(|e| !crate::scan::is_hidden_or_system_entry(e))
            {
                if let Ok(entry) = e {
                    if !entry.file_type().is_file() {
                        continue;
                    }
                    if waxlab_tag::is_supported_audio_path(&entry.path()) {
                        files.push(entry.path().to_owned());
                        if files.len() >= cap {
                            break;
                        }
                    }
                }
            }
        } else {
            for entry in read_dir(path)? {
                let Ok(entry) = entry else {
                    continue;
                };
                if entry.path().is_dir() {
                    continue;
                }
                if waxlab_tag::is_supported_audio_path(&entry.path()) {
                    files.push(entry.path());
                    if files.len() >= cap {
                        break;
                    }
                }
            }
        }
        if max_files.is_none() {
            files.sort();
        }
        Ok(files)
    }

    /// Load all files from folder
    pub fn load_files_path(
        path: impl AsRef<Path>,
        recursive: bool,
        separators: &TagSeparators,
        skip: usize,
        limit: usize,
    ) -> Result<QuickTagData, Error> {
        let max_files = if skip == 0 && limit < usize::MAX {
            Some(limit)
        } else {
            None
        };
        let files = Self::collect_folder_files(path, recursive, max_files)?;
        let files = files.into_iter().skip(skip).take(limit).collect();
        QuickTag::load_files(files, separators)
    }

    /// Load all files from playlist
    pub fn load_files_playlist(playlist: &UIPlaylist, separators: &TagSeparators) -> Result<QuickTagData, Error> {
        QuickTag::load_files(playlist.get_files()?, separators)
    }

    /// Check extension and load file (batch SQLite qt_cache lookup + bounded parallel tag parsing)
    pub fn load_files(files: Vec<PathBuf>, separators: &TagSeparators) -> Result<QuickTagData, Error> {
        Self::load_files_inner(files, separators, true)
    }

    /// Same as `load_files`, but skips expensive `relink_moved_candidates` lookups (e.g. for Library / Saved tracks).
    pub fn load_files_no_relink(files: Vec<PathBuf>, separators: &TagSeparators) -> Result<QuickTagData, Error> {
        Self::load_files_inner(files, separators, false)
    }

    fn load_files_inner(
        files: Vec<PathBuf>,
        separators: &TagSeparators,
        run_relink: bool,
    ) -> Result<QuickTagData, Error> {
        let mut out: Vec<Option<QuickTagFile>> = Vec::with_capacity(files.len());
        let mut misses: Vec<(usize, PathBuf, String, i64, u64)> = Vec::new();

        // 1. Stat & batch-lookup qt_cache under a single SQLite lock
        let valid_files: Vec<PathBuf> = files
            .into_iter()
            .filter(|p| waxlab_tag::is_supported_audio_path(p))
            .collect();

        let stats: Vec<(PathBuf, String, u64, i64)> = valid_files
            .into_iter()
            .map(|p| {
                let (size, mtime) = crate::similarity::identity::get_file_stat(&p);
                let p_str = p.to_string_lossy().to_string();
                (p, p_str, size, mtime)
            })
            .collect();

        out.resize_with(stats.len(), || None);

        let _ = crate::similarity::db::with_db(|db| {
            for (idx, (p, p_str, size, mtime)) in stats.iter().enumerate() {
                if let Some(cached_json) = db.qt_cache_get(p_str, *mtime, *size) {
                    if let Ok(qt) = serde_json::from_str::<QuickTagFile>(&cached_json) {
                        out[idx] = Some(qt);
                        continue;
                    }
                }
                misses.push((idx, p.clone(), p_str.clone(), *mtime, *size));
            }
            Ok(())
        });

        // If db lock failed, fall back to parsing all
        if misses.is_empty() && out.iter().all(|o| o.is_none()) && !stats.is_empty() {
            for (idx, (p, p_str, size, mtime)) in stats.iter().enumerate() {
                misses.push((idx, p.clone(), p_str.clone(), *mtime, *size));
            }
        }

        // 2. Parse cache misses in parallel with bounded workers (2-4 threads: fast on SSD, safe on HDD)
        let mut failed = vec![];
        let mut to_cache: Vec<(String, i64, u64, String)> = Vec::new();

        if !misses.is_empty() {
            let workers = std::thread::available_parallelism()
                .map(|n| n.get().clamp(2, 4))
                .unwrap_or(4)
                .min(misses.len());
            let next_idx = std::sync::atomic::AtomicUsize::new(0);
            let parsed_slots: std::sync::Mutex<Vec<(usize, Result<QuickTagFile, String>, String, i64, u64)>> =
                std::sync::Mutex::new(Vec::with_capacity(misses.len()));

            std::thread::scope(|s| {
                for _ in 0..workers {
                    s.spawn(|| loop {
                        let i = next_idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= misses.len() {
                            break;
                        }
                        let (orig_idx, ref p, ref p_str, mtime, size) = misses[i];
                        let res = QuickTagFile::from_path(p, separators).map_err(|e| e.to_string());
                        if let Ok(mut guard) = parsed_slots.lock() {
                            guard.push((orig_idx, res, p_str.clone(), mtime, size));
                        }
                    });
                }
            });

            if let Ok(results) = parsed_slots.into_inner() {
                for (orig_idx, res, p_str, mtime, size) in results {
                    match res {
                        Ok(t) => {
                            if let Ok(json_str) = serde_json::to_string(&t) {
                                to_cache.push((p_str, mtime, size, json_str));
                            }
                            out[orig_idx] = Some(t);
                        }
                        Err(e) => {
                            let p = &stats[orig_idx].0;
                            failed.push(QuickTagFailed::new(p, e.clone()));
                            error!("Error loading file: {:?} {}", p, e);
                        }
                    }
                }
            }
        }

        if !to_cache.is_empty() || (run_relink && !misses.is_empty()) {
            let relink_candidates: Vec<(PathBuf, u64, i64)> = if run_relink {
                misses
                    .iter()
                    .map(|(_, p, _, mtime, size)| (p.clone(), *size, *mtime))
                    .collect()
            } else {
                Vec::new()
            };
            let _ = crate::similarity::db::with_db(|db| {
                if !to_cache.is_empty() {
                    db.qt_cache_put_many(&to_cache);
                }
                if !relink_candidates.is_empty() {
                    db.relink_moved_candidates(&relink_candidates);
                }
                Ok(())
            });
        }

        let files_out = out.into_iter().flatten().collect();
        Ok(QuickTagData {
            files: files_out,
            failed,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuickTagData {
    pub files: Vec<QuickTagFile>,
    pub failed: Vec<QuickTagFailed>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickTagFailed {
    pub path: PathBuf,
    pub error: String,
}

impl QuickTagFailed {
    /// Create new instance
    pub fn new(path: impl AsRef<Path>, error: impl Into<String>) -> QuickTagFailed {
        QuickTagFailed {
            path: path.as_ref().into(),
            error: error.into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct QuickTagFile {
    pub path: PathBuf,
    format: AudioFileFormat,
    title: String,
    artists: Vec<String>,
    genres: Vec<String>,
    bpm: Option<i64>,
    rating: u8,
    tags: HashMap<String, Vec<String>>,
    year: Option<i32>,
    key: Option<String>,
    duration: Option<u64>,
    bitrate: Option<u32>,
    sample_rate: Option<u32>,
    bit_depth: Option<u8>,
    channels: Option<u8>,
    pub file_size: Option<u64>,
    pub modified_at: Option<u64>,
}

impl QuickTagFile {
    /// Load tags from path
    pub fn from_path(path: impl AsRef<Path>, separators: &TagSeparators) -> Result<QuickTagFile, Error> {
        // Allow files without any tag, so they can be tagged
        let mut tag_wrap = Tag::load_file(&path, true)?;
        tag_wrap.set_separators(separators);
        Ok(QuickTagFile::from_tag(path, &tag_wrap)?)
    }

    /// Load tags from `Tag`
    pub fn from_tag(path: impl AsRef<Path>, tag_wrap: &Tag) -> Result<QuickTagFile, Error> {
        let tag = tag_wrap.tag();
        let mut all_tags = tag.all_tags();
        // Insert overriden tags
        if let Some(v) = tag.get_raw("COMM") {
            all_tags.insert("COMM".to_string(), v);
        }
        if let Some(v) = tag.get_raw("USLT") {
            all_tags.insert("USLT".to_string(), v);
        }

        // Filter null bytes
        let all_tags = all_tags
            .into_iter()
            .map(|(k, v)| (k, v.into_iter().map(|v| v.replace("\0", "")).collect::<Vec<_>>()))
            .collect();
        let props = waxlab_tag::read_audio_properties(path.as_ref());

        Ok(QuickTagFile {
            path: path.as_ref().to_owned(),
            format: tag_wrap.format(),
            // Show files with missing title / artist as well, title falls back to filename
            title: tag
                .get_field(Field::Title)
                .and_then(|t| t.into_iter().find(|t| !t.trim().is_empty()))
                .unwrap_or_else(|| {
                    path.as_ref()
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default()
                }),
            artists: tag.get_field(Field::Artist).unwrap_or(vec![]),
            genres: tag.get_field(Field::Genre).unwrap_or(vec![]),
            rating: tag.get_rating().unwrap_or(0),
            bpm: Self::first_value(tag.get_field(Field::BPM), &["BPM", "TEMPO"], *tag)
                // Some apps write decimal BPM (eg. 89.5)
                .and_then(|b| b.replace(',', ".").parse::<f64>().ok())
                .map(|b| b.round() as i64)
                .filter(|b| *b > 0),
            tags: all_tags,
            year: tag.get_date().map(|d| d.year),
            key: Self::first_value(tag.get_field(Field::Key), &["INITIALKEY", "KEY"], *tag),
            duration: props.duration_ms,
            bitrate: props.bitrate,
            sample_rate: props.sample_rate,
            bit_depth: props.bit_depth,
            channels: props.channels,
            file_size: props.file_size,
            modified_at: props.modified_at,
        })
    }

    /// First non empty value of the field, falling back to other (non standard) tag names
    /// (eg. ID3 `TXXX:BPM` / `TXXX:INITIALKEY` written by some DJ apps)
    fn first_value(value: Option<Vec<String>>, fallback: &[&str], tag: &dyn TagImpl) -> Option<String> {
        value
            .into_iter()
            .chain(fallback.iter().map(|t| tag.get_raw(t)).flatten())
            .flatten()
            .map(|v| v.replace("\0", "").trim().to_string())
            .find(|v| !v.is_empty())
    }

    /// Load album art from tag and downscale
    pub fn get_art(path: impl AsRef<Path>) -> Result<Vec<u8>, Error> {
        // Load
        let tag_wrap = Tag::load_file(path, false)?;
        let tag = tag_wrap.tag();
        let pictures = tag.get_art();
        let picture = pictures.first().ok_or(anyhow!("Missing album art!"))?;
        let img = ImageReader::new(Cursor::new(&picture.data))
            .with_guessed_format()?
            .decode()?;
        // Downscale and save
        let scaled = img.thumbnail_exact(50, 50);
        let mut out = vec![];
        scaled.write_to(&mut Cursor::new(&mut out), ImageFormat::Jpeg)?;
        Ok(out)
    }
}
