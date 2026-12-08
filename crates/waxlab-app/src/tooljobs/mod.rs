//! The log of batch tool jobs (ADR 002, spec `docs/specs/background-tools.md`): each run of a batch
//! tool is a job in `tools.db` with one row per file, so the Background tasks panel can show what
//! happened to every track, and an interrupted job can be resumed.
//!
//! A tool records its run through a [`JobLog`]: `begin` when the run starts, `set_total` once the
//! files are listed, `file` per result, `finish` at the end. Rows are buffered and written in
//! batches, so a run of millions of files costs a few transactions per second.
//!
//! **Resume** (an interrupted or stopped job): [`resume`] starts the job's tool again with the
//! request it was started with, after arming the job with [`ToolJobs::arm_resume`]. The run's
//! `begin` then continues that job instead of creating one, and the tool keeps only the files the
//! log does not list yet ([`JobLog::remaining`]). The file that was in progress has no row, so it
//! is done again from its original (every tool writes atomically: the original is intact).

mod feature;
pub(crate) mod parent;
pub(crate) mod record;
mod store;
#[cfg(test)]
mod tests;

pub use feature::{clear_finished, delete, items, list, resume, stop, ResumeRefusal, ToolJobsEvent, PAGE_ROWS};
pub use store::{NewItem, Retention, StoreError, ToolJobStore};

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The batch tools that run as jobs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ToolKind {
    Converter,
    Loudness,
    Renamer,
    Repair,
    Analyzer,
    Autotag,
    /// Library standardize: a parent job whose phases are tool jobs
    Standardize,
    /// Export & Sync of one destination: a parent job whose phases follow
    Export,
    /// Export phase: the tracks added to (or found in) an app's library
    ExportTracks,
    /// Export phase: the playlists written (files) or set (apps)
    ExportPlaylists,
    /// Export phase: the copy folders of a backup made like the reference
    ExportBackup,
}

/// Where a job is
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ToolJobStatus {
    Running,
    Completed,
    /// Completed, with files that failed or were not found
    CompletedWithErrors,
    Stopped,
    /// Its process ended before it finished (app closed, crash, power loss)
    Interrupted,
}

/// What happened to one file
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ItemState {
    Done,
    Skipped,
    Failed,
    /// The file was gone when its turn came
    Missing,
}

/// A job as the panel lists it
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ToolJobSummary {
    pub job_id: String,
    pub kind: ToolKind,
    pub status: ToolJobStatus,
    #[ts(type = "number")]
    pub total: u64,
    #[ts(type = "number")]
    pub done: u64,
    #[ts(type = "number")]
    pub skipped: u64,
    #[ts(type = "number")]
    pub failed: u64,
    #[ts(type = "number")]
    pub missing: u64,
    /// Unix seconds
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number | null")]
    pub finished_at: Option<i64>,
    /// The parent job, when this one is a phase of it
    pub parent_id: Option<String>,
    /// Its place among the parent's phases (1 = the first tool; 0 = the parent's listing)
    pub phase: Option<u32>,
    /// A parent's tools, in order (empty for other jobs)
    pub plan: Vec<ToolKind>,
}

/// One row of a job's log
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ToolJobItem {
    #[ts(type = "number")]
    pub seq: i64,
    pub state: ItemState,
    pub path: String,
    /// The error, or what changed (new name, detected values, gain…)
    pub message: Option<String>,
    /// The file written, when it is not `path`
    pub output: Option<String>,
}

/// A page of a job's log: rows after `after_seq`, optionally of one state and matching a name
#[derive(Debug, Clone, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct ItemQuery {
    pub state: Option<ItemState>,
    pub search: Option<String>,
    #[ts(type = "number | null")]
    pub after_seq: Option<i64>,
    #[serde(default)]
    #[ts(type = "number")]
    pub limit: usize,
}

macro_rules! str_enum {
    ($t:ty { $($v:ident = $s:literal),+ $(,)? }) => {
        impl $t {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$v => $s),+ }
            }
            pub fn parse(s: &str) -> Option<Self> {
                match s { $($s => Some(Self::$v),)+ _ => None }
            }
        }
    };
}

str_enum!(ToolKind { Converter = "converter", Loudness = "loudness", Renamer = "renamer", Repair = "repair", Analyzer = "analyzer", Autotag = "autotag", Standardize = "standardize", Export = "export", ExportTracks = "exportTracks", ExportPlaylists = "exportPlaylists", ExportBackup = "exportBackup" });
str_enum!(ToolJobStatus { Running = "running", Completed = "completed", CompletedWithErrors = "completedWithErrors", Stopped = "stopped", Interrupted = "interrupted" });
str_enum!(ItemState { Done = "done", Skipped = "skipped", Failed = "failed", Missing = "missing" });

impl ItemState {
    /// Column of the job's counts
    fn index(self) -> usize {
        self as usize
    }
}

/// The tool jobs database, opened on first use. Disabled (nothing recorded) in the CLI and in
/// tests that don't look at it; a database that cannot open is logged and the tools still run.
pub struct ToolJobs {
    dir: Option<PathBuf>,
    store: OnceLock<Option<Mutex<ToolJobStore>>>,
    /// Live updates for every window
    updates: tokio::sync::broadcast::Sender<ToolJobsEvent>,
    /// The job the next run of its tool continues (see the module docs)
    resume: Mutex<Option<Armed>>,
    /// The parent job and phase the next run of a tool belongs to (library standardize)
    phase: Mutex<Option<(ToolKind, String, u32)>>,
}

/// A job waiting for its tool's run to continue it: the run whose request is the job's
struct Armed {
    kind: ToolKind,
    job_id: String,
    request: serde_json::Value,
}

impl ToolJobs {
    /// In the app data folder, next to `transfers.db`
    pub fn default_location() -> ToolJobs {
        ToolJobs::new(waxlab_shared::Settings::get_folder().ok())
    }

    pub fn at(dir: impl Into<PathBuf>) -> ToolJobs {
        ToolJobs::new(Some(dir.into()))
    }

    pub fn disabled() -> ToolJobs {
        ToolJobs::new(None)
    }

    fn new(dir: Option<PathBuf>) -> ToolJobs {
        ToolJobs {
            dir,
            store: OnceLock::new(),
            updates: tokio::sync::broadcast::channel(256).0,
            resume: Mutex::new(None),
            phase: Mutex::new(None),
        }
    }

    /// The next run of `kind` is phase `phase` of `parent` (a new job is created as its child)
    pub fn arm_phase(&self, kind: ToolKind, parent: &str, phase: u32) {
        *self.phase.lock().unwrap_or_else(|e| e.into_inner()) = Some((kind, parent.to_string(), phase));
    }

    /// The armed phase for a run of `kind`; a run of another tool leaves it armed
    fn take_phase(&self, kind: ToolKind) -> Option<(String, u32)> {
        let mut armed = self.phase.lock().unwrap_or_else(|e| e.into_inner());
        if armed.as_ref().is_some_and(|a| a.0 == kind) {
            return armed.take().map(|(_, parent, phase)| (parent, phase));
        }
        None
    }

    /// The next run of `kind` with this `request` continues `job_id` instead of starting a job
    pub fn arm_resume(&self, kind: ToolKind, job_id: &str, request: serde_json::Value) {
        *self.resume.lock().unwrap_or_else(|e| e.into_inner()) = Some(Armed {
            kind,
            job_id: job_id.to_string(),
            request,
        });
    }

    /// The armed job for a run of `kind` with `request`; any other run of that tool disarms it
    fn take_resume(&self, kind: ToolKind, request: &serde_json::Value) -> Option<String> {
        let mut armed = self.resume.lock().unwrap_or_else(|e| e.into_inner());
        if armed.as_ref().is_some_and(|a| a.kind == kind) {
            return armed.take().filter(|a| a.request == *request).map(|a| a.job_id);
        }
        None
    }

    /// Live updates of the jobs (one receiver per window)
    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<ToolJobsEvent> {
        self.updates.subscribe()
    }

    /// Send an update to every window (none listening is fine)
    pub fn publish(&self, event: ToolJobsEvent) {
        let _ = self.updates.send(event);
    }

    /// Like [`ToolJobs::with`], keeping the error (to show it)
    pub fn try_with<T>(&self, f: impl FnOnce(&mut ToolJobStore) -> Result<T, StoreError>) -> Result<T, StoreError> {
        let mut out = Err(StoreError::Unavailable);
        self.with(|s| {
            out = f(s);
            Ok(())
        });
        out
    }

    /// Run `f` on the store; `None` when it is disabled or could not open
    pub fn with<T>(&self, f: impl FnOnce(&mut ToolJobStore) -> Result<T, StoreError>) -> Option<T> {
        let store = self.store.get_or_init(|| {
            let dir = self.dir.as_ref()?;
            match ToolJobStore::open_at(dir) {
                Ok(mut s) => {
                    // Jobs of a process that died are not running any more (spec: interrupted)
                    let _ = s.mark_stale_running_as_interrupted();
                    let _ = s.prune(Retention::default(), now_sec());
                    Some(Mutex::new(s))
                }
                Err(e) => {
                    log::error!("tool jobs database unavailable, runs are not logged: {e}");
                    None
                }
            }
        });
        let mut guard = store.as_ref()?.lock().unwrap_or_else(|e| e.into_inner());
        match f(&mut guard) {
            Ok(v) => Some(v),
            Err(e) => {
                log::warn!("tool jobs database: {e}");
                None
            }
        }
    }
}

fn now_sec() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Rows buffered before a write, and the longest a row waits
const FLUSH_ROWS: usize = 500;
const FLUSH_EVERY: Duration = Duration::from_millis(250);

struct LogBuf {
    next_seq: i64,
    pending: Vec<NewItem>,
    last_flush: Instant,
    finished: bool,
}

/// Identity of a logged path, to skip it on resume: 16 bytes per file instead of the path, so a
/// job of millions of files stays small in memory
fn path_key(path: &str) -> [u8; 16] {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(path.as_bytes());
    let mut key = [0u8; 16];
    key.copy_from_slice(&digest[..16]);
    key
}

/// One run's log (see the module docs). Dropped without [`JobLog::finish`] (the run panicked), the
/// job is marked interrupted.
pub struct JobLog {
    jobs: std::sync::Arc<ToolJobs>,
    job_id: Option<String>,
    buf: Mutex<LogBuf>,
    /// Resumed: the files the job is already through and the files it wrote (skipped by
    /// [`JobLog::remaining`])
    logged: HashSet<[u8; 16]>,
    /// Resumed: how many files the job was through, added to the run's total
    base: u64,
    /// It continues an earlier job
    resumed: bool,
}

impl JobLog {
    pub fn begin(jobs: &std::sync::Arc<ToolJobs>, kind: ToolKind, request: &impl Serialize) -> JobLog {
        let request = serde_json::to_value(request).unwrap_or(serde_json::Value::Null);
        let mut log = JobLog {
            jobs: jobs.clone(),
            job_id: None,
            buf: Mutex::new(LogBuf {
                next_seq: 0,
                pending: Vec::new(),
                last_flush: Instant::now(),
                finished: false,
            }),
            logged: HashSet::new(),
            base: 0,
            resumed: false,
        };
        let phase = jobs.take_phase(kind);
        if let Some(id) = jobs.take_resume(kind, &request) {
            let mut logged = HashSet::new();
            let reopened = jobs.with(|s| {
                let Some(at) = s.reopen_job(&id)? else { return Ok(None) };
                // Its outputs too: a folder listed again holds what the first run wrote
                s.for_each_row(&id, |_, p, output| {
                    logged.insert(path_key(p));
                    if let Some(o) = output {
                        logged.insert(path_key(o));
                    }
                })?;
                Ok(Some(at))
            });
            if let Some(Some((next_seq, processed))) = reopened {
                log.buf.get_mut().unwrap_or_else(|e| e.into_inner()).next_seq = next_seq;
                log.logged = logged;
                log.base = processed;
                log.resumed = true;
                log.job_id = Some(id);
                return log;
            }
        }
        log.job_id = jobs.with(|s| s.create_phase_job(kind, &request, phase.as_ref().map(|(p, n)| (p.as_str(), *n))));
        log
    }

    /// `files` without the ones a resumed job is already through (all of them for a new job)
    pub fn remaining(&self, files: Vec<PathBuf>) -> Vec<PathBuf> {
        if self.logged.is_empty() {
            return files;
        }
        files.into_iter().filter(|f| !self.is_logged(f)).collect()
    }

    /// The resumed job already has a row for this file
    pub fn is_logged(&self, path: &Path) -> bool {
        !self.logged.is_empty() && self.logged.contains(&path_key(&path.to_string_lossy()))
    }

    /// `None` when nothing is recorded
    pub fn job_id(&self) -> Option<&str> {
        self.job_id.as_deref()
    }

    /// The run's file count (after [`JobLog::remaining`]); a resumed job adds what it was through
    pub fn set_total(&self, total: usize) {
        if let Some(id) = &self.job_id {
            self.jobs.with(|s| s.set_total(id, self.base + total as u64));
            self.publish(None);
        }
    }

    /// Tell every window where the job is
    fn publish(&self, current: Option<String>) {
        let Some(id) = &self.job_id else { return };
        if let Some(job) = self.jobs.with(|s| s.job(id)).flatten() {
            self.jobs.publish(ToolJobsEvent::ToolJobUpdated { job, current });
        }
    }

    pub fn file(&self, path: &Path, state: ItemState, message: Option<String>, output: Option<&Path>) {
        if self.job_id.is_none() {
            return;
        }
        let mut buf = self.buf.lock().unwrap_or_else(|e| e.into_inner());
        let seq = buf.next_seq;
        buf.next_seq += 1;
        buf.pending.push(NewItem {
            seq,
            state,
            path: path.to_string_lossy().into_owned(),
            message,
            output: output.filter(|o| *o != path).map(|o| o.to_string_lossy().into_owned()),
        });
        if buf.pending.len() >= FLUSH_ROWS || buf.last_flush.elapsed() >= FLUSH_EVERY {
            self.flush(&mut buf);
        }
    }

    fn flush(&self, buf: &mut LogBuf) {
        buf.last_flush = Instant::now();
        let Some(id) = &self.job_id else { return };
        if buf.pending.is_empty() {
            return;
        }
        let items = std::mem::take(&mut buf.pending);
        self.jobs.with(|s| s.append_items(id, &items));
        self.publish(items.last().map(|i| i.path.clone()));
    }

    /// The run ended before it processed anything (stopped while listing, a bad template): a new
    /// job is removed, a resumed one goes back to interrupted (it can be resumed again)
    pub fn abandon(&self) {
        self.buf.lock().unwrap_or_else(|e| e.into_inner()).finished = true;
        let Some(id) = &self.job_id else { return };
        if self.resumed {
            self.jobs.with(|s| s.interrupt_job(id));
            self.publish(None);
        } else if self
            .jobs
            .try_with(|s| s.interrupt_job(id).and_then(|()| s.delete_job(id)))
            .is_ok()
        {
            self.jobs.publish(ToolJobsEvent::ToolJobRemoved { job_id: id.clone() });
        }
    }

    /// Write what is buffered and close the job: stopped, or completed (with errors if any file
    /// failed or was not found)
    pub fn finish(&self, stopped: bool) {
        let mut buf = self.buf.lock().unwrap_or_else(|e| e.into_inner());
        if buf.finished {
            return;
        }
        buf.finished = true;
        self.flush(&mut buf);
        if let Some(id) = &self.job_id {
            self.jobs.with(|s| s.finish_job(id, stopped));
            self.publish(None);
        }
    }
}

impl Drop for JobLog {
    fn drop(&mut self) {
        let mut buf = self.buf.lock().unwrap_or_else(|e| e.into_inner());
        if buf.finished {
            return;
        }
        buf.finished = true;
        self.flush(&mut buf);
        if let Some(id) = &self.job_id {
            self.jobs.with(|s| s.interrupt_job(id));
            self.publish(None);
        }
    }
}
