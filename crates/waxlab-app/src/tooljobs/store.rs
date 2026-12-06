//! `tools.db`: the batch tool jobs and one row per file (spec `docs/specs/background-tools.md`).
//!
//! Built for jobs of millions of files: the counts per state live in the job row and grow as rows
//! are appended (never a `COUNT(*)`), pages are read by keyset on `(job_id, seq)`, the state filter
//! has its own index, and old jobs are pruned with their rows (`ON DELETE CASCADE`).

use super::{ItemQuery, ItemState, ToolJobItem, ToolJobStatus, ToolJobSummary, ToolKind};
use rusqlite::{params, Connection, OptionalExtension, ToSql};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("tool jobs database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Fs(#[from] waxlab_fs::FsError),
    #[error("tool job request: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the job is still running")]
    Running,
    #[error("the background tasks log is unavailable")]
    Unavailable,
}

pub type StoreResult<T> = Result<T, StoreError>;

/// A file result waiting to be written
#[derive(Debug, Clone)]
pub struct NewItem {
    pub seq: i64,
    pub state: ItemState,
    pub path: String,
    pub message: Option<String>,
    pub output: Option<String>,
}

/// How much of the log is kept (spec, "Retention")
#[derive(Debug, Clone, Copy)]
pub struct Retention {
    /// Finished jobs older than this are removed
    pub days: i64,
    /// The newest finished jobs that keep every row; older ones keep only failed / not found rows
    /// (interrupted and stopped jobs keep theirs, to be resumed)
    pub keep_full: usize,
    /// At most this many finished jobs are kept
    pub max_jobs: usize,
}

impl Default for Retention {
    fn default() -> Retention {
        Retention {
            days: waxlab_shared::LOG_RETENTION_DAYS as i64,
            keep_full: 5,
            max_jobs: 50,
        }
    }
}

pub struct ToolJobStore {
    conn: Connection,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS tool_jobs (
    job_id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    status TEXT NOT NULL,
    request TEXT NOT NULL,
    total INTEGER NOT NULL DEFAULT 0,
    done INTEGER NOT NULL DEFAULT 0,
    skipped INTEGER NOT NULL DEFAULT 0,
    failed INTEGER NOT NULL DEFAULT 0,
    missing INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    finished_at INTEGER
);
CREATE INDEX IF NOT EXISTS tool_jobs_created ON tool_jobs(created_at);
CREATE TABLE IF NOT EXISTS tool_items (
    job_id TEXT NOT NULL REFERENCES tool_jobs(job_id) ON DELETE CASCADE,
    seq INTEGER NOT NULL,
    state TEXT NOT NULL,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    message TEXT,
    output TEXT,
    PRIMARY KEY (job_id, seq)
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS tool_items_state ON tool_items(job_id, state, seq);
";

/// Columns added after the first version, for a job made of phases (library standardize): the
/// parent job, the phase number of a child, the parent's planned tools. Added to an existing
/// database when it opens.
const PHASE_COLUMNS: [(&str, &str); 3] = [
    ("parent_id", "TEXT REFERENCES tool_jobs(job_id) ON DELETE CASCADE"),
    ("phase", "INTEGER"),
    ("plan", "TEXT"),
];

const JOB_COLUMNS: &str =
    "job_id, kind, status, total, done, skipped, failed, missing, created_at, finished_at, parent_id, phase, plan";

/// Top-level jobs (a standalone tool run, or the parent of phases), newest first
const TOP_LEVEL: &str = "SELECT job_id FROM tool_jobs WHERE parent_id IS NULL ORDER BY created_at DESC, rowid DESC";

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// The lowercase file name, what the log's search looks in
fn search_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_else(|| path.to_lowercase())
}

/// `LIKE` pattern matching `text` anywhere, with `%`, `_` and `\` taken literally
fn like_pattern(text: &str) -> String {
    let mut out = String::from("%");
    for c in text.to_lowercase().chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('%');
    out
}

fn add_phase_columns(conn: &Connection) -> StoreResult<()> {
    let existing: Vec<String> = {
        let mut stmt = conn.prepare("SELECT name FROM pragma_table_info('tool_jobs')")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        rows.collect::<Result<_, _>>()?
    };
    for (name, def) in PHASE_COLUMNS {
        if !existing.iter().any(|c| c == name) {
            conn.execute_batch(&format!("ALTER TABLE tool_jobs ADD COLUMN {name} {def};"))?;
        }
    }
    conn.execute_batch("CREATE INDEX IF NOT EXISTS tool_jobs_parent ON tool_jobs(parent_id, phase);")?;
    Ok(())
}

impl ToolJobStore {
    /// `<app_data_dir>/database/tools.db`, next to `transfers.db`
    pub fn open_at(app_data_dir: &Path) -> StoreResult<ToolJobStore> {
        let dir = app_data_dir.join("database");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
        let conn = Connection::open(dir.join("tools.db"))?;
        // auto_vacuum only takes effect before the first table exists
        conn.execute_batch(
            "PRAGMA auto_vacuum = INCREMENTAL;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        conn.execute_batch(SCHEMA)?;
        add_phase_columns(&conn)?;
        Ok(ToolJobStore { conn })
    }

    pub fn create_job(&mut self, kind: ToolKind, request: &serde_json::Value) -> StoreResult<String> {
        self.create_phase_job(kind, request, None)
    }

    /// A job that is phase `phase` of `parent` (or top-level with `None`)
    pub fn create_phase_job(
        &mut self,
        kind: ToolKind,
        request: &serde_json::Value,
        parent: Option<(&str, u32)>,
    ) -> StoreResult<String> {
        let id = uuid::Uuid::new_v4().to_string();
        let t = now();
        self.conn.execute(
            "INSERT INTO tool_jobs (job_id, kind, status, request, created_at, updated_at, parent_id, phase)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7)",
            params![
                id,
                kind.as_str(),
                ToolJobStatus::Running.as_str(),
                request.to_string(),
                t,
                parent.map(|p| p.0),
                parent.map(|p| p.1)
            ],
        )?;
        Ok(id)
    }

    /// The tools a parent job runs, in order (what its phases will be)
    pub fn set_plan(&mut self, job_id: &str, plan: &[ToolKind]) -> StoreResult<()> {
        let plan: Vec<&str> = plan.iter().map(|k| k.as_str()).collect();
        self.conn.execute(
            "UPDATE tool_jobs SET plan = ?2 WHERE job_id = ?1",
            params![job_id, plan.join(",")],
        )?;
        Ok(())
    }

    /// Set a job's counts (a parent's: files through every phase, and those that left)
    pub fn set_counts(&mut self, job_id: &str, [done, skipped, failed, missing]: [u64; 4]) -> StoreResult<()> {
        self.conn.execute(
            "UPDATE tool_jobs SET done = ?2, skipped = ?3, failed = ?4, missing = ?5, updated_at = ?6
             WHERE job_id = ?1",
            params![
                job_id,
                done as i64,
                skipped as i64,
                failed as i64,
                missing as i64,
                now()
            ],
        )?;
        Ok(())
    }

    /// The phases of a parent job, in order
    pub fn children(&self, parent: &str) -> StoreResult<Vec<ToolJobSummary>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {JOB_COLUMNS} FROM tool_jobs WHERE parent_id = ?1 ORDER BY phase, rowid"
        ))?;
        let rows = stmt.query_map(params![parent], Self::map_job)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Call `f` with each row's state, path and output, in order (streamed)
    pub fn for_each_row(&self, job_id: &str, mut f: impl FnMut(ItemState, &str, Option<&str>)) -> StoreResult<()> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT state, path, output FROM tool_items WHERE job_id = ?1 ORDER BY seq")?;
        let mut rows = stmt.query(params![job_id])?;
        while let Some(r) = rows.next()? {
            let state = ItemState::parse(r.get_ref(0)?.as_str().unwrap_or_default()).unwrap_or(ItemState::Failed);
            f(
                state,
                r.get_ref(1)?.as_str().unwrap_or_default(),
                r.get_ref(2)?.as_str_or_null().ok().flatten(),
            );
        }
        Ok(())
    }

    pub fn set_total(&mut self, job_id: &str, total: u64) -> StoreResult<()> {
        self.conn.execute(
            "UPDATE tool_jobs SET total = ?2, updated_at = ?3 WHERE job_id = ?1",
            params![job_id, total as i64, now()],
        )?;
        Ok(())
    }

    /// Write `items` and add them to the job's counts, in one transaction
    pub fn append_items(&mut self, job_id: &str, items: &[NewItem]) -> StoreResult<()> {
        if items.is_empty() {
            return Ok(());
        }
        let mut counts = [0i64; 4];
        let tx = self.conn.transaction()?;
        {
            let mut insert = tx.prepare_cached(
                "INSERT OR REPLACE INTO tool_items (job_id, seq, state, path, name, message, output)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for it in items {
                counts[it.state.index()] += 1;
                insert.execute(params![
                    job_id,
                    it.seq,
                    it.state.as_str(),
                    it.path,
                    search_name(&it.path),
                    it.message,
                    it.output
                ])?;
            }
        }
        tx.execute(
            "UPDATE tool_jobs SET done = done + ?2, skipped = skipped + ?3, failed = failed + ?4,
             missing = missing + ?5, updated_at = ?6 WHERE job_id = ?1",
            params![job_id, counts[0], counts[1], counts[2], counts[3], now()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The job ended: stopped, or completed (with errors when a file failed or was not found)
    pub fn finish_job(&mut self, job_id: &str, stopped: bool) -> StoreResult<()> {
        let t = now();
        self.conn.execute(
            "UPDATE tool_jobs SET status = CASE
                 WHEN ?2 THEN ?3 WHEN failed + missing > 0 THEN ?4 ELSE ?5 END,
             finished_at = ?6, updated_at = ?6 WHERE job_id = ?1",
            params![
                job_id,
                stopped,
                ToolJobStatus::Stopped.as_str(),
                ToolJobStatus::CompletedWithErrors.as_str(),
                ToolJobStatus::Completed.as_str(),
                t
            ],
        )?;
        Ok(())
    }

    /// Mark one job interrupted (its run ended without finishing)
    pub fn interrupt_job(&mut self, job_id: &str) -> StoreResult<()> {
        let t = now();
        self.conn.execute(
            "UPDATE tool_jobs SET status = ?2, finished_at = ?3, updated_at = ?3
             WHERE job_id = ?1 AND status = ?4",
            params![
                job_id,
                ToolJobStatus::Interrupted.as_str(),
                t,
                ToolJobStatus::Running.as_str()
            ],
        )?;
        Ok(())
    }

    /// Put an interrupted or stopped job back to running, to resume it. Returns the next row
    /// number and how many files it is already through; `None` when it can't be resumed (gone,
    /// running, completed)
    pub fn reopen_job(&mut self, job_id: &str) -> StoreResult<Option<(i64, u64)>> {
        let changed = self.conn.execute(
            "UPDATE tool_jobs SET status = ?2, finished_at = NULL, updated_at = ?3
             WHERE job_id = ?1 AND status IN (?4, ?5)",
            params![
                job_id,
                ToolJobStatus::Running.as_str(),
                now(),
                ToolJobStatus::Interrupted.as_str(),
                ToolJobStatus::Stopped.as_str()
            ],
        )?;
        if changed == 0 {
            return Ok(None);
        }
        let next: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(seq), -1) + 1 FROM tool_items WHERE job_id = ?1",
            params![job_id],
            |r| r.get(0),
        )?;
        let processed: i64 = self.conn.query_row(
            "SELECT done + skipped + failed + missing FROM tool_jobs WHERE job_id = ?1",
            params![job_id],
            |r| r.get(0),
        )?;
        Ok(Some((next, processed.max(0) as u64)))
    }

    /// Call `f` with the path of every row of the job, in order (streamed: a job may have millions)
    pub fn for_each_path(&self, job_id: &str, mut f: impl FnMut(&str)) -> StoreResult<()> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT path FROM tool_items WHERE job_id = ?1 ORDER BY seq")?;
        let mut rows = stmt.query(params![job_id])?;
        while let Some(r) = rows.next()? {
            f(r.get_ref(0)?.as_str().unwrap_or_default());
        }
        Ok(())
    }

    /// Jobs left running by a process that died (crash, power loss) become interrupted
    pub fn mark_stale_running_as_interrupted(&mut self) -> StoreResult<usize> {
        let t = now();
        Ok(self.conn.execute(
            "UPDATE tool_jobs SET status = ?1, finished_at = ?2, updated_at = ?2 WHERE status = ?3",
            params![ToolJobStatus::Interrupted.as_str(), t, ToolJobStatus::Running.as_str()],
        )?)
    }

    fn map_job(r: &rusqlite::Row) -> rusqlite::Result<ToolJobSummary> {
        let kind: String = r.get(1)?;
        let status: String = r.get(2)?;
        let n = |i: usize| r.get::<_, i64>(i).map(|v| v.max(0) as u64);
        Ok(ToolJobSummary {
            job_id: r.get(0)?,
            kind: ToolKind::parse(&kind).unwrap_or(ToolKind::Converter),
            status: ToolJobStatus::parse(&status).unwrap_or(ToolJobStatus::Interrupted),
            total: n(3)?,
            done: n(4)?,
            skipped: n(5)?,
            failed: n(6)?,
            missing: n(7)?,
            created_at: r.get(8)?,
            finished_at: r.get(9)?,
            parent_id: r.get(10)?,
            phase: r.get(11)?,
            plan: r
                .get::<_, Option<String>>(12)?
                .map(|p| p.split(',').filter_map(ToolKind::parse).collect())
                .unwrap_or_default(),
        })
    }

    pub fn job(&self, job_id: &str) -> StoreResult<Option<ToolJobSummary>> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {JOB_COLUMNS} FROM tool_jobs WHERE job_id = ?1"),
                params![job_id],
                Self::map_job,
            )
            .optional()?)
    }

    /// The typed request the job was started with (to resume it)
    pub fn request(&self, job_id: &str) -> StoreResult<Option<serde_json::Value>> {
        let raw: Option<String> = self
            .conn
            .query_row(
                "SELECT request FROM tool_jobs WHERE job_id = ?1",
                params![job_id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(raw.map(|s| serde_json::from_str(&s)).transpose()?)
    }

    /// The newest `limit` top-level jobs, newest first, then the phases of those that have them
    pub fn list_jobs(&self, limit: usize) -> StoreResult<Vec<ToolJobSummary>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {JOB_COLUMNS} FROM tool_jobs WHERE parent_id IS NULL
             ORDER BY created_at DESC, rowid DESC LIMIT ?1"
        ))?;
        let mut jobs: Vec<ToolJobSummary> = stmt
            .query_map(params![limit as i64], Self::map_job)?
            .collect::<Result<_, _>>()?;
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {JOB_COLUMNS} FROM tool_jobs WHERE parent_id IN ({TOP_LEVEL} LIMIT ?1)
             ORDER BY parent_id, phase, rowid"
        ))?;
        let phases: Vec<ToolJobSummary> = stmt
            .query_map(params![limit as i64], Self::map_job)?
            .collect::<Result<_, _>>()?;
        jobs.extend(phases);
        Ok(jobs)
    }

    /// One page of a job's rows after `after_seq`, filtered by state and file name
    pub fn items_page(&self, job_id: &str, q: &ItemQuery) -> StoreResult<Vec<ToolJobItem>> {
        let mut sql =
            String::from("SELECT seq, state, path, message, output FROM tool_items WHERE job_id = ?1 AND seq > ?2");
        let after = q.after_seq.unwrap_or(-1);
        let limit = q.limit.clamp(1, 1000) as i64;
        let mut args: Vec<Box<dyn ToSql>> = vec![Box::new(job_id.to_string()), Box::new(after)];
        if let Some(state) = q.state {
            args.push(Box::new(state.as_str()));
            sql.push_str(&format!(" AND state = ?{}", args.len()));
        }
        if let Some(text) = q.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            args.push(Box::new(like_pattern(text)));
            sql.push_str(&format!(" AND name LIKE ?{} ESCAPE '\\'", args.len()));
        }
        args.push(Box::new(limit));
        sql.push_str(&format!(" ORDER BY seq LIMIT ?{}", args.len()));
        let mut stmt = self.conn.prepare_cached(&sql)?;
        let refs: Vec<&dyn ToSql> = args.iter().map(|a| a.as_ref()).collect();
        let rows = stmt.query_map(refs.as_slice(), |r| {
            let state: String = r.get(1)?;
            Ok(ToolJobItem {
                seq: r.get(0)?,
                state: ItemState::parse(&state).unwrap_or(ItemState::Failed),
                path: r.get(2)?,
                message: r.get(3)?,
                output: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Delete a finished job and all of its rows; a running one is refused
    pub fn delete_job(&mut self, job_id: &str) -> StoreResult<()> {
        if let Some(job) = self.job(job_id)? {
            if job.status == ToolJobStatus::Running {
                return Err(StoreError::Running);
            }
        }
        self.conn
            .execute("DELETE FROM tool_jobs WHERE job_id = ?1", params![job_id])?;
        self.reclaim_space();
        Ok(())
    }

    /// Delete every finished job with its rows; returns their ids
    pub fn clear_finished(&mut self) -> StoreResult<Vec<String>> {
        let ids = self.finished_ids()?;
        let tx = self.conn.transaction()?;
        for id in &ids {
            tx.execute("DELETE FROM tool_jobs WHERE job_id = ?1", params![id])?;
        }
        tx.commit()?;
        self.reclaim_space();
        Ok(ids)
    }

    /// Finished jobs, newest first
    fn finished_ids(&self) -> StoreResult<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT job_id FROM tool_jobs WHERE status != ?1 AND parent_id IS NULL ORDER BY created_at DESC, rowid DESC")?;
        let rows = stmt.query_map(params![ToolJobStatus::Running.as_str()], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Apply `keep`: trim older jobs to their failed / not found rows, remove the oldest. Returns
    /// the removed job ids.
    pub fn prune(&mut self, keep: Retention, now_sec: i64) -> StoreResult<Vec<String>> {
        let finished: Vec<(String, i64)> = {
            let mut stmt = self.conn.prepare_cached(
                "SELECT job_id, created_at FROM tool_jobs WHERE status != ?1 AND parent_id IS NULL
                 ORDER BY created_at DESC, rowid DESC",
            )?;
            let rows = stmt.query_map(params![ToolJobStatus::Running.as_str()], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })?;
            rows.collect::<Result<_, _>>()?
        };
        let cutoff = now_sec - keep.days * 86_400;
        let mut removed = vec![];
        let tx = self.conn.transaction()?;
        for (i, (id, created)) in finished.iter().enumerate() {
            if i >= keep.max_jobs || *created < cutoff {
                tx.execute("DELETE FROM tool_jobs WHERE job_id = ?1", params![id])?;
                removed.push(id.clone());
            } else if i >= keep.keep_full {
                // Interrupted and stopped jobs keep every row: Resume skips the files listed
                tx.execute(
                    "DELETE FROM tool_items
                     WHERE job_id IN (SELECT job_id FROM tool_jobs WHERE job_id = ?1 OR parent_id = ?1)
                     AND state NOT IN (?2, ?3)
                     AND (SELECT status FROM tool_jobs WHERE job_id = ?1) NOT IN (?4, ?5)",
                    params![
                        id,
                        ItemState::Failed.as_str(),
                        ItemState::Missing.as_str(),
                        ToolJobStatus::Interrupted.as_str(),
                        ToolJobStatus::Stopped.as_str()
                    ],
                )?;
            }
        }
        tx.commit()?;
        self.reclaim_space();
        Ok(removed)
    }

    /// Give the pages of deleted rows back to the disk
    fn reclaim_space(&mut self) {
        if let Ok(mut stmt) = self.conn.prepare("PRAGMA incremental_vacuum;") {
            if let Ok(mut rows) = stmt.query([]) {
                while let Ok(Some(_)) = rows.next() {}
            }
        }
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
}
