//! Scanning the library roots: reading tags of audio files and indexing what changed.

use super::*;

fn is_audio_ext(ext: &str) -> bool {
    waxlab_media::formats::is_supported(ext)
}

#[derive(Debug, Clone, Default)]
pub struct ScannedTrackInput {
    pub path: PathBuf,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub genre: String,
    pub year: Option<i32>,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub mood: String,
    pub comments: String,
    pub rating: i64,
    pub file_size: u64,
    pub mtime_sec: i64,
    pub fast_hash: String,
}

/// Rating (1-5), mood and comments exactly as the library stores them
pub fn extract_extra_tags(t: &dyn waxlab_tag::TagImpl) -> (i64, String, String) {
    let rating = t.get_rating().unwrap_or(0) as i64;
    let mood = t
        .get_field(waxlab_tag::Field::Mood)
        .and_then(|v| v.into_iter().find(|s| !s.trim().is_empty()))
        .map(|s| s.replace('\0', "").trim().to_string())
        .unwrap_or_default();
    let mut comments = String::new();
    for key in ["COMM", "COMMENT", "©cmt", "COMMENTS"] {
        if let Some(vals) = t.get_raw(key) {
            let cleaned: Vec<String> = vals
                .into_iter()
                .map(|s| s.replace('\0', "").trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !cleaned.is_empty() {
                comments = cleaned.join(", ");
                break;
            }
        }
    }
    (rating, mood, comments)
}

/// Read everything the library indexes from one file (single tag parse, no DB access).
pub fn read_scanned_track(p: &Path) -> ScannedTrackInput {
    use waxlab_tag::{Field, Tag};
    let mut out = ScannedTrackInput {
        path: p.to_path_buf(),
        title: p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string(),
        ..Default::default()
    };
    if let Ok(tag_file) = Tag::load_file(p, false) {
        let t = tag_file.tag();
        let first = |f: Field| -> Option<String> {
            t.get_field(f)
                .and_then(|v| v.into_iter().find(|s| !s.trim().is_empty()))
                .map(|s| s.replace('\0', "").trim().to_string())
        };
        if let Some(a) = first(Field::Artist) {
            out.artist = a;
        }
        if let Some(tt) = first(Field::Title) {
            out.title = tt;
        }
        if let Some(al) = first(Field::Album) {
            out.album = al;
        }
        if let Some(g) = first(Field::Genre) {
            out.genre = g;
        }
        out.bpm = waxlab_tag::read_bpm(*t).map(|b| b as f32);
        out.key = waxlab_tag::read_key(*t);
        out.year = t.get_date().map(|d| d.year);
        let (rating, mood, comments) = extract_extra_tags(*t);
        out.rating = rating;
        out.mood = mood;
        out.comments = comments;
    }
    let (file_size, mtime_sec) = crate::similarity::identity::get_file_stat(p);
    out.file_size = file_size;
    out.mtime_sec = mtime_sec;
    out.fast_hash = crate::similarity::identity::compute_partial_fast_hash(p, file_size).unwrap_or_default();
    out
}

pub fn is_library_audio_ext(ext: &str) -> bool {
    is_audio_ext(ext)
}
