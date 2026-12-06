//! The Library screen: tracks list, duplicates, dashboard statistics and stream downloads.

use super::*;

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTrackItem {
    pub track_id: String,
    pub path: String,
    pub filename: String,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub genre: String,
    pub year: Option<i32>,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub energy: Option<f32>,
    pub mood: String,
    pub comments: String,
    pub rating: Option<u8>,
    pub file_size: u64,
    pub duration_sec: f32,
    pub analyzed: bool,
    pub available: bool,
    /// How the file is tagged (FORMATS); None for a format that cannot be tagged
    pub format: Option<waxlab_tag::AudioFileFormat>,
}

/// How a file is tagged, from its extension (the FORMATS table); None when it cannot be tagged
pub fn tag_format(path: &str) -> Option<waxlab_tag::AudioFileFormat> {
    waxlab_tag::AudioFileFormat::from_extension(Path::new(path).extension()?.to_str()?)
}

/// The dashboard's format groups
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FormatGroup {
    Lossless,
    Mp3,
    Aac,
    Other,
}

/// The group of an extension, from the FORMATS table
fn format_group(ext: &str) -> FormatGroup {
    match waxlab_media::formats::by_extension(ext) {
        Some(f) if f.lossless => FormatGroup::Lossless,
        Some(f) if f.id == "mp3" => FormatGroup::Mp3,
        Some(f) if f.id == "m4a" || f.id == "aac" => FormatGroup::Aac,
        _ => FormatGroup::Other,
    }
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTracksResponse {
    pub tracks: Vec<LibraryTrackItem>,
    pub total_count: usize,
    pub analyzed_count: usize,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStatBucket {
    pub label: String,
    pub count: usize,
    pub percent: f32,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDashboardStats {
    pub total_tracks: usize,
    pub available_count: usize,
    pub missing_count: usize,
    pub analyzed_count: usize,
    pub total_size_bytes: u64,
    pub total_duration_sec: f64,
    /// The pending-work counts (no genre, BPM or key, not analyzed) cover only the files that
    /// are there: their pills open the Tag view, which lists only those
    pub missing_genre_count: usize,
    pub missing_bpm_count: usize,
    pub missing_key_count: usize,
    pub not_analyzed_count: usize,
    pub duplicate_hash_count: usize,
    pub lossless_count: usize,
    pub mp3_count: usize,
    pub aac_count: usize,
    pub other_format_count: usize,
    pub formats: Vec<LibraryStatBucket>,
    pub genres: Vec<LibraryStatBucket>,
    pub bpm_buckets: Vec<LibraryStatBucket>,
    pub top_keys: Vec<LibraryStatBucket>,
}

impl SimilarityDb {
    /// Indexed path -> (file_size, mtime_sec) as last seen, used by the scanner to detect
    /// files whose tags were changed outside the app.
    pub fn list_all_indexed_paths(&self) -> HashMap<String, (u64, i64)> {
        let mut existing = HashMap::new();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT root_id, rel_path, filename, meta_size, meta_mtime FROM audio_files")
        {
            if let Ok(rows) = stmt.query_map([], |r| {
                let root_id: String = r.get(0)?;
                let rel_path: String = r.get(1)?;
                let filename: String = r.get(2)?;
                let size: i64 = r.get(3)?;
                let mtime: i64 = r.get(4)?;
                // -1 never matches a real stat -> forces one refresh
                let size = if size < 0 { u64::MAX } else { size as u64 };
                Ok((
                    self.resolve_file_path_str(&root_id, &rel_path, &filename),
                    (size, mtime),
                ))
            }) {
                for (p, st) in rows.flatten() {
                    existing.insert(p, st);
                }
            }
        }
        existing
    }

    /// Playlist rows keep a copy of the basic fields as fallback for when the library row
    /// disappears (file deleted/unmounted): keep that copy current.
    pub(super) fn refresh_playlist_copies(&self, tid: &str) {
        let _ = self.conn.execute(
            "UPDATE playlist_items SET
                artist = (SELECT artist FROM tracks WHERE track_id = ?1),
                title = (SELECT title FROM tracks WHERE track_id = ?1),
                bpm = (SELECT bpm FROM tracks WHERE track_id = ?1),
                key_str = (SELECT key_str FROM tracks WHERE track_id = ?1)
             WHERE track_id = ?1 AND EXISTS(SELECT 1 FROM tracks WHERE track_id = ?1)",
            params![tid],
        );
    }

    /// Refresh metadata of already indexed files that changed on disk (external tag editors,
    /// re-encodes, files replaced by the Explorer...). One transaction per batch.
    pub fn update_library_batch(&mut self, items: &[ScannedTrackInput]) -> usize {
        if items.is_empty() {
            return 0;
        }
        let in_tx = self.conn.execute_batch("BEGIN IMMEDIATE").is_ok();
        let mut updated = 0usize;
        let now = now_ts();
        for item in items {
            let p_str = item.path.to_string_lossy().to_string();
            let _ = self
                .conn
                .execute("DELETE FROM qt_cache WHERE path = ?1", params![p_str]);
            let Some(tid) = self.find_track_id_by_path(&item.path) else {
                continue;
            };
            let _ = self.conn.execute(
                "UPDATE tracks SET artist = ?1, title = CASE WHEN ?2 != '' THEN ?2 ELSE title END,
                    album = ?3, genre = ?4, year = ?5, bpm = ?6, key_str = ?7,
                    mood = ?8, comments = ?9, rating = ?10, updated_at = ?11
                 WHERE track_id = ?12",
                params![
                    item.artist,
                    item.title,
                    item.album,
                    item.genre,
                    item.year,
                    item.bpm,
                    item.key,
                    item.mood,
                    item.comments,
                    item.rating,
                    now,
                    tid
                ],
            );
            self.refresh_playlist_copies(&tid);
            let (root_id, rel_path) = self.decompose_readonly(&item.path);
            let _ = self.conn.execute(
                "UPDATE audio_files SET meta_size = ?1, meta_mtime = ?2,
                    availability_status = 'available', last_verified_at = ?3
                 WHERE root_id = ?4 AND rel_path = ?5",
                params![item.file_size as i64, item.mtime_sec, now, root_id, rel_path],
            );
            updated += 1;
        }
        if in_tx {
            let _ = self.conn.execute_batch("COMMIT");
        }
        updated
    }

    /// Paths of every library file whose content hash is shared with another library file
    /// (the "Duplicates" dashboard count), grouped so copies sit next to each other.
    /// Only files that exist on disk are returned, since they are opened in the tag editor.
    /// Each entry is `(path, track_id)`: copies share a track row, so the UI reuses its metadata.
    pub fn library_duplicate_paths(&self) -> Vec<(String, String)> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT af.fast_hash, af.root_id, af.rel_path, af.filename, af.track_id
             FROM audio_files af
             WHERE af.fast_hash != ''
             ORDER BY af.fast_hash, af.rel_path",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        }) else {
            return Vec::new();
        };
        let mut groups: Vec<(String, Vec<(String, String, bool)>)> = Vec::new();
        for (hash, root_id, rel_path, filename, track_id) in rows.flatten() {
            let resolved = self.resolve_file_path(&root_id, &rel_path);
            let exists = matches!(resolved, Some(ref p) if p.exists());
            let path = resolved
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| self.resolve_file_path_str(&root_id, &rel_path, &filename));
            if !crate::similarity::is_path_in_library(&path) {
                continue;
            }
            match groups.last_mut() {
                Some((h, files)) if *h == hash => files.push((path, track_id, exists)),
                _ => groups.push((hash, vec![(path, track_id, exists)])),
            }
        }
        groups
            .into_iter()
            .filter(|(_, files)| files.len() > 1)
            .flat_map(|(_, files)| files.into_iter().filter(|(_, _, e)| *e).map(|(p, t, _)| (p, t)))
            .collect()
    }

    pub fn library_dashboard_stats(&self) -> LibraryDashboardStats {
        let mut total_tracks = 0usize;
        let mut available_count = 0usize;
        let mut missing_count = 0usize;
        let mut analyzed_count = 0usize;
        let mut total_size_bytes = 0u64;
        let mut total_duration_sec = 0f64;
        let mut missing_genre_count = 0usize;
        let mut missing_bpm_count = 0usize;
        let mut missing_key_count = 0usize;
        let mut not_analyzed_count = 0usize;
        let mut lossless_count = 0usize;
        let mut mp3_count = 0usize;
        let mut aac_count = 0usize;
        let mut other_format_count = 0usize;

        let mut ext_counts: HashMap<String, usize> = HashMap::new();
        let mut genre_counts: HashMap<String, usize> = HashMap::new();
        let mut key_counts: HashMap<String, usize> = HashMap::new();
        let mut hash_counts: HashMap<String, usize> = HashMap::new();
        let mut bpm_lt100 = 0usize;
        let mut bpm_100_118 = 0usize;
        let mut bpm_118_126 = 0usize;
        let mut bpm_126_135 = 0usize;
        let mut bpm_gt135 = 0usize;
        let mut bpm_none = 0usize;

        if let Ok(mut stmt) = self.conn.prepare_cached(
            "SELECT t.genre, t.bpm, t.key_str, af.extension, af.file_size, af.duration_sec, t.duration_sec, af.fast_hash, af.availability_status,
                    CASE WHEN EXISTS(SELECT 1 FROM audio_analyses aa WHERE aa.track_id = t.track_id AND aa.status = 'completed') THEN 1 ELSE 0 END AS analyzed,
                    t.track_id, af.root_id, af.rel_path, af.filename
             FROM audio_files af
             JOIN tracks t ON t.track_id = af.track_id"
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0).unwrap_or_default(),
                    r.get::<_, Option<f32>>(1).ok().flatten(),
                    r.get::<_, Option<String>>(2).ok().flatten(),
                    r.get::<_, String>(3).unwrap_or_default(),
                    r.get::<_, i64>(4).unwrap_or(0).max(0) as u64,
                    r.get::<_, f64>(5).unwrap_or(0.0),
                    r.get::<_, f64>(6).unwrap_or(0.0),
                    r.get::<_, String>(7).unwrap_or_default(),
                    r.get::<_, String>(8).unwrap_or_default(),
                    r.get::<_, i64>(9).unwrap_or(0) > 0,
                    r.get::<_, String>(10).unwrap_or_default(),
                    r.get::<_, String>(11).unwrap_or_default(),
                    r.get::<_, String>(12).unwrap_or_default(),
                    r.get::<_, String>(13).unwrap_or_default(),
                ))
            }) {
                // Same scope and unit as the Library list: one entry per track, only inside the
                // configured library folders (rows from removed roots / analyzed loose files stay
                // in the DB for identity, but must not inflate the dashboard).
                let mut seen_tracks: std::collections::HashSet<String> = std::collections::HashSet::new();
                for (genre, bpm, key_str, ext, fsize, af_dur, t_dur, fhash, status, analyzed, tid, root_id, rel_path, filename) in rows.flatten() {
                    let resolved = self.resolve_file_path(&root_id, &rel_path);
                    let path_str = resolved
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| self.resolve_file_path_str(&root_id, &rel_path, &filename));
                    if !crate::similarity::is_path_in_library(&path_str) {
                        continue;
                    }
                    if !fhash.is_empty() {
                        *hash_counts.entry(fhash).or_insert(0) += 1;
                    }
                    if !seen_tracks.insert(tid) {
                        continue;
                    }
                    let _ = status;
                    total_tracks += 1;
                    let present = matches!(resolved, Some(ref p) if p.exists());
                    if present {
                        available_count += 1;
                    } else {
                        missing_count += 1;
                    }
                    if analyzed {
                        analyzed_count += 1;
                    } else if present {
                        not_analyzed_count += 1;
                    }
                    total_size_bytes = total_size_bytes.saturating_add(fsize);
                    let dur = if af_dur > 0.0 { af_dur } else { t_dur.max(0.0) };
                    total_duration_sec += dur;

                    let ext_lc = ext.trim().to_ascii_lowercase();
                    if !ext_lc.is_empty() {
                        *ext_counts.entry(ext_lc.to_uppercase()).or_insert(0) += 1;
                    }
                    match format_group(&ext_lc) {
                        FormatGroup::Lossless => lossless_count += 1,
                        FormatGroup::Mp3 => mp3_count += 1,
                        FormatGroup::Aac => aac_count += 1,
                        FormatGroup::Other => other_format_count += 1,
                    }

                    let g_trimmed = genre.trim();
                    if g_trimmed.is_empty() {
                        missing_genre_count += usize::from(present);
                    } else {
                        for part in g_trimmed.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
                            // Rows scanned before ID3v1 index resolution may still hold "(15)".
                            let label = if part.starts_with('(') || part.chars().all(|c| c.is_ascii_digit()) {
                                waxlab_tag::id3::resolve_id3v1_genre(part)
                            } else {
                                part.to_string()
                            };
                            *genre_counts.entry(label).or_insert(0) += 1;
                        }
                    }

                    match bpm {
                        Some(b) if b > 0.0 => {
                            if b < 100.0 { bpm_lt100 += 1; }
                            else if b < 118.0 { bpm_100_118 += 1; }
                            else if b < 126.0 { bpm_118_126 += 1; }
                            else if b <= 135.0 { bpm_126_135 += 1; }
                            else { bpm_gt135 += 1; }
                        }
                        _ => {
                            missing_bpm_count += usize::from(present);
                            bpm_none += 1;
                        }
                    }

                    match key_str {
                        Some(ref k) if !k.trim().is_empty() => {
                            *key_counts.entry(k.trim().to_string()).or_insert(0) += 1;
                        }
                        _ => {
                            missing_key_count += usize::from(present);
                        }
                    }
                }
            }
        }

        let duplicate_hash_count = hash_counts.values().filter(|&&c| c > 1).map(|&c| c - 1).sum();
        let pct = |c: usize, denom: usize| -> f32 {
            if denom == 0 {
                0.0
            } else {
                ((c as f32) * 1000.0 / (denom as f32)).round() / 10.0
            }
        };

        let mut ext_vec: Vec<(String, usize)> = ext_counts.into_iter().collect();
        ext_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let formats = ext_vec
            .into_iter()
            .take(6)
            .map(|(label, count)| LibraryStatBucket {
                label,
                count,
                percent: pct(count, total_tracks),
            })
            .collect();

        let genre_total: usize = genre_counts.values().sum();
        let mut genre_vec: Vec<(String, usize)> = genre_counts.into_iter().collect();
        genre_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let mut genres: Vec<LibraryStatBucket> = genre_vec
            .iter()
            .take(7)
            .map(|(label, count)| LibraryStatBucket {
                label: label.clone(),
                count: *count,
                percent: pct(*count, genre_total.max(1)),
            })
            .collect();
        if genre_vec.len() > 7 {
            let other_count: usize = genre_vec.iter().skip(7).map(|(_, c)| *c).sum();
            genres.push(LibraryStatBucket {
                label: "Outros".to_string(),
                count: other_count,
                percent: pct(other_count, genre_total.max(1)),
            });
        }

        let bpm_buckets = vec![
            LibraryStatBucket {
                label: "< 100".to_string(),
                count: bpm_lt100,
                percent: pct(bpm_lt100, total_tracks),
            },
            LibraryStatBucket {
                label: "100–117".to_string(),
                count: bpm_100_118,
                percent: pct(bpm_100_118, total_tracks),
            },
            LibraryStatBucket {
                label: "118–125".to_string(),
                count: bpm_118_126,
                percent: pct(bpm_118_126, total_tracks),
            },
            LibraryStatBucket {
                label: "126–135".to_string(),
                count: bpm_126_135,
                percent: pct(bpm_126_135, total_tracks),
            },
            LibraryStatBucket {
                label: "> 135".to_string(),
                count: bpm_gt135,
                percent: pct(bpm_gt135, total_tracks),
            },
            LibraryStatBucket {
                label: "Sem BPM".to_string(),
                count: bpm_none,
                percent: pct(bpm_none, total_tracks),
            },
        ];

        let mut key_vec: Vec<(String, usize)> = key_counts.into_iter().collect();
        key_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let top_keys = key_vec
            .into_iter()
            .take(6)
            .map(|(label, count)| LibraryStatBucket {
                label,
                count,
                percent: pct(count, total_tracks),
            })
            .collect();

        LibraryDashboardStats {
            total_tracks,
            available_count,
            missing_count,
            analyzed_count,
            total_size_bytes,
            total_duration_sec,
            missing_genre_count,
            missing_bpm_count,
            missing_key_count,
            not_analyzed_count,
            duplicate_hash_count,
            lossless_count,
            mp3_count,
            aac_count,
            other_format_count,
            formats,
            genres,
            bpm_buckets,
            top_keys,
        }
    }

    pub fn insert_library_batch(&mut self, items: &[ScannedTrackInput]) -> usize {
        if items.is_empty() {
            return 0;
        }
        let in_tx = self.conn.execute_batch("BEGIN IMMEDIATE").is_ok();
        let mut added = 0usize;
        let now = now_ts();
        for item in items {
            if self.find_track_id_by_path(&item.path).is_some() {
                continue;
            }
            let (root_id, rel_path) = self.decompose_and_register(&item.path);
            let filename = item.path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let ext = item
                .path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            let track_id = Uuid::new_v4().to_string();
            let file_id = Uuid::new_v4().to_string();

            let _ = self.conn.execute(
                "INSERT INTO tracks (track_id, artist, title, album, genre, year, duration_sec, bpm, key_str, mood, comments, rating, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0.0, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
                params![track_id, item.artist, item.title, item.album, item.genre, item.year, item.bpm, item.key,
                        item.mood, item.comments, item.rating, now],
            );
            let _ = self.conn.execute(
                "INSERT INTO audio_files (file_id, track_id, root_id, rel_path, filename, extension, file_size, mtime_sec, duration_sec, fast_hash, availability_status, last_verified_at, meta_size, meta_mtime)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0.0, ?9, 'available', ?10, ?7, ?8)",
                params![file_id, track_id, root_id, rel_path, filename, ext, item.file_size as i64, item.mtime_sec, item.fast_hash, now],
            );
            added += 1;
        }
        if in_tx {
            let _ = self.conn.execute_batch("COMMIT");
        }
        added
    }

    pub fn list_library_tracks(&self, query: &str, only_unanalyzed: bool, limit: usize) -> LibraryTracksResponse {
        let q_lower = query.trim().to_lowercase();
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT t.track_id, af.root_id, af.rel_path, af.filename,
                    t.artist, t.title, t.album, t.genre, t.year, t.bpm, t.key_str, t.energy,
                    t.mood, t.comments, t.rating, af.file_size, t.duration_sec,
                    EXISTS(SELECT 1 FROM audio_analyses aa WHERE aa.track_id = t.track_id AND aa.status = 'completed') AS is_analyzed,
                    MAX((af.availability_status = 'available') * 10000000000 + af.last_verified_at) AS pick
             FROM tracks t
             JOIN audio_files af ON af.track_id = t.track_id
             GROUP BY t.track_id
             ORDER BY LOWER(t.artist) ASC, LOWER(t.title) ASC",
        ) else {
            return LibraryTracksResponse { tracks: Vec::new(), total_count: 0, analyzed_count: 0 };
        };

        let Ok(rows) = stmt.query_map([], |r| {
            let tid: String = r.get(0)?;
            let root_id: String = r.get(1)?;
            let rel_path: String = r.get(2)?;
            let filename: String = r.get(3)?;
            let resolved_opt = self.resolve_file_path(&root_id, &rel_path);
            let available = matches!(resolved_opt, Some(ref p) if p.exists());
            let path = resolved_opt
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| self.resolve_file_path_str(&root_id, &rel_path, &filename));
            let rating_raw: i64 = r.get(14).unwrap_or(0);
            let format = tag_format(&path);
            Ok(LibraryTrackItem {
                track_id: tid,
                path,
                filename,
                artist: r.get(4)?,
                title: r.get(5)?,
                album: r.get(6).unwrap_or_default(),
                genre: r.get(7)?,
                year: r.get(8).ok().flatten(),
                bpm: r.get(9)?,
                key: r.get(10)?,
                energy: r.get(11)?,
                mood: r.get(12).unwrap_or_default(),
                comments: r.get(13).unwrap_or_default(),
                rating: if rating_raw > 0 { Some(rating_raw as u8) } else { None },
                file_size: r.get::<_, i64>(15).unwrap_or(0).max(0) as u64,
                duration_sec: r.get(16)?,
                analyzed: r.get::<_, i64>(17).unwrap_or(0) > 0,
                available,
                format,
            })
        }) else {
            return LibraryTracksResponse {
                tracks: Vec::new(),
                total_count: 0,
                analyzed_count: 0,
            };
        };

        let mut total_count = 0usize;
        let mut analyzed_count = 0usize;
        let mut out = Vec::new();

        for item in rows.flatten() {
            if !crate::similarity::is_path_in_library(&item.path) {
                continue;
            }
            total_count += 1;
            if item.analyzed {
                analyzed_count += 1;
            }
            if only_unanalyzed && item.analyzed {
                continue;
            }
            if !q_lower.is_empty() {
                let hay = format!(
                    "{} {} {} {} {}",
                    item.artist,
                    item.title,
                    item.genre,
                    item.key.as_deref().unwrap_or(""),
                    item.filename
                )
                .to_lowercase();
                if !hay.contains(&q_lower) {
                    continue;
                }
            }
            if out.len() < limit {
                out.push(item);
            }
        }

        LibraryTracksResponse {
            tracks: out,
            total_count,
            analyzed_count,
        }
    }

    /// Paths of every indexed file whose track has a completed analysis. Read on startup by
    /// the UI to restore the "analyzed" status column, so it must survive restarts.
    pub fn list_analyzed_paths(&self) -> Vec<String> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT af.root_id, af.rel_path, af.filename
             FROM audio_files af
             WHERE EXISTS(SELECT 1 FROM audio_analyses aa WHERE aa.track_id = af.track_id AND aa.status = 'completed')",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| {
            let root_id: String = r.get(0)?;
            let rel_path: String = r.get(1)?;
            let filename: String = r.get(2)?;
            Ok(self.resolve_file_path_str(&root_id, &rel_path, &filename))
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }

    pub fn record_stream_download(&self, platform: &str, track_id: &str, file_path: &str) {
        let key = format!("{platform}:{track_id}");
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let _ = self.conn.execute(
            "INSERT INTO stream_downloads (stream_key, platform, track_id, file_path, downloaded_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(stream_key) DO UPDATE SET
                file_path = excluded.file_path,
                downloaded_at = excluded.downloaded_at",
            rusqlite::params![key, platform, track_id, file_path, now],
        );
    }

    pub fn list_stream_downloaded_keys(&self) -> Vec<String> {
        let Ok(mut stmt) = self.conn.prepare("SELECT stream_key FROM stream_downloads") else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::open_test_db;
    use super::*;

    fn track(path: PathBuf, genre: &str) -> ScannedTrackInput {
        ScannedTrackInput {
            title: "t".into(),
            genre: genre.into(),
            path,
            ..Default::default()
        }
    }

    /// The dashboard's format groups come from the FORMATS table (they were an extension list of
    /// their own, with "alac", which is no extension, and without "oga")
    #[test]
    fn format_groups_follow_the_formats_table() {
        use FormatGroup::*;
        for (ext, want) in [
            ("FLAC", Lossless),
            ("wav", Lossless),
            ("aif", Lossless),
            ("aiff", Lossless),
            ("mp3", Mp3),
            ("m4a", Aac),
            ("mp4", Aac),
            ("aac", Aac),
            ("ogg", Other),
            ("oga", Other),
            ("opus", Other),
            ("alac", Other),
            ("", Other),
        ] {
            assert_eq!(format_group(ext), want, "{ext:?}");
        }
    }

    /// The Tag view's library rows guessed the tag format from a list of its own (".opus" became
    /// "mp3"): the backend says it, from the FORMATS table
    #[test]
    fn tag_formats_come_from_the_formats_table() {
        use waxlab_tag::AudioFileFormat as F;
        assert_eq!(tag_format("/m/a.AIF"), Some(F::AIFF));
        assert_eq!(tag_format("/m/a.m4a"), Some(F::MP4));
        assert_eq!(tag_format("/m/a.opus"), Some(F::OGG));
        assert_eq!(tag_format("/m/a.wma"), None, "not taggable");
        assert_eq!(tag_format("/m/noext"), None);
    }

    /// The pending pills open the Tag view, which lists only files that are there: "No genre 2"
    /// opened a list of 1 when the other file had gone missing
    #[test]
    fn pending_counts_cover_only_files_that_are_there() {
        let tmp = std::env::temp_dir().join(format!("waxlab_dash_test_{}", uuid::Uuid::new_v4()));
        let mut db = open_test_db(&tmp);
        let present = tmp.join("present.mp3");
        std::fs::write(&present, b"x").unwrap();
        let gone = tmp.join("gone.mp3");
        assert_eq!(db.insert_library_batch(&[track(present, ""), track(gone, "")]), 2);

        let d = db.library_dashboard_stats();
        assert_eq!((d.total_tracks, d.available_count, d.missing_count), (2, 1, 1));
        assert_eq!(d.missing_genre_count, 1);
        assert_eq!(d.missing_bpm_count, 1);
        assert_eq!(d.missing_key_count, 1);
        assert_eq!(d.not_analyzed_count, 1);
        // The distribution still covers the whole collection
        assert_eq!(
            d.bpm_buckets.iter().find(|b| b.label == "Sem BPM").map(|b| b.count),
            Some(2)
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
