use anyhow::{anyhow, Error};
use log::warn;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, Notify};
use uuid::Uuid;
use walkdir::WalkDir;

use crate::db::{check_not_self_nested, now_ts, NewTransferItem, TransferDb, TransferItemRow};
use crate::fs_utils::{
    apply_mtime, cleanup_part_files_under, clear_readonly_if_windows, durability_barrier, files_look_identical,
    human_bytes, inspect_volume, is_fat32, is_job_part_file, light_sync, mtime_secs, part_path_for, same_device,
    sanitize_fat_rel_path, send_os_notification, try_clonefile, unique_dest_path_typed, volume_queue_key,
    SleepInhibitor,
};
use crate::types::{
    ConflictPolicy, CreateJobRequest, ItemStatus, JobStatus, SyncBatch, TransferJobSummary, TransferOp, WorkerEvent,
};

/// Disk changes of the engine go through waxlab-fs primitives (refactor 1.13). The queue, resume
/// and batched durability model stay here; the primitives give typed errors and one audit point.
mod wfs {
    use std::path::Path;
    use waxlab_fs::{FileSystem, FsResult};

    pub fn remove_file(p: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::real().remove_file(p.as_ref())
    }
    /// Only removes an empty folder
    pub fn remove_dir(p: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::real().remove_dir(p.as_ref())
    }
    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::real().rename(from.as_ref(), to.as_ref())
    }
    pub fn create_dir_all(p: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::create_dir_all(waxlab_fs::real(), p.as_ref())
    }
    pub fn trash(p: &Path) -> FsResult<()> {
        waxlab_fs::trash(waxlab_fs::real(), &[p.to_path_buf()])
    }
}

const CHUNK_SIZE: usize = 2 * 1024 * 1024; // 2 MiB
const SYNC_DATA_MIN_BYTES: u64 = 512 * 1024; // 512 KiB: every audio track gets sync_data(); tiny files batch-sync
const COPYING_MARK_MIN_BYTES: u64 = 4 * 1024 * 1024; // 4 MiB: skip extra DB write before small files
const SMALL_SYNC_INTERVAL_FILES: usize = 64;
const ITEM_COMMIT_BATCH_SIZE: usize = 50;
const ITEM_COMMIT_INTERVAL: Duration = Duration::from_millis(500);
const FAT32_MAX_FILE_BYTES: u64 = 4 * 1024 * 1024 * 1024 - 1; // 4 GiB - 1
const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(150);
const SYNC_BATCH_THRESHOLD: usize = 50;
const SYNC_BATCH_INTERVAL: Duration = Duration::from_secs(2);
const MAX_FINISHED_JOBS_KEEP: usize = 50;
const FAST_LANE_MAX_BYTES: u64 = 100 * 1024 * 1024; // 100 MiB

pub type SyncCallback = Arc<dyn Fn(&SyncBatch) + Send + Sync>;

#[derive(Default)]
struct JobControl {
    paused: AtomicBool,
    user_paused: AtomicBool,
    cancelled: AtomicBool,
    cleanup_partial: AtomicBool,
    fast_lane: AtomicBool,
}

impl JobControl {
    fn reset_for_resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        self.user_paused.store(false, Ordering::SeqCst);
        self.cancelled.store(false, Ordering::SeqCst);
        self.cleanup_partial.store(false, Ordering::SeqCst);
    }
}

struct VolumeQueueState {
    priority: VecDeque<String>,
    normal: VecDeque<String>,
    current: Option<String>,
    preempted: Option<String>,
}

impl VolumeQueueState {
    fn new() -> Self {
        Self {
            priority: VecDeque::new(),
            normal: VecDeque::new(),
            current: None,
            preempted: None,
        }
    }
}

struct VolumeQueueHandle {
    state: Arc<Mutex<VolumeQueueState>>,
    notify: Arc<Notify>,
}

pub struct TransferEngine {
    db: Arc<Mutex<TransferDb>>,
    controls: Arc<Mutex<HashMap<String, Arc<JobControl>>>>,
    queues: Arc<Mutex<HashMap<String, VolumeQueueHandle>>>,
    needs_full_reconcile: Arc<Mutex<HashSet<String>>>,
    events_tx: broadcast::Sender<WorkerEvent>,
    sync_cb: Option<SyncCallback>,
    active_jobs: Arc<AtomicUsize>,
    sleep_guard: Arc<Mutex<Option<SleepInhibitor>>>,
    last_activity_ts: Arc<Mutex<Instant>>,
}

impl TransferEngine {
    pub fn new(db: TransferDb, sync_cb: Option<SyncCallback>) -> (Arc<Self>, broadcast::Receiver<WorkerEvent>) {
        let (events_tx, events_rx) = broadcast::channel(512);
        let engine = Arc::new(Self {
            db: Arc::new(Mutex::new(db)),
            controls: Arc::new(Mutex::new(HashMap::new())),
            queues: Arc::new(Mutex::new(HashMap::new())),
            needs_full_reconcile: Arc::new(Mutex::new(HashSet::new())),
            events_tx,
            sync_cb,
            active_jobs: Arc::new(AtomicUsize::new(0)),
            sleep_guard: Arc::new(Mutex::new(None)),
            last_activity_ts: Arc::new(Mutex::new(Instant::now())),
        });
        (engine, events_rx)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WorkerEvent> {
        self.events_tx.subscribe()
    }

    pub fn active_count(&self) -> usize {
        self.active_jobs.load(Ordering::SeqCst)
    }

    pub fn idle_duration(&self) -> Duration {
        self.last_activity_ts.lock().map(|t| t.elapsed()).unwrap_or_default()
    }

    fn touch_activity(&self) {
        if let Ok(mut t) = self.last_activity_ts.lock() {
            *t = Instant::now();
        }
    }

    fn enter_active(&self) {
        let prev = self.active_jobs.fetch_add(1, Ordering::SeqCst);
        self.touch_activity();
        if prev == 0 {
            if let Ok(mut guard) = self.sleep_guard.lock() {
                if guard.is_none() {
                    *guard = Some(SleepInhibitor::acquire());
                }
            }
        }
    }

    fn leave_active(&self) {
        let prev = self.active_jobs.fetch_sub(1, Ordering::SeqCst);
        self.touch_activity();
        if prev <= 1 {
            self.active_jobs.store(0, Ordering::SeqCst);
            if let Ok(mut guard) = self.sleep_guard.lock() {
                *guard = None;
            }
        }
    }

    fn emit(&self, ev: WorkerEvent) {
        let _ = self.events_tx.send(ev);
    }

    pub fn list_jobs(&self) -> Result<Vec<TransferJobSummary>, Error> {
        let db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
        db.list_jobs()
    }

    pub fn mark_stale_interrupted(&self) -> Result<Vec<String>, Error> {
        let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
        db.mark_stale_running_as_interrupted()
    }

    pub fn mark_ui_synced(&self, job_id: &str) -> Result<(), Error> {
        let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
        db.mark_ui_synced(job_id)?;
        if let Some(job) = db.get_job(job_id)? {
            self.emit(WorkerEvent::JobUpdated { job });
        }
        Ok(())
    }

    pub fn submit_job(self: &Arc<Self>, req: CreateJobRequest) -> Result<TransferJobSummary, Error> {
        if req.sources.is_empty() {
            return Err(anyhow!("No source paths specified"));
        }
        if !req.op.is_delete() && req.op != TransferOp::Duplicate && req.dest_dir.is_none() {
            return Err(anyhow!("Destination directory is required"));
        }

        let job_id = Uuid::new_v4().to_string();
        let now = now_ts();
        let dest_dir_path = if req.op == TransferOp::Duplicate {
            req.sources
                .first()
                .and_then(|s| s.parent().map(|p| p.to_path_buf()))
                .unwrap_or_default()
        } else {
            req.dest_dir.clone().unwrap_or_default()
        };

        let vol_info = if req.op.is_delete() {
            req.sources.first().map(|p| inspect_volume(p)).unwrap_or_default()
        } else {
            inspect_volume(&dest_dir_path)
        };
        let dest_label = vol_info.label.clone();
        let queue_key = if !vol_info.volume_key.is_empty() {
            vol_info.volume_key
        } else if req.op.is_delete() {
            "delete".to_string()
        } else {
            "default".to_string()
        };
        let fast_lane = is_fast_lane_request(&req);

        let summary = TransferJobSummary {
            job_id: job_id.clone(),
            op: req.op,
            status: JobStatus::Queued,
            sources: req.sources.iter().map(|p| p.to_string_lossy().to_string()).collect(),
            dest_dir: dest_dir_path.to_string_lossy().to_string(),
            dest_label,
            pane_id: req.pane_id,
            options: req.options,
            total_files: 0,
            done_files: 0,
            skipped_files: 0,
            failed_files: 0,
            total_bytes: 0,
            done_bytes: 0,
            speed_bps: 0,
            eta_sec: None,
            current_file: None,
            current_file_bytes: 0,
            current_file_total_bytes: 0,
            error_message: None,
            warnings: Vec::new(),
            recent_errors: Vec::new(),
            created_at: now,
            updated_at: now,
            started_at: None,
            finished_at: None,
            ui_synced: false,
            can_resume: false,
            missing_volume: None,
        };

        {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            db.insert_job(&summary)?;
        }

        let ctrl = Arc::new(JobControl::default());
        ctrl.fast_lane.store(fast_lane, Ordering::SeqCst);
        {
            let mut map = self.controls.lock().map_err(|_| anyhow!("Control lock poisoned"))?;
            map.insert(job_id.clone(), ctrl);
        }

        self.emit(WorkerEvent::JobUpdated { job: summary.clone() });

        self.enqueue_for_volume(&queue_key, &job_id, fast_lane);
        Ok(summary)
    }

    pub fn pause_job(&self, job_id: &str) -> Result<(), Error> {
        if let Some(ctrl) = self.get_control(job_id) {
            ctrl.user_paused.store(true, Ordering::SeqCst);
            ctrl.paused.store(true, Ordering::SeqCst);
        }
        let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
        if let Some(job) = db.get_job(job_id)? {
            if job.status == JobStatus::Queued {
                db.update_job_status(job_id, JobStatus::Paused, None, None)?;
                if let Some(updated) = db.get_job(job_id)? {
                    self.emit(WorkerEvent::JobUpdated { job: updated });
                }
            }
        }
        Ok(())
    }

    pub fn resume_job(self: &Arc<Self>, job_id: &str) -> Result<(), Error> {
        let (summary, was_interrupted) = {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            let Some(job) = db.get_job(job_id)? else {
                return Err(anyhow!("Transfer job not found: {job_id}"));
            };
            if !job.status.can_resume() {
                return Err(anyhow!("Job cannot be resumed from state {:?}", job.status));
            }
            let interrupted = job.status == JobStatus::Interrupted;
            db.update_job_status(job_id, JobStatus::Queued, None, None)?;
            (
                db.get_job(job_id)?
                    .ok_or_else(|| anyhow!("transfer job {job_id} disappeared"))?,
                interrupted,
            )
        };

        if was_interrupted {
            if let Ok(mut set) = self.needs_full_reconcile.lock() {
                set.insert(job_id.to_string());
            }
        }

        let ctrl = self.get_or_create_control(job_id);
        ctrl.reset_for_resume();
        let fast_lane = ctrl.fast_lane.load(Ordering::SeqCst);
        self.emit(WorkerEvent::JobUpdated { job: summary.clone() });

        let queue_key = if summary.op.is_delete() {
            summary
                .sources
                .first()
                .map(|p| volume_queue_key(Path::new(p)))
                .unwrap_or_else(|| "delete".to_string())
        } else {
            volume_queue_key(Path::new(&summary.dest_dir))
        };
        self.enqueue_for_volume(&queue_key, job_id, fast_lane);
        Ok(())
    }

    pub fn prioritize_job(self: &Arc<Self>, job_id: &str) -> Result<(), Error> {
        let (summary, was_interrupted) = {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            let Some(job) = db.get_job(job_id)? else {
                return Err(anyhow!("Transfer job not found: {job_id}"));
            };
            if job.status.is_terminal() {
                return Err(anyhow!("Transfer already finished"));
            }
            if job.status != JobStatus::Queued && !job.status.can_resume() {
                return Ok(());
            }
            let interrupted = job.status == JobStatus::Interrupted;
            if job.status.can_resume() {
                db.update_job_status(job_id, JobStatus::Queued, None, None)?;
            }
            (
                db.get_job(job_id)?
                    .ok_or_else(|| anyhow!("transfer job {job_id} disappeared"))?,
                interrupted,
            )
        };

        if was_interrupted {
            if let Ok(mut set) = self.needs_full_reconcile.lock() {
                set.insert(job_id.to_string());
            }
        }

        let ctrl = self.get_or_create_control(job_id);
        ctrl.reset_for_resume();
        ctrl.fast_lane.store(true, Ordering::SeqCst);
        self.emit(WorkerEvent::JobUpdated { job: summary.clone() });

        let queue_key = if summary.op.is_delete() {
            summary
                .sources
                .first()
                .map(|p| volume_queue_key(Path::new(p)))
                .unwrap_or_else(|| "delete".to_string())
        } else {
            volume_queue_key(Path::new(&summary.dest_dir))
        };
        self.enqueue_for_volume(&queue_key, job_id, true);
        Ok(())
    }

    pub fn cancel_job(&self, job_id: &str, cleanup_partial: bool) -> Result<(), Error> {
        if let Some(ctrl) = self.get_control(job_id) {
            ctrl.cleanup_partial.store(cleanup_partial, Ordering::SeqCst);
            ctrl.cancelled.store(true, Ordering::SeqCst);
        }

        let summary_opt = {
            let db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            db.get_job(job_id)?
        };
        let Some(summary) = summary_opt else {
            return Ok(());
        };

        if !summary.status.is_active() || summary.status == JobStatus::Queued {
            // Execute cancellation/cleanup synchronously right away for queued/paused/interrupted jobs
            self.cleanup_cancelled_job(job_id, cleanup_partial)?;
        }
        Ok(())
    }

    pub fn retry_failed(self: &Arc<Self>, job_id: &str) -> Result<(), Error> {
        let summary = {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            let Some(job) = db.get_job(job_id)? else {
                return Err(anyhow!("Transfer job not found: {job_id}"));
            };
            if job.failed_files == 0 && job.status != JobStatus::Failed {
                return Err(anyhow!("Job has no failed items to retry"));
            }
            let reset = db.reset_failed_items_to_pending(job_id)?;
            if reset == 0 && job.status == JobStatus::Failed {
                // Job failed during pre-flight before items were populated: reset to Queued for rescan
            }
            db.update_job_status(job_id, JobStatus::Queued, None, None)?;
            db.get_job(job_id)?
                .ok_or_else(|| anyhow!("transfer job {job_id} disappeared"))?
        };

        let ctrl = self.get_or_create_control(job_id);
        ctrl.reset_for_resume();
        let fast_lane = ctrl.fast_lane.load(Ordering::SeqCst);
        self.emit(WorkerEvent::JobUpdated { job: summary.clone() });

        let queue_key = if summary.op.is_delete() {
            summary
                .sources
                .first()
                .map(|p| volume_queue_key(Path::new(p)))
                .unwrap_or_else(|| "delete".to_string())
        } else {
            volume_queue_key(Path::new(&summary.dest_dir))
        };
        self.enqueue_for_volume(&queue_key, job_id, fast_lane);
        Ok(())
    }

    pub fn dismiss_job(&self, job_id: &str) -> Result<(), Error> {
        let mut cleanup_dir: Option<PathBuf> = None;
        {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            if let Some(job) = db.get_job(job_id)? {
                if job.status.is_active() {
                    return Err(anyhow!("Cannot dismiss an active transfer"));
                }
                if matches!(job.status, JobStatus::Interrupted | JobStatus::Failed)
                    && !job.op.is_delete()
                    && !job.dest_dir.is_empty()
                {
                    cleanup_dir = Some(PathBuf::from(&job.dest_dir));
                }
            }
            db.delete_job(job_id)?;
        }
        if let Some(dir) = cleanup_dir {
            cleanup_part_files_under(&dir, job_id);
        }
        if let Ok(mut map) = self.controls.lock() {
            map.remove(job_id);
        }
        self.emit(WorkerEvent::JobRemoved {
            job_id: job_id.to_string(),
        });
        Ok(())
    }

    pub fn clear_finished(&self) -> Result<Vec<String>, Error> {
        let ids = {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            db.clear_finished_jobs()?
        };
        if let Ok(mut map) = self.controls.lock() {
            for id in &ids {
                map.remove(id);
            }
        }
        for id in &ids {
            self.emit(WorkerEvent::JobRemoved { job_id: id.clone() });
        }
        Ok(ids)
    }

    pub fn pause_all_active_for_shutdown(&self) {
        if let Ok(map) = self.controls.lock() {
            for ctrl in map.values() {
                ctrl.paused.store(true, Ordering::SeqCst);
            }
        }
    }

    fn get_control(&self, job_id: &str) -> Option<Arc<JobControl>> {
        self.controls.lock().ok().and_then(|m| m.get(job_id).cloned())
    }

    fn get_or_create_control(&self, job_id: &str) -> Arc<JobControl> {
        let mut map = self.controls.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        map.entry(job_id.to_string())
            .or_insert_with(|| Arc::new(JobControl::default()))
            .clone()
    }

    fn enqueue_for_volume(self: &Arc<Self>, volume_key: &str, job_id: &str, high_priority: bool) {
        let handle = {
            let mut queues = self.queues.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let entry = queues.entry(volume_key.to_string()).or_insert_with(|| {
                let state = Arc::new(Mutex::new(VolumeQueueState::new()));
                let notify = Arc::new(Notify::new());
                let q_state = Arc::clone(&state);
                let q_notify = Arc::clone(&notify);
                let engine = Arc::clone(self);

                tokio::spawn(async move {
                    loop {
                        let next_job = {
                            let mut st = q_state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            if let Some(id) = st.priority.pop_front() {
                                st.current = Some(id.clone());
                                Some((id, false))
                            } else if let Some(preempted_id) = st.preempted.take() {
                                st.current = Some(preempted_id.clone());
                                Some((preempted_id, true))
                            } else if let Some(id) = st.normal.pop_front() {
                                st.current = Some(id.clone());
                                Some((id, false))
                            } else {
                                st.current = None;
                                None
                            }
                        };

                        let Some((jid, is_preempted_resume)) = next_job else {
                            q_notify.notified().await;
                            continue;
                        };

                        if is_preempted_resume {
                            let ctrl = engine.get_or_create_control(&jid);
                            if ctrl.user_paused.load(Ordering::SeqCst) || ctrl.cancelled.load(Ordering::SeqCst) {
                                continue;
                            }
                            let can_auto_resume = {
                                if let Ok(mut db) = engine.db.lock() {
                                    if let Ok(Some(job)) = db.get_job(&jid) {
                                        if job.status == JobStatus::Paused {
                                            let _ = db.update_job_status(&jid, JobStatus::Queued, None, None);
                                            true
                                        } else {
                                            false
                                        }
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            };
                            if !can_auto_resume {
                                continue;
                            }
                            ctrl.reset_for_resume();
                        }

                        let eng = Arc::clone(&engine);
                        let run_id = jid.clone();
                        eng.enter_active();
                        let res = tokio::task::spawn_blocking(move || eng.run_job_blocking(&run_id)).await;
                        if let Err(e) = res {
                            warn!("Transfer worker task panicked: {e}");
                        }
                        {
                            let mut st = q_state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            if st.current.as_deref() == Some(&jid) {
                                st.current = None;
                            }
                        }
                        engine.leave_active();
                    }
                });

                VolumeQueueHandle { state, notify }
            });

            (Arc::clone(&entry.state), Arc::clone(&entry.notify))
        };

        let mut preempt_target: Option<String> = None;
        {
            let mut st = handle.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            st.priority.retain(|id| id != job_id);
            st.normal.retain(|id| id != job_id);
            if st.preempted.as_deref() == Some(job_id) {
                st.preempted = None;
            }
            if high_priority {
                st.priority.push_back(job_id.to_string());
                if let Some(cur_id) = st.current.clone() {
                    if cur_id != job_id {
                        let cur_is_fast = self
                            .get_control(&cur_id)
                            .map(|c| c.fast_lane.load(Ordering::SeqCst))
                            .unwrap_or(false);
                        if !cur_is_fast && st.preempted.is_none() {
                            st.preempted = Some(cur_id.clone());
                            preempt_target = Some(cur_id);
                        }
                    }
                }
            } else {
                st.normal.push_back(job_id.to_string());
            }
        }

        if let Some(cur_id) = preempt_target {
            if let Some(ctrl) = self.get_control(&cur_id) {
                ctrl.paused.store(true, Ordering::SeqCst);
            }
        }
        handle.1.notify_one();
    }

    fn run_job_blocking(&self, job_id: &str) {
        let ctrl = self.get_or_create_control(job_id);
        let Some(mut summary) = self.db.lock().ok().and_then(|d| d.get_job(job_id).ok().flatten()) else {
            return;
        };

        if summary.status != JobStatus::Queued {
            return;
        }
        if ctrl.cancelled.load(Ordering::SeqCst) {
            let _ = self.cleanup_cancelled_job(job_id, ctrl.cleanup_partial.load(Ordering::SeqCst));
            return;
        }
        if ctrl.paused.load(Ordering::SeqCst) {
            summary.status = JobStatus::Paused;
            summary.can_resume = true;
            summary.updated_at = now_ts();
            self.save_and_emit(&summary);
            return;
        }

        if summary.started_at.is_none() {
            summary.started_at = Some(now_ts());
        }

        let has_items = self
            .db
            .lock()
            .ok()
            .and_then(|d| d.has_any_items(job_id).ok())
            .unwrap_or(false);

        if !has_items {
            if let Err(e) = self.scan_and_prepare(&mut summary, &ctrl) {
                if ctrl.cancelled.load(Ordering::SeqCst) {
                    let _ = self.cleanup_cancelled_job(job_id, ctrl.cleanup_partial.load(Ordering::SeqCst));
                    return;
                }
                if ctrl.paused.load(Ordering::SeqCst) {
                    summary.status = JobStatus::Paused;
                    summary.can_resume = true;
                    summary.updated_at = now_ts();
                    self.save_and_emit(&summary);
                    return;
                }
                summary.status = JobStatus::Failed;
                summary.error_message = Some(e.to_string());
                summary.finished_at = Some(now_ts());
                summary.updated_at = now_ts();
                summary.can_resume = false;
                self.save_and_emit(&summary);
                return;
            }
        } else {
            let full_verify = self
                .needs_full_reconcile
                .lock()
                .map(|mut s| s.remove(job_id))
                .unwrap_or(false);
            if let Err(e) = self.reconcile_before_resume(&mut summary, full_verify) {
                summary.status = JobStatus::Interrupted;
                summary.can_resume = true;
                summary.error_message = Some(e.to_string());
                summary.updated_at = now_ts();
                self.save_and_emit(&summary);
                return;
            }
        }

        // Fast-path check: if scan already finished everything (e.g. same-volume atomic move)
        if summary.status.is_terminal() {
            self.flush_sync_batch(&summary, true);
            self.cleanup_after_job_finished(&summary);
            self.save_and_emit(&summary);
            return;
        }

        if summary.op.is_delete() {
            self.execute_delete_job(&mut summary, &ctrl);
        } else {
            self.execute_copy_or_move_job(&mut summary, &ctrl);
        }
    }

    fn scan_and_prepare(&self, summary: &mut TransferJobSummary, ctrl: &Arc<JobControl>) -> Result<(), Error> {
        summary.status = JobStatus::Scanning;
        summary.error_message = None;
        summary.missing_volume = None;
        summary.updated_at = now_ts();
        self.save_and_emit(summary);

        if summary.op.is_delete() {
            return self.scan_delete_job(summary, ctrl);
        }

        let dest_dir = PathBuf::from(&summary.dest_dir);
        if !dest_dir.exists() || !dest_dir.is_dir() {
            return Err(anyhow!("Destination directory does not exist: {}", dest_dir.display()));
        }

        let vol = inspect_volume(&dest_dir);
        if !vol.label.is_empty() {
            summary.dest_label = vol.label.clone();
        }
        if vol.read_only {
            let hint = if vol.fs_type.contains("NTFS") {
                " (NTFS volumes are read-only on macOS without a third-party driver)"
            } else {
                " (check disk or repair filesystem if dirty after power loss)"
            };
            return Err(anyhow!("Destination volume '{}' is read-only{}", vol.label, hint));
        }

        // Check fast-path for same-volume Move
        if summary.op == TransferOp::Move {
            let all_same_device = summary
                .sources
                .iter()
                .all(|s| Path::new(s).exists() && same_device(Path::new(s), &dest_dir));
            if all_same_device {
                return self.try_fast_same_volume_move(summary, &dest_dir);
            }
        }

        let dest_is_fat = is_fat32(&vol.fs_type);
        let mut items: Vec<NewTransferItem> = Vec::new();
        let mut total_bytes: u64 = 0;
        let mut total_files: u64 = 0;
        let mut fat_sanitized_count: u64 = 0;
        let mut oversized_fat_files: Vec<String> = Vec::new();

        for src_str in &summary.sources {
            if ctrl.cancelled.load(Ordering::SeqCst) || ctrl.paused.load(Ordering::SeqCst) {
                return Err(anyhow!("Scan interrupted"));
            }
            let src = PathBuf::from(src_str);
            if !src.exists() {
                continue;
            }
            check_not_self_nested(&src, &dest_dir)?;

            let parent_dir = if summary.op == TransferOp::Duplicate {
                src.parent().unwrap_or(&dest_dir).to_path_buf()
            } else {
                dest_dir.clone()
            };

            let meta = fs::symlink_metadata(&src)?;
            if meta.file_type().is_symlink() {
                continue;
            }
            let raw_name = src
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow!("Invalid source filename: {}", src.display()))?;
            let is_dir = meta.is_dir();

            let (top_rel, changed) = if dest_is_fat && summary.options.sanitize_fat_names {
                sanitize_fat_rel_path(Path::new(raw_name))
            } else {
                (PathBuf::from(raw_name), false)
            };
            if changed {
                fat_sanitized_count += 1;
            }
            let top_name = top_rel.to_string_lossy().to_string();

            let top_dst = match summary.options.conflict_policy {
                ConflictPolicy::Rename => unique_dest_path_typed(&parent_dir, &top_name, is_dir),
                ConflictPolicy::SkipIdentical | ConflictPolicy::Overwrite => {
                    let cand = parent_dir.join(&top_name);
                    if cand == src {
                        unique_dest_path_typed(&parent_dir, &top_name, is_dir)
                    } else {
                        cand
                    }
                }
            };

            if is_dir {
                items.push(NewTransferItem {
                    src_path: src.to_string_lossy().to_string(),
                    dst_path: top_dst.to_string_lossy().to_string(),
                    is_dir: true,
                    size: 0,
                    mtime_sec: mtime_secs(&meta),
                    status: ItemStatus::Pending,
                });

                for entry in WalkDir::new(&src).min_depth(1) {
                    if ctrl.cancelled.load(Ordering::SeqCst) || ctrl.paused.load(Ordering::SeqCst) {
                        return Err(anyhow!("Scan interrupted"));
                    }
                    let Ok(entry) = entry else { continue };
                    let emeta = match entry.metadata() {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    if entry.file_type().is_symlink() {
                        continue;
                    }
                    let Ok(rel) = entry.path().strip_prefix(&src) else {
                        continue;
                    };
                    let (rel_clean, rel_changed) = if dest_is_fat && summary.options.sanitize_fat_names {
                        sanitize_fat_rel_path(rel)
                    } else {
                        (rel.to_path_buf(), false)
                    };
                    if rel_changed {
                        fat_sanitized_count += 1;
                    }
                    let child_dst = top_dst.join(&rel_clean);
                    if emeta.is_dir() {
                        items.push(NewTransferItem {
                            src_path: entry.path().to_string_lossy().to_string(),
                            dst_path: child_dst.to_string_lossy().to_string(),
                            is_dir: true,
                            size: 0,
                            mtime_sec: mtime_secs(&emeta),
                            status: ItemStatus::Pending,
                        });
                    } else {
                        let sz = emeta.len();
                        if dest_is_fat && sz > FAT32_MAX_FILE_BYTES {
                            oversized_fat_files.push(entry.path().to_string_lossy().to_string());
                        }
                        total_bytes = total_bytes.saturating_add(sz);
                        total_files += 1;
                        items.push(NewTransferItem {
                            src_path: entry.path().to_string_lossy().to_string(),
                            dst_path: child_dst.to_string_lossy().to_string(),
                            is_dir: false,
                            size: sz,
                            mtime_sec: mtime_secs(&emeta),
                            status: ItemStatus::Pending,
                        });
                    }
                }
            } else {
                let sz = meta.len();
                if dest_is_fat && sz > FAT32_MAX_FILE_BYTES {
                    oversized_fat_files.push(src.to_string_lossy().to_string());
                }
                total_bytes = total_bytes.saturating_add(sz);
                total_files += 1;
                items.push(NewTransferItem {
                    src_path: src.to_string_lossy().to_string(),
                    dst_path: top_dst.to_string_lossy().to_string(),
                    is_dir: false,
                    size: sz,
                    mtime_sec: mtime_secs(&meta),
                    status: ItemStatus::Pending,
                });
            }

            summary.total_files = total_files;
            summary.total_bytes = total_bytes;
            if total_files % 500 == 0 {
                summary.updated_at = now_ts();
                self.emit(WorkerEvent::JobUpdated { job: summary.clone() });
            }
        }

        if !oversized_fat_files.is_empty() {
            return Err(anyhow!(
                "FAT32 destination cannot store files >= 4 GB ({} oversized file(s), e.g. {})",
                oversized_fat_files.len(),
                oversized_fat_files[0]
            ));
        }

        if let Some(free) = vol.free_bytes {
            let safety_margin = 16 * 1024 * 1024u64;
            if total_bytes.saturating_add(safety_margin) > free {
                return Err(anyhow!(
                    "Insufficient free space on '{}': needs {}, available {}",
                    vol.label,
                    human_bytes(total_bytes),
                    human_bytes(free)
                ));
            }
        }

        if fat_sanitized_count > 0 {
            summary.warnings.push(format!(
                "FAT32 compatibility: sanitized {fat_sanitized_count} filename(s) with invalid characters"
            ));
        }

        summary.total_files = total_files;
        summary.total_bytes = total_bytes;
        summary.updated_at = now_ts();

        {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            db.replace_items_bulk(&summary.job_id, &items)?;
            db.update_job_summary(summary)?;
        }

        if total_files == 0 && items.is_empty() {
            summary.status = JobStatus::Completed;
            summary.finished_at = Some(now_ts());
            summary.updated_at = now_ts();
        }
        Ok(())
    }

    fn try_fast_same_volume_move(&self, summary: &mut TransferJobSummary, dest_dir: &Path) -> Result<(), Error> {
        let mut pairs: Vec<(String, String)> = Vec::new();
        let mut moved_items: Vec<NewTransferItem> = Vec::new();
        let mut total_bytes: u64 = 0;

        for src_str in &summary.sources {
            let src = PathBuf::from(src_str);
            if !src.exists() {
                continue;
            }
            check_not_self_nested(&src, dest_dir)?;
            let name = src
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow!("Invalid source filename: {}", src.display()))?;
            let is_dir = src.is_dir();
            let dst = match summary.options.conflict_policy {
                ConflictPolicy::Rename => unique_dest_path_typed(dest_dir, name, is_dir),
                ConflictPolicy::Overwrite => dest_dir.join(name),
                ConflictPolicy::SkipIdentical => {
                    let cand = dest_dir.join(name);
                    if cand.exists() && !is_dir {
                        let smeta = fs::metadata(&src)?;
                        // Same size and date is not proof: the source is only dropped when the
                        // content is byte-identical (R-022)
                        if files_look_identical(&cand, smeta.len(), mtime_secs(&smeta))
                            && crate::verify_files_equal(&src, &cand).unwrap_or(false)
                        {
                            waxlab_fs::delete_permanently(waxlab_fs::real(), &src)?;
                            summary.skipped_files += 1;
                            continue;
                        }
                    }
                    if cand.exists() {
                        unique_dest_path_typed(dest_dir, name, is_dir)
                    } else {
                        cand
                    }
                }
            };
            if dst == src {
                continue;
            }
            // waxlab-fs: an existing file is replaced atomically, an existing folder is merged —
            // never renamed away and deleted (R-021)
            let conflict = if summary.options.conflict_policy == ConflictPolicy::Overwrite {
                if dst.is_file() {
                    clear_readonly_if_windows(&dst);
                }
                waxlab_fs::Conflict::Replace
            } else {
                waxlab_fs::Conflict::KeepBoth
            };
            waxlab_fs::move_(waxlab_fs::real(), &src, &dst, conflict)?;

            let sz = if !is_dir {
                fs::metadata(&dst).map(|m| m.len()).unwrap_or(0)
            } else {
                0
            };
            total_bytes = total_bytes.saturating_add(sz);
            let s_str = src.to_string_lossy().to_string();
            let d_str = dst.to_string_lossy().to_string();
            pairs.push((s_str.clone(), d_str.clone()));
            moved_items.push(NewTransferItem {
                src_path: s_str,
                dst_path: d_str,
                is_dir: false, // record top-level pair for SyncBatch even if folder
                size: sz,
                mtime_sec: 0,
                status: ItemStatus::Done,
            });
        }

        summary.total_files = moved_items.len() as u64;
        summary.done_files = moved_items.len() as u64;
        summary.total_bytes = total_bytes;
        summary.done_bytes = total_bytes;
        summary.status = JobStatus::Completed;
        summary.finished_at = Some(now_ts());
        summary.updated_at = now_ts();

        {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            db.replace_items_bulk(&summary.job_id, &moved_items)?;
            db.update_job_summary(summary)?;
        }

        let _ = pairs;
        Ok(())
    }

    fn scan_delete_job(&self, summary: &mut TransferJobSummary, ctrl: &Arc<JobControl>) -> Result<(), Error> {
        let mut items: Vec<NewTransferItem> = Vec::new();
        let mut total_bytes: u64 = 0;
        let mut total_files: u64 = 0;

        for src_str in &summary.sources {
            if ctrl.cancelled.load(Ordering::SeqCst) || ctrl.paused.load(Ordering::SeqCst) {
                return Err(anyhow!("Scan interrupted"));
            }
            let src = PathBuf::from(src_str);
            if !src.exists() {
                continue;
            }
            if summary.op == TransferOp::Delete {
                // Trash deletes top-level entries
                let sz = if src.is_dir() {
                    0
                } else {
                    fs::metadata(&src).map(|m| m.len()).unwrap_or(0)
                };
                total_files += 1;
                total_bytes = total_bytes.saturating_add(sz);
                items.push(NewTransferItem {
                    src_path: src.to_string_lossy().to_string(),
                    dst_path: String::new(),
                    is_dir: src.is_dir(),
                    size: sz,
                    mtime_sec: 0,
                    status: ItemStatus::Pending,
                });
            } else {
                // DeletePermanent walks iteratively so huge folders show file-by-file progress & can pause/cancel
                for entry in WalkDir::new(&src).contents_first(true) {
                    if ctrl.cancelled.load(Ordering::SeqCst) || ctrl.paused.load(Ordering::SeqCst) {
                        return Err(anyhow!("Scan interrupted"));
                    }
                    let Ok(entry) = entry else { continue };
                    let is_dir = entry.file_type().is_dir();
                    let sz = if is_dir {
                        0
                    } else {
                        entry.metadata().map(|m| m.len()).unwrap_or(0)
                    };
                    if !is_dir {
                        total_files += 1;
                        total_bytes = total_bytes.saturating_add(sz);
                    }
                    items.push(NewTransferItem {
                        src_path: entry.path().to_string_lossy().to_string(),
                        dst_path: String::new(),
                        is_dir,
                        size: sz,
                        mtime_sec: 0,
                        status: ItemStatus::Pending,
                    });
                }
            }
        }

        summary.total_files = total_files.max(items.iter().filter(|i| !i.is_dir).count() as u64);
        summary.total_bytes = total_bytes;
        summary.updated_at = now_ts();
        {
            let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            db.replace_items_bulk(&summary.job_id, &items)?;
            db.update_job_summary(summary)?;
        }
        Ok(())
    }

    fn reconcile_before_resume(&self, summary: &mut TransferJobSummary, full_verify: bool) -> Result<(), Error> {
        if !summary.op.is_delete() {
            let dest_dir = Path::new(&summary.dest_dir);
            if !dest_dir.exists() {
                summary.missing_volume = Some(summary.dest_label.clone());
                return Err(anyhow!(
                    "Waiting for destination volume '{}' ({})",
                    summary.dest_label,
                    summary.dest_dir
                ));
            }
            let vol = inspect_volume(dest_dir);
            if vol.read_only {
                return Err(anyhow!(
                    "Destination volume '{}' is currently read-only. Repair disk before resuming.",
                    vol.label
                ));
            }
            summary.missing_volume = None;

            if full_verify {
                // Remove any stale .waxlab.<job_tag>.part files left by power loss/crash
                cleanup_part_files_under(dest_dir, &summary.job_id);
            }
        }

        // Fast path for clean pauses / fast-lane preemptions: skip re-statting tens of thousands of files
        if !full_verify {
            return Ok(());
        }

        let items = {
            let db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            db.list_items_for_job(&summary.job_id)?
        };

        // Perform all filesystem metadata/stat checks WITHOUT holding self.db.lock()!
        let mut done_files = 0u64;
        let mut skipped_files = 0u64;
        let mut failed_files = 0u64;
        let mut done_bytes = 0u64;
        let mut status_updates: Vec<(i64, ItemStatus)> = Vec::new();

        for item in &items {
            if item.is_dir {
                continue;
            }
            match item.status {
                ItemStatus::Done | ItemStatus::Copied => {
                    if !summary.op.is_delete() {
                        let dst = Path::new(&item.dst_path);
                        let valid = fs::metadata(dst)
                            .map(|m| m.is_file() && m.len() == item.size)
                            .unwrap_or(false);
                        if !valid {
                            // Interrupted before FAT32 flushed file or size truncated -> remove truncated target & recopy
                            if dst.exists() {
                                let _ = wfs::remove_file(dst);
                            }
                            status_updates.push((item.id, ItemStatus::Pending));
                            continue;
                        }
                    }
                    done_files += 1;
                    done_bytes = done_bytes.saturating_add(item.size);
                }
                ItemStatus::Pending | ItemStatus::Copying => {
                    if !summary.op.is_delete() {
                        let dst = Path::new(&item.dst_path);
                        // After a crash, an uncommitted item can sit at its final name with the
                        // right size and date (we set the mtime) but content that never reached
                        // the disk. Size + date alone is not proof; compare bytes with the source.
                        if files_look_identical(dst, item.size, item.mtime_sec) {
                            let src = Path::new(&item.src_path);
                            if src.is_file() && !crate::verify_files_equal(src, dst).unwrap_or(false) {
                                warn!(
                                    "Discarding unverified destination left by an interrupted copy: {}",
                                    dst.display()
                                );
                                let _ = wfs::remove_file(dst);
                                if item.status == ItemStatus::Copying {
                                    status_updates.push((item.id, ItemStatus::Pending));
                                }
                                continue;
                            }
                        }
                        if files_look_identical(dst, item.size, item.mtime_sec) {
                            let target_status = if summary.op == TransferOp::Move {
                                ItemStatus::Copied
                            } else {
                                ItemStatus::Done
                            };
                            status_updates.push((item.id, target_status));
                            done_files += 1;
                            done_bytes = done_bytes.saturating_add(item.size);
                            continue;
                        }
                    }
                    if item.status == ItemStatus::Copying {
                        status_updates.push((item.id, ItemStatus::Pending));
                    }
                }
                ItemStatus::Skipped => {
                    skipped_files += 1;
                    done_bytes = done_bytes.saturating_add(item.size);
                }
                ItemStatus::Failed => {
                    failed_files += 1;
                }
                ItemStatus::Cancelled => {}
            }
        }

        summary.done_files = done_files;
        summary.skipped_files = skipped_files;
        summary.failed_files = failed_files;
        summary.done_bytes = done_bytes;
        summary.updated_at = now_ts();

        let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
        if !status_updates.is_empty() {
            db.update_items_status_bulk(&status_updates)?;
        }
        db.update_job_summary(summary)?;
        Ok(())
    }

    fn execute_copy_or_move_job(&self, summary: &mut TransferJobSummary, ctrl: &Arc<JobControl>) {
        summary.status = JobStatus::Running;
        summary.error_message = None;
        summary.missing_volume = None;
        summary.can_resume = false;
        summary.updated_at = now_ts();
        self.save_and_emit(summary);

        let items = match self
            .db
            .lock()
            .ok()
            .and_then(|d| d.list_pending_items_for_job(&summary.job_id).ok())
        {
            Some(list) => list,
            None => {
                summary.status = JobStatus::Failed;
                summary.error_message = Some("Failed reading transfer items".to_string());
                summary.finished_at = Some(now_ts());
                self.save_and_emit(summary);
                return;
            }
        };

        // 1. Create directories first
        for item in items.iter().filter(|i| i.is_dir && i.status == ItemStatus::Pending) {
            if ctrl.cancelled.load(Ordering::SeqCst) {
                let _ = self.cleanup_cancelled_job(&summary.job_id, ctrl.cleanup_partial.load(Ordering::SeqCst));
                return;
            }
            if ctrl.paused.load(Ordering::SeqCst) {
                self.mark_paused(summary);
                return;
            }
            match wfs::create_dir_all(&item.dst_path) {
                Ok(_) => {
                    if let Ok(mut db) = self.db.lock() {
                        let _ = db.update_item_status(item.id, ItemStatus::Done, None);
                    }
                }
                Err(e) => {
                    if let Ok(mut db) = self.db.lock() {
                        let _ = db.update_item_status(item.id, ItemStatus::Failed, Some(&e.to_string()));
                    }
                }
            }
        }

        let mut last_emit = Instant::now();
        let mut last_sync_flush = Instant::now();
        let mut last_item_commit = Instant::now();
        let mut unsynced_since_flush = 0usize;
        let mut small_files_since_sync = 0usize;
        let mut speed_window_start = Instant::now();
        let mut speed_window_bytes = 0u64;
        let mut copy_buf = vec![0u8; CHUNK_SIZE];
        let mut pending_item_commits: Vec<(i64, ItemStatus)> = Vec::with_capacity(ITEM_COMMIT_BATCH_SIZE);
        let mut touched_dirs: HashSet<PathBuf> = HashSet::new();

        let file_items: Vec<TransferItemRow> = items
            .iter()
            .filter(|i| !i.is_dir && i.status == ItemStatus::Pending)
            .cloned()
            .collect();
        let file_items_len = file_items.len();

        for (idx, item) in file_items.iter().enumerate() {
            if ctrl.cancelled.load(Ordering::SeqCst) {
                self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                let _ = self.cleanup_cancelled_job(&summary.job_id, ctrl.cleanup_partial.load(Ordering::SeqCst));
                return;
            }
            if ctrl.paused.load(Ordering::SeqCst) {
                self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                self.mark_paused(summary);
                return;
            }

            let src = Path::new(&item.src_path);
            let mut dst = PathBuf::from(&item.dst_path);

            // Conflict check at copy time
            if dst.exists() {
                match summary.options.conflict_policy {
                    ConflictPolicy::SkipIdentical => {
                        if files_look_identical(&dst, item.size, item.mtime_sec) {
                            pending_item_commits.push((item.id, ItemStatus::Skipped));
                            summary.skipped_files += 1;
                            summary.done_bytes = summary.done_bytes.saturating_add(item.size);
                            if pending_item_commits.len() >= ITEM_COMMIT_BATCH_SIZE
                                || last_item_commit.elapsed() >= ITEM_COMMIT_INTERVAL
                            {
                                self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                                last_item_commit = Instant::now();
                            }
                            continue;
                        }
                        if let (Some(p), Some(n)) = (dst.parent(), dst.file_name().and_then(|s| s.to_str())) {
                            dst = unique_dest_path_typed(p, n, false);
                            let _ = self.update_item_dst(item.id, &dst.to_string_lossy());
                        }
                    }
                    ConflictPolicy::Rename => {
                        if let (Some(p), Some(n)) = (dst.parent(), dst.file_name().and_then(|s| s.to_str())) {
                            dst = unique_dest_path_typed(p, n, false);
                            let _ = self.update_item_dst(item.id, &dst.to_string_lossy());
                        }
                    }
                    ConflictPolicy::Overwrite => {}
                }
            }

            summary.current_file = src.file_name().map(|s| s.to_string_lossy().to_string());
            summary.current_file_bytes = 0;
            summary.current_file_total_bytes = item.size;
            if item.size >= COPYING_MARK_MIN_BYTES {
                let _ = self.update_item(item.id, ItemStatus::Copying, None);
            }

            let is_last_file = idx + 1 == file_items_len;
            let force_sync = if item.size < SYNC_DATA_MIN_BYTES && !is_last_file {
                small_files_since_sync += 1;
                if small_files_since_sync >= SMALL_SYNC_INTERVAL_FILES {
                    small_files_since_sync = 0;
                    true
                } else {
                    false
                }
            } else {
                small_files_since_sync = 0;
                true
            };

            let base_done_bytes = summary.done_bytes;
            let job_id_str = summary.job_id.clone();
            let verify_chk = summary.options.verify_checksum;
            let copy_res = self.copy_single_file_atomic(
                src,
                &dst,
                item,
                &job_id_str,
                verify_chk,
                force_sync,
                &mut copy_buf,
                ctrl,
                &mut |copied_in_file| {
                    let delta = copied_in_file.saturating_sub(summary.current_file_bytes);
                    speed_window_bytes = speed_window_bytes.saturating_add(delta);
                    summary.current_file_bytes = copied_in_file;
                    summary.done_bytes = base_done_bytes.saturating_add(copied_in_file);

                    let elapsed_win = speed_window_start.elapsed();
                    if elapsed_win >= Duration::from_millis(500) {
                        let bps = ((speed_window_bytes as f64) / elapsed_win.as_secs_f64()) as u64;
                        summary.speed_bps = if summary.speed_bps == 0 {
                            bps
                        } else {
                            ((summary.speed_bps as f64 * 0.6) + (bps as f64 * 0.4)) as u64
                        };
                        speed_window_start = Instant::now();
                        speed_window_bytes = 0;
                    }
                    if summary.speed_bps > 0 && summary.total_bytes > summary.done_bytes {
                        let rem = summary.total_bytes - summary.done_bytes;
                        summary.eta_sec = Some(rem / summary.speed_bps.max(1));
                    }

                    if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                        summary.updated_at = now_ts();
                        self.emit(WorkerEvent::JobUpdated { job: summary.clone() });
                        last_emit = Instant::now();
                    }
                },
            );

            match copy_res {
                Ok(FileCopyOutcome::Copied) => {
                    if let Some(parent) = dst.parent() {
                        touched_dirs.insert(parent.to_path_buf());
                    }
                    let target_status = if summary.op == TransferOp::Move {
                        ItemStatus::Copied
                    } else {
                        ItemStatus::Done
                    };
                    pending_item_commits.push((item.id, target_status));
                    summary.done_files += 1;
                    summary.done_bytes = base_done_bytes.saturating_add(item.size);
                    summary.current_file_bytes = item.size;
                    unsynced_since_flush += 1;

                    if pending_item_commits.len() >= ITEM_COMMIT_BATCH_SIZE
                        || last_item_commit.elapsed() >= ITEM_COMMIT_INTERVAL
                    {
                        self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                        last_item_commit = Instant::now();
                    }

                    if summary.op != TransferOp::Move
                        && (unsynced_since_flush >= SYNC_BATCH_THRESHOLD
                            || last_sync_flush.elapsed() >= SYNC_BATCH_INTERVAL)
                    {
                        self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                        last_item_commit = Instant::now();
                        self.flush_sync_batch(summary, false);
                        unsynced_since_flush = 0;
                        last_sync_flush = Instant::now();
                    }
                }
                Ok(FileCopyOutcome::Paused) => {
                    summary.done_bytes = base_done_bytes;
                    summary.current_file_bytes = 0;
                    self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                    if item.size >= COPYING_MARK_MIN_BYTES {
                        let _ = self.update_item(item.id, ItemStatus::Pending, None);
                    }
                    self.mark_paused(summary);
                    return;
                }
                Ok(FileCopyOutcome::Cancelled) => {
                    self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                    let _ = self.update_item(item.id, ItemStatus::Cancelled, None);
                    let _ = self.cleanup_cancelled_job(&summary.job_id, ctrl.cleanup_partial.load(Ordering::SeqCst));
                    return;
                }
                Err(err) => {
                    summary.done_bytes = base_done_bytes;
                    summary.current_file_bytes = 0;
                    summary.failed_files += 1;
                    self.commit_durable(&mut pending_item_commits, &mut touched_dirs);
                    let _ = self.update_item(item.id, ItemStatus::Failed, Some(&err.to_string()));
                }
            }

            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                summary.updated_at = now_ts();
                self.save_and_emit(summary);
                last_emit = Instant::now();
            }
        }

        self.commit_durable(&mut pending_item_commits, &mut touched_dirs);

        // Phase 2 for cross-volume Move: only delete source when ZERO failures and all copied
        if summary.op == TransferOp::Move && summary.failed_files == 0 {
            // Every destination must be physically on disk before any source disappears
            durability_barrier(&mut touched_dirs);
            if ctrl.cancelled.load(Ordering::SeqCst) {
                let _ = self.cleanup_cancelled_job(&summary.job_id, ctrl.cleanup_partial.load(Ordering::SeqCst));
                return;
            }
            if ctrl.paused.load(Ordering::SeqCst) {
                self.mark_paused(summary);
                return;
            }

            summary.status = JobStatus::DeletingSource;
            summary.current_file = Some("Cleaning up source files...".to_string());
            summary.current_file_bytes = 0;
            summary.current_file_total_bytes = 0;
            summary.updated_at = now_ts();
            self.save_and_emit(summary);

            let current_items = self
                .db
                .lock()
                .ok()
                .and_then(|d| d.list_copied_and_dir_items_for_job(&summary.job_id).ok())
                .unwrap_or_default();

            for item in current_items
                .iter()
                .filter(|i| !i.is_dir && i.status == ItemStatus::Copied)
            {
                if ctrl.paused.load(Ordering::SeqCst) {
                    self.mark_paused(summary);
                    return;
                }
                let dst = Path::new(&item.dst_path);
                let verified = fs::metadata(dst)
                    .map(|m| m.is_file() && m.len() == item.size)
                    .unwrap_or(false);
                if !verified {
                    summary.failed_files += 1;
                    let _ = self.update_item(
                        item.id,
                        ItemStatus::Failed,
                        Some("Destination verification failed before source removal"),
                    );
                    continue;
                }
                clear_readonly_if_windows(Path::new(&item.src_path));
                match wfs::remove_file(&item.src_path) {
                    // Already gone: removed before a crash lost the DB update
                    Ok(_) => {
                        let _ = self.update_item(item.id, ItemStatus::Done, None);
                    }
                    Err(e) if e.is_not_found() => {
                        let _ = self.update_item(item.id, ItemStatus::Done, None);
                    }
                    Err(e) => {
                        summary.failed_files += 1;
                        let _ = self.update_item(item.id, ItemStatus::Failed, Some(&e.to_string()));
                    }
                }
            }

            // Remove empty source directories bottom-up
            let mut dirs: Vec<&TransferItemRow> = current_items.iter().filter(|i| i.is_dir).collect();
            dirs.sort_by(|a, b| b.src_path.len().cmp(&a.src_path.len()));
            for dir_item in dirs {
                let _ = wfs::remove_dir(&dir_item.src_path);
            }
        }

        // Finalize status
        summary.speed_bps = 0;
        summary.eta_sec = None;
        summary.current_file = None;
        summary.current_file_bytes = 0;
        summary.current_file_total_bytes = 0;
        summary.finished_at = Some(now_ts());
        summary.updated_at = now_ts();
        summary.can_resume = false;
        summary.status = if summary.failed_files > 0 {
            JobStatus::CompletedWithErrors
        } else {
            JobStatus::Completed
        };

        self.flush_sync_batch(summary, true);
        self.cleanup_after_job_finished(summary);
        self.save_and_emit(summary);
        self.notify_completion(summary);
    }

    fn execute_delete_job(&self, summary: &mut TransferJobSummary, ctrl: &Arc<JobControl>) {
        summary.status = JobStatus::Running;
        summary.error_message = None;
        summary.can_resume = false;
        summary.updated_at = now_ts();
        self.save_and_emit(summary);

        let items = match self
            .db
            .lock()
            .ok()
            .and_then(|d| d.list_pending_items_for_job(&summary.job_id).ok())
        {
            Some(list) => list,
            None => {
                summary.status = JobStatus::Failed;
                summary.error_message = Some("Failed reading delete items".to_string());
                summary.finished_at = Some(now_ts());
                self.save_and_emit(summary);
                return;
            }
        };

        let mut last_emit = Instant::now();
        for item in items.iter().filter(|i| i.status == ItemStatus::Pending) {
            if ctrl.cancelled.load(Ordering::SeqCst) {
                let _ = self.cleanup_cancelled_job(&summary.job_id, false);
                return;
            }
            if ctrl.paused.load(Ordering::SeqCst) {
                self.mark_paused(summary);
                return;
            }
            let p = Path::new(&item.src_path);
            summary.current_file = p.file_name().map(|s| s.to_string_lossy().to_string());

            let res: Result<(), Error> = if summary.op == TransferOp::Delete {
                if p.exists() {
                    wfs::trash(p).map_err(|e| anyhow!("Trash error: {e}"))
                } else {
                    Ok(())
                }
            } else if item.is_dir {
                if p.exists() {
                    wfs::remove_dir(p).map_err(|e| e.into())
                } else {
                    Ok(())
                }
            } else if p.exists() {
                clear_readonly_if_windows(p);
                wfs::remove_file(p).map_err(|e| e.into())
            } else {
                Ok(())
            };

            match res {
                Ok(_) => {
                    let _ = self.update_item(item.id, ItemStatus::Done, None);
                    if !item.is_dir || summary.op == TransferOp::Delete {
                        summary.done_files += 1;
                        summary.done_bytes = summary.done_bytes.saturating_add(item.size);
                    }
                }
                Err(e) => {
                    summary.failed_files += 1;
                    let _ = self.update_item(item.id, ItemStatus::Failed, Some(&e.to_string()));
                }
            }

            if last_emit.elapsed() >= PROGRESS_EMIT_INTERVAL {
                summary.updated_at = now_ts();
                self.emit(WorkerEvent::JobUpdated { job: summary.clone() });
                last_emit = Instant::now();
            }
        }

        summary.current_file = None;
        summary.speed_bps = 0;
        summary.eta_sec = None;
        summary.finished_at = Some(now_ts());
        summary.updated_at = now_ts();
        summary.status = if summary.failed_files > 0 {
            JobStatus::CompletedWithErrors
        } else {
            JobStatus::Completed
        };

        self.flush_sync_batch(summary, true);
        self.cleanup_after_job_finished(summary);
        self.save_and_emit(summary);
        self.notify_completion(summary);
    }

    fn copy_single_file_atomic<F: FnMut(u64)>(
        &self,
        src: &Path,
        dst: &Path,
        item: &TransferItemRow,
        job_id: &str,
        verify_checksum: bool,
        force_sync: bool,
        buf: &mut [u8],
        ctrl: &Arc<JobControl>,
        on_progress: &mut F,
    ) -> Result<FileCopyOutcome, Error> {
        if let Some(parent) = dst.parent() {
            wfs::create_dir_all(parent)?;
        }

        let part = part_path_for(dst, job_id);
        if part.exists() {
            let _ = wfs::remove_file(&part);
        }

        // Fast APFS copy-on-write clone when on same device and checksum isn't requested
        if !verify_checksum && same_device(src, dst.parent().unwrap_or(dst)) && try_clonefile(src, &part) {
            if let Ok(f) = OpenOptions::new().write(true).open(&part) {
                apply_mtime(&f, item.mtime_sec);
            }
            if let Err(e) = wfs::rename(&part, dst) {
                let _ = wfs::remove_file(&part);
                return Err(e.into());
            }
            on_progress(item.size);
            return Ok(FileCopyOutcome::Copied);
        }

        let mut reader = File::open(src)?;
        let mut writer = OpenOptions::new()
            .create(true)
            .write(true)
            .read(verify_checksum)
            .truncate(true)
            .open(&part)?;

        let mut src_hasher = if verify_checksum { Some(Sha256::new()) } else { None };

        let mut copied: u64 = 0;

        loop {
            if ctrl.cancelled.load(Ordering::SeqCst) {
                drop(writer);
                let _ = wfs::remove_file(&part);
                return Ok(FileCopyOutcome::Cancelled);
            }
            if ctrl.paused.load(Ordering::SeqCst) {
                drop(writer);
                let _ = wfs::remove_file(&part);
                return Ok(FileCopyOutcome::Paused);
            }

            let n = reader.read(buf)?;
            if n == 0 {
                break;
            }
            if let Some(ref mut hasher) = src_hasher {
                hasher.update(&buf[..n]);
            }
            if let Err(e) = writer.write_all(&buf[..n]) {
                drop(writer);
                let _ = wfs::remove_file(&part);
                return Err(e.into());
            }
            copied = copied.saturating_add(n as u64);
            on_progress(copied);
        }

        writer.flush()?;
        // The data must reach the device before the rename makes the file look complete,
        // otherwise a power loss can leave a correctly sized, correctly dated file full of
        // zeros that resume logic would accept. Large files get a full flush right away;
        // small ones a cheap push, made durable by the batch barrier before DB commit.
        if force_sync || verify_checksum {
            writer.sync_data()?;
        } else {
            light_sync(&writer)?;
        }

        if let Some(src_hasher) = src_hasher {
            let expected = src_hasher.finalize();
            writer.seek(SeekFrom::Start(0))?;
            let mut dst_hasher = Sha256::new();
            loop {
                if ctrl.cancelled.load(Ordering::SeqCst) {
                    drop(writer);
                    let _ = wfs::remove_file(&part);
                    return Ok(FileCopyOutcome::Cancelled);
                }
                let n = writer.read(buf)?;
                if n == 0 {
                    break;
                }
                dst_hasher.update(&buf[..n]);
            }
            let actual = dst_hasher.finalize();
            if actual != expected {
                drop(writer);
                let _ = wfs::remove_file(&part);
                return Err(anyhow!("Checksum mismatch after writing {}", dst.display()));
            }
        }

        apply_mtime(&writer, item.mtime_sec);
        drop(writer);

        if dst.exists() {
            clear_readonly_if_windows(dst);
        }
        if let Err(e) = wfs::rename(&part, dst) {
            let _ = wfs::remove_file(&part);
            return Err(e.into());
        }

        Ok(FileCopyOutcome::Copied)
    }

    /// Barrier first, then record items as done: the DB must never claim a file that a
    /// power loss could still take away.
    fn commit_durable(&self, pending: &mut Vec<(i64, ItemStatus)>, touched_dirs: &mut HashSet<PathBuf>) {
        if pending.is_empty() {
            return;
        }
        durability_barrier(touched_dirs);
        self.flush_item_commits(pending);
    }

    fn flush_item_commits(&self, pending: &mut Vec<(i64, ItemStatus)>) {
        if pending.is_empty() {
            return;
        }
        if let Ok(mut db) = self.db.lock() {
            let _ = db.update_items_status_bulk(pending);
        }
        pending.clear();
    }

    fn mark_paused(&self, summary: &mut TransferJobSummary) {
        summary.status = JobStatus::Paused;
        summary.can_resume = true;
        summary.speed_bps = 0;
        summary.eta_sec = None;
        summary.current_file = None;
        summary.current_file_bytes = 0;
        summary.updated_at = now_ts();
        self.flush_sync_batch(summary, false);
        self.save_and_emit(summary);
    }

    fn cleanup_cancelled_job(&self, job_id: &str, cleanup_partial: bool) -> Result<(), Error> {
        let (summary_opt, items) = {
            let db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
            (db.get_job(job_id)?, db.list_items_for_job(job_id)?)
        };
        let Some(mut summary) = summary_opt else {
            return Ok(());
        };

        if !summary.op.is_delete() {
            let dest_dir = Path::new(&summary.dest_dir);
            if dest_dir.exists() {
                cleanup_part_files_under(dest_dir, job_id);
            }
            if cleanup_partial {
                let fs_real = waxlab_fs::real();
                for item in items.iter().filter(|i| !i.is_dir && !i.dst_path.is_empty()) {
                    let dst = Path::new(&item.dst_path);
                    let src = Path::new(&item.src_path);
                    if dst.exists() && is_job_part_file(dst, job_id) {
                        let _ = waxlab_fs::delete_permanently(fs_real, dst);
                    } else if dst.exists()
                        && matches!(item.status, ItemStatus::Done | ItemStatus::Copied | ItemStatus::Copying)
                        // Only while the source still exists: in a move the destination of a Done
                        // item is the only copy left (R-023)
                        && src.is_file()
                        && !waxlab_fs::FileSystem::same_file(fs_real, src, dst)
                    {
                        let _ = waxlab_fs::delete_permanently(fs_real, dst);
                    }
                }
                let mut dirs: Vec<&TransferItemRow> = items.iter().filter(|i| i.is_dir).collect();
                dirs.sort_by(|a, b| b.dst_path.len().cmp(&a.dst_path.len()));
                for d in dirs {
                    let _ = wfs::remove_dir(&d.dst_path);
                }
            }
        }

        summary.status = JobStatus::Cancelled;
        summary.can_resume = false;
        summary.speed_bps = 0;
        summary.eta_sec = None;
        summary.current_file = None;
        summary.current_file_bytes = 0;
        summary.finished_at = Some(now_ts());
        summary.updated_at = now_ts();
        self.flush_sync_batch(&summary, true);
        self.cleanup_after_job_finished(&summary);
        self.save_and_emit(&summary);
        Ok(())
    }

    fn cleanup_after_job_finished(&self, summary: &TransferJobSummary) {
        let keep_failed = summary.status == JobStatus::CompletedWithErrors;
        let pruned_ids = {
            let Ok(mut db) = self.db.lock() else {
                return;
            };
            let _ = db.prune_items_for_terminal_job(&summary.job_id, keep_failed);
            let pruned = db
                .prune_old_finished_jobs(waxlab_shared::LOG_RETENTION_DAYS, MAX_FINISHED_JOBS_KEEP)
                .unwrap_or_default();
            db.reclaim_space();
            pruned
        };
        if let Ok(mut map) = self.controls.lock() {
            map.remove(&summary.job_id);
            for id in &pruned_ids {
                map.remove(id);
            }
        }
        for id in pruned_ids {
            self.emit(WorkerEvent::JobRemoved { job_id: id });
        }
    }

    fn flush_sync_batch(&self, summary: &TransferJobSummary, finished: bool) {
        let unsynced = {
            let db = match self.db.lock() {
                Ok(d) => d,
                Err(_) => return,
            };
            db.list_unsynced_completed_items(&summary.job_id).unwrap_or_default()
        };

        let mut pairs: Vec<(String, String)> = Vec::new();
        let mut deleted: Vec<String> = Vec::new();
        let mut ids: Vec<i64> = Vec::new();

        for item in &unsynced {
            // For cross-volume move, wait until source is actually removed (ItemStatus::Done)
            if summary.op == TransferOp::Move && item.status != ItemStatus::Done {
                continue;
            }
            ids.push(item.id);
            if summary.op.is_delete() {
                deleted.push(item.src_path.clone());
            } else {
                pairs.push((item.src_path.clone(), item.dst_path.clone()));
            }
        }

        if pairs.is_empty() && deleted.is_empty() && !finished {
            return;
        }

        if !ids.is_empty() {
            if let Ok(mut db) = self.db.lock() {
                let _ = db.mark_items_db_synced(&ids);
            }
        }

        let batch = SyncBatch {
            job_id: summary.job_id.clone(),
            op: summary.op,
            pairs,
            deleted,
            finished,
        };

        if (!batch.pairs.is_empty() || !batch.deleted.is_empty()) && self.sync_cb.is_some() {
            if let Some(ref cb) = self.sync_cb {
                cb(&batch);
            }
        }

        self.emit(WorkerEvent::BatchSynced { batch });
    }

    fn notify_completion(&self, summary: &TransferJobSummary) {
        if summary.total_files == 0 && summary.done_files == 0 {
            return;
        }
        // Only send OS notification if operation took noticeable time (>= 4s) or had errors
        let elapsed = summary
            .finished_at
            .unwrap_or(0)
            .saturating_sub(summary.started_at.unwrap_or(0));
        if elapsed < 4 && summary.failed_files == 0 {
            return;
        }
        let op_label = match summary.op {
            TransferOp::Copy => "Copy",
            TransferOp::Move => "Move",
            TransferOp::Duplicate => "Duplicate",
            TransferOp::Delete | TransferOp::DeletePermanent => "Delete",
        };
        let body = if summary.failed_files > 0 {
            format!(
                "{op_label} finished with {} error(s): {} file(s) processed",
                summary.failed_files, summary.done_files
            )
        } else {
            format!(
                "{op_label} complete: {} file(s) ({})",
                summary.done_files,
                human_bytes(summary.done_bytes)
            )
        };
        send_os_notification("WaxLab DJ Transfer", &body);
    }

    fn update_item(&self, item_id: i64, status: ItemStatus, err: Option<&str>) -> Result<(), Error> {
        let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
        db.update_item_status(item_id, status, err)
    }

    fn update_item_dst(&self, item_id: i64, dst_path: &str) -> Result<(), Error> {
        let mut db = self.db.lock().map_err(|_| anyhow!("DB lock poisoned"))?;
        db.update_item_dst_path(item_id, dst_path)
    }

    fn save_and_emit(&self, summary: &TransferJobSummary) {
        let latest = if let Ok(mut db) = self.db.lock() {
            let _ = db.update_job_summary(summary);
            db.get_job(&summary.job_id).ok().flatten()
        } else {
            None
        };
        self.emit(WorkerEvent::JobUpdated {
            job: latest.unwrap_or_else(|| summary.clone()),
        });
    }
}

enum FileCopyOutcome {
    Copied,
    Paused,
    Cancelled,
}

fn is_fast_lane_request(req: &CreateJobRequest) -> bool {
    if req.op.is_delete() || req.sources.is_empty() || req.sources.len() > 25 {
        return false;
    }
    let mut total_bytes: u64 = 0;
    for src in &req.sources {
        let Ok(meta) = fs::symlink_metadata(src) else {
            return false;
        };
        if meta.is_dir() {
            return false;
        }
        total_bytes = total_bytes.saturating_add(meta.len());
        if total_bytes > FAST_LANE_MAX_BYTES {
            return false;
        }
    }
    true
}
