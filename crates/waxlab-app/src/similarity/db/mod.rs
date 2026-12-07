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

mod file_events;
mod library;
mod path_sync;
mod qt_cache;
mod scan;
mod schema;
mod tracks;
mod waves;

pub use library::*;
pub use scan::*;

static STORE: OnceLock<Mutex<SimilarityDb>> = OnceLock::new();

fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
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

/// A fresh database under `tmp` (created), with `tmp` as its only root
#[cfg(test)]
pub(crate) fn open_test_db(tmp: &Path) -> SimilarityDb {
    let base_dir = tmp.join("similarity");
    let db_dir = tmp.join("database");
    fs::create_dir_all(&base_dir).unwrap();
    fs::create_dir_all(&db_dir).unwrap();
    let db_path = db_dir.join("library.db");
    let conn = Connection::open(&db_path).unwrap();
    SimilarityDb::init_schema(&conn).unwrap();
    let mut root_mounts = HashMap::new();
    root_mounts.insert("@test".to_string(), tmp.to_string_lossy().to_string());
    let detected_roots = vec![crate::similarity::roots::DetectedRoot {
        root_id: "@test".to_string(),
        volume_uuid: String::new(),
        label: "Test".to_string(),
        mount_path: tmp.to_string_lossy().to_string(),
        kind: "custom".to_string(),
    }];
    SimilarityDb {
        base_dir,
        db_path,
        conn,
        detected_roots,
        root_mounts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_resolve_save_record_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("waxlab_sim_test_{}", Uuid::new_v4()));
        let mut db = open_test_db(&tmp);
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
