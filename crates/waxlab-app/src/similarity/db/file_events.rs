//! Keeping the index in step with what happened to files: moves, conversions, deletions, tag
//! edits, durations and missing files.

use super::*;

impl SimilarityDb {
    /// Sync Auto Rename / Converter moves or copies immediately without re-analyzing audio.
    pub fn on_file_moved_or_converted(&mut self, old_path: &Path, new_path: &Path, keep_old: bool) {
        let old_str = old_path.to_string_lossy().to_string();
        let new_str = new_path.to_string_lossy().to_string();
        if old_str == new_str {
            return;
        }
        let Some(tid) = self.find_track_id_by_path(old_path) else {
            return;
        };
        let (old_root, old_rel) = self.decompose_readonly(old_path);
        let (new_root, new_rel) = self.decompose_and_register(new_path);
        let (size, mtime) = crate::similarity::identity::get_file_stat(new_path);
        let fast_hash = crate::similarity::identity::compute_partial_fast_hash(new_path, size).unwrap_or_default();
        let filename = new_path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let ext = new_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let _ = self
            .conn
            .execute("DELETE FROM qt_cache WHERE path = ?1", params![&old_str]);
        let _ = self.conn.execute(
            "DELETE FROM audio_files WHERE root_id = ?1 AND rel_path = ?2",
            params![&new_root, &new_rel],
        );

        if keep_old {
            let fid = Uuid::new_v4().to_string();
            let _ = self.conn.execute(
                "INSERT INTO audio_files (file_id, track_id, root_id, rel_path, filename, extension, file_size, mtime_sec, fast_hash, availability_status, last_verified_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'available', ?10)",
                params![fid, tid, new_root, new_rel, filename, ext, size as i64, mtime, fast_hash, now_ts()],
            );
        } else {
            let _ = self.conn.execute(
                "UPDATE audio_files
                 SET root_id = ?1, rel_path = ?2, filename = ?3, extension = ?4, file_size = ?5, mtime_sec = ?6,
                     fast_hash = CASE WHEN ?7 != '' THEN ?7 ELSE fast_hash END,
                     availability_status = 'available', last_verified_at = ?8
                 WHERE root_id = ?9 AND rel_path = ?10",
                params![
                    new_root,
                    new_rel,
                    filename,
                    ext,
                    size as i64,
                    mtime,
                    fast_hash,
                    now_ts(),
                    old_root,
                    old_rel
                ],
            );
        }
    }

    fn delete_track_if_orphan(&self, tid: &str) {
        let remaining: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM audio_files WHERE track_id = ?1",
                params![tid],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if remaining == 0 {
            if let Ok(mut stmt) = self
                .conn
                .prepare("SELECT embedding_path FROM audio_analyses WHERE track_id = ?1")
            {
                if let Ok(rows) = stmt.query_map(params![tid], |r| r.get::<_, String>(0)) {
                    for emb_p in rows.flatten() {
                        let _ = waxlab_fs::delete_permanently(waxlab_fs::real(), &self.resolve_embedding_path(&emb_p));
                    }
                }
            }
            let _ = self
                .conn
                .execute("DELETE FROM tracks WHERE track_id = ?1", params![tid]);
        }
    }

    /// Lightweight auto-relink when QuickTag scans new/uncached files:
    /// checks `file_size` against `audio_files` and verifies `fast_hash` only if the old path no longer exists.
    pub fn relink_moved_candidates(&mut self, candidates: &[(PathBuf, u64, i64)]) -> usize {
        if candidates.is_empty() {
            return 0;
        }
        let now = now_ts();
        let mut relinked = 0usize;

        for (new_path, size, mtime) in candidates {
            if *size == 0 {
                continue;
            }
            let matches: Vec<(String, String, String, String)> = {
                let Ok(mut stmt) = self.conn.prepare_cached(
                    "SELECT file_id, root_id, rel_path, fast_hash FROM audio_files WHERE file_size = ?1 AND fast_hash != ''",
                ) else {
                    continue;
                };
                let Ok(rows) = stmt.query_map(params![*size as i64], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                    ))
                }) else {
                    continue;
                };
                rows.flatten().collect()
            };
            if matches.is_empty() {
                continue;
            }

            let (new_root, new_rel) = self.decompose_and_register(new_path);
            let mut computed_fast_hash: Option<String> = None;

            for (fid, old_root, old_rel, old_fast_hash) in matches {
                if old_root == new_root && old_rel == new_rel {
                    continue;
                }
                let old_path_opt = self.resolve_file_path(&old_root, &old_rel);
                if matches!(old_path_opt, Some(ref op) if op.exists()) {
                    continue;
                }

                let new_fh = match computed_fast_hash {
                    Some(ref h) => h,
                    None => {
                        let Ok(h) = crate::similarity::identity::compute_partial_fast_hash(new_path, *size) else {
                            break;
                        };
                        &*computed_fast_hash.insert(h)
                    }
                };
                if new_fh != &old_fast_hash {
                    continue;
                }

                let fname = new_path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
                let ext = new_path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase();

                let _ = self.conn.execute(
                    "DELETE FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 AND file_id != ?3",
                    params![&new_root, &new_rel, &fid],
                );
                if let Ok(n) = self.conn.execute(
                    "UPDATE audio_files
                     SET root_id = ?1, rel_path = ?2, filename = ?3, extension = ?4,
                         mtime_sec = ?5, availability_status = 'available', last_verified_at = ?6
                     WHERE file_id = ?7",
                    params![&new_root, &new_rel, &fname, &ext, *mtime, now, &fid],
                ) {
                    if n > 0 {
                        relinked += n;
                        if let Some(op) = old_path_opt {
                            let _ = self.conn.execute(
                                "DELETE FROM qt_cache WHERE path = ?1",
                                params![op.to_string_lossy().to_string()],
                            );
                        }
                    }
                }
                break;
            }
        }

        relinked
    }

    /// Remove deleted files from SQLite and clean up orphan tracks + .bin embeddings.
    pub fn on_files_deleted(&mut self, paths: &[String]) {
        for p in paths {
            let _ = self.conn.execute("DELETE FROM qt_cache WHERE path = ?1", params![p]);
            let (root_id, rel_path) = self.decompose_readonly(Path::new(p));
            let tid_opt: Option<String> = self
                .conn
                .query_row(
                    "SELECT track_id FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 LIMIT 1",
                    params![&root_id, &rel_path],
                    |r| r.get(0),
                )
                .optional()
                .ok()
                .flatten();
            let _ = self.conn.execute(
                "DELETE FROM audio_files WHERE root_id = ?1 AND rel_path = ?2",
                params![&root_id, &rel_path],
            );
            if let Some(tid) = tid_opt {
                self.delete_track_if_orphan(&tid);
            }
        }
    }

    /// Sync all track metadata (Artist, Title, Album, Genre, Year, BPM, Key, Mood, Comments, Rating, Duration)
    /// when edited via Quick Tag, Tag Editor, or Auto Tag.
    pub fn on_track_tags_updated(&mut self, path: &Path) {
        let p_str = path.to_string_lossy().to_string();
        let _ = self
            .conn
            .execute("DELETE FROM qt_cache WHERE path = ?1", params![p_str]);
        let Some(tid) = self.find_track_id_by_path(path) else {
            return;
        };
        let (size, mtime) = crate::similarity::identity::get_file_stat(path);
        let duration_sec = waxlab_tag::read_audio_properties(path)
            .duration_ms
            .map(|ms| (ms as f32) / 1000.0)
            .unwrap_or(0.0);
        let meta = crate::similarity::identity::read_track_metadata(path, duration_sec);

        let (rating_i64, mood, comments) = waxlab_tag::Tag::load_file(path, true)
            .map(|tf| extract_extra_tags(*tf.tag()))
            .unwrap_or_default();

        let _ = self.conn.execute(
            "UPDATE tracks SET
                artist = ?1,
                title = CASE WHEN ?2 != '' THEN ?2 ELSE title END,
                album = ?3,
                genre = ?4,
                year = ?5,
                bpm = ?6,
                key_str = ?7,
                duration_sec = CASE WHEN ?8 > 0 THEN ?8 ELSE duration_sec END,
                mood = ?9,
                comments = ?10,
                rating = ?11,
                updated_at = ?12
             WHERE track_id = ?13",
            params![
                &meta.artist,
                &meta.title,
                &meta.album,
                &meta.genre,
                meta.year,
                meta.bpm,
                &meta.key,
                duration_sec,
                &mood,
                &comments,
                rating_i64,
                now_ts(),
                &tid,
            ],
        );
        self.refresh_playlist_copies(&tid);

        let (root_id, rel_path) = self.decompose_readonly(path);
        let _ = self.conn.execute(
            "UPDATE audio_files
             SET file_size = ?1, mtime_sec = ?2, last_verified_at = ?3,
                 meta_size = ?1, meta_mtime = ?2,
                 duration_sec = CASE WHEN ?4 > 0 THEN ?4 ELSE duration_sec END
             WHERE root_id = ?5 AND rel_path = ?6",
            params![size as i64, mtime, now_ts(), duration_sec, root_id, rel_path],
        );
    }

    pub fn list_tracks_missing_duration(&self) -> Vec<(String, String, PathBuf)> {
        let mut out = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "SELECT af.file_id, af.track_id, af.root_id, af.rel_path, af.filename
             FROM audio_files af
             JOIN tracks t ON t.track_id = af.track_id
             WHERE af.availability_status = 'available' AND (af.duration_sec <= 0 OR t.duration_sec <= 0)",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            }) {
                for (fid, tid, root_id, rel_path, filename) in rows.flatten() {
                    let p_str = self.resolve_file_path_str(&root_id, &rel_path, &filename);
                    out.push((fid, tid, PathBuf::from(p_str)));
                }
            }
        }
        out
    }

    pub fn update_track_durations_batch(&mut self, updates: &[(String, String, f32)]) {
        if updates.is_empty() {
            return;
        }
        let in_tx = self.conn.execute_batch("BEGIN IMMEDIATE").is_ok();
        for (fid, tid, dur) in updates {
            if *dur <= 0.0 {
                continue;
            }
            if let Ok(mut stmt) = self
                .conn
                .prepare_cached("UPDATE audio_files SET duration_sec = ?1 WHERE file_id = ?2")
            {
                let _ = stmt.execute(params![*dur, fid]);
            }
            if let Ok(mut stmt) = self
                .conn
                .prepare_cached("UPDATE tracks SET duration_sec = ?1 WHERE track_id = ?2")
            {
                let _ = stmt.execute(params![*dur, tid]);
            }
        }
        if in_tx {
            let _ = self.conn.execute_batch("COMMIT");
        }
    }

    pub fn count_missing_files(&self) -> usize {
        self.conn
            .query_row(
                "SELECT COUNT(*) FROM audio_files WHERE availability_status = 'missing'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0) as usize
    }

    /// Explicit user action: purge files marked `missing` and clean orphan tracks/embeddings + stale qt_cache.
    pub fn purge_missing_files(&mut self) -> Result<usize, Error> {
        let mut missing_rows: Vec<(String, String, Option<String>)> = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT file_id, track_id, root_id, rel_path FROM audio_files WHERE availability_status = 'missing'",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for (fid, tid, rid, rel) in rows.flatten() {
                let p_opt = self
                    .resolve_file_path(&rid, &rel)
                    .map(|p| p.to_string_lossy().to_string());
                missing_rows.push((fid, tid, p_opt));
            }
        }
        let count = missing_rows.len();
        for (fid, tid, p_opt) in missing_rows {
            if let Some(p) = p_opt {
                let _ = self.conn.execute("DELETE FROM qt_cache WHERE path = ?1", params![p]);
            }
            let _ = self
                .conn
                .execute("DELETE FROM audio_files WHERE file_id = ?1", params![&fid]);
            self.delete_track_if_orphan(&tid);
        }

        // Also remove stale qt_cache entries whose files no longer exist on connected drives
        let mut stale_qt = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare("SELECT path FROM qt_cache") {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
                for p in rows.flatten() {
                    if !Path::new(&p).exists() {
                        stale_qt.push(p);
                    }
                }
            }
        }
        if !stale_qt.is_empty() {
            if let Ok(tx) = self.conn.transaction() {
                for p in &stale_qt {
                    let _ = tx.execute("DELETE FROM qt_cache WHERE path = ?1", params![p]);
                }
                let _ = tx.commit();
            }
        }

        Ok(count)
    }
}
