use anyhow::{anyhow, Error};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use waxlab_shared::Settings;

use crate::types::{
    ConflictPolicy, ItemStatus, JobStatus, TransferItemError, TransferJobOptions, TransferJobSummary, TransferOp,
};

pub fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone)]
pub struct TransferItemRow {
    pub id: i64,
    pub job_id: String,
    pub src_path: String,
    pub dst_path: String,
    pub is_dir: bool,
    pub size: u64,
    pub mtime_sec: i64,
    pub status: ItemStatus,
    pub error_message: Option<String>,
    pub db_synced: bool,
}

#[derive(Debug, Clone)]
pub struct NewTransferItem {
    pub src_path: String,
    pub dst_path: String,
    pub is_dir: bool,
    pub size: u64,
    pub mtime_sec: i64,
    pub status: ItemStatus,
}

/// What a job finished with errors keeps for a retry, as an SQL condition on what goes: the failed
/// items, the copied ones of a move (their sources are not deleted yet: dropping them left every
/// such file twice after a successful retry) and its folders (the empty source folders a move
/// removes at the end)
const RETRY_LEFTOVERS_NOT: &str = "status NOT IN ('failed', 'copied') AND is_dir = 0";

pub struct TransferDb {
    pub db_path: PathBuf,
    conn: Connection,
}

impl TransferDb {
    pub fn default_base_dir() -> Result<PathBuf, Error> {
        Ok(Settings::get_folder()?)
    }

    pub fn open_default() -> Result<Self, Error> {
        let base = Self::default_base_dir()?;
        Self::open_at(&base)
    }

    pub fn open_at(app_data_dir: &Path) -> Result<Self, Error> {
        let db_dir = app_data_dir.join("database");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &db_dir)?;
        let db_path = db_dir.join("transfers.db");
        let conn = Connection::open(&db_path)?;

        let auto_vac: i64 = conn.query_row("PRAGMA auto_vacuum;", [], |r| r.get(0)).unwrap_or(0);
        if auto_vac != 2 {
            let _ = conn.execute_batch("PRAGMA auto_vacuum = INCREMENTAL; VACUUM;");
        }

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA checkpoint_fullfsync = ON;
            PRAGMA auto_vacuum = INCREMENTAL;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 10000;
            PRAGMA temp_store = MEMORY;

            CREATE TABLE IF NOT EXISTS transfer_jobs (
                job_id TEXT PRIMARY KEY,
                op TEXT NOT NULL,
                status TEXT NOT NULL,
                sources_json TEXT NOT NULL,
                dest_dir TEXT NOT NULL DEFAULT '',
                dest_label TEXT NOT NULL DEFAULT '',
                pane_id TEXT,
                options_json TEXT NOT NULL DEFAULT '{}',
                total_files INTEGER NOT NULL DEFAULT 0,
                done_files INTEGER NOT NULL DEFAULT 0,
                skipped_files INTEGER NOT NULL DEFAULT 0,
                failed_files INTEGER NOT NULL DEFAULT 0,
                total_bytes INTEGER NOT NULL DEFAULT 0,
                done_bytes INTEGER NOT NULL DEFAULT 0,
                speed_bps INTEGER NOT NULL DEFAULT 0,
                eta_sec INTEGER,
                current_file TEXT,
                current_file_bytes INTEGER NOT NULL DEFAULT 0,
                current_file_total_bytes INTEGER NOT NULL DEFAULT 0,
                error_message TEXT,
                warnings_json TEXT NOT NULL DEFAULT '[]',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                started_at INTEGER,
                finished_at INTEGER,
                ui_synced INTEGER NOT NULL DEFAULT 0,
                missing_volume TEXT
            );

            CREATE TABLE IF NOT EXISTS transfer_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                job_id TEXT NOT NULL REFERENCES transfer_jobs(job_id) ON DELETE CASCADE,
                src_path TEXT NOT NULL,
                dst_path TEXT NOT NULL DEFAULT '',
                is_dir INTEGER NOT NULL DEFAULT 0,
                size INTEGER NOT NULL DEFAULT 0,
                mtime_sec INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL DEFAULT 'pending',
                error_message TEXT,
                db_synced INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_transfer_items_job_status
                ON transfer_items(job_id, status);
            CREATE INDEX IF NOT EXISTS idx_transfer_items_job_synced
                ON transfer_items(job_id, db_synced);
            ",
        )?;

        Ok(Self { db_path, conn })
    }

    pub fn insert_job(&mut self, summary: &TransferJobSummary) -> Result<(), Error> {
        let sources_json = serde_json::to_string(&summary.sources)?;
        let options_json = serde_json::to_string(&summary.options)?;
        let warnings_json = serde_json::to_string(&summary.warnings)?;
        self.conn.execute(
            "INSERT INTO transfer_jobs (
                job_id, op, status, sources_json, dest_dir, dest_label, pane_id, options_json,
                total_files, done_files, skipped_files, failed_files, total_bytes, done_bytes,
                speed_bps, eta_sec, current_file, current_file_bytes, current_file_total_bytes,
                error_message, warnings_json, created_at, updated_at, started_at, finished_at,
                ui_synced, missing_volume
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27)",
            params![
                summary.job_id,
                summary.op.as_str(),
                summary.status.as_str(),
                sources_json,
                summary.dest_dir,
                summary.dest_label,
                summary.pane_id,
                options_json,
                summary.total_files as i64,
                summary.done_files as i64,
                summary.skipped_files as i64,
                summary.failed_files as i64,
                summary.total_bytes as i64,
                summary.done_bytes as i64,
                summary.speed_bps as i64,
                summary.eta_sec.map(|v| v as i64),
                summary.current_file,
                summary.current_file_bytes as i64,
                summary.current_file_total_bytes as i64,
                summary.error_message,
                warnings_json,
                summary.created_at,
                summary.updated_at,
                summary.started_at,
                summary.finished_at,
                if summary.ui_synced { 1 } else { 0 },
                summary.missing_volume,
            ],
        )?;
        Ok(())
    }

    pub fn replace_items_bulk(&mut self, job_id: &str, items: &[NewTransferItem]) -> Result<(), Error> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM transfer_items WHERE job_id = ?1", params![job_id])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO transfer_items (job_id, src_path, dst_path, is_dir, size, mtime_sec, status, db_synced)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)",
            )?;
            for item in items {
                stmt.execute(params![
                    job_id,
                    item.src_path,
                    item.dst_path,
                    if item.is_dir { 1 } else { 0 },
                    item.size as i64,
                    item.mtime_sec,
                    item.status.as_str(),
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn update_job_summary(&mut self, summary: &TransferJobSummary) -> Result<(), Error> {
        let warnings_json = serde_json::to_string(&summary.warnings)?;
        let options_json = serde_json::to_string(&summary.options)?;
        self.conn.execute(
            "UPDATE transfer_jobs SET
                status = ?2,
                dest_label = ?3,
                options_json = ?4,
                total_files = ?5,
                done_files = ?6,
                skipped_files = ?7,
                failed_files = ?8,
                total_bytes = ?9,
                done_bytes = ?10,
                speed_bps = ?11,
                eta_sec = ?12,
                current_file = ?13,
                current_file_bytes = ?14,
                current_file_total_bytes = ?15,
                error_message = ?16,
                warnings_json = ?17,
                updated_at = ?18,
                started_at = ?19,
                finished_at = ?20,
                ui_synced = ?21,
                missing_volume = ?22
             WHERE job_id = ?1",
            params![
                summary.job_id,
                summary.status.as_str(),
                summary.dest_label,
                options_json,
                summary.total_files as i64,
                summary.done_files as i64,
                summary.skipped_files as i64,
                summary.failed_files as i64,
                summary.total_bytes as i64,
                summary.done_bytes as i64,
                summary.speed_bps as i64,
                summary.eta_sec.map(|v| v as i64),
                summary.current_file,
                summary.current_file_bytes as i64,
                summary.current_file_total_bytes as i64,
                summary.error_message,
                warnings_json,
                summary.updated_at,
                summary.started_at,
                summary.finished_at,
                if summary.ui_synced { 1 } else { 0 },
                summary.missing_volume,
            ],
        )?;
        Ok(())
    }

    pub fn update_job_status(
        &mut self,
        job_id: &str,
        status: JobStatus,
        error_message: Option<&str>,
        missing_volume: Option<&str>,
    ) -> Result<(), Error> {
        let now = now_ts();
        let finished_at = if status.is_terminal() { Some(now) } else { None };
        self.conn.execute(
            "UPDATE transfer_jobs
             SET status = ?2,
                 error_message = COALESCE(?3, error_message),
                 missing_volume = ?4,
                 speed_bps = CASE WHEN ?5 THEN 0 ELSE speed_bps END,
                 eta_sec = CASE WHEN ?5 THEN NULL ELSE eta_sec END,
                 updated_at = ?6,
                 finished_at = COALESCE(?7, finished_at)
             WHERE job_id = ?1",
            params![
                job_id,
                status.as_str(),
                error_message,
                missing_volume,
                !status.is_active(),
                now,
                finished_at,
            ],
        )?;
        Ok(())
    }

    pub fn update_item_status(
        &mut self,
        item_id: i64,
        status: ItemStatus,
        error_message: Option<&str>,
    ) -> Result<(), Error> {
        self.conn.execute(
            "UPDATE transfer_items SET status = ?2, error_message = ?3 WHERE id = ?1",
            params![item_id, status.as_str(), error_message],
        )?;
        Ok(())
    }

    pub fn update_items_status_bulk(&mut self, updates: &[(i64, ItemStatus)]) -> Result<(), Error> {
        if updates.is_empty() {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        {
            let mut stmt =
                tx.prepare_cached("UPDATE transfer_items SET status = ?2, error_message = NULL WHERE id = ?1")?;
            for (item_id, status) in updates {
                stmt.execute(params![item_id, status.as_str()])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn update_item_dst_path(&mut self, item_id: i64, dst_path: &str) -> Result<(), Error> {
        self.conn.execute(
            "UPDATE transfer_items SET dst_path = ?2 WHERE id = ?1",
            params![item_id, dst_path],
        )?;
        Ok(())
    }

    pub fn mark_items_db_synced(&mut self, item_ids: &[i64]) -> Result<(), Error> {
        if item_ids.is_empty() {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached("UPDATE transfer_items SET db_synced = 1 WHERE id = ?1")?;
            for id in item_ids {
                stmt.execute(params![id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_unsynced_completed_items(&self, job_id: &str) -> Result<Vec<TransferItemRow>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, job_id, src_path, dst_path, is_dir, size, mtime_sec, status, error_message, db_synced
             FROM transfer_items
             WHERE job_id = ?1 AND db_synced = 0 AND is_dir = 0 AND status IN ('done', 'copied')
             ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map(params![job_id], Self::map_item_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn has_any_items(&self, job_id: &str) -> Result<bool, Error> {
        let exists = self
            .conn
            .query_row(
                "SELECT 1 FROM transfer_items WHERE job_id = ?1 LIMIT 1",
                params![job_id],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);
        Ok(exists)
    }

    pub fn list_pending_items_for_job(&self, job_id: &str) -> Result<Vec<TransferItemRow>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, job_id, src_path, dst_path, is_dir, size, mtime_sec, status, error_message, db_synced
             FROM transfer_items
             WHERE job_id = ?1 AND status IN ('pending', 'copying')
             ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map(params![job_id], Self::map_item_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn list_copied_and_dir_items_for_job(&self, job_id: &str) -> Result<Vec<TransferItemRow>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, job_id, src_path, dst_path, is_dir, size, mtime_sec, status, error_message, db_synced
             FROM transfer_items
             WHERE job_id = ?1 AND (is_dir = 1 OR status = 'copied')
             ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map(params![job_id], Self::map_item_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn list_items_for_job(&self, job_id: &str) -> Result<Vec<TransferItemRow>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, job_id, src_path, dst_path, is_dir, size, mtime_sec, status, error_message, db_synced
             FROM transfer_items
             WHERE job_id = ?1
             ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map(params![job_id], Self::map_item_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn list_failed_items(&self, job_id: &str, limit: usize) -> Result<Vec<TransferItemError>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT src_path, COALESCE(error_message, 'Unknown error')
             FROM transfer_items
             WHERE job_id = ?1 AND status = 'failed'
             ORDER BY id ASC
             LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![job_id, limit as i64], |r| {
                Ok(TransferItemError {
                    path: r.get(0)?,
                    message: r.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// The failed items of a job go back to pending, and the job's failure count with them: a
    /// retry that succeeds then ends "completed" (and a move then deletes its sources)
    pub fn reset_failed_items_to_pending(&mut self, job_id: &str) -> Result<usize, Error> {
        let count = self.conn.execute(
            "UPDATE transfer_items SET status = 'pending', error_message = NULL
             WHERE job_id = ?1 AND status = 'failed'",
            params![job_id],
        )?;
        self.conn.execute(
            "UPDATE transfer_jobs SET failed_files = MAX(failed_files - ?2, 0) WHERE job_id = ?1",
            params![job_id, count as i64],
        )?;
        Ok(count)
    }

    pub fn get_job(&self, job_id: &str) -> Result<Option<TransferJobSummary>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT job_id, op, status, sources_json, dest_dir, dest_label, pane_id, options_json,
                    total_files, done_files, skipped_files, failed_files, total_bytes, done_bytes,
                    speed_bps, eta_sec, current_file, current_file_bytes, current_file_total_bytes,
                    error_message, warnings_json, created_at, updated_at, started_at, finished_at,
                    ui_synced, missing_volume
             FROM transfer_jobs WHERE job_id = ?1",
        )?;
        let mut summary = stmt.query_row(params![job_id], Self::map_job_row).optional()?;
        if let Some(ref mut s) = summary {
            s.recent_errors = self.list_failed_items(&s.job_id, 25)?;
        }
        Ok(summary)
    }

    pub fn list_jobs(&self) -> Result<Vec<TransferJobSummary>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT job_id, op, status, sources_json, dest_dir, dest_label, pane_id, options_json,
                    total_files, done_files, skipped_files, failed_files, total_bytes, done_bytes,
                    speed_bps, eta_sec, current_file, current_file_bytes, current_file_total_bytes,
                    error_message, warnings_json, created_at, updated_at, started_at, finished_at,
                    ui_synced, missing_volume
             FROM transfer_jobs
             ORDER BY created_at DESC",
        )?;
        let mut jobs = stmt.query_map([], Self::map_job_row)?.collect::<Result<Vec<_>, _>>()?;
        for j in &mut jobs {
            if j.failed_files > 0 {
                j.recent_errors = self.list_failed_items(&j.job_id, 25)?;
            }
        }
        Ok(jobs)
    }

    /// Detect jobs left in an active state after an unexpected shutdown/power loss and mark them Interrupted.
    pub fn mark_stale_running_as_interrupted(&mut self) -> Result<Vec<String>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT job_id FROM transfer_jobs
             WHERE status IN ('queued', 'scanning', 'running', 'deletingSource')",
        )?;
        let ids: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);

        if ids.is_empty() {
            return Ok(ids);
        }

        let now = now_ts();
        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE transfer_jobs
             SET status = 'interrupted',
                 speed_bps = 0,
                 eta_sec = NULL,
                 updated_at = ?1,
                 error_message = COALESCE(error_message, 'Interrupted by shutdown or power loss')
             WHERE status IN ('queued', 'scanning', 'running', 'deletingSource')",
            params![now],
        )?;
        tx.execute(
            "UPDATE transfer_items
             SET status = 'pending'
             WHERE status = 'copying'",
            [],
        )?;
        tx.commit()?;
        Ok(ids)
    }

    pub fn mark_ui_synced(&mut self, job_id: &str) -> Result<(), Error> {
        self.conn.execute(
            "UPDATE transfer_jobs SET ui_synced = 1 WHERE job_id = ?1",
            params![job_id],
        )?;
        Ok(())
    }

    pub fn delete_job(&mut self, job_id: &str) -> Result<(), Error> {
        self.conn
            .execute("DELETE FROM transfer_jobs WHERE job_id = ?1", params![job_id])?;
        self.reclaim_space();
        Ok(())
    }

    pub fn clear_finished_jobs(&mut self) -> Result<Vec<String>, Error> {
        let mut stmt = self.conn.prepare(
            "SELECT job_id FROM transfer_jobs WHERE status IN ('completed', 'completedWithErrors', 'failed', 'cancelled')",
        )?;
        let ids: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);
        self.conn.execute(
            "DELETE FROM transfer_jobs WHERE status IN ('completed', 'completedWithErrors', 'failed', 'cancelled')",
            [],
        )?;
        self.reclaim_space();
        Ok(ids)
    }

    /// Prune per-file rows in `transfer_items` once a job reaches a terminal state.
    /// Keeps only `failed` items when `keep_failed` is true (`CompletedWithErrors`).
    pub fn prune_items_for_terminal_job(&mut self, job_id: &str, keep_failed: bool) -> Result<usize, Error> {
        let deleted = if keep_failed {
            self.conn.execute(
                &format!("DELETE FROM transfer_items WHERE job_id = ?1 AND {RETRY_LEFTOVERS_NOT}"),
                params![job_id],
            )?
        } else {
            self.conn
                .execute("DELETE FROM transfer_items WHERE job_id = ?1", params![job_id])?
        };
        Ok(deleted)
    }

    /// Prune terminal jobs older than `max_age_days` or exceeding the most recent `max_finished_keep` entries.
    /// Never deletes active, paused, or interrupted jobs.
    pub fn prune_old_finished_jobs(
        &mut self,
        max_age_days: i64,
        max_finished_keep: usize,
    ) -> Result<Vec<String>, Error> {
        let cutoff = now_ts() - max_age_days.max(0) * 86_400;
        let mut stmt = self.conn.prepare(
            "SELECT job_id, COALESCE(finished_at, updated_at) AS ts
             FROM transfer_jobs
             WHERE status IN ('completed', 'completedWithErrors', 'failed', 'cancelled')
             ORDER BY ts DESC",
        )?;
        let rows: Vec<(String, i64)> = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);

        let mut to_delete = Vec::new();
        for (idx, (jid, ts)) in rows.into_iter().enumerate() {
            if idx >= max_finished_keep || ts < cutoff {
                to_delete.push(jid);
            }
        }
        if to_delete.is_empty() {
            return Ok(to_delete);
        }

        let tx = self.conn.transaction()?;
        {
            let mut del_stmt = tx.prepare_cached("DELETE FROM transfer_jobs WHERE job_id = ?1")?;
            for jid in &to_delete {
                del_stmt.execute(params![jid])?;
            }
        }
        tx.commit()?;
        Ok(to_delete)
    }

    pub fn prune_all_terminal_items(&mut self) -> Result<usize, Error> {
        let tx = self.conn.transaction()?;
        let a = tx.execute(
            "DELETE FROM transfer_items
             WHERE job_id IN (SELECT job_id FROM transfer_jobs WHERE status IN ('completed', 'failed', 'cancelled'))",
            [],
        )?;
        let b = tx.execute(
            &format!(
                "DELETE FROM transfer_items
                 WHERE {RETRY_LEFTOVERS_NOT}
                   AND job_id IN (SELECT job_id FROM transfer_jobs WHERE status = 'completedWithErrors')"
            ),
            [],
        )?;
        tx.commit()?;
        Ok(a + b)
    }

    pub fn reclaim_space(&mut self) {
        if let Ok(mut stmt) = self.conn.prepare("PRAGMA incremental_vacuum;") {
            if let Ok(mut rows) = stmt.query([]) {
                while let Ok(Some(_)) = rows.next() {}
            }
        }
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }

    fn map_item_row(r: &rusqlite::Row) -> rusqlite::Result<TransferItemRow> {
        let status_str: String = r.get(7)?;
        Ok(TransferItemRow {
            id: r.get(0)?,
            job_id: r.get(1)?,
            src_path: r.get(2)?,
            dst_path: r.get(3)?,
            is_dir: r.get::<_, i64>(4)? != 0,
            size: r.get::<_, i64>(5)?.max(0) as u64,
            mtime_sec: r.get(6)?,
            status: ItemStatus::from_str(&status_str),
            error_message: r.get(8)?,
            db_synced: r.get::<_, i64>(9)? != 0,
        })
    }

    fn map_job_row(r: &rusqlite::Row) -> rusqlite::Result<TransferJobSummary> {
        let op_str: String = r.get(1)?;
        let status_str: String = r.get(2)?;
        let sources_json: String = r.get(3)?;
        let options_json: String = r.get(7)?;
        let warnings_json: String = r.get(20)?;

        let op = TransferOp::from_str(&op_str).unwrap_or(TransferOp::Copy);
        let status = JobStatus::from_str(&status_str);
        let sources: Vec<String> = serde_json::from_str(&sources_json).unwrap_or_default();
        let options: TransferJobOptions = serde_json::from_str(&options_json).unwrap_or(TransferJobOptions {
            conflict_policy: ConflictPolicy::Rename,
            verify_checksum: false,
            sanitize_fat_names: true,
        });
        let warnings: Vec<String> = serde_json::from_str(&warnings_json).unwrap_or_default();

        Ok(TransferJobSummary {
            job_id: r.get(0)?,
            op,
            status,
            sources,
            dest_dir: r.get(4)?,
            dest_label: r.get(5)?,
            pane_id: r.get(6)?,
            options,
            total_files: r.get::<_, i64>(8)?.max(0) as u64,
            done_files: r.get::<_, i64>(9)?.max(0) as u64,
            skipped_files: r.get::<_, i64>(10)?.max(0) as u64,
            failed_files: r.get::<_, i64>(11)?.max(0) as u64,
            total_bytes: r.get::<_, i64>(12)?.max(0) as u64,
            done_bytes: r.get::<_, i64>(13)?.max(0) as u64,
            speed_bps: r.get::<_, i64>(14)?.max(0) as u64,
            eta_sec: r.get::<_, Option<i64>>(15)?.map(|v| v.max(0) as u64),
            current_file: r.get(16)?,
            current_file_bytes: r.get::<_, i64>(17)?.max(0) as u64,
            current_file_total_bytes: r.get::<_, i64>(18)?.max(0) as u64,
            error_message: r.get(19)?,
            warnings,
            recent_errors: Vec::new(),
            created_at: r.get(21)?,
            updated_at: r.get(22)?,
            started_at: r.get(23)?,
            finished_at: r.get(24)?,
            ui_synced: r.get::<_, i64>(25)? != 0,
            can_resume: status.can_resume(),
            missing_volume: r.get(26)?,
        })
    }
}

pub fn ensure_job_error(err: Error) -> String {
    err.to_string()
}

pub fn check_not_self_nested(src: &Path, dst_dir: &Path) -> Result<(), Error> {
    if src.is_dir() && dst_dir.starts_with(src) {
        return Err(anyhow!("Cannot transfer a folder into itself: {}", src.display()));
    }
    Ok(())
}
