use anyhow::Error;
use std::path::PathBuf;
use std::collections::HashMap;
use std::fs::read_dir;
use std::path::Path;
use std::io::Cursor;
use walkdir::WalkDir;
use image::{ImageFormat, ImageReader};
use serde::{Deserialize, Serialize};
use waxlab_tag::{AudioFileFormat, Field, Tag, TagImpl, EXTENSIONS, TagSeparators};
use waxlab_playlist::{UIPlaylist, get_files_from_playlist_file};

pub struct QuickTag {}

impl QuickTag {
    /// Load all files from folder
    pub fn load_files_path(path: impl AsRef<Path>, recursive: bool, separators: &TagSeparators, skip: usize, limit: usize) -> Result<QuickTagData, Error> {
        // Check if path to playlist
        if !path.as_ref().is_dir() {
            return QuickTag::load_files(get_files_from_playlist_file(path)?, separators);
        }
        
        let mut files = vec![];
        // Load recursivly
        if recursive {
            for e in WalkDir::new(path) {
                if let Ok(entry) = e {
                    // Filter extensions to not make large arrays
                    if EXTENSIONS.iter().any(|e| entry.path().extension().unwrap_or_default().to_ascii_lowercase() == *e) {
                        files.push(entry.path().to_owned());
                    }
                }
            }
        } else {
            //  Load just dir
            for entry in read_dir(path)? {
                // Check if valid
                if entry.is_err() {
                    continue;
                }
                let entry = entry.unwrap();
                // Skip dirs
                if entry.path().is_dir() {
                    continue;
                }
                // Filter extensions to not make large arrays
                if EXTENSIONS.iter().any(|e| entry.path().extension().unwrap_or_default().to_ascii_lowercase() == *e) {
                    files.push(entry.path());
                }
            }
        }
        
        let files = files.into_iter().skip(skip).take(limit).collect();
        QuickTag::load_files(files, separators)
    }

    /// Load all files from playlist
    pub fn load_files_playlist(playlist: &UIPlaylist, separators: &TagSeparators) -> Result<QuickTagData, Error> {
        QuickTag::load_files(playlist.get_files()?, separators)
    }

    /// Check extension and load file
    pub fn load_files(files: Vec<PathBuf>, separators: &TagSeparators) -> Result<QuickTagData, Error> {
        let mut out = vec![];
        let mut failed = vec![];
        for path in files {
            if EXTENSIONS.iter().any(|e| path.extension().unwrap_or_default().to_ascii_lowercase() == *e) {
                match QuickTagFile::from_path(&path, separators) {
                    Ok(t) => out.push(t),
                    Err(e) => {
                        failed.push(QuickTagFailed::new(&path, e.to_string()));
                        error!("Error loading file: {:?} {}", path, e);
                    }
                }
            }
        }
        Ok(QuickTagData {
            files: out,
            failed
        })
    }

}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuickTagData {
    pub files: Vec<QuickTagFile>,
    pub failed: Vec<QuickTagFailed>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickTagFailed {
    pub path: PathBuf,
    pub error: String
}

impl QuickTagFailed {
    /// Create new instance
    pub fn new(path: impl AsRef<Path>, error: impl Into<String>) -> QuickTagFailed {
        QuickTagFailed { path: path.as_ref().into(), error: error.into() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct QuickTagFile {
    path: PathBuf,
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
    file_size: Option<u64>,
    modified_at: Option<u64>,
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
        let all_tags = all_tags.into_iter().map(|(k, v)| (k, v.into_iter().map(|v| v.replace("\0", "")).collect::<Vec<_>>())).collect();
        let props = waxlab_tag::read_audio_properties(path.as_ref());

        Ok(QuickTagFile {
            path: path.as_ref().to_owned(),
            format: tag_wrap.format(),
            // Show files with missing title / artist as well, title falls back to filename
            title: tag.get_field(Field::Title)
                .and_then(|t| t.into_iter().find(|t| !t.trim().is_empty()))
                .unwrap_or_else(|| path.as_ref().file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()),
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
        value.into_iter()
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
        let img = ImageReader::new(Cursor::new(&picture.data)).with_guessed_format()?.decode()?;
        // Downscale and save
        let scaled = img.thumbnail_exact(50, 50);
        let mut out = vec![];
        scaled.write_to(&mut Cursor::new(&mut out), ImageFormat::Jpeg)?;
        Ok(out)
    }
}
