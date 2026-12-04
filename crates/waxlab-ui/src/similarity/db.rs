use anyhow::{anyhow, Error};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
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
    pub(crate) detected_roots: Vec<super::roots::DetectedRoot>,
    pub(crate) root_mounts: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRootInfo {
    pub root_id: String,
    pub volume_uuid: String,
    pub label: String,
    pub last_mount_path: String,
    pub kind: String,
    pub track_count: usize,
    pub missing_count: usize,
    pub mounted: bool,
}

impl SimilarityDb {
    pub fn base_dir() -> Result<PathBuf, Error> {
        Ok(Settings::get_folder()?.join("similarity"))
    }

    fn open_or_init() -> Result<Self, Error> {
        let settings_dir = Settings::get_folder()?;
        let base_dir = settings_dir.join("similarity");
        let db_dir = settings_dir.join("database");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &base_dir)?;
        waxlab_fs::create_dir_all(waxlab_fs::real(), &db_dir)?;
        let db_path = db_dir.join("library.db");
        let conn = Connection::open(&db_path)?;

        let has_legacy_path: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('audio_files') WHERE name = 'path'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0)
            > 0;
        if has_legacy_path {
            conn.execute_batch(
                "DROP TABLE IF EXISTS audio_analyses;
                 DROP TABLE IF EXISTS audio_files;
                 DROP TABLE IF EXISTS tracks;",
            )?;
        }

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA checkpoint_fullfsync = ON;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 5000;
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
                mood TEXT NOT NULL DEFAULT '',
                comments TEXT NOT NULL DEFAULT '',
                rating INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audio_files (
                file_id TEXT PRIMARY KEY,
                track_id TEXT NOT NULL,
                root_id TEXT NOT NULL,
                rel_path TEXT NOT NULL,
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
                UNIQUE(root_id, rel_path),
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
            CREATE INDEX IF NOT EXISTS idx_audio_files_fast_hash ON audio_files(fast_hash, file_size);
            CREATE INDEX IF NOT EXISTS idx_audio_files_file_size ON audio_files(file_size);
            CREATE INDEX IF NOT EXISTS idx_audio_files_root_id ON audio_files(root_id);
            CREATE INDEX IF NOT EXISTS idx_analyses_lookup ON audio_analyses(track_id, model_name, model_version, status);

            CREATE TABLE IF NOT EXISTS library_roots (
                root_id TEXT PRIMARY KEY,
                volume_uuid TEXT NOT NULL DEFAULT '',
                label TEXT NOT NULL DEFAULT '',
                last_mount_path TEXT NOT NULL DEFAULT '',
                kind TEXT NOT NULL DEFAULT 'folder',
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS playlist_nodes (
                node_id TEXT PRIMARY KEY,
                parent_id TEXT,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                color TEXT NOT NULL DEFAULT '',
                icon TEXT NOT NULL DEFAULT '',
                smart_rules_json TEXT NOT NULL DEFAULT '',
                smart_limit INTEGER,
                smart_sort TEXT NOT NULL DEFAULT '',
                external_sync_json TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                FOREIGN KEY(parent_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS playlist_items (
                item_id TEXT PRIMARY KEY,
                playlist_id TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,
                track_id TEXT NOT NULL DEFAULT '',
                root_id TEXT NOT NULL,
                rel_path TEXT NOT NULL,
                filename TEXT NOT NULL DEFAULT '',
                artist TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL DEFAULT '',
                bpm REAL,
                key_str TEXT,
                duration_sec REAL NOT NULL DEFAULT 0,
                added_at INTEGER NOT NULL,
                external_refs_json TEXT NOT NULL DEFAULT '',
                FOREIGN KEY(playlist_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS playlist_sync_targets (
                sync_id TEXT PRIMARY KEY,
                node_id TEXT NOT NULL,
                provider TEXT NOT NULL,
                external_id TEXT NOT NULL DEFAULT '',
                external_path TEXT NOT NULL DEFAULT '',
                sync_mode TEXT NOT NULL DEFAULT 'export',
                last_synced_at INTEGER NOT NULL DEFAULT 0,
                last_status TEXT NOT NULL DEFAULT '',
                FOREIGN KEY(node_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS smart_playlist_order (
                playlist_id TEXT NOT NULL,
                track_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (playlist_id, track_id),
                FOREIGN KEY(playlist_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS stream_downloads (
                stream_key TEXT PRIMARY KEY,
                platform TEXT NOT NULL,
                track_id TEXT NOT NULL,
                file_path TEXT NOT NULL DEFAULT '',
                downloaded_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_playlist_nodes_parent ON playlist_nodes(parent_id, sort_order);
            CREATE INDEX IF NOT EXISTS idx_playlist_items_pl ON playlist_items(playlist_id, position);
            CREATE INDEX IF NOT EXISTS idx_playlist_items_path ON playlist_items(root_id, rel_path);
            CREATE INDEX IF NOT EXISTS idx_playlist_sync_node ON playlist_sync_targets(node_id);
            CREATE INDEX IF NOT EXISTS idx_smart_order_pl ON smart_playlist_order(playlist_id, position);
            ",
        )?;

        let _ = conn.execute(
            "ALTER TABLE tracks ADD COLUMN effnet_styles_json TEXT NOT NULL DEFAULT ''",
            [],
        );
        let _ = conn.execute("ALTER TABLE tracks ADD COLUMN mood TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute("ALTER TABLE tracks ADD COLUMN comments TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute("ALTER TABLE tracks ADD COLUMN rating INTEGER NOT NULL DEFAULT 0", []);
        // Stat of the file when its tags were last read into `tracks`. Kept apart from
        // file_size/mtime_sec (used by the analyzer to skip unchanged audio). -1 = never read
        // with the full reader, so the next library scan refreshes it once.
        let _ = conn.execute(
            "ALTER TABLE audio_files ADD COLUMN meta_size INTEGER NOT NULL DEFAULT -1",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE audio_files ADD COLUMN meta_mtime INTEGER NOT NULL DEFAULT -1",
            [],
        );
        let _ = conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_playlist_items_track ON playlist_items(track_id)",
            [],
        );
        // Data-format migrations. v1: genre reading now resolves ID3v1 indices ("(15)" -> "Rap"):
        // drop cached Tag-view rows so they are re-read (the library refreshes via meta_* on scan).
        let user_version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap_or(0);
        if user_version < 1 {
            let _ = conn.execute("DELETE FROM qt_cache", []);
            let _ = conn.execute("UPDATE audio_files SET meta_size = -1, meta_mtime = -1", []);
            let _ = conn.execute_batch("PRAGMA user_version = 1");
        }
        // v2: rewrite stored ID3v1 genre indices ("(15)", "17") to their names.
        if user_version < 2 {
            let rows: Vec<String> = conn
                .prepare("SELECT DISTINCT genre FROM tracks WHERE genre GLOB '(*' OR (genre GLOB '[0-9]*' AND length(genre) <= 3)")
                .and_then(|mut st| st.query_map([], |r| r.get::<_, String>(0))?.collect())
                .unwrap_or_default();
            for old in rows {
                let new = waxlab_tag::id3::resolve_id3v1_genre(&old);
                if new != old {
                    let _ = conn.execute("UPDATE tracks SET genre = ?1 WHERE genre = ?2", params![new, old]);
                }
            }
            let _ = conn.execute_batch("PRAGMA user_version = 2");
        }
        // v3: energy formula v2 (gated loudness + punch; v1 saturated at 1.0 for most masters).
        // Old values are on another scale, so they're cleared; the analyzer refills them
        // (decode only, embeddings are kept) for every track whose energy is missing.
        if user_version < 3 {
            let _ = conn.execute("UPDATE tracks SET energy = NULL", []);
            let _ = conn.execute_batch("PRAGMA user_version = 3");
        }

        let detected_roots = super::roots::detect_known_roots(None);
        let mut root_mounts = HashMap::new();
        if let Ok(mut stmt) = conn.prepare("SELECT root_id, last_mount_path FROM library_roots") {
            if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                for (rid, mount) in rows.flatten() {
                    root_mounts.insert(rid, mount);
                }
            }
        }
        for r in &detected_roots {
            root_mounts
                .entry(r.root_id.clone())
                .or_insert_with(|| r.mount_path.clone());
        }

        Ok(Self {
            base_dir,
            db_path,
            conn,
            detected_roots,
            root_mounts,
        })
    }

    fn normalize_abs_path(path: &Path) -> String {
        path.to_string_lossy().replace('\\', "/")
    }

    fn native_abs_path(rel_path: &str) -> PathBuf {
        #[cfg(windows)]
        {
            PathBuf::from(rel_path.replace('/', "\\"))
        }
        #[cfg(not(windows))]
        {
            PathBuf::from(rel_path)
        }
    }

    pub(crate) fn decompose_readonly(&self, path: &Path) -> (String, String) {
        if let Some((root, rel)) = super::roots::decompose_path(path, &self.detected_roots) {
            (root.root_id, rel)
        } else {
            ("@abs".to_string(), Self::normalize_abs_path(path))
        }
    }

    pub(crate) fn decompose_and_register(&mut self, path: &Path) -> (String, String) {
        if let Some((root, rel)) = super::roots::decompose_path(path, &self.detected_roots) {
            let needs_upsert = self
                .root_mounts
                .get(&root.root_id)
                .map(|m| m != &root.mount_path)
                .unwrap_or(true)
                || self
                    .conn
                    .query_row(
                        "SELECT 1 FROM library_roots WHERE root_id = ?1 LIMIT 1",
                        params![&root.root_id],
                        |_| Ok(()),
                    )
                    .optional()
                    .ok()
                    .flatten()
                    .is_none();

            if needs_upsert {
                let _ = self.conn.execute(
                    "INSERT INTO library_roots (root_id, volume_uuid, label, last_mount_path, kind, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT(root_id) DO UPDATE SET
                        volume_uuid = CASE WHEN excluded.volume_uuid != '' THEN excluded.volume_uuid ELSE library_roots.volume_uuid END,
                        label = CASE WHEN excluded.label != '' THEN excluded.label ELSE library_roots.label END,
                        last_mount_path = excluded.last_mount_path,
                        kind = excluded.kind,
                        updated_at = excluded.updated_at",
                    params![&root.root_id, &root.volume_uuid, &root.label, &root.mount_path, &root.kind, now_ts()],
                );
                self.root_mounts.insert(root.root_id.clone(), root.mount_path);
            }
            (root.root_id, rel)
        } else {
            ("@abs".to_string(), Self::normalize_abs_path(path))
        }
    }

    pub(crate) fn resolve_file_path(&self, root_id: &str, rel_path: &str) -> Option<PathBuf> {
        if root_id == "@abs" || root_id.is_empty() {
            return Some(Self::native_abs_path(rel_path));
        }
        if let Some(mount) = self.root_mounts.get(root_id).filter(|m| !m.is_empty()) {
            return Some(super::roots::join_rel_path(mount, rel_path));
        }
        if let Some(root) = self
            .detected_roots
            .iter()
            .find(|r| r.root_id == root_id && !r.mount_path.is_empty())
        {
            return Some(super::roots::join_rel_path(&root.mount_path, rel_path));
        }
        None
    }

    pub(crate) fn resolve_file_path_str(&self, root_id: &str, rel_path: &str, fallback_filename: &str) -> String {
        if let Some(p) = self.resolve_file_path(root_id, rel_path) {
            return p.to_string_lossy().to_string();
        }
        if rel_path.is_empty() {
            fallback_filename.to_string()
        } else {
            format!("[{root_id}]/{rel_path}")
        }
    }

    /// Kept for API compatibility; SQLite commits each operation atomically.
    pub fn save_atomic(&self) -> Result<(), Error> {
        Ok(())
    }

    /// Store embedding paths relative to `base_dir` (`similarity/`) using `/` separators for portability.
    fn to_stored_embedding_path(&self, embedding_path: &Path) -> String {
        let rel = embedding_path.strip_prefix(&self.base_dir).unwrap_or(embedding_path);
        rel.to_string_lossy().replace('\\', "/")
    }

    /// Resolve a stored (relative or absolute) embedding path against `base_dir`.
    pub fn resolve_embedding_path(&self, stored: &str) -> PathBuf {
        let p = Path::new(stored);
        if p.is_absolute() {
            return p.to_path_buf();
        }
        let mut out = self.base_dir.clone();
        for part in stored.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".") {
            out.push(part);
        }
        out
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
        let (size, mtime) = super::identity::get_file_stat(new_path);
        let fast_hash = super::identity::compute_partial_fast_hash(new_path, size).unwrap_or_default();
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
                        let Ok(h) = super::identity::compute_partial_fast_hash(new_path, *size) else {
                            break;
                        };
                        computed_fast_hash = Some(h);
                        computed_fast_hash.as_ref().unwrap()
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
        let (size, mtime) = super::identity::get_file_stat(path);
        let duration_sec = waxlab_tag::read_audio_properties(path)
            .duration_ms
            .map(|ms| (ms as f32) / 1000.0)
            .unwrap_or(0.0);
        let meta = super::identity::read_track_metadata(path, duration_sec);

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

    /// Instant read of already-cached QuickTag JSONs under `folder_path` before walking disk,
    /// pruning entries whose files no longer exist on disk (e.g. moved/deleted in Finder).
    pub fn qt_cache_list_by_folder(
        &mut self,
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

        let rows_vec: Vec<(String, String)> = {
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
            rows.flatten().collect()
        };

        let cap = max_items.unwrap_or(usize::MAX);
        let mut out = Vec::new();
        let mut stale = Vec::new();
        for (p, json) in rows_vec {
            if !recursive && Path::new(&p).parent() != Some(folder) {
                continue;
            }
            if !Path::new(&p).exists() {
                stale.push(p);
                continue;
            }
            out.push((p, json));
            if out.len() >= cap {
                break;
            }
        }
        if !stale.is_empty() {
            if let Ok(tx) = self.conn.transaction() {
                for p in &stale {
                    let _ = tx.execute("DELETE FROM qt_cache WHERE path = ?1", params![p]);
                }
                let _ = tx.commit();
            }
        }
        out
    }

    /// Bulk-fetch already-cached QuickTag JSONs matching a set of paths without touching disk.
    pub fn qt_cache_list_by_paths(&self, wanted: &std::collections::HashSet<String>) -> Vec<(String, String)> {
        if wanted.is_empty() {
            return Vec::new();
        }
        let Ok(mut stmt) = self.conn.prepare_cached("SELECT path, track_json FROM qt_cache") else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for row in rows.flatten() {
            if wanted.contains(&row.0) {
                out.push(row);
            }
        }
        out
    }

    fn rewrite_qt_json_path(track_json: &str, new_path: &str) -> String {
        if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(track_json) {
            if let Some(obj) = v.as_object_mut() {
                obj.insert("path".to_string(), serde_json::Value::String(new_path.to_string()));
                if let Some(fname) = Path::new(new_path).file_name().and_then(|s| s.to_str()) {
                    obj.insert("filename".to_string(), serde_json::Value::String(fname.to_string()));
                }
            }
            if let Ok(s) = serde_json::to_string(&v) {
                return s;
            }
        }
        track_json.to_string()
    }

    fn dir_prefix(p: &str) -> String {
        let mut s = p.to_string();
        if !s.ends_with('/') && !s.ends_with('\\') {
            s.push(std::path::MAIN_SEPARATOR);
        }
        s
    }

    /// Sync SQLite (`audio_files` & `qt_cache`) after files or folders are moved/renamed.
    pub fn sync_paths_moved(&mut self, pairs: &[(String, String)]) -> usize {
        if pairs.is_empty() {
            return 0;
        }
        let now = now_ts();
        let decomposed: Vec<(String, String, (String, String), (String, String))> = pairs
            .iter()
            .filter(|(o, n)| o != n)
            .map(|(o, n)| {
                let old_rr = self.decompose_readonly(Path::new(o));
                let new_rr = self.decompose_and_register(Path::new(n));
                (o.clone(), n.clone(), old_rr, new_rr)
            })
            .collect();
        if decomposed.is_empty() {
            return 0;
        }

        let mut affected = 0usize;
        let Ok(tx) = self.conn.transaction() else {
            return 0;
        };

        for (old_path, new_path, (old_root, old_rel), (new_root, new_rel)) in &decomposed {
            let old_prefix = Self::dir_prefix(old_path);
            let new_prefix = Self::dir_prefix(new_path);
            let old_prefix_len = old_prefix.chars().count() as i64;

            // 1. Update audio_files (exact + children if directory)
            let mut audio_updates: Vec<(String, String, String, String)> =
                vec![(old_root.clone(), old_rel.clone(), new_root.clone(), new_rel.clone())];
            if old_rel.is_empty() {
                if let Ok(mut stmt) = tx.prepare_cached("SELECT rel_path FROM audio_files WHERE root_id = ?1") {
                    if let Ok(rows) = stmt.query_map(params![old_root], |r| r.get::<_, String>(0)) {
                        for child_rel in rows.flatten() {
                            if !child_rel.is_empty() {
                                let dst_rel = if new_rel.is_empty() {
                                    child_rel.clone()
                                } else {
                                    format!("{new_rel}/{child_rel}")
                                };
                                audio_updates.push((old_root.clone(), child_rel, new_root.clone(), dst_rel));
                            }
                        }
                    }
                }
            } else {
                let rel_prefix = format!("{old_rel}/");
                let rel_prefix_len = rel_prefix.chars().count() as i64;
                if let Ok(mut stmt) = tx.prepare_cached(
                    "SELECT rel_path FROM audio_files WHERE root_id = ?1 AND substr(rel_path, 1, ?2) = ?3",
                ) {
                    if let Ok(rows) = stmt.query_map(params![old_root, rel_prefix_len, &rel_prefix], |r| {
                        r.get::<_, String>(0)
                    }) {
                        for child_rel in rows.flatten() {
                            if let Some(sub) = child_rel.strip_prefix(&rel_prefix) {
                                let dst_rel = if new_rel.is_empty() {
                                    sub.to_string()
                                } else {
                                    format!("{new_rel}/{sub}")
                                };
                                audio_updates.push((old_root.clone(), child_rel, new_root.clone(), dst_rel));
                            }
                        }
                    }
                }
            }

            for (s_root, s_rel, d_root, d_rel) in audio_updates {
                let _ = tx.execute(
                    "DELETE FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 AND NOT (root_id = ?3 AND rel_path = ?4)",
                    params![&d_root, &d_rel, &s_root, &s_rel],
                );
                let fname = Path::new(&d_rel).file_name().and_then(|s| s.to_str()).unwrap_or("");
                if let Ok(n) = tx.execute(
                    "UPDATE audio_files SET root_id = ?3, rel_path = ?4, filename = ?5, availability_status = 'available', last_verified_at = ?6 WHERE root_id = ?1 AND rel_path = ?2",
                    params![&s_root, &s_rel, &d_root, &d_rel, fname, now],
                ) {
                    affected += n;
                }
            }

            // 1b. Playlist entries follow the file (exact + children if directory). Done
            // separately from audio_files because playlists may hold files outside the library.
            {
                let mut pl_updates: Vec<(String, String)> = Vec::new();
                // Whole root moved (old_rel empty): every entry of that root matches
                let sql = "SELECT DISTINCT rel_path FROM playlist_items WHERE root_id = ?1
                           AND (?2 = '' OR rel_path = ?2 OR substr(rel_path, 1, ?3) = ?2 || '/')";
                let child_len = old_rel.chars().count() as i64 + 1;
                if let Ok(mut stmt) = tx.prepare_cached(sql) {
                    if let Ok(rows) = stmt.query_map(params![old_root, old_rel, child_len], |r| r.get::<_, String>(0)) {
                        for rel in rows.flatten() {
                            let dst_rel = if rel == *old_rel {
                                new_rel.clone()
                            } else {
                                let sub = if old_rel.is_empty() {
                                    rel.as_str()
                                } else {
                                    &rel[old_rel.len() + 1..]
                                };
                                if new_rel.is_empty() {
                                    sub.to_string()
                                } else {
                                    format!("{new_rel}/{sub}")
                                }
                            };
                            pl_updates.push((rel, dst_rel));
                        }
                    }
                }
                for (s_rel, d_rel) in pl_updates {
                    let fname = Path::new(&d_rel).file_name().and_then(|s| s.to_str()).unwrap_or("");
                    let _ = tx.execute(
                        "UPDATE playlist_items SET root_id = ?3, rel_path = ?4, filename = ?5 WHERE root_id = ?1 AND rel_path = ?2",
                        params![old_root, &s_rel, new_root, &d_rel, fname],
                    );
                }
            }

            // 2. Update qt_cache (exact + children if directory)
            let mut qt_rows: Vec<(String, i64, i64, String)> = Vec::new();
            if let Ok(mut stmt) = tx.prepare_cached(
                "SELECT path, mtime_sec, file_size, track_json FROM qt_cache WHERE path = ?1 OR substr(path, 1, ?2) = ?3",
            ) {
                if let Ok(rows) = stmt.query_map(params![old_path, old_prefix_len, old_prefix], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                }) {
                    qt_rows.extend(rows.flatten());
                }
            }
            for (src, mtime, fsize, json) in qt_rows {
                let dst = if src == *old_path {
                    new_path.clone()
                } else if let Some(rel) = src.strip_prefix(&old_prefix) {
                    format!("{new_prefix}{rel}")
                } else {
                    continue;
                };
                let updated_json = Self::rewrite_qt_json_path(&json, &dst);
                let _ = tx.execute("DELETE FROM qt_cache WHERE path = ?1", params![src]);
                let _ = tx.execute(
                    "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
                    params![dst, mtime, fsize, updated_json],
                );
            }
        }

        let _ = tx.commit();
        affected
    }

    /// Sync SQLite (`audio_files` & `qt_cache`) after files or folders are copied/duplicated.
    pub fn sync_paths_copied(&mut self, pairs: &[(String, String)]) -> usize {
        if pairs.is_empty() {
            return 0;
        }
        let now = now_ts();
        let decomposed: Vec<(String, String, (String, String), (String, String))> = pairs
            .iter()
            .filter(|(s, d)| s != d)
            .map(|(s, d)| {
                let src_rr = self.decompose_readonly(Path::new(s));
                let dst_rr = self.decompose_and_register(Path::new(d));
                (s.clone(), d.clone(), src_rr, dst_rr)
            })
            .collect();
        if decomposed.is_empty() {
            return 0;
        }

        let mut affected = 0usize;
        let Ok(tx) = self.conn.transaction() else {
            return 0;
        };

        for (src_path, dst_path, (src_root, src_rel), (dst_root, dst_rel)) in &decomposed {
            let src_prefix = Self::dir_prefix(src_path);
            let dst_prefix = Self::dir_prefix(dst_path);
            let src_prefix_len = src_prefix.chars().count() as i64;

            // 1. Clone audio_files rows pointing to the same track_id
            let rel_prefix = format!("{src_rel}/");
            let rel_prefix_len = rel_prefix.chars().count() as i64;
            let mut audio_rows: Vec<(String, String, String, i64, i64, f64, String, String, String, String)> =
                Vec::new();
            let query = if src_rel.is_empty() {
                "SELECT rel_path, track_id, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint
                 FROM audio_files WHERE root_id = ?1"
            } else {
                "SELECT rel_path, track_id, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint
                 FROM audio_files WHERE root_id = ?1 AND (rel_path = ?2 OR substr(rel_path, 1, ?3) = ?4)"
            };
            if let Ok(mut stmt) = tx.prepare_cached(query) {
                let mapper = |r: &rusqlite::Row| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                    ))
                };
                let rows_res = if src_rel.is_empty() {
                    stmt.query_map(params![src_root], mapper)
                } else {
                    stmt.query_map(params![src_root, src_rel, rel_prefix_len, &rel_prefix], mapper)
                };
                if let Ok(rows) = rows_res {
                    audio_rows.extend(rows.flatten());
                }
            }
            for (s_rel, track_id, ext, fsize, mtime, dur, fhash, fasthash, dechash, fp) in audio_rows {
                let d_rel = if s_rel == *src_rel {
                    dst_rel.clone()
                } else if src_rel.is_empty() {
                    if dst_rel.is_empty() {
                        s_rel.clone()
                    } else {
                        format!("{dst_rel}/{s_rel}")
                    }
                } else if let Some(sub) = s_rel.strip_prefix(&rel_prefix) {
                    if dst_rel.is_empty() {
                        sub.to_string()
                    } else {
                        format!("{dst_rel}/{sub}")
                    }
                } else {
                    continue;
                };
                let fname = Path::new(&d_rel)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let new_fid = Uuid::new_v4().to_string();
                if let Ok(n) = tx.execute(
                    "INSERT INTO audio_files (file_id, track_id, root_id, rel_path, filename, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint, availability_status, last_verified_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'available', ?14)
                     ON CONFLICT(root_id, rel_path) DO UPDATE SET track_id = excluded.track_id, filename = excluded.filename, last_verified_at = excluded.last_verified_at",
                    params![new_fid, track_id, dst_root, d_rel, fname, ext, fsize, mtime, dur, fhash, fasthash, dechash, fp, now],
                ) {
                    affected += n;
                }
            }

            // 2. Clone qt_cache rows
            let mut qt_rows: Vec<(String, i64, i64, String)> = Vec::new();
            if let Ok(mut stmt) = tx.prepare_cached(
                "SELECT path, mtime_sec, file_size, track_json FROM qt_cache WHERE path = ?1 OR substr(path, 1, ?2) = ?3",
            ) {
                if let Ok(rows) = stmt.query_map(params![src_path, src_prefix_len, src_prefix], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                }) {
                    qt_rows.extend(rows.flatten());
                }
            }
            for (s_path, mtime, fsize, json) in qt_rows {
                let d_path = if s_path == *src_path {
                    dst_path.clone()
                } else if let Some(rel) = s_path.strip_prefix(&src_prefix) {
                    format!("{dst_prefix}{rel}")
                } else {
                    continue;
                };
                let updated_json = Self::rewrite_qt_json_path(&json, &d_path);
                let _ = tx.execute(
                    "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
                    params![d_path, mtime, fsize, updated_json],
                );
            }
        }

        let _ = tx.commit();
        affected
    }

    /// Sync SQLite (`audio_files`, `qt_cache`, orphan `tracks`) after files or folders are deleted.
    pub fn sync_paths_deleted(&mut self, paths: &[String]) -> usize {
        if paths.is_empty() {
            return 0;
        }
        let decomposed: Vec<(String, String, String)> = paths
            .iter()
            .map(|p| {
                let (rid, rel) = self.decompose_readonly(Path::new(p));
                (p.clone(), rid, rel)
            })
            .collect();

        let mut affected = 0usize;
        let Ok(tx) = self.conn.transaction() else {
            return 0;
        };

        for (p, rid, rel) in &decomposed {
            let prefix = Self::dir_prefix(p);
            let prefix_len = prefix.chars().count() as i64;
            let _ = tx.execute(
                "DELETE FROM qt_cache WHERE path = ?1 OR substr(path, 1, ?2) = ?3",
                params![p, prefix_len, prefix],
            );
            let res = if rel.is_empty() {
                tx.execute("DELETE FROM audio_files WHERE root_id = ?1", params![rid])
            } else {
                let rel_prefix = format!("{rel}/");
                let rel_prefix_len = rel_prefix.chars().count() as i64;
                tx.execute(
                    "DELETE FROM audio_files WHERE root_id = ?1 AND (rel_path = ?2 OR substr(rel_path, 1, ?3) = ?4)",
                    params![rid, rel, rel_prefix_len, rel_prefix],
                )
            };
            if let Ok(n) = res {
                affected += n;
            }
        }
        let _ = tx.execute(
            "DELETE FROM tracks WHERE track_id NOT IN (SELECT DISTINCT track_id FROM audio_files)",
            [],
        );

        let _ = tx.commit();
        affected
    }

    /// Reconcile mounted roots on the current OS (e.g. drive letter D:\ -> E:\ or Mac <-> Windows),
    /// updating `library_roots.last_mount_path` and `qt_cache` whenever a known `root_id` is mounted at a new path.
    pub fn sync_mounted_roots(&mut self, stream_download_dir: Option<&str>) -> usize {
        self.detected_roots = super::roots::detect_known_roots(stream_download_dir);
        let detected = self.detected_roots.clone();
        let now = now_ts();
        let mut updated_files = 0usize;

        for root in &detected {
            let prev_mount: Option<String> = self
                .conn
                .query_row(
                    "SELECT last_mount_path FROM library_roots WHERE root_id = ?1 LIMIT 1",
                    params![&root.root_id],
                    |r| r.get(0),
                )
                .optional()
                .ok()
                .flatten();

            let _ = self.conn.execute(
                "INSERT INTO library_roots (root_id, volume_uuid, label, last_mount_path, kind, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(root_id) DO UPDATE SET
                    volume_uuid = CASE WHEN excluded.volume_uuid != '' THEN excluded.volume_uuid ELSE library_roots.volume_uuid END,
                    label = CASE WHEN excluded.label != '' THEN excluded.label ELSE library_roots.label END,
                    last_mount_path = excluded.last_mount_path,
                    kind = excluded.kind,
                    updated_at = excluded.updated_at",
                params![&root.root_id, &root.volume_uuid, &root.label, &root.mount_path, &root.kind, now],
            );
            self.root_mounts.insert(root.root_id.clone(), root.mount_path.clone());

            if let Some(old_mount) = prev_mount {
                if !old_mount.is_empty() && old_mount != root.mount_path {
                    updated_files += self.on_root_mount_changed(&root.root_id, &old_mount, &root.mount_path);
                }
            }
        }
        updated_files
    }

    fn on_root_mount_changed(&mut self, root_id: &str, old_mount_path: &str, new_mount_path: &str) -> usize {
        self.root_mounts.insert(root_id.to_string(), new_mount_path.to_string());
        let n = self
            .conn
            .execute(
                "UPDATE audio_files SET availability_status = 'available' WHERE root_id = ?1",
                params![root_id],
            )
            .unwrap_or(0);

        if !old_mount_path.is_empty() && old_mount_path != new_mount_path {
            let old_prefix = Self::dir_prefix(old_mount_path);
            let new_prefix = Self::dir_prefix(new_mount_path);
            let old_len = old_prefix.chars().count() as i64;
            if let Ok(tx) = self.conn.transaction() {
                let mut qt_rows: Vec<(String, i64, i64, String)> = Vec::new();
                if let Ok(mut stmt) = tx.prepare_cached(
                    "SELECT path, mtime_sec, file_size, track_json FROM qt_cache WHERE substr(path, 1, ?1) = ?2",
                ) {
                    if let Ok(rows) = stmt.query_map(params![old_len, &old_prefix], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                    }) {
                        qt_rows.extend(rows.flatten());
                    }
                }
                for (src, mtime, fsize, json) in qt_rows {
                    if let Some(rel) = src.strip_prefix(&old_prefix) {
                        let dst = format!("{new_prefix}{rel}");
                        let updated_json = Self::rewrite_qt_json_path(&json, &dst);
                        let _ = tx.execute("DELETE FROM qt_cache WHERE path = ?1", params![src]);
                        let _ = tx.execute(
                            "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                             ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
                            params![dst, mtime, fsize, updated_json],
                        );
                    }
                }
                let _ = tx.commit();
            }
        }
        n
    }

    /// List all registered library roots with track & missing counts.
    pub fn list_library_roots(&self) -> Vec<LibraryRootInfo> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT r.root_id, r.volume_uuid, r.label, r.last_mount_path, r.kind,
                    COUNT(af.file_id) AS total_cnt,
                    SUM(CASE WHEN af.availability_status = 'missing' THEN 1 ELSE 0 END) AS missing_cnt
             FROM library_roots r
             LEFT JOIN audio_files af ON af.root_id = r.root_id
             GROUP BY r.root_id
             ORDER BY total_cnt DESC, r.label ASC",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| {
            let mount: String = r.get(3)?;
            Ok(LibraryRootInfo {
                root_id: r.get(0)?,
                volume_uuid: r.get(1)?,
                label: r.get(2)?,
                mounted: !mount.is_empty() && Path::new(&mount).exists(),
                last_mount_path: mount,
                kind: r.get(4)?,
                track_count: r.get::<_, i64>(5).unwrap_or(0) as usize,
                missing_count: r.get::<_, i64>(6).unwrap_or(0) as usize,
            })
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }

    /// Manually relink a `library_roots` entry (e.g. cloned external HD with new UUID) to `new_mount_path`.
    pub fn relink_root(&mut self, root_id: &str, new_mount_path: &Path) -> usize {
        let old_mount = self.root_mounts.get(root_id).cloned().unwrap_or_default();
        let new_mount_str = new_mount_path.to_string_lossy().to_string();
        let now = now_ts();
        let _ = self.conn.execute(
            "UPDATE library_roots SET last_mount_path = ?2, updated_at = ?3 WHERE root_id = ?1",
            params![root_id, &new_mount_str, now],
        );
        self.on_root_mount_changed(root_id, &old_mount, &new_mount_str)
    }

    /// List sample missing file paths for Smart Relocate UI.
    pub fn list_missing_files(&self, limit: usize) -> Vec<String> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT root_id, rel_path, filename FROM audio_files WHERE availability_status = 'missing' ORDER BY filename ASC LIMIT ?1",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![limit as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        }) else {
            return Vec::new();
        };
        rows.flatten()
            .map(|(rid, rel, fname)| self.resolve_file_path_str(&rid, &rel, &fname))
            .collect()
    }

    /// Smart Relocate: given one missing file's `old_path` and its located `new_path`,
    /// detect the common moved folder prefix and relink all sibling missing tracks in one transaction.
    pub fn relocate_missing_prefix(&mut self, old_path: &Path, new_path: &Path) -> usize {
        let old_comps: Vec<String> = old_path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect();
        let new_comps: Vec<String> = new_path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect();

        // Find longest common suffix (filename + parent subfolders that kept the same relative structure)
        let mut common_suffix = 0usize;
        while common_suffix < old_comps.len()
            && common_suffix < new_comps.len()
            && old_comps[old_comps.len() - 1 - common_suffix] == new_comps[new_comps.len() - 1 - common_suffix]
        {
            common_suffix += 1;
        }

        let (old_prefix, new_prefix) = if common_suffix >= 1 {
            let mut op = PathBuf::new();
            for c in &old_comps[..old_comps.len() - common_suffix] {
                op.push(c);
            }
            let mut np = PathBuf::new();
            for c in &new_comps[..new_comps.len() - common_suffix] {
                np.push(c);
            }
            (op, np)
        } else {
            let Some(op) = old_path.parent() else { return 0 };
            let Some(np) = new_path.parent() else { return 0 };
            (op.to_path_buf(), np.to_path_buf())
        };

        let old_p_str = old_prefix.to_string_lossy().to_string();
        let new_p_str = new_prefix.to_string_lossy().to_string();
        if old_p_str.is_empty() || new_p_str.is_empty() || old_p_str == new_p_str {
            return 0;
        }

        self.sync_paths_moved(&[(old_p_str, new_p_str)])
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
    let mutex = STORE.get().ok_or_else(|| anyhow!("Similarity store unavailable"))?;
    let mut guard = mutex.lock().map_err(|_| anyhow!("Similarity store lock poisoned"))?;
    f(&mut guard)
}

#[derive(Debug, Clone, Serialize)]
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
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTracksResponse {
    pub tracks: Vec<LibraryTrackItem>,
    pub total_count: usize,
    pub analyzed_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStatBucket {
    pub label: String,
    pub count: usize,
    pub percent: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDashboardStats {
    pub total_tracks: usize,
    pub available_count: usize,
    pub missing_count: usize,
    pub analyzed_count: usize,
    pub total_size_bytes: u64,
    pub total_duration_sec: f64,
    pub missing_genre_count: usize,
    pub missing_bpm_count: usize,
    pub missing_key_count: usize,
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

fn is_audio_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp3" | "flac" | "wav" | "aiff" | "aif" | "m4a" | "ogg" | "opus" | "aac" | "alac"
    )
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
    let (file_size, mtime_sec) = super::identity::get_file_stat(p);
    out.file_size = file_size;
    out.mtime_sec = mtime_sec;
    out.fast_hash = super::identity::compute_partial_fast_hash(p, file_size).unwrap_or_default();
    out
}

pub fn is_library_audio_ext(ext: &str) -> bool {
    is_audio_ext(ext)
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
    fn refresh_playlist_copies(&self, tid: &str) {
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
                    if matches!(resolved, Some(ref p) if p.exists()) {
                        available_count += 1;
                    } else {
                        missing_count += 1;
                    }
                    if analyzed {
                        analyzed_count += 1;
                    }
                    total_size_bytes = total_size_bytes.saturating_add(fsize);
                    let dur = if af_dur > 0.0 { af_dur } else { t_dur.max(0.0) };
                    total_duration_sec += dur;

                    let ext_lc = ext.trim().to_ascii_lowercase();
                    if !ext_lc.is_empty() {
                        *ext_counts.entry(ext_lc.to_uppercase()).or_insert(0) += 1;
                    }
                    match ext_lc.as_str() {
                        "flac" | "wav" | "aiff" | "aif" | "alac" => lossless_count += 1,
                        "mp3" => mp3_count += 1,
                        "m4a" | "aac" | "mp4" => aac_count += 1,
                        _ => other_format_count += 1,
                    }

                    let g_trimmed = genre.trim();
                    if g_trimmed.is_empty() {
                        missing_genre_count += 1;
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
                            missing_bpm_count += 1;
                            bpm_none += 1;
                        }
                    }

                    match key_str {
                        Some(ref k) if !k.trim().is_empty() => {
                            *key_counts.entry(k.trim().to_string()).or_insert(0) += 1;
                        }
                        _ => {
                            missing_key_count += 1;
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

                        let (file_size, mtime_sec) = super::identity::get_file_stat(p);
                        let duration_sec = waxlab_tag::read_audio_properties(p)
                            .duration_ms
                            .map(|ms| (ms as f32) / 1000.0)
                            .unwrap_or(0.0);
                        let fast_hash = super::identity::compute_partial_fast_hash(p, file_size).unwrap_or_default();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_resolve_save_record_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("waxlab_sim_test_{}", Uuid::new_v4()));
        let base_dir = tmp.join("similarity");
        let db_dir = tmp.join("database");
        fs::create_dir_all(&base_dir).unwrap();
        fs::create_dir_all(&db_dir).unwrap();
        let db_path = db_dir.join("library.db");
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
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
                mood TEXT NOT NULL DEFAULT '',
                comments TEXT NOT NULL DEFAULT '',
                rating INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS audio_files (
                file_id TEXT PRIMARY KEY,
                track_id TEXT NOT NULL,
                root_id TEXT NOT NULL,
                rel_path TEXT NOT NULL,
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
                UNIQUE(root_id, rel_path),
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
            CREATE TABLE IF NOT EXISTS library_roots (
                root_id TEXT PRIMARY KEY,
                volume_uuid TEXT NOT NULL DEFAULT '',
                label TEXT NOT NULL DEFAULT '',
                last_mount_path TEXT NOT NULL DEFAULT '',
                kind TEXT NOT NULL DEFAULT 'folder',
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS playlist_nodes (
                node_id TEXT PRIMARY KEY,
                parent_id TEXT,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                color TEXT NOT NULL DEFAULT '',
                icon TEXT NOT NULL DEFAULT '',
                smart_rules_json TEXT NOT NULL DEFAULT '',
                smart_limit INTEGER,
                smart_sort TEXT NOT NULL DEFAULT '',
                external_sync_json TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                FOREIGN KEY(parent_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS playlist_items (
                item_id TEXT PRIMARY KEY,
                playlist_id TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,
                track_id TEXT NOT NULL DEFAULT '',
                root_id TEXT NOT NULL,
                rel_path TEXT NOT NULL,
                filename TEXT NOT NULL DEFAULT '',
                artist TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL DEFAULT '',
                bpm REAL,
                key_str TEXT,
                duration_sec REAL NOT NULL DEFAULT 0,
                added_at INTEGER NOT NULL,
                external_refs_json TEXT NOT NULL DEFAULT '',
                FOREIGN KEY(playlist_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS playlist_sync_targets (
                sync_id TEXT PRIMARY KEY,
                node_id TEXT NOT NULL,
                provider TEXT NOT NULL,
                external_id TEXT NOT NULL DEFAULT '',
                external_path TEXT NOT NULL DEFAULT '',
                sync_mode TEXT NOT NULL DEFAULT 'export',
                last_synced_at INTEGER NOT NULL DEFAULT 0,
                last_status TEXT NOT NULL DEFAULT '',
                FOREIGN KEY(node_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS smart_playlist_order (
                playlist_id TEXT NOT NULL,
                track_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (playlist_id, track_id),
                FOREIGN KEY(playlist_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS stream_downloads (
                stream_key TEXT PRIMARY KEY,
                platform TEXT NOT NULL,
                track_id TEXT NOT NULL,
                file_path TEXT NOT NULL DEFAULT '',
                downloaded_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_playlist_nodes_parent ON playlist_nodes(parent_id, sort_order);
            CREATE INDEX IF NOT EXISTS idx_playlist_items_pl ON playlist_items(playlist_id, position);
            CREATE INDEX IF NOT EXISTS idx_playlist_items_path ON playlist_items(root_id, rel_path);
            CREATE INDEX IF NOT EXISTS idx_playlist_sync_node ON playlist_sync_targets(node_id);
            CREATE INDEX IF NOT EXISTS idx_smart_order_pl ON smart_playlist_order(playlist_id, position);
            ",
        )
        .unwrap();

        let mut root_mounts = HashMap::new();
        root_mounts.insert("@test".to_string(), tmp.to_string_lossy().to_string());
        let detected_roots = vec![crate::similarity::roots::DetectedRoot {
            root_id: "@test".to_string(),
            volume_uuid: String::new(),
            label: "Test".to_string(),
            mount_path: tmp.to_string_lossy().to_string(),
            kind: "custom".to_string(),
        }];

        let mut db = SimilarityDb {
            base_dir: base_dir.clone(),
            db_path,
            conn,
            detected_roots,
            root_mounts,
        };
        let spec = crate::similarity::model_spec(true);
        let meta = TrackMetadata {
            artist: "Test".into(),
            title: "Track".into(),
            album: String::new(),
            genre: String::new(),
            year: None,
            bpm: Some(120.0),
            key: Some("8A".into()),
            duration_sec: 10.0,
        };
        let fake_audio = tmp.join("test.mp3");
        let (tid, has_emb) = db
            .resolve_identity(&fake_audio, 1234, 1000, "fh", "fullh", "dech", "", &meta, 0.5, spec)
            .unwrap();
        assert!(!has_emb);

        let emb = vec![0.1f32; spec.dim];
        let emb_path =
            crate::similarity::embedding::save_embedding_atomic(&db.base_dir, spec.name, spec.version, &tid, &emb)
                .unwrap();
        assert!(emb_path.exists());

        db.record_analysis(&tid, "dech", &emb_path, spec).unwrap();
        assert!(db.has_completed_embedding(&tid, spec));

        let stored: String = db
            .conn
            .query_row(
                "SELECT embedding_path FROM audio_analyses WHERE track_id = ?1",
                params![&tid],
                |r| r.get(0),
            )
            .unwrap();
        assert!(
            !Path::new(&stored).is_absolute(),
            "expected relative path, got {stored}"
        );
        assert!(db.resolve_embedding_path(&stored).exists());

        // Test auto-relink when a file is moved externally (e.g. Finder)
        let moved_dir = tmp.join("moved_folder");
        fs::create_dir_all(&moved_dir).unwrap();
        let moved_audio = moved_dir.join("test_moved.mp3");
        fs::write(&moved_audio, vec![42u8; 2048]).unwrap();
        let (msize, mmtime) = crate::similarity::identity::get_file_stat(&moved_audio);
        let mfh = crate::similarity::identity::compute_partial_fast_hash(&moved_audio, msize).unwrap();
        let (tid2, _) = db
            .resolve_identity(
                &tmp.join("old_missing.mp3"),
                msize,
                mmtime,
                &mfh,
                "fullh2",
                "dech2",
                "",
                &meta,
                0.5,
                spec,
            )
            .unwrap();
        let relinked = db.relink_moved_candidates(&[(moved_audio.clone(), msize, mmtime)]);
        assert_eq!(relinked, 1);
        assert_eq!(db.find_track_id_by_path(&moved_audio).as_deref(), Some(tid2.as_str()));

        let _ = fs::remove_dir_all(&tmp);
    }
}
