//! The destinations and their sync state in the library database (tables `export_*`).

use super::{ExportDestination, SyncSummary};
use crate::similarity::db::{with_db, SimilarityDb};
use anyhow::Error;
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use waxlab_export::plan::Synced;

/// How many past syncs a destination keeps
const HISTORY: usize = 20;

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// What a sync left of one item: its fingerprint (for pending changes) and what it owns in the
/// destination (a file's relative path, a Music playlist or folder id)
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ItemState {
    pub key: String,
    pub label: String,
    pub fingerprint: String,
    pub tracks: u64,
    pub external_id: String,
}

impl ItemState {
    pub fn synced(&self) -> Synced {
        Synced {
            key: self.key.clone(),
            label: self.label.clone(),
            fingerprint: self.fingerprint.clone(),
            tracks: self.tracks,
        }
    }
}

fn destinations_db(db: &SimilarityDb) -> Result<Vec<ExportDestination>, Error> {
    let mut stmt = db
        .conn
        .prepare("SELECT dest_id, config_json FROM export_destinations ORDER BY created_at, dest_id")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    Ok(rows
        .flatten()
        .filter_map(|(id, json)| {
            let mut d: ExportDestination = serde_json::from_str(&json).ok()?;
            d.id = id;
            Some(d)
        })
        .collect())
}

pub(crate) fn destinations() -> Result<Vec<ExportDestination>, Error> {
    with_db(|db| destinations_db(db))
}

pub(crate) fn destination(id: &str) -> Result<Option<ExportDestination>, Error> {
    Ok(destinations()?.into_iter().find(|d| d.id == id))
}

/// Insert or update (by id); a new destination gets an id
pub(crate) fn save(mut dest: ExportDestination) -> Result<ExportDestination, Error> {
    if dest.id.is_empty() {
        dest.id = uuid::Uuid::new_v4().to_string();
    }
    let json = serde_json::to_string(&dest)?;
    let t = now();
    with_db(|db| {
        db.conn.execute(
            "INSERT INTO export_destinations (dest_id, config_json, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)
             ON CONFLICT(dest_id) DO UPDATE SET config_json = excluded.config_json, updated_at = excluded.updated_at",
            params![dest.id, json, t],
        )?;
        Ok(())
    })?;
    Ok(dest)
}

/// Delete a destination with its state and history (nothing in the destination is touched)
pub(crate) fn delete(id: &str) -> Result<(), Error> {
    with_db(|db| {
        let tx = db.conn.transaction()?;
        for table in [
            "export_items",
            "export_history",
            "export_music_tracks",
            "export_music_playlists",
            "export_music_state",
            "export_retired_folders",
            "export_destinations",
        ] {
            tx.execute(&format!("DELETE FROM {table} WHERE dest_id = ?1"), params![id])?;
        }
        tx.commit()?;
        Ok(())
    })
}

pub(crate) fn items(id: &str) -> Result<Vec<ItemState>, Error> {
    with_db(|db| {
        let mut stmt = db.conn.prepare(
            "SELECT item_key, label, fingerprint, tracks, external_id FROM export_items WHERE dest_id = ?1 ORDER BY rowid",
        )?;
        let rows = stmt.query_map(params![id], |r| {
            Ok(ItemState {
                key: r.get(0)?,
                label: r.get(1)?,
                fingerprint: r.get(2)?,
                tracks: r.get::<_, i64>(3)?.max(0) as u64,
                external_id: r.get(4)?,
            })
        })?;
        Ok(rows.flatten().collect())
    })
}

/// Record what a sync did: `set` items written or found as they should be, `removed` keys gone
pub(crate) fn update_items(id: &str, set: &[ItemState], removed: &[String]) -> Result<(), Error> {
    let t = now();
    with_db(|db| {
        let tx = db.conn.transaction()?;
        for i in set {
            tx.execute(
                "INSERT INTO export_items (dest_id, item_key, label, fingerprint, tracks, external_id, synced_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(dest_id, item_key) DO UPDATE SET label = excluded.label, fingerprint = excluded.fingerprint,
                    tracks = excluded.tracks, external_id = excluded.external_id, synced_at = excluded.synced_at",
                params![id, i.key, i.label, i.fingerprint, i.tracks as i64, i.external_id, t],
            )?;
        }
        for k in removed {
            tx.execute(
                "DELETE FROM export_items WHERE dest_id = ?1 AND item_key = ?2",
                params![id, k],
            )?;
            tx.execute(
                "DELETE FROM export_music_playlists WHERE dest_id = ?1 AND item_key = ?2",
                params![id, k],
            )?;
        }
        tx.commit()?;
        Ok(())
    })
}

/// Forget what the destination's syncs left (its folder changed: the next sync starts afresh)
pub(crate) fn forget_items(id: &str) -> Result<(), Error> {
    with_db(|db| {
        db.conn
            .execute("DELETE FROM export_items WHERE dest_id = ?1", params![id])?;
        Ok(())
    })
}

/// A folder the destination moved away from (`true`), or one it uses again (`false`)
pub(crate) fn set_retired(id: &str, folder: &Path, retired: bool) -> Result<(), Error> {
    let folder = folder.to_string_lossy();
    with_db(|db| {
        let sql = if retired {
            "INSERT OR IGNORE INTO export_retired_folders (dest_id, folder) VALUES (?1, ?2)"
        } else {
            "DELETE FROM export_retired_folders WHERE dest_id = ?1 AND folder = ?2"
        };
        db.conn.execute(sql, params![id, folder])?;
        Ok(())
    })
}

pub(crate) fn retired(id: &str) -> Result<Vec<PathBuf>, Error> {
    with_db(|db| {
        let mut stmt = db
            .conn
            .prepare("SELECT folder FROM export_retired_folders WHERE dest_id = ?1 ORDER BY folder")?;
        let rows = stmt.query_map(params![id], |r| r.get::<_, String>(0))?;
        Ok(rows.flatten().map(PathBuf::from).collect())
    })
}

/// Keep a finished sync's summary (the newest [`HISTORY`] are kept)
pub(crate) fn add_history(id: &str, summary: &SyncSummary) -> Result<(), Error> {
    let json = serde_json::to_string(summary)?;
    with_db(|db| {
        db.conn.execute(
            "INSERT OR REPLACE INTO export_history (dest_id, job_id, finished_at, summary_json) VALUES (?1, ?2, ?3, ?4)",
            params![id, summary.job_id, summary.finished_at, json],
        )?;
        db.conn.execute(
            "DELETE FROM export_history WHERE dest_id = ?1 AND job_id NOT IN
                (SELECT job_id FROM export_history WHERE dest_id = ?1 ORDER BY finished_at DESC, rowid DESC LIMIT ?2)",
            params![id, HISTORY as i64],
        )?;
        Ok(())
    })
}

/// Past syncs, newest first
pub(crate) fn history(id: &str) -> Result<Vec<SyncSummary>, Error> {
    with_db(|db| {
        let mut stmt = db.conn.prepare(
            "SELECT summary_json FROM export_history WHERE dest_id = ?1 ORDER BY finished_at DESC, rowid DESC",
        )?;
        let rows = stmt.query_map(params![id], |r| r.get::<_, String>(0))?;
        Ok(rows.flatten().filter_map(|j| serde_json::from_str(&j).ok()).collect())
    })
}

pub(crate) fn last_sync(id: &str) -> Result<Option<SyncSummary>, Error> {
    with_db(|db| {
        let json: Option<String> = db
            .conn
            .query_row(
                "SELECT summary_json FROM export_history WHERE dest_id = ?1 ORDER BY finished_at DESC, rowid DESC LIMIT 1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()))
    })
}

/// The Music ids of the files this destination added: path → (id, file mtime when seen)
pub(crate) fn music_tracks(id: &str) -> Result<HashMap<String, (String, i64)>, Error> {
    with_db(|db| {
        let mut stmt = db
            .conn
            .prepare("SELECT path, music_id, mtime FROM export_music_tracks WHERE dest_id = ?1")?;
        let rows = stmt.query_map(params![id], |r| {
            Ok((r.get::<_, String>(0)?, (r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))
        })?;
        Ok(rows.flatten().collect())
    })
}

/// Set (`Some`) or forget (`None`) the Music id of files
pub(crate) fn set_music_tracks(id: &str, tracks: &[(String, Option<(String, i64)>)]) -> Result<(), Error> {
    with_db(|db| {
        let tx = db.conn.transaction()?;
        for (path, entry) in tracks {
            match entry {
                Some((music_id, mtime)) => tx.execute(
                    "INSERT OR REPLACE INTO export_music_tracks (dest_id, path, music_id, mtime) VALUES (?1, ?2, ?3, ?4)",
                    params![id, path, music_id, mtime],
                )?,
                None => tx.execute(
                    "DELETE FROM export_music_tracks WHERE dest_id = ?1 AND path = ?2",
                    params![id, path],
                )?,
            };
        }
        tx.commit()?;
        Ok(())
    })
}

/// What the syncs wrote to each Music playlist: item key → Music ids in order
pub(crate) fn music_playlists(id: &str) -> Result<HashMap<String, Vec<String>>, Error> {
    with_db(|db| {
        let mut stmt = db
            .conn
            .prepare("SELECT item_key, track_ids FROM export_music_playlists WHERE dest_id = ?1")?;
        let rows = stmt.query_map(params![id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        Ok(rows
            .flatten()
            .map(|(k, ids)| (k, ids.lines().map(str::to_string).collect()))
            .collect())
    })
}

/// Record what a sync wrote to a Music playlist
pub(crate) fn set_music_playlist(id: &str, key: &str, tracks: &[String]) -> Result<(), Error> {
    let joined = tracks.join("\n");
    with_db(|db| {
        db.conn.execute(
            "INSERT OR REPLACE INTO export_music_playlists (dest_id, item_key, track_ids) VALUES (?1, ?2, ?3)",
            params![id, key, joined],
        )?;
        Ok(())
    })
}

/// When the destination last checked every track it added in Music (0: never)
pub(crate) fn last_full_check(id: &str) -> Result<i64, Error> {
    with_db(|db| {
        Ok(db
            .conn
            .query_row(
                "SELECT last_full_check FROM export_music_state WHERE dest_id = ?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0))
    })
}

pub(crate) fn set_last_full_check(id: &str, at: i64) -> Result<(), Error> {
    with_db(|db| {
        db.conn.execute(
            "INSERT INTO export_music_state (dest_id, last_full_check) VALUES (?1, ?2)
             ON CONFLICT(dest_id) DO UPDATE SET last_full_check = excluded.last_full_check",
            params![id, at],
        )?;
        Ok(())
    })
}
