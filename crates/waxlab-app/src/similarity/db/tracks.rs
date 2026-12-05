//! Tracks, files and analyses: identity, reuse of earlier analyses, candidates for search and
//! the EffNet styles.

use super::*;

impl SimilarityDb {
    pub fn has_completed_embedding(&self, track_id: &str, spec: ModelSpec) -> bool {
        let path_opt: Option<String> = self
            .conn
            .query_row(
                "SELECT embedding_path FROM audio_analyses
                 WHERE track_id = ?1 AND model_name = ?2 AND model_version = ?3 AND embedding_dim = ?4 AND status = 'completed'
                 LIMIT 1",
                params![track_id, spec.name, spec.version, spec.dim as i64],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten();

        matches!(path_opt, Some(p) if self.resolve_embedding_path(&p).exists())
    }

    /// Ultra-fast O(1) skip: if path, file_size, and mtime_sec match and embedding exists,
    /// skip hashing and decoding completely.
    pub fn try_fast_skip_unchanged(
        &self,
        path: &Path,
        file_size: u64,
        mtime_sec: i64,
        spec: ModelSpec,
    ) -> Option<(String, Option<f32>, Option<String>)> {
        if file_size == 0 || mtime_sec == 0 {
            return None;
        }
        let (root_id, rel_path) = self.decompose_readonly(path);
        let row: Option<(String, i64, i64)> = self
            .conn
            .query_row(
                "SELECT track_id, file_size, mtime_sec FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 LIMIT 1",
                params![root_id, rel_path],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .ok()
            .flatten();

        let (tid, db_size, db_mtime) = row?;
        if db_size as u64 != file_size || db_mtime != mtime_sec {
            return None;
        }
        if !self.has_completed_embedding(&tid, spec) {
            return None;
        }
        let track = self.get_track(&tid)?;
        // Energy missing (cleared by a formula upgrade): decode once more to refill it
        track.energy?;
        Some((tid, track.bpm, track.key))
    }

    /// False when the track's energy still has to be (re)computed
    pub fn track_has_energy(&self, track_id: &str) -> bool {
        self.conn
            .query_row(
                "SELECT energy IS NOT NULL FROM tracks WHERE track_id = ?1",
                params![track_id],
                |r| r.get::<_, bool>(0),
            )
            .unwrap_or(false)
    }

    /// Fast pre-decode relink: match moved/renamed files by `(fast_hash, file_size)` or `file_hash`.
    pub fn try_reuse_by_fast_or_file_hash(
        &mut self,
        path: &Path,
        fast_hash: &str,
        file_hash: &str,
        file_size: u64,
        mtime_sec: i64,
        meta: &TrackMetadata,
        spec: ModelSpec,
    ) -> Option<String> {
        let row: Option<(String, String)> = if !fast_hash.is_empty() && file_size > 0 {
            self.conn
                .query_row(
                    "SELECT file_id, track_id FROM audio_files WHERE fast_hash = ?1 AND file_size = ?2 LIMIT 1",
                    params![fast_hash, file_size as i64],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .ok()
                .flatten()
        } else {
            None
        }
        .or_else(|| {
            if file_hash.is_empty() {
                None
            } else {
                self.conn
                    .query_row(
                        "SELECT file_id, track_id FROM audio_files WHERE file_hash = ?1 LIMIT 1",
                        params![file_hash],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                    .ok()
                    .flatten()
            }
        });

        let (fid, track_id) = row?;
        if !self.has_completed_embedding(&track_id, spec) {
            return None;
        }

        let (root_id, rel_path) = self.decompose_and_register(path);
        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

        let _ = self.conn.execute(
            "DELETE FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 AND file_id != ?3",
            params![&root_id, &rel_path, &fid],
        );

        let _ = self.conn.execute(
            "UPDATE audio_files
             SET root_id = ?1, rel_path = ?2, filename = ?3, extension = ?4, file_size = ?5, mtime_sec = ?6,
                 fast_hash = CASE WHEN ?7 != '' THEN ?7 ELSE fast_hash END,
                 availability_status = 'available', last_verified_at = ?8
             WHERE file_id = ?9",
            params![
                root_id,
                rel_path,
                filename,
                ext,
                file_size as i64,
                mtime_sec,
                fast_hash,
                now_ts(),
                fid
            ],
        );

        self.update_track_metadata(&track_id, meta, None);
        Some(track_id)
    }

    /// Resolve permanent track_id after decoding PCM (handles tag edits, moves, renames, transcodes).
    /// Returns `(track_id, embedding_already_exists)`.
    pub fn resolve_identity(
        &mut self,
        path: &Path,
        file_size: u64,
        mtime_sec: i64,
        fast_hash: &str,
        file_hash: &str,
        decoded_audio_hash: &str,
        acoustic_fingerprint: &str,
        meta: &TrackMetadata,
        energy: f32,
        spec: ModelSpec,
    ) -> Result<(String, bool), Error> {
        let now = now_ts();
        let (root_id, rel_path) = self.decompose_and_register(path);
        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

        // 1. Exact decoded_audio_hash match
        let mut matched_track_id: Option<String> = if !decoded_audio_hash.is_empty() {
            self.conn
                .query_row(
                    "SELECT track_id FROM audio_files WHERE decoded_audio_hash = ?1 LIMIT 1",
                    params![decoded_audio_hash],
                    |r| r.get(0),
                )
                .optional()
                .ok()
                .flatten()
        } else {
            None
        };

        // 2. Acoustic fingerprint + duration match (e.g. MP3 <-> FLAC transcode)
        if matched_track_id.is_none() && !acoustic_fingerprint.is_empty() {
            if let Ok(mut stmt) = self.conn.prepare(
                "SELECT track_id, acoustic_fingerprint FROM audio_files
                 WHERE ABS(duration_sec - ?1) <= 2.0 AND acoustic_fingerprint != ''",
            ) {
                let mut best_sim = 0.0f32;
                let mut best_tid: Option<String> = None;
                if let Ok(rows) = stmt.query_map(params![meta.duration_sec], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                }) {
                    for row in rows.flatten() {
                        let sim = fingerprint_similarity(acoustic_fingerprint, &row.1);
                        if sim >= 0.92 && sim > best_sim {
                            best_sim = sim;
                            best_tid = Some(row.0);
                        }
                    }
                }
                matched_track_id = best_tid;
            }
        }

        // 3. Existing file at same (root_id, rel_path)
        let existing_by_path: Option<(String, String, String)> = self
            .conn
            .query_row(
                "SELECT file_id, track_id, decoded_audio_hash FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 LIMIT 1",
                params![&root_id, &rel_path],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .ok()
            .flatten();

        if matched_track_id.is_none() {
            if let Some((_, ref tid, ref dh)) = existing_by_path {
                if dh == decoded_audio_hash {
                    matched_track_id = Some(tid.clone());
                }
            }
        }

        let track_id = if let Some(tid) = matched_track_id {
            self.update_track_metadata(&tid, meta, Some(energy));
            tid
        } else {
            let tid = Uuid::new_v4().to_string();
            self.conn.execute(
                "INSERT INTO tracks (track_id, artist, title, album, genre, year, duration_sec, bpm, key_str, energy, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    &tid,
                    &meta.artist,
                    &meta.title,
                    &meta.album,
                    &meta.genre,
                    meta.year,
                    meta.duration_sec,
                    meta.bpm,
                    &meta.key,
                    Some(energy),
                    now,
                    now,
                ],
            )?;
            tid
        };

        let existing_fid_by_hash: Option<String> = if !file_hash.is_empty() {
            self.conn
                .query_row(
                    "SELECT file_id FROM audio_files WHERE file_hash = ?1 LIMIT 1",
                    params![file_hash],
                    |r| r.get(0),
                )
                .optional()
                .ok()
                .flatten()
        } else {
            None
        };

        let fid = existing_by_path
            .map(|(f, _, _)| f)
            .or(existing_fid_by_hash)
            .unwrap_or_else(|| Uuid::new_v4().to_string());

        self.conn.execute(
            "DELETE FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 AND file_id != ?3",
            params![&root_id, &rel_path, &fid],
        )?;

        self.conn.execute(
            "INSERT INTO audio_files (file_id, track_id, root_id, rel_path, filename, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint, availability_status, last_verified_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'available', ?14)
             ON CONFLICT(file_id) DO UPDATE SET
                track_id = excluded.track_id,
                root_id = excluded.root_id,
                rel_path = excluded.rel_path,
                filename = excluded.filename,
                extension = excluded.extension,
                file_size = excluded.file_size,
                mtime_sec = excluded.mtime_sec,
                duration_sec = excluded.duration_sec,
                file_hash = excluded.file_hash,
                fast_hash = excluded.fast_hash,
                decoded_audio_hash = excluded.decoded_audio_hash,
                acoustic_fingerprint = excluded.acoustic_fingerprint,
                availability_status = 'available',
                last_verified_at = excluded.last_verified_at",
            params![
                fid,
                &track_id,
                root_id,
                rel_path,
                filename,
                ext,
                file_size as i64,
                mtime_sec,
                meta.duration_sec,
                file_hash,
                fast_hash,
                decoded_audio_hash,
                acoustic_fingerprint,
                now,
            ],
        )?;

        let has_emb = self.has_completed_embedding(&track_id, spec);
        Ok((track_id, has_emb))
    }

    pub fn update_track_metadata(&mut self, track_id: &str, meta: &TrackMetadata, energy: Option<f32>) {
        let _ = self.conn.execute(
            "UPDATE tracks SET
                artist = CASE WHEN ?1 != '' THEN ?1 ELSE artist END,
                title = CASE WHEN ?2 != '' THEN ?2 ELSE title END,
                album = CASE WHEN ?3 != '' THEN ?3 ELSE album END,
                genre = CASE WHEN ?4 != '' THEN ?4 ELSE genre END,
                year = COALESCE(?5, year),
                bpm = COALESCE(?6, bpm),
                key_str = COALESCE(?7, key_str),
                duration_sec = CASE WHEN ?8 > 0 THEN ?8 ELSE duration_sec END,
                energy = COALESCE(?9, energy),
                updated_at = ?10
             WHERE track_id = ?11",
            params![
                &meta.artist,
                &meta.title,
                &meta.album,
                &meta.genre,
                meta.year,
                meta.bpm,
                &meta.key,
                meta.duration_sec,
                energy,
                now_ts(),
                track_id,
            ],
        );
    }

    pub fn record_analysis(
        &mut self,
        track_id: &str,
        decoded_audio_hash: &str,
        embedding_path: &Path,
        spec: ModelSpec,
    ) -> Result<(), Error> {
        self.conn.execute(
            "DELETE FROM audio_analyses WHERE track_id = ?1 AND model_name = ?2 AND model_version = ?3",
            params![track_id, spec.name, spec.version],
        )?;
        let aid = Uuid::new_v4().to_string();
        self.conn.execute(
            "INSERT INTO audio_analyses (analysis_id, track_id, model_name, model_version, embedding_dim, embedding_path, decoded_audio_hash, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'completed', ?8)",
            params![
                aid,
                track_id,
                spec.name,
                spec.version,
                spec.dim as i64,
                self.to_stored_embedding_path(embedding_path),
                decoded_audio_hash,
                now_ts(),
            ],
        )?;
        Ok(())
    }

    pub fn find_track_id_by_path(&self, path: &Path) -> Option<String> {
        let (root_id, rel_path) = self.decompose_readonly(path);
        if let Ok(Some(tid)) = self
            .conn
            .query_row(
                "SELECT track_id FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 LIMIT 1",
                params![root_id, rel_path],
                |r| r.get::<_, String>(0),
            )
            .optional()
        {
            return Some(tid);
        }
        if let Ok(canon) = fs::canonicalize(path) {
            let (c_root, c_rel) = self.decompose_readonly(&canon);
            if let Ok(Some(tid)) = self
                .conn
                .query_row(
                    "SELECT track_id FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 LIMIT 1",
                    params![c_root, c_rel],
                    |r| r.get::<_, String>(0),
                )
                .optional()
            {
                return Some(tid);
            }
        }
        None
    }

    pub fn get_track(&self, track_id: &str) -> Option<TrackRecord> {
        self.conn
            .query_row(
                "SELECT track_id, artist, title, album, genre, year, duration_sec, bpm, key_str, energy, created_at, updated_at
                 FROM tracks WHERE track_id = ?1 LIMIT 1",
                params![track_id],
                |r| {
                    Ok(TrackRecord {
                        track_id: r.get(0)?,
                        artist: r.get(1)?,
                        title: r.get(2)?,
                        album: r.get(3)?,
                        genre: r.get(4)?,
                        year: r.get(5)?,
                        duration_sec: r.get(6)?,
                        bpm: r.get(7)?,
                        key: r.get(8)?,
                        energy: r.get(9)?,
                        created_at: r.get::<_, i64>(10)? as u64,
                        updated_at: r.get::<_, i64>(11)? as u64,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn primary_file_for_track(&self, track_id: &str) -> Option<(String, String)> {
        let mut stmt = self
            .conn
            .prepare("SELECT root_id, rel_path, filename FROM audio_files WHERE track_id = ?1")
            .ok()?;
        let mut rows: Vec<(String, String)> = stmt
            .query_map(params![track_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
            })
            .ok()?
            .flatten()
            .map(|(rid, rel, fname)| (self.resolve_file_path_str(&rid, &rel, &fname), fname))
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows.iter()
            .find(|(p, _)| Path::new(p).exists())
            .cloned()
            .or_else(|| rows.into_iter().next())
    }

    pub fn list_analyses_for_track(&self, track_id: &str) -> Vec<AudioAnalysisRecord> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT analysis_id, track_id, model_name, model_version, embedding_dim, embedding_path, decoded_audio_hash, status, created_at
             FROM audio_analyses WHERE track_id = ?1 AND status = 'completed'",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![track_id], |r| {
            let raw_emb: String = r.get(5)?;
            Ok(AudioAnalysisRecord {
                analysis_id: r.get(0)?,
                track_id: r.get(1)?,
                model_name: r.get(2)?,
                model_version: r.get(3)?,
                embedding_dim: r.get::<_, i64>(4)? as usize,
                embedding_path: self.resolve_embedding_path(&raw_emb).to_string_lossy().to_string(),
                decoded_audio_hash: r.get(6)?,
                status: r.get(7)?,
                created_at: r.get::<_, i64>(8)? as u64,
            })
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }

    pub fn list_candidates(
        &self,
        source_tid: &str,
        model_name: &str,
        model_version: &str,
        embedding_dim: usize,
    ) -> Vec<(TrackRecord, String, String, String)> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT t.track_id, t.artist, t.title, t.album, t.genre, t.year, t.duration_sec, t.bpm, t.key_str, t.energy, t.created_at, t.updated_at,
                    a.embedding_path, af.root_id, af.rel_path, af.filename,
                    -- SQLite takes the bare columns from the row of the single MAX(): when a track
                    -- has several copies, prefer one that's available, then the most recently seen
                    MAX((af.availability_status = 'available') * 10000000000 + af.last_verified_at) AS pick
             FROM audio_analyses a
             JOIN tracks t ON t.track_id = a.track_id
             JOIN audio_files af ON af.track_id = t.track_id
             WHERE a.model_name = ?1 AND a.model_version = ?2 AND a.embedding_dim = ?3 AND a.status = 'completed' AND a.track_id != ?4
             GROUP BY t.track_id",
        ) else {
            return Vec::new();
        };

        let Ok(rows) = stmt.query_map(
            params![model_name, model_version, embedding_dim as i64, source_tid],
            |r| {
                let tr = TrackRecord {
                    track_id: r.get(0)?,
                    artist: r.get(1)?,
                    title: r.get(2)?,
                    album: r.get(3)?,
                    genre: r.get(4)?,
                    year: r.get(5)?,
                    duration_sec: r.get(6)?,
                    bpm: r.get(7)?,
                    key: r.get(8)?,
                    energy: r.get(9)?,
                    created_at: r.get::<_, i64>(10)? as u64,
                    updated_at: r.get::<_, i64>(11)? as u64,
                };
                let raw_emb_path: String = r.get(12)?;
                let emb_path = self.resolve_embedding_path(&raw_emb_path).to_string_lossy().to_string();
                let root_id: String = r.get(13)?;
                let rel_path: String = r.get(14)?;
                let filename: String = r.get(15)?;
                let path = self.resolve_file_path_str(&root_id, &rel_path, &filename);
                Ok((tr, path, filename, emb_path))
            },
        ) else {
            return Vec::new();
        };

        rows.flatten().collect()
    }

    /// Tracks with a completed analysis of model `with` but none of model `without` (name, version)
    pub fn count_analyzed_without(&self, with: (&str, &str), without: (&str, &str)) -> usize {
        self.conn
            .query_row(
                "SELECT COUNT(DISTINCT a.track_id) FROM audio_analyses a
                 WHERE a.model_name = ?1 AND a.model_version = ?2 AND a.status = 'completed'
                   AND NOT EXISTS (SELECT 1 FROM audio_analyses b WHERE b.track_id = a.track_id
                       AND b.model_name = ?3 AND b.model_version = ?4 AND b.status = 'completed')",
                params![with.0, with.1, without.0, without.1],
                |r| r.get::<_, i64>(0),
            )
            .map_or(0, |n| n as usize)
    }

    pub fn count_stats(&self, model_name: &str, model_version: &str) -> (usize, usize, usize) {
        let total_tracks: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM tracks", [], |r| r.get(0))
            .unwrap_or(0);
        let total_files: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM audio_files", [], |r| r.get(0))
            .unwrap_or(0);
        let analyzed: usize = self
            .conn
            .prepare("SELECT embedding_path FROM audio_analyses WHERE model_name = ?1 AND model_version = ?2 AND status = 'completed'")
            .and_then(|mut s| {
                let rows = s.query_map(params![model_name, model_version], |r| r.get::<_, String>(0))?;
                Ok(rows.flatten().filter(|p| self.resolve_embedding_path(p).exists()).count())
            })
            .unwrap_or(0);
        (total_tracks as usize, total_files as usize, analyzed)
    }

    pub fn list_model_embeddings(&self, model_name: &str, model_version: &str) -> Vec<(String, String)> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT track_id, embedding_path FROM audio_analyses
             WHERE model_name = ?1 AND model_version = ?2 AND status = 'completed'",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![model_name, model_version], |r| {
            let raw_emb: String = r.get(1)?;
            Ok((
                r.get::<_, String>(0)?,
                self.resolve_embedding_path(&raw_emb).to_string_lossy().to_string(),
            ))
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }

    pub fn refresh_file_availability(&mut self) -> Result<(), Error> {
        let mut updates = Vec::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT file_id, root_id, rel_path FROM audio_files")?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
            })?;
            for (fid, rid, rel) in rows.flatten() {
                let status = if matches!(self.resolve_file_path(&rid, &rel), Some(p) if p.exists()) {
                    "available"
                } else {
                    "missing"
                };
                updates.push((fid, status));
            }
        }
        let tx = self.conn.transaction()?;
        for (fid, status) in updates {
            tx.execute(
                "UPDATE audio_files SET availability_status = ?1 WHERE file_id = ?2",
                params![status, fid],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// List candidate tracks matching specific track_ids for a given model.
    pub fn list_candidates_by_ids(
        &self,
        target_ids: &[String],
        source_tid: &str,
        model_name: &str,
        model_version: &str,
        embedding_dim: usize,
    ) -> Vec<(TrackRecord, String)> {
        if target_ids.is_empty() {
            return Vec::new();
        }
        let target_set: std::collections::HashSet<&str> = target_ids.iter().map(|s| s.as_str()).collect();
        self.list_candidates(source_tid, model_name, model_version, embedding_dim)
            .into_iter()
            .filter(|(tr, _, _, _)| target_set.contains(tr.track_id.as_str()))
            .map(|(tr, _, _, emb_path)| (tr, emb_path))
            .collect()
    }

    pub fn update_effnet_styles(&self, track_id: &str, styles_json: &str) {
        let _ = self.conn.execute(
            "UPDATE tracks SET effnet_styles_json = ?1 WHERE track_id = ?2",
            params![styles_json, track_id],
        );
    }

    pub fn get_effnet_styles(&self, track_id: &str) -> Option<String> {
        self.conn
            .query_row(
                "SELECT effnet_styles_json FROM tracks WHERE track_id = ?1",
                params![track_id],
                |r| r.get::<_, String>(0),
            )
            .ok()
            .filter(|s| !s.trim().is_empty())
    }

    pub fn list_effnet_styles_map(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        let Ok(mut stmt) = self
            .conn
            .prepare("SELECT track_id, effnet_styles_json FROM tracks WHERE effnet_styles_json != ''")
        else {
            return map;
        };
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for (tid, json_str) in rows.flatten() {
                map.insert(tid, json_str);
            }
        }
        map
    }

    /// Count how many distinct playlists each track_id belongs to.
    pub fn count_playlist_memberships(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT track_id, COUNT(DISTINCT playlist_id) FROM playlist_items WHERE track_id IS NOT NULL AND track_id != '' GROUP BY track_id",
        ) else {
            return counts;
        };
        if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))) {
            for row in rows.flatten() {
                counts.insert(row.0, row.1.max(0) as usize);
            }
        }
        counts
    }

    /// Search analyzed tracks by title, artist, genre, or filename.
    pub fn search_analyzed_tracks(&self, query: &str, limit: usize) -> Vec<(TrackRecord, String, String)> {
        let q = format!("%{}%", query.trim().to_lowercase());
        let lim = limit.clamp(1, 100) as i64;
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT t.track_id, t.artist, t.title, t.album, t.genre, t.year, t.duration_sec, t.bpm, t.key_str, t.energy, t.created_at, t.updated_at,
                    af.root_id, af.rel_path, af.filename,
                    MAX((af.availability_status = 'available') * 10000000000 + af.last_verified_at) AS pick
             FROM audio_analyses a
             JOIN tracks t ON t.track_id = a.track_id
             JOIN audio_files af ON af.track_id = t.track_id
             WHERE a.status = 'completed'
               AND (LOWER(t.title) LIKE ?1 OR LOWER(t.artist) LIKE ?1 OR LOWER(t.genre) LIKE ?1 OR LOWER(af.filename) LIKE ?1)
             GROUP BY t.track_id
             ORDER BY t.artist ASC, t.title ASC
             LIMIT ?2",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![q, lim], |r| {
            let tr = TrackRecord {
                track_id: r.get(0)?,
                artist: r.get(1)?,
                title: r.get(2)?,
                album: r.get(3)?,
                genre: r.get(4)?,
                year: r.get(5)?,
                duration_sec: r.get(6)?,
                bpm: r.get(7)?,
                key: r.get(8)?,
                energy: r.get(9)?,
                created_at: r.get::<_, i64>(10)? as u64,
                updated_at: r.get::<_, i64>(11)? as u64,
            };
            let root_id: String = r.get(12)?;
            let rel_path: String = r.get(13)?;
            let filename: String = r.get(14)?;
            let path = self.resolve_file_path_str(&root_id, &rel_path, &filename);
            Ok((tr, path, filename))
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }
}
