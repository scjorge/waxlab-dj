use anyhow::{anyhow, Error};
use log::{info, warn};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, BufReader};
use tokio::sync::{broadcast, mpsc, Notify};
use waxlab_worker::{write_line, Endpoint};

use crate::db::TransferDb;
use crate::engine::{SyncCallback, TransferEngine};
use crate::types::{CreateJobRequest, IpcRequest, TransferJobSummary, WorkerEvent};

/// The transfer worker's lock, socket and pipe in `app_data_dir`. The name is what older builds
/// use, so the window still finds a worker they started.
pub fn transfer_endpoint(app_data_dir: &Path) -> Endpoint {
    Endpoint::new(app_data_dir, "transfer")
}

/// Start the detached transfer worker (this executable with `--transfer-worker`)
fn spawn_detached_worker() -> Result<(), Error> {
    Ok(waxlab_worker::spawn_detached("--transfer-worker", "transfer")?)
}

async fn handle_ipc_connection<S>(
    stream: S,
    engine: Arc<TransferEngine>,
    subscribers: Arc<AtomicUsize>,
    shutdown_notify: Arc<Notify>,
) where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (read_half, mut write_half) = tokio::io::split(stream);
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    match reader.read_line(&mut line).await {
        Ok(0) | Err(_) => return,
        Ok(_) => {}
    }

    let req: IpcRequest = match serde_json::from_str(line.trim()) {
        Ok(r) => r,
        Err(e) => {
            let err = WorkerEvent::Error {
                message: format!("Invalid IPC request: {e}"),
            };
            let _ = write_line(&mut write_half, &err).await;
            return;
        }
    };

    if matches!(req, IpcRequest::Subscribe) {
        subscribers.fetch_add(1, Ordering::SeqCst);
        let mut rx = engine.subscribe();
        let snapshot = WorkerEvent::Snapshot {
            jobs: engine.list_jobs().unwrap_or_default(),
        };
        if write_line(&mut write_half, &snapshot).await.is_err() {
            subscribers.fetch_sub(1, Ordering::SeqCst);
            return;
        }
        loop {
            tokio::select! {
                ev_res = rx.recv() => {
                    match ev_res {
                        Ok(ev) => {
                            if write_line(&mut write_half, &ev).await.is_err() {
                                break;
                            }
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => {
                            let snap = WorkerEvent::Snapshot {
                                jobs: engine.list_jobs().unwrap_or_default(),
                            };
                            if write_line(&mut write_half, &snap).await.is_err() {
                                break;
                            }
                        }
                        Err(broadcast::error::RecvError::Closed) => break,
                    }
                }
                _ = tokio::time::sleep(Duration::from_secs(15)) => {
                    let ping = WorkerEvent::Ack {
                        job_id: None,
                        ok: true,
                        message: Some("keepalive".to_string()),
                    };
                    if write_line(&mut write_half, &ping).await.is_err() {
                        break;
                    }
                }
            }
        }
        subscribers.fetch_sub(1, Ordering::SeqCst);
        return;
    }

    let resp = process_request(req, &engine, &shutdown_notify);
    let _ = write_line(&mut write_half, &resp).await;
}

/// The answer to a request that only acts: an acknowledgement, or the error
fn ack(job_id: Option<String>, result: Result<impl Sized, Error>) -> WorkerEvent {
    match result {
        Ok(_) => WorkerEvent::Ack {
            job_id,
            ok: true,
            message: None,
        },
        Err(e) => WorkerEvent::Error { message: e.to_string() },
    }
}

fn process_request(req: IpcRequest, engine: &Arc<TransferEngine>, shutdown_notify: &Arc<Notify>) -> WorkerEvent {
    match req {
        IpcRequest::SubmitJob { request } => match engine.submit_job(request) {
            Ok(job) => WorkerEvent::JobUpdated { job },
            Err(e) => WorkerEvent::Error { message: e.to_string() },
        },
        IpcRequest::ListJobs => match engine.list_jobs() {
            Ok(jobs) => WorkerEvent::Snapshot { jobs },
            Err(e) => WorkerEvent::Error { message: e.to_string() },
        },
        IpcRequest::PauseJob { job_id } => {
            let r = engine.pause_job(&job_id);
            ack(Some(job_id), r)
        }
        IpcRequest::ResumeJob { job_id } => {
            let r = engine.resume_job(&job_id);
            ack(Some(job_id), r)
        }
        IpcRequest::CancelJob {
            job_id,
            cleanup_partial,
        } => {
            let r = engine.cancel_job(&job_id, cleanup_partial);
            ack(Some(job_id), r)
        }
        IpcRequest::RetryFailed { job_id } => {
            let r = engine.retry_failed(&job_id);
            ack(Some(job_id), r)
        }
        IpcRequest::PrioritizeJob { job_id } => {
            let r = engine.prioritize_job(&job_id);
            ack(Some(job_id), r)
        }
        IpcRequest::DismissJob { job_id } => {
            let r = engine.dismiss_job(&job_id);
            ack(Some(job_id), r)
        }
        IpcRequest::ClearFinished => ack(None, engine.clear_finished()),
        IpcRequest::MarkUiSynced { job_id } => {
            let r = engine.mark_ui_synced(&job_id);
            ack(Some(job_id), r)
        }
        IpcRequest::Ping => WorkerEvent::Ack {
            job_id: None,
            ok: true,
            message: Some(format!("pong:{}", waxlab_shared::COMMIT)),
        },
        IpcRequest::ShutdownIfIdle => {
            let idle = engine.active_count() == 0;
            if idle {
                shutdown_notify.notify_waiters();
            }
            WorkerEvent::Ack {
                job_id: None,
                ok: idle,
                message: Some(if idle { "shutting_down" } else { "busy" }.to_string()),
            }
        }
        IpcRequest::Subscribe => ack(None, Ok::<(), Error>(())),
    }
}

/// Entrypoint for `--transfer-worker` detached background daemon.
pub fn run_worker(app_data_dir: Option<PathBuf>, sync_cb: Option<SyncCallback>) -> Result<(), Error> {
    let base_dir = match app_data_dir {
        Some(p) => p,
        None => TransferDb::default_base_dir()?,
    };

    let endpoint = transfer_endpoint(&base_dir);
    let Some(_lock_guard) = endpoint.acquire_lock()? else {
        info!("Transfer worker already running; exiting duplicate instance.");
        return Ok(());
    };

    let mut db = TransferDb::open_at(&base_dir)?;
    let interrupted = db.mark_stale_running_as_interrupted()?;
    if !interrupted.is_empty() {
        warn!(
            "Marked {} stale transfer job(s) as interrupted after previous shutdown: {:?}",
            interrupted.len(),
            interrupted
        );
    }
    let _ = db.prune_all_terminal_items();
    let _ = db.prune_old_finished_jobs(waxlab_shared::LOG_RETENTION_DAYS, 50);
    db.reclaim_space();

    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;

    rt.block_on(async move {
        let (engine, _rx) = TransferEngine::new(db, sync_cb);
        let subscribers = Arc::new(AtomicUsize::new(0));
        let shutdown_notify = Arc::new(Notify::new());

        // Exits after 60s when no jobs are active and no UI bridge is connected
        {
            let engine = Arc::clone(&engine);
            let subscribers = Arc::clone(&subscribers);
            waxlab_worker::spawn_idle_watchdog(
                "transfer",
                Duration::from_secs(5),
                move || {
                    engine.active_count() == 0
                        && subscribers.load(Ordering::SeqCst) == 0
                        && engine.idle_duration() >= Duration::from_secs(60)
                },
                Arc::clone(&shutdown_notify),
            );
        }
        waxlab_worker::spawn_signal_handler(Arc::clone(&shutdown_notify));

        {
            let engine = Arc::clone(&engine);
            let subscribers = Arc::clone(&subscribers);
            let notify = Arc::clone(&shutdown_notify);
            endpoint
                .serve(Arc::clone(&shutdown_notify), move |conn| {
                    handle_ipc_connection(conn, Arc::clone(&engine), Arc::clone(&subscribers), Arc::clone(&notify))
                })
                .await?;
        }

        // Gracefully pause any active jobs before exiting
        if engine.active_count() > 0 {
            info!("Pausing active transfers before worker exit...");
            engine.pause_all_active_for_shutdown();
            let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
            while engine.active_count() > 0 && tokio::time::Instant::now() < deadline {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            let _ = engine.mark_stale_interrupted();
        }

        Ok::<(), Error>(())
    })
}

/// Bridge used inside `waxlab-ui` to communicate with the detached transfer worker
/// and broadcast live worker events to WebSocket clients.
pub struct TransferBridge {
    app_data_dir: PathBuf,
    events_tx: broadcast::Sender<WorkerEvent>,
    wake_sub_tx: mpsc::UnboundedSender<()>,
    allow_spawn: bool,
}

impl TransferBridge {
    pub fn new_default() -> Result<Arc<Self>, Error> {
        let base = TransferDb::default_base_dir()?;
        Ok(Self::new_at(base, true))
    }

    /// Whether this bridge starts the detached worker (the current executable) when none runs
    pub fn spawns_worker(&self) -> bool {
        self.allow_spawn
    }

    pub fn new_at(app_data_dir: PathBuf, allow_spawn: bool) -> Arc<Self> {
        // Detect interrupted jobs from power loss / crash right on startup if no worker is alive
        if !transfer_endpoint(&app_data_dir).is_running() {
            if let Ok(mut db) = TransferDb::open_at(&app_data_dir) {
                let _ = db.mark_stale_running_as_interrupted();
            }
        }

        let (events_tx, _) = broadcast::channel(512);
        let (wake_sub_tx, mut wake_sub_rx) = mpsc::unbounded_channel::<()>();

        let bridge = Arc::new(Self {
            app_data_dir: app_data_dir.clone(),
            events_tx: events_tx.clone(),
            wake_sub_tx: wake_sub_tx.clone(),
            allow_spawn,
        });

        // Pre-warm the detached worker silently in background (and upgrade idle worker from older build)
        if allow_spawn {
            let pre_dir = app_data_dir.clone();
            let pre_wake = wake_sub_tx;
            tokio::spawn(async move {
                let pre_dir_check = pre_dir.clone();
                let already = tokio::task::spawn_blocking(move || transfer_endpoint(&pre_dir_check).is_running())
                    .await
                    .unwrap_or(false);
                if !already {
                    let _ = tokio::task::spawn_blocking(spawn_detached_worker).await;
                    let _ = pre_wake.send(());
                    return;
                }
                let expected_pong = format!("pong:{}", waxlab_shared::COMMIT);
                if let Ok(WorkerEvent::Ack { message: Some(msg), .. }) =
                    Self::send_ipc_once(&pre_dir, IpcRequest::Ping).await
                {
                    if msg != expected_pong {
                        if let Ok(WorkerEvent::Ack { ok: true, .. }) =
                            Self::send_ipc_once(&pre_dir, IpcRequest::ShutdownIfIdle).await
                        {
                            tokio::time::sleep(Duration::from_millis(150)).await;
                            let _ = tokio::task::spawn_blocking(spawn_detached_worker).await;
                            let _ = pre_wake.send(());
                        }
                    }
                }
            });
        }

        // Background subscriber loop: whenever a worker is alive, stream its live events
        let b_dir = app_data_dir;
        let b_tx = events_tx;
        tokio::spawn(async move {
            let mut fast_retries: u8 = if allow_spawn { 40 } else { 0 };
            loop {
                let connected_res = transfer_endpoint(&b_dir).connect().await;
                if let Ok(stream) = connected_res {
                    fast_retries = 0;
                    let (read_half, mut write_half) = tokio::io::split(stream);
                    if write_line(&mut write_half, &IpcRequest::Subscribe).await.is_ok() {
                        let mut reader = BufReader::new(read_half);
                        let mut line = String::new();
                        loop {
                            line.clear();
                            match reader.read_line(&mut line).await {
                                Ok(0) | Err(_) => break,
                                Ok(_) => {
                                    if let Ok(ev) = serde_json::from_str::<WorkerEvent>(line.trim()) {
                                        if !matches!(
                                            ev,
                                            WorkerEvent::Ack {
                                                message: Some(ref m),
                                                ..
                                            } if m == "keepalive"
                                        ) {
                                            let _ = b_tx.send(ev);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                let sleep_ms = if fast_retries > 0 {
                    fast_retries -= 1;
                    50
                } else {
                    800
                };

                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_millis(sleep_ms)) => {}
                    msg = wake_sub_rx.recv() => {
                        if msg.is_some() {
                            fast_retries = 40;
                        }
                    }
                }
            }
        });

        bridge
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WorkerEvent> {
        self.events_tx.subscribe()
    }

    pub fn list_jobs(&self) -> Result<Vec<TransferJobSummary>, Error> {
        if !self.worker_running() {
            if let Ok(mut db) = TransferDb::open_at(&self.app_data_dir) {
                let _ = db.mark_stale_running_as_interrupted();
                return db.list_jobs();
            }
        }
        let db = TransferDb::open_at(&self.app_data_dir)?;
        db.list_jobs()
    }

    pub async fn submit_job(&self, request: CreateJobRequest) -> Result<TransferJobSummary, Error> {
        match self.send_to_worker(IpcRequest::SubmitJob { request }).await? {
            WorkerEvent::JobUpdated { job } => {
                let _ = self.events_tx.send(WorkerEvent::JobUpdated { job: job.clone() });
                Ok(job)
            }
            WorkerEvent::Error { message } => Err(anyhow!(message)),
            _ => Err(anyhow!("Unexpected response from transfer worker")),
        }
    }

    pub async fn pause_job(&self, job_id: &str) -> Result<(), Error> {
        if !self.worker_running() {
            return Ok(());
        }
        match self
            .send_to_worker_no_spawn(IpcRequest::PauseJob {
                job_id: job_id.to_string(),
            })
            .await?
        {
            WorkerEvent::Error { message } => Err(anyhow!(message)),
            _ => Ok(()),
        }
    }

    pub async fn resume_job(&self, job_id: &str) -> Result<(), Error> {
        match self
            .send_to_worker(IpcRequest::ResumeJob {
                job_id: job_id.to_string(),
            })
            .await?
        {
            WorkerEvent::Error { message } => Err(anyhow!(message)),
            _ => Ok(()),
        }
    }

    pub async fn cancel_job(&self, job_id: &str, cleanup_partial: bool) -> Result<(), Error> {
        match self
            .send_to_worker(IpcRequest::CancelJob {
                job_id: job_id.to_string(),
                cleanup_partial,
            })
            .await?
        {
            WorkerEvent::Error { message } => Err(anyhow!(message)),
            _ => Ok(()),
        }
    }

    pub async fn retry_failed(&self, job_id: &str) -> Result<(), Error> {
        match self
            .send_to_worker(IpcRequest::RetryFailed {
                job_id: job_id.to_string(),
            })
            .await?
        {
            WorkerEvent::Error { message } => Err(anyhow!(message)),
            _ => Ok(()),
        }
    }

    pub async fn prioritize_job(&self, job_id: &str) -> Result<(), Error> {
        match self
            .send_to_worker(IpcRequest::PrioritizeJob {
                job_id: job_id.to_string(),
            })
            .await?
        {
            WorkerEvent::Error { message } => Err(anyhow!(message)),
            _ => Ok(()),
        }
    }

    pub async fn dismiss_job(&self, job_id: &str) -> Result<(), Error> {
        if self.worker_running() {
            match self
                .send_to_worker_no_spawn(IpcRequest::DismissJob {
                    job_id: job_id.to_string(),
                })
                .await?
            {
                WorkerEvent::Error { message } => return Err(anyhow!(message)),
                _ => return Ok(()),
            }
        }
        let mut db = TransferDb::open_at(&self.app_data_dir)?;
        db.delete_job(job_id)?;
        let _ = self.events_tx.send(WorkerEvent::JobRemoved {
            job_id: job_id.to_string(),
        });
        Ok(())
    }

    pub async fn clear_finished(&self) -> Result<(), Error> {
        if self.worker_running() {
            match self.send_to_worker_no_spawn(IpcRequest::ClearFinished).await? {
                WorkerEvent::Error { message } => return Err(anyhow!(message)),
                _ => return Ok(()),
            }
        }
        let mut db = TransferDb::open_at(&self.app_data_dir)?;
        let ids = db.clear_finished_jobs()?;
        for id in ids {
            let _ = self.events_tx.send(WorkerEvent::JobRemoved { job_id: id });
        }
        Ok(())
    }

    pub async fn mark_ui_synced(&self, job_id: &str) -> Result<(), Error> {
        if self.worker_running() {
            let _ = self
                .send_to_worker_no_spawn(IpcRequest::MarkUiSynced {
                    job_id: job_id.to_string(),
                })
                .await;
            return Ok(());
        }
        let mut db = TransferDb::open_at(&self.app_data_dir)?;
        db.mark_ui_synced(job_id)?;
        Ok(())
    }

    /// Best-effort synchronous shutdown of an idle worker when the main app closes.
    pub fn shutdown_worker_if_idle(&self) {
        if !self.worker_running() {
            return;
        }
        let dir = self.app_data_dir.clone();
        // Run on a dedicated OS thread so calling from inside an existing Tokio runtime never panics
        let _ = std::thread::spawn(move || {
            if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() {
                rt.block_on(async move {
                    let _ = tokio::time::timeout(
                        Duration::from_millis(350),
                        Self::send_ipc_once(&dir, IpcRequest::ShutdownIfIdle),
                    )
                    .await;
                });
            }
        })
        .join();
    }

    async fn send_to_worker(&self, req: IpcRequest) -> Result<WorkerEvent, Error> {
        // Fast path: try connecting directly without extra flock syscalls
        if let Ok(resp) = Self::send_ipc_once(&self.app_data_dir, req.clone()).await {
            let _ = self.wake_sub_tx.send(());
            return Ok(resp);
        }

        if !self.worker_running() {
            if !self.allow_spawn {
                return Err(anyhow!("Transfer worker not running"));
            }
            spawn_detached_worker()?;
            let _ = self.wake_sub_tx.send(());
        }

        // Wait up to 6 seconds for detached worker socket to come online (cold-start safe)
        let deadline = tokio::time::Instant::now() + Duration::from_secs(6);
        loop {
            match Self::send_ipc_once(&self.app_data_dir, req.clone()).await {
                Ok(resp) => {
                    let _ = self.wake_sub_tx.send(());
                    return Ok(resp);
                }
                Err(e) => {
                    if tokio::time::Instant::now() >= deadline {
                        return Err(anyhow!("Timed out connecting to transfer worker: {e}"));
                    }
                    tokio::time::sleep(Duration::from_millis(40)).await;
                }
            }
        }
    }

    async fn send_to_worker_no_spawn(&self, req: IpcRequest) -> Result<WorkerEvent, Error> {
        Self::send_ipc_once(&self.app_data_dir, req).await
    }

    fn worker_running(&self) -> bool {
        transfer_endpoint(&self.app_data_dir).is_running()
    }

    async fn send_ipc_once(app_data_dir: &Path, req: IpcRequest) -> Result<WorkerEvent, Error> {
        Ok(transfer_endpoint(app_data_dir).request(&req).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{temp_dir, wait_terminal};
    use crate::JobStatus;

    fn ask(engine: &Arc<TransferEngine>, req: IpcRequest) -> WorkerEvent {
        process_request(req, engine, &Arc::new(Notify::new()))
    }

    fn acked(ev: &WorkerEvent) -> bool {
        matches!(ev, WorkerEvent::Ack { ok: true, .. })
    }

    /// With no worker running (and none allowed to start, as in a read-only view), the bridge reads
    /// and tidies the job list straight from the database: a job left running by a worker that died
    /// shows as interrupted, finished jobs can be dismissed or cleared, and whatever needs the
    /// worker is refused instead of starting one
    #[tokio::test]
    async fn without_a_worker_the_bridge_works_on_the_database() {
        let root = temp_dir("bridge_no_worker");
        let app_data = root.join("app_data");
        let src = root.join("a.wav");
        std::fs::write(&src, b"audio").unwrap();
        let job_with = |id: &str, status: JobStatus| {
            let mut job = crate::tests::paused_job(id, crate::TransferOp::Copy, &[&src], &root);
            job.status = status;
            job
        };
        {
            let mut db = TransferDb::open_at(&app_data).unwrap();
            for (id, status) in [
                ("died", JobStatus::Running),
                ("done", JobStatus::Completed),
                ("old", JobStatus::Cancelled),
            ] {
                db.insert_job(&job_with(id, status)).unwrap();
            }
        }
        let bridge = TransferBridge::new_at(app_data.clone(), false);
        let mut events = bridge.subscribe();
        let status = |id: &str| {
            bridge
                .list_jobs()
                .unwrap()
                .into_iter()
                .find(|j| j.job_id == id)
                .map(|j| j.status)
        };
        assert_eq!(status("died"), Some(JobStatus::Interrupted));

        bridge.mark_ui_synced("done").await.unwrap();
        assert!(bridge
            .list_jobs()
            .unwrap()
            .iter()
            .any(|j| j.job_id == "done" && j.ui_synced));
        bridge.pause_job("died").await.unwrap();
        for refused in [
            bridge.resume_job("died").await,
            bridge.cancel_job("died", false).await,
            bridge.retry_failed("died").await,
            bridge.prioritize_job("died").await,
        ] {
            assert!(refused.is_err());
        }
        assert_eq!(status("died"), Some(JobStatus::Interrupted));

        bridge.dismiss_job("old").await.unwrap();
        bridge.clear_finished().await.unwrap();
        let left: Vec<String> = bridge.list_jobs().unwrap().into_iter().map(|j| j.job_id).collect();
        assert_eq!(left, vec!["died".to_string()]);
        let mut removed = Vec::new();
        while let Ok(WorkerEvent::JobRemoved { job_id }) = events.try_recv() {
            removed.push(job_id);
        }
        assert_eq!(removed, vec!["old".to_string(), "done".to_string()]);
        assert!(!bridge.worker_running());
        assert!(src.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn every_request_gets_its_answer() {
        let root = temp_dir("ipc_requests");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join("dst")).unwrap();
        std::fs::write(root.join("src/a.wav"), b"audio").unwrap();
        let (engine, _rx) = TransferEngine::new(crate::TransferDb::open_at(&root.join("app_data")).unwrap(), None);

        let WorkerEvent::JobUpdated { job } = ask(
            &engine,
            IpcRequest::SubmitJob {
                request: crate::CreateJobRequest {
                    op: crate::TransferOp::Copy,
                    sources: vec![root.join("src/a.wav")],
                    dest_dir: Some(root.join("dst")),
                    pane_id: None,
                    options: Default::default(),
                },
            },
        ) else {
            panic!("no job");
        };
        wait_terminal(&engine, &job.job_id).await;
        assert!(matches!(ask(&engine, IpcRequest::ListJobs), WorkerEvent::Snapshot { jobs } if jobs.len() == 1));
        assert!(acked(&ask(
            &engine,
            IpcRequest::MarkUiSynced {
                job_id: job.job_id.clone()
            }
        )));
        assert!(acked(&ask(&engine, IpcRequest::Subscribe)));
        assert!(
            matches!(ask(&engine, IpcRequest::Ping), WorkerEvent::Ack { message: Some(m), .. } if m.starts_with("pong:"))
        );
        // The job's task counts itself out just after the job is marked finished
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while engine.active_count() > 0 && std::time::Instant::now() < deadline {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(matches!(
            ask(&engine, IpcRequest::ShutdownIfIdle),
            WorkerEvent::Ack { ok: true, message: Some(m), .. } if m == "shutting_down"
        ));

        // A finished job: it cannot be resumed, retried or put first; it can be cleared
        let id = || job.job_id.clone();
        for req in [
            IpcRequest::ResumeJob { job_id: id() },
            IpcRequest::RetryFailed { job_id: id() },
            IpcRequest::PrioritizeJob { job_id: id() },
        ] {
            assert!(matches!(ask(&engine, req), WorkerEvent::Error { .. }));
        }
        assert!(acked(&ask(&engine, IpcRequest::PauseJob { job_id: id() })));
        assert!(acked(&ask(
            &engine,
            IpcRequest::CancelJob {
                job_id: "gone".into(),
                cleanup_partial: true
            }
        )));
        assert!(acked(&ask(&engine, IpcRequest::ClearFinished)));
        assert!(acked(&ask(&engine, IpcRequest::DismissJob { job_id: id() })));
        assert!(matches!(ask(&engine, IpcRequest::ListJobs), WorkerEvent::Snapshot { jobs } if jobs.is_empty()));
        assert_eq!(std::fs::read(root.join("dst/a.wav")).unwrap(), b"audio");
        assert!(matches!(
            ask(
                &engine,
                IpcRequest::SubmitJob {
                    request: crate::CreateJobRequest {
                        op: crate::TransferOp::Copy,
                        sources: vec![],
                        dest_dir: None,
                        pane_id: None,
                        options: Default::default(),
                    },
                },
            ),
            WorkerEvent::Error { .. } | WorkerEvent::JobUpdated { .. }
        ));
        let _ = std::fs::remove_dir_all(&root);
    }
}
