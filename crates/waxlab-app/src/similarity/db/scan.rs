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
        out.bpm = first(Field::BPM)
            .and_then(|b| b.parse::<f32>().ok())
            .filter(|b| *b > 0.0);
        out.key = first(Field::Key);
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

impl SimilarityDb {
    pub fn scan_library_roots(&mut self, roots: &[String]) -> usize {
        self.scan_library_roots_with_progress(roots, |_, _, _, _, _, _, _, _, _| true)
    }

    pub fn scan_library_roots_with_progress<F>(&mut self, roots: &[String], mut on_progress: F) -> usize
    where
        F: FnMut(&str, &str, &str, usize, usize, usize, usize, usize, usize) -> bool,
    {
        use std::collections::HashSet;
        use waxlab_tag::{Field, Tag};

        let valid_roots: Vec<String> = roots.iter().filter(|r| Path::new(r).is_dir()).cloned().collect();
        let total_folders = valid_roots.len();

        // Pre-load existing indexed paths in O(1) HashSet to avoid per-file SQL queries
        let mut existing_paths: HashSet<String> = HashSet::new();
        if let Ok(mut stmt) = self.conn.prepare("SELECT root_id, rel_path, filename FROM audio_files") {
            if let Ok(rows) = stmt.query_map([], |r| {
                let root_id: String = r.get(0)?;
                let rel_path: String = r.get(1)?;
                let filename: String = r.get(2)?;
                Ok(self.resolve_file_path_str(&root_id, &rel_path, &filename))
            }) {
                for p in rows.flatten() {
                    existing_paths.insert(p);
                }
            }
        }

        let mut files: Vec<(usize, String, PathBuf)> = Vec::new();
        let mut dirs_scanned = 0usize;

        for (fi, root_str) in valid_roots.iter().enumerate() {
            let mut stack: Vec<PathBuf> = vec![PathBuf::from(root_str)];
            while let Some(dir) = stack.pop() {
                dirs_scanned += 1;
                let dir_str = dir.to_string_lossy().to_string();
                if !on_progress(
                    "scanning",
                    root_str,
                    &dir_str,
                    fi + 1,
                    total_folders,
                    dirs_scanned,
                    0,
                    files.len(),
                    0,
                ) {
                    return 0;
                }
                if !crate::similarity::is_path_in_library(&dir_str) {
                    continue;
                }
                let Ok(entries) = std::fs::read_dir(&dir) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with('.') {
                        continue;
                    }
                    let p = entry.path();
                    let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or_else(|_| p.is_dir());
                    if is_dir {
                        let p_str = p.to_string_lossy().to_string();
                        if crate::similarity::is_path_in_library(&p_str) {
                            stack.push(p);
                        }
                        continue;
                    }
                    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                    if is_audio_ext(ext) {
                        files.push((fi, root_str.clone(), p));
                    }
                }
            }
        }

        let total_files = files.len();
        let mut new_files: Vec<(usize, usize, String, PathBuf, String)> = Vec::new();
        for (idx, (fi, root_str, p)) in files.into_iter().enumerate() {
            let p_str = p.to_string_lossy().to_string();
            if !existing_paths.contains(&p_str) {
                new_files.push((idx, fi, root_str, p, p_str));
            }
        }

        if new_files.is_empty() {
            return 0;
        }

        struct PreparedIndexRow {
            fi: usize,
            root_str: String,
            p: PathBuf,
            p_str: String,
            ext: String,
            artist: String,
            title: String,
            album: String,
            genre: String,
            year: Option<i32>,
            bpm: Option<f32>,
            key: Option<String>,
            mood: String,
            comments: String,
            rating: i64,
            file_size: u64,
            mtime_sec: i64,
            duration_sec: f32,
            fast_hash: String,
            filename: String,
        }

        let mut added = 0usize;
        let workers = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 4))
            .unwrap_or(4);

        for chunk in new_files.chunks(128) {
            if let Some(&(first_idx, first_fi, ref first_root, ref first_p, _)) = chunk.first() {
                let cur_dir = first_p
                    .parent()
                    .map(|d| d.to_string_lossy().to_string())
                    .unwrap_or_else(|| first_root.clone());
                if !on_progress(
                    "indexing",
                    first_root,
                    &cur_dir,
                    first_fi + 1,
                    total_folders,
                    dirs_scanned,
                    first_idx,
                    total_files,
                    added,
                ) {
                    break;
                }
            }

            let next_i = std::sync::atomic::AtomicUsize::new(0);
            let prepared = std::sync::Mutex::new(Vec::<PreparedIndexRow>::with_capacity(chunk.len()));
            let thread_count = workers.min(chunk.len());

            std::thread::scope(|s| {
                for _ in 0..thread_count {
                    s.spawn(|| loop {
                        let i = next_i.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= chunk.len() {
                            break;
                        }
                        let (_, fi, ref root_str, ref p, ref p_str) = chunk[i];
                        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                        let mut artist = String::new();
                        let mut title = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
                        let mut album = String::new();
                        let mut genre = String::new();
                        let mut year: Option<i32> = None;
                        let mut bpm: Option<f32> = None;
                        let mut key: Option<String> = None;
                        let mut mood = String::new();
                        let mut comments = String::new();
                        let mut rating: i64 = 0;

                        if let Ok(tag_file) = Tag::load_file(p, true) {
                            let t = tag_file.tag();
                            let first = |f: Field| -> Option<String> {
                                t.get_field(f)
                                    .and_then(|v| v.into_iter().find(|s| !s.trim().is_empty()))
                                    .map(|s| s.replace('\0', "").trim().to_string())
                            };
                            if let Some(a) = first(Field::Artist) {
                                artist = a;
                            }
                            if let Some(tt) = first(Field::Title) {
                                title = tt;
                            }
                            if let Some(al) = first(Field::Album) {
                                album = al;
                            }
                            if let Some(g) = first(Field::Genre) {
                                genre = g;
                            }
                            if let Some(d) = t.get_date() {
                                if d.year > 0 {
                                    year = Some(d.year);
                                }
                            }
                            if let Some(b_str) = first(Field::BPM) {
                                if let Ok(b) = b_str.parse::<f32>() {
                                    if b > 0.0 {
                                        bpm = Some(b);
                                    }
                                }
                            }
                            if let Some(ks) = first(Field::Key) {
                                key = Some(ks);
                            }
                            if let Some(m) = first(Field::Mood) {
                                mood = m;
                            }
                            rating = t.get_rating().unwrap_or(0) as i64;
                            for ckey in ["COMM", "COMMENT", "©cmt", "COMMENTS"] {
                                if let Some(vals) = t.get_raw(ckey) {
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
                        }

                        let (file_size, mtime_sec) = crate::similarity::identity::get_file_stat(p);
                        let duration_sec = waxlab_tag::read_audio_properties(p)
                            .duration_ms
                            .map(|ms| (ms as f32) / 1000.0)
                            .unwrap_or(0.0);
                        let fast_hash =
                            crate::similarity::identity::compute_partial_fast_hash(p, file_size).unwrap_or_default();
                        let filename = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();

                        if let Ok(mut guard) = prepared.lock() {
                            guard.push(PreparedIndexRow {
                                fi,
                                root_str: root_str.clone(),
                                p: p.clone(),
                                p_str: p_str.clone(),
                                ext,
                                artist,
                                title,
                                album,
                                genre,
                                year,
                                bpm,
                                key,
                                mood,
                                comments,
                                rating,
                                file_size,
                                mtime_sec,
                                duration_sec,
                                fast_hash,
                                filename,
                            });
                        }
                    });
                }
            });

            let rows = prepared.into_inner().unwrap_or_default();
            if rows.is_empty() {
                continue;
            }

            let in_tx = self.conn.execute_batch("BEGIN IMMEDIATE").is_ok();
            let now = now_ts();
            let mut last_meta: Option<(usize, String, String)> = None;

            for row in rows {
                if !existing_paths.insert(row.p_str) {
                    continue;
                }
                let (root_id, rel_path) = self.decompose_and_register(&row.p);
                let track_id = Uuid::new_v4().to_string();
                let file_id = Uuid::new_v4().to_string();

                if let Ok(mut stmt) = self.conn.prepare_cached(
                    "INSERT INTO tracks (track_id, artist, title, album, genre, year, duration_sec, bpm, key_str, mood, comments, rating, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)",
                ) {
                    let _ = stmt.execute(params![track_id, row.artist, row.title, row.album, row.genre, row.year, row.duration_sec, row.bpm, row.key, row.mood, row.comments, row.rating, now]);
                }
                if let Ok(mut stmt) = self.conn.prepare_cached(
                    "INSERT INTO audio_files (file_id, track_id, root_id, rel_path, filename, extension, file_size, mtime_sec, duration_sec, fast_hash, availability_status, last_verified_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'available', ?11)",
                ) {
                    let _ = stmt.execute(params![file_id, track_id, root_id, rel_path, row.filename, row.ext, row.file_size as i64, row.mtime_sec, row.duration_sec, row.fast_hash, now]);
                }
                added += 1;
                let cur_dir = row
                    .p
                    .parent()
                    .map(|d| d.to_string_lossy().to_string())
                    .unwrap_or_else(|| row.root_str.clone());
                last_meta = Some((row.fi, row.root_str, cur_dir));
            }

            if in_tx {
                let _ = self.conn.execute_batch("COMMIT");
            }

            if let Some((last_fi, last_root, last_dir)) = last_meta {
                let done_idx = chunk.last().map(|x| x.0 + 1).unwrap_or(total_files);
                if !on_progress(
                    "indexing",
                    &last_root,
                    &last_dir,
                    last_fi + 1,
                    total_folders,
                    dirs_scanned,
                    done_idx,
                    total_files,
                    added,
                ) {
                    break;
                }
            }
        }

        added
    }
}
