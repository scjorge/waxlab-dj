use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use anyhow::{anyhow, Error};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use waxlab_shared::Settings;

use super::identity::{fingerprint_similarity, TrackMetadata};
use super::ModelSpec;

static STORE: OnceLock<Mutex<SimilarityDb>> = OnceLock::new();

fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackRecord {
    pub track_id: String,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub genre: String,
    pub year: Option<i32>,
    pub duration_sec: f32,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub energy: Option<f32>,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioFileRecord {
    pub file_id: String,
    pub track_id: String,
    pub path: String,
    pub filename: String,
    pub extension: String,
    pub file_size: u64,
    pub duration_sec: f32,
    pub file_hash: String,
    pub decoded_audio_hash: String,
    pub acoustic_fingerprint: String,
    pub availability_status: String,
    pub last_verified_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioAnalysisRecord {
    pub analysis_id: String,
    pub track_id: String,
    pub model_name: String,
    pub model_version: String,
    pub embedding_dim: usize,
    pub embedding_path: String,
    pub decoded_audio_hash: String,
    pub status: String,
    pub created_at: u64,
}

pub struct SimilarityDb {
    pub base_dir: PathBuf,
    pub db_path: PathBuf,
    pub conn: Connection,
}

impl SimilarityDb {
    pub fn base_dir() -> Result<PathBuf, Error> {
        Ok(Settings::get_folder()?.join("similarity"))
    }

    fn open_or_init() -> Result<Self, Error> {
        let settings_dir = Settings::get_folder()?;
        let base_dir = settings_dir.join("similarity");
        let db_dir = settings_dir.join("database");
        fs::create_dir_all(&base_dir)?;
        fs::create_dir_all(&db_dir)?;
        let db_path = db_dir.join("library.db");
        let conn = Connection::open(&db_path)?;

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            PRAGMA cache_size = -64000;
            PRAGMA temp_store = MEMORY;

            CREATE TABLE IF NOT EXISTS tracks (
                track_id TEXT PRIMARY KEY,
                artist TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL DEFAULT '',
                album TEXT NOT NULL DEFAULT '',
                genre TEXT NOT NULL DEFAULT '',
                year INTEGER,
                duration_sec REAL NOT NULL DEFAULT 0,
                bpm REAL,
                key_str TEXT,
                energy REAL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audio_files (
                file_id TEXT PRIMARY KEY,
                track_id TEXT NOT NULL,
                path TEXT NOT NULL UNIQUE,
                filename TEXT NOT NULL DEFAULT '',
                extension TEXT NOT NULL DEFAULT '',
                file_size INTEGER NOT NULL DEFAULT 0,
                mtime_sec INTEGER NOT NULL DEFAULT 0,
                duration_sec REAL NOT NULL DEFAULT 0,
                file_hash TEXT NOT NULL DEFAULT '',
                fast_hash TEXT NOT NULL DEFAULT '',
                decoded_audio_hash TEXT NOT NULL DEFAULT '',
                acoustic_fingerprint TEXT NOT NULL DEFAULT '',
                availability_status TEXT NOT NULL DEFAULT 'available',
                last_verified_at INTEGER NOT NULL,
                FOREIGN KEY(track_id) REFERENCES tracks(track_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS qt_cache (
                path TEXT PRIMARY KEY,
                mtime_sec INTEGER NOT NULL,
                file_size INTEGER NOT NULL,
                track_json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audio_analyses (
                analysis_id TEXT PRIMARY KEY,
                track_id TEXT NOT NULL,
                model_name TEXT NOT NULL,
                model_version TEXT NOT NULL,
                embedding_dim INTEGER NOT NULL,
                embedding_path TEXT NOT NULL,
                decoded_audio_hash TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                FOREIGN KEY(track_id) REFERENCES tracks(track_id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_audio_files_track_id ON audio_files(track_id);
            CREATE INDEX IF NOT EXISTS idx_audio_files_file_hash ON audio_files(file_hash);
            CREATE INDEX IF NOT EXISTS idx_audio_files_decoded_hash ON audio_files(decoded_audio_hash);
            CREATE INDEX IF NOT EXISTS idx_analyses_lookup ON audio_analyses(track_id, model_name, model_version, status);
            ",
        )?;

        // Safe schema upgrades for existing library.db
        let _ = conn.execute("ALTER TABLE audio_files ADD COLUMN mtime_sec INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE audio_files ADD COLUMN fast_hash TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute("CREATE INDEX IF NOT EXISTS idx_audio_files_fast_hash ON audio_files(fast_hash, file_size)", []);

        Ok(Self {
            base_dir,
            db_path,
            conn,
        })
    }

    /// Kept for API compatibility; SQLite commits each operation atomically.
    pub fn save_atomic(&self) -> Result<(), Error> {
        Ok(())
    }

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

        matches!(path_opt, Some(p) if Path::new(&p).exists())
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
        let path_str = path.to_string_lossy().to_string();
        let row: Option<(String, i64, i64)> = self
            .conn
            .query_row(
                "SELECT track_id, file_size, mtime_sec FROM audio_files WHERE path = ?1 LIMIT 1",
                params![path_str],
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
        let (bpm, key) = self
            .get_track(&tid)
            .map(|t| (t.bpm, t.key))
            .unwrap_or((None, None));
        Some((tid, bpm, key))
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

        let path_str = path.to_string_lossy().to_string();
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let _ = self.conn.execute(
            "DELETE FROM audio_files WHERE path = ?1 AND file_id != ?2",
            params![&path_str, &fid],
        );

        let _ = self.conn.execute(
            "UPDATE audio_files
             SET path = ?1, filename = ?2, extension = ?3, file_size = ?4, mtime_sec = ?5,
                 fast_hash = CASE WHEN ?6 != '' THEN ?6 ELSE fast_hash END,
                 availability_status = 'available', last_verified_at = ?7
             WHERE file_id = ?8",
            params![path_str, filename, ext, file_size as i64, mtime_sec, fast_hash, now_ts(), fid],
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
    ) -> (String, bool) {
        let now = now_ts();
        let path_str = path.to_string_lossy().to_string();
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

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

        // 3. Existing file at same path
        let existing_by_path: Option<(String, String, String)> = self
            .conn
            .query_row(
                "SELECT file_id, track_id, decoded_audio_hash FROM audio_files WHERE path = ?1 LIMIT 1",
                params![&path_str],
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
            let _ = self.conn.execute(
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
            );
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

        let _ = self.conn.execute(
            "DELETE FROM audio_files WHERE path = ?1 AND file_id != ?2",
            params![&path_str, &fid],
        );

        let _ = self.conn.execute(
            "INSERT INTO audio_files (file_id, track_id, path, filename, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint, availability_status, last_verified_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 'available', ?13)
             ON CONFLICT(file_id) DO UPDATE SET
                track_id = excluded.track_id,
                path = excluded.path,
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
                path_str,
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
        );

        let has_emb = self.has_completed_embedding(&track_id, spec);
        (track_id, has_emb)
    }

    pub fn update_track_metadata(
        &mut self,
        track_id: &str,
        meta: &TrackMetadata,
        energy: Option<f32>,
    ) {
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
    ) {
        let _ = self.conn.execute(
            "DELETE FROM audio_analyses WHERE track_id = ?1 AND model_name = ?2 AND model_version = ?3",
            params![track_id, spec.name, spec.version],
        );
        let aid = Uuid::new_v4().to_string();
        let _ = self.conn.execute(
            "INSERT INTO audio_analyses (analysis_id, track_id, model_name, model_version, embedding_dim, embedding_path, decoded_audio_hash, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'completed', ?8)",
            params![
                aid,
                track_id,
                spec.name,
                spec.version,
                spec.dim as i64,
                embedding_path.to_string_lossy().to_string(),
                decoded_audio_hash,
                now_ts(),
            ],
        );
    }

    pub fn find_track_id_by_path(&self, path: &Path) -> Option<String> {
        let p = path.to_string_lossy().to_string();
        if let Ok(Some(tid)) = self
            .conn
            .query_row(
                "SELECT track_id FROM audio_files WHERE path = ?1 LIMIT 1",
                params![p],
                |r| r.get::<_, String>(0),
            )
            .optional()
        {
            return Some(tid);
        }
        if let Ok(canon) = fs::canonicalize(path) {
            let cp = canon.to_string_lossy().to_string();
            if let Ok(Some(tid)) = self
                .conn
                .query_row(
                    "SELECT track_id FROM audio_files WHERE path = ?1 LIMIT 1",
                    params![cp],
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
            .prepare("SELECT path, filename FROM audio_files WHERE track_id = ?1 ORDER BY path ASC")
            .ok()?;
        let rows: Vec<(String, String)> = stmt
            .query_map(params![track_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .ok()?
            .flatten()
            .collect();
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
            Ok(AudioAnalysisRecord {
                analysis_id: r.get(0)?,
                track_id: r.get(1)?,
                model_name: r.get(2)?,
                model_version: r.get(3)?,
                embedding_dim: r.get::<_, i64>(4)? as usize,
                embedding_path: r.get(5)?,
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
                    a.embedding_path, af.path, af.filename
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
                let emb_path: String = r.get(12)?;
                let path: String = r.get(13)?;
                let filename: String = r.get(14)?;
                Ok((tr, path, filename, emb_path))
            },
        ) else {
            return Vec::new();
        };

        rows.flatten().collect()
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
                Ok(rows.flatten().filter(|p| Path::new(p).exists()).count())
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
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }

    pub fn refresh_file_availability(&mut self) -> Result<(), Error> {
        let mut updates = Vec::new();
        {
            let mut stmt = self.conn.prepare("SELECT file_id, path FROM audio_files")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            for (fid, p) in rows.flatten() {
                let status = if Path::new(&p).exists() {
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
        let (size, mtime) = super::identity::get_file_stat(new_path);
        let fast_hash = super::identity::compute_partial_fast_hash(new_path, size).unwrap_or_default();
        let filename = new_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let ext = new_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let _ = self.conn.execute("DELETE FROM qt_cache WHERE path = ?1", params![&old_str]);
        let _ = self.conn.execute("DELETE FROM audio_files WHERE path = ?1", params![&new_str]);

        if keep_old {
            let fid = Uuid::new_v4().to_string();
            let _ = self.conn.execute(
                "INSERT INTO audio_files (file_id, track_id, path, filename, extension, file_size, mtime_sec, fast_hash, availability_status, last_verified_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'available', ?9)",
                params![fid, tid, new_str, filename, ext, size as i64, mtime, fast_hash, now_ts()],
            );
        } else {
            let _ = self.conn.execute(
                "UPDATE audio_files
                 SET path = ?1, filename = ?2, extension = ?3, file_size = ?4, mtime_sec = ?5,
                     fast_hash = CASE WHEN ?6 != '' THEN ?6 ELSE fast_hash END,
                     availability_status = 'available', last_verified_at = ?7
                 WHERE path = ?8",
                params![new_str, filename, ext, size as i64, mtime, fast_hash, now_ts(), old_str],
            );
        }
    }

    /// Remove deleted files from SQLite and clean up orphan tracks + .bin embeddings.
    pub fn on_files_deleted(&mut self, paths: &[String]) {
        for p in paths {
            let _ = self.conn.execute("DELETE FROM qt_cache WHERE path = ?1", params![p]);
            let tid_opt: Option<String> = self
                .conn
                .query_row("SELECT track_id FROM audio_files WHERE path = ?1 LIMIT 1", params![p], |r| r.get(0))
                .optional()
                .ok()
                .flatten();
            let _ = self.conn.execute("DELETE FROM audio_files WHERE path = ?1", params![p]);
            if let Some(tid) = tid_opt {
                let remaining: i64 = self
                    .conn
                    .query_row("SELECT COUNT(*) FROM audio_files WHERE track_id = ?1", params![&tid], |r| r.get(0))
                    .unwrap_or(0);
                if remaining == 0 {
                    if let Ok(mut stmt) = self.conn.prepare("SELECT embedding_path FROM audio_analyses WHERE track_id = ?1") {
                        if let Ok(rows) = stmt.query_map(params![&tid], |r| r.get::<_, String>(0)) {
                            for emb_p in rows.flatten() {
                                let _ = fs::remove_file(emb_p);
                            }
                        }
                    }
                    let _ = self.conn.execute("DELETE FROM tracks WHERE track_id = ?1", params![&tid]);
                }
            }
        }
    }

    /// Sync track metadata (BPM, Key, Genre, Artist, Title) when edited via Quick Tag or Auto Tag.
    pub fn on_track_tags_updated(&mut self, path: &Path) {
        let Some(tid) = self.find_track_id_by_path(path) else {
            return;
        };
        let (size, mtime) = super::identity::get_file_stat(path);
        let meta = super::identity::read_track_metadata(path, 0.0);
        self.update_track_metadata(&tid, &meta, None);
        let p_str = path.to_string_lossy().to_string();
        let _ = self.conn.execute(
            "UPDATE audio_files SET file_size = ?1, mtime_sec = ?2, last_verified_at = ?3 WHERE path = ?4",
            params![size as i64, mtime, now_ts(), p_str],
        );
    }

    pub fn count_missing_files(&self) -> usize {
        self.conn
            .query_row("SELECT COUNT(*) FROM audio_files WHERE availability_status = 'missing'", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize
    }

    /// Explicit user action: purge files marked `missing` and clean orphan tracks/embeddings + stale qt_cache.
    pub fn purge_missing_files(&mut self) -> Result<usize, Error> {
        let mut missing_paths = Vec::new();
        {
            let mut stmt = self.conn.prepare("SELECT path FROM audio_files WHERE availability_status = 'missing'")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for p in rows.flatten() {
                missing_paths.push(p);
            }
        }
        let count = missing_paths.len();
        self.on_files_deleted(&missing_paths);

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

    pub fn qt_cache_get(&self, path: &str, mtime_sec: i64, file_size: u64) -> Option<String> {
        if mtime_sec == 0 || file_size == 0 {
            return None;
        }
        let mut stmt = self
            .conn
            .prepare_cached("SELECT mtime_sec, file_size, track_json FROM qt_cache WHERE path = ?1 LIMIT 1")
            .ok()?;
        let row: Option<(i64, i64, String)> = stmt
            .query_row(params![path], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()
            .ok()
            .flatten();
        match row {
            Some((m, s, json)) if m == mtime_sec && s as u64 == file_size => Some(json),
            _ => None,
        }
    }

    pub fn qt_cache_put_many(&mut self, entries: &[(String, i64, u64, String)]) {
        if entries.is_empty() {
            return;
        }
        if let Ok(tx) = self.conn.transaction() {
            if let Ok(mut stmt) = tx.prepare_cached(
                "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
            ) {
                for (p, m, s, j) in entries {
                    let _ = stmt.execute(params![p, m, *s as i64, j]);
                }
            }
            let _ = tx.commit();
        }
    }

    /// Instant read of already-cached QuickTag JSONs under `folder_path` before walking disk.
    pub fn qt_cache_list_by_folder(
        &self,
        folder_path: &str,
        recursive: bool,
        max_items: Option<usize>,
    ) -> Vec<(String, String)> {
        let mut prefix = folder_path.to_string();
        if !prefix.ends_with('/') && !prefix.ends_with('\\') {
            prefix.push(std::path::MAIN_SEPARATOR);
        }
        let prefix_len = prefix.chars().count() as i64;
        let folder = Path::new(folder_path);

        let Ok(mut stmt) = self.conn.prepare_cached(
            "SELECT path, track_json FROM qt_cache WHERE substr(path, 1, ?1) = ?2 ORDER BY path ASC",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![prefix_len, prefix], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        }) else {
            return Vec::new();
        };

        let cap = max_items.unwrap_or(usize::MAX);
        let mut out = Vec::new();
        for (p, json) in rows.flatten() {
            if !recursive && Path::new(&p).parent() != Some(folder) {
                continue;
            }
            out.push((p, json));
            if out.len() >= cap {
                break;
            }
        }
        out
    }
}

pub fn with_db<F, R>(f: F) -> Result<R, Error>
where
    F: FnOnce(&mut SimilarityDb) -> Result<R, Error>,
{
    if STORE.get().is_none() {
        let loaded = SimilarityDb::open_or_init()?;
        let _ = STORE.set(Mutex::new(loaded));
    }
    let mutex = STORE
        .get()
        .ok_or_else(|| anyhow!("Similarity store unavailable"))?;
    let mut guard = mutex
        .lock()
        .map_err(|_| anyhow!("Similarity store lock poisoned"))?;
    f(&mut guard)
}
