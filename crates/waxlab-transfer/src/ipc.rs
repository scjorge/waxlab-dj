use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use anyhow::{anyhow, Error};
use log::{info, warn};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{broadcast, mpsc, Notify};

use crate::db::TransferDb;
use crate::engine::{SyncCallback, TransferEngine};
use crate::fs_utils::{acquire_worker_lock, is_worker_lock_held, spawn_detached_worker};
use crate::types::{CreateJobRequest, IpcRequest, TransferJobSummary, WorkerEvent};

#[cfg(unix)]
fn socket_path(app_data_dir: &Path) -> PathBuf {
    let candidate = app_data_dir.join("transfer.sock");
    if candidate.as_os_str().len() <= 95 {
        return candidate;
    }
    let mut hasher = Sha256::new();
    hasher.update(app_data_dir.to_string_lossy().as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    PathBuf::from(format!("/tmp/waxlab-dj-transfer-{}.sock", &hex[..16]))
}

#[cfg(windows)]
fn pipe_name(app_data_dir: &Path) -> String {
    let mut hasher = Sha256::new();
    hasher.update(app_data_dir.to_string_lossy().as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    format!(r"\\.\pipe\waxlab-dj-transfer-{}", &hex[..16])
}

#[cfg(unix)]
async fn connect_ipc(app_data_dir: &Path) -> Result<tokio::net::UnixStream, Error> {
    let sock = socket_path(app_data_dir);
    let stream = tokio::net::UnixStream::connect(&sock).await?;
    Ok(stream)
}

#[cfg(windows)]
async fn connect_ipc(
    app_data_dir: &Path,
) -> Result<tokio::net::windows::named_pipe::NamedPipeClient, Error> {
    use tokio::net::windows::named_pipe::ClientOptions;
    let name = pipe_name(app_data_dir);
    for attempt in 0..20 {
        match ClientOptions::new().open(&name) {
            Ok(client) => return Ok(client),
            Err(e) if e.raw_os_error() == Some(231) && attempt < 19 => {
                // ERROR_PIPE_BUSY: wait briefly for next server instance
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!()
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
            if let Ok(s) = serde_json::to_string(&err) {
                let _ = write_half.write_all(format!("{s}\n").as_bytes()).await;
            }
            return;
        }
    };

    if matches!(req, IpcRequest::Subscribe) {
        subscribers.fetch_add(1, Ordering::SeqCst);
        let mut rx = engine.subscribe();
        let snapshot = WorkerEvent::Snapshot {
            jobs: engine.list_jobs().unwrap_or_default(),
        };
        if let Ok(s) = serde_json::to_string(&snapshot) {
            if write_half.write_all(format!("{s}\n").as_bytes()).await.is_err() {
                subscribers.fetch_sub(1, Ordering::SeqCst);
                return;
            }
        }
        loop {
            tokio::select! {
                ev_res = rx.recv() => {
                    match ev_res {
                        Ok(ev) => {
                            if let Ok(s) = serde_json::to_string(&ev) {
                                if write_half.write_all(format!("{s}\n").as_bytes()).await.is_err() {
                                    break;
                                }
                            }
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => {
                            let snap = WorkerEvent::Snapshot {
                                jobs: engine.list_jobs().unwrap_or_default(),
                            };
                            if let Ok(s) = serde_json::to_string(&snap) {
                                if write_half.write_all(format!("{s}\n").as_bytes()).await.is_err() {
                                    break;
                                }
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
                    if let Ok(s) = serde_json::to_string(&ping) {
                        if write_half.write_all(format!("{s}\n").as_bytes()).await.is_err() {
                            break;
                        }
                    }
                }
            }
        }
        subscribers.fetch_sub(1, Ordering::SeqCst);
        return;
    }

    let resp = process_request(req, &engine, &shutdown_notify);
    if let Ok(s) = serde_json::to_string(&resp) {
        let _ = write_half.write_all(format!("{s}\n").as_bytes()).await;
        let _ = write_half.flush().await;
    }
}

fn process_request(
    req: IpcRequest,
    engine: &Arc<TransferEngine>,
    shutdown_notify: &Arc<Notify>,
) -> WorkerEvent {
    match req {
        IpcRequest::SubmitJob { request } => match engine.submit_job(request) {
            Ok(job) => WorkerEvent::JobUpdated { job },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::ListJobs => match engine.list_jobs() {
            Ok(jobs) => WorkerEvent::Snapshot { jobs },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::PauseJob { job_id } => match engine.pause_job(&job_id) {
            Ok(_) => WorkerEvent::Ack {
                job_id: Some(job_id),
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::ResumeJob { job_id } => match engine.resume_job(&job_id) {
            Ok(_) => WorkerEvent::Ack {
                job_id: Some(job_id),
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::CancelJob {
            job_id,
            cleanup_partial,
        } => match engine.cancel_job(&job_id, cleanup_partial) {
            Ok(_) => WorkerEvent::Ack {
                job_id: Some(job_id),
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::RetryFailed { job_id } => match engine.retry_failed(&job_id) {
            Ok(_) => WorkerEvent::Ack {
                job_id: Some(job_id),
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::PrioritizeJob { job_id } => match engine.prioritize_job(&job_id) {
            Ok(_) => WorkerEvent::Ack {
                job_id: Some(job_id),
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::DismissJob { job_id } => match engine.dismiss_job(&job_id) {
            Ok(_) => WorkerEvent::Ack {
                job_id: Some(job_id),
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::ClearFinished => match engine.clear_finished() {
            Ok(_) => WorkerEvent::Ack {
                job_id: None,
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::MarkUiSynced { job_id } => match engine.mark_ui_synced(&job_id) {
            Ok(_) => WorkerEvent::Ack {
                job_id: Some(job_id),
                ok: true,
                message: None,
            },
            Err(e) => WorkerEvent::Error {
                message: e.to_string(),
            },
        },
        IpcRequest::Ping => WorkerEvent::Ack {
            job_id: None,
            ok: true,
            message: Some(format!("pong:{}", waxlab_shared::COMMIT)),
        },
        IpcRequest::ShutdownIfIdle => {
            if engine.active_count() == 0 {
                shutdown_notify.notify_waiters();
                WorkerEvent::Ack {
                    job_id: None,
                    ok: true,
                    message: Some("shutting_down".to_string()),
                }
            } else {
                WorkerEvent::Ack {
                    job_id: None,
                    ok: false,
                    message: Some("busy".to_string()),
                }
            }
        }
        IpcRequest::Subscribe => WorkerEvent::Ack {
            job_id: None,
            ok: true,
            message: None,
        },
    }
}

/// Entrypoint for `--transfer-worker` detached background daemon.
pub fn run_worker(app_data_dir: Option<PathBuf>, sync_cb: Option<SyncCallback>) -> Result<(), Error> {
    let base_dir = match app_data_dir {
        Some(p) => p,
        None => TransferDb::default_base_dir()?,
    };

    let Some(_lock_guard) = acquire_worker_lock(&base_dir)? else {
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

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    rt.block_on(async move {
        let (engine, _rx) = TransferEngine::new(db, sync_cb);
        let subscribers = Arc::new(AtomicUsize::new(0));
        let shutdown_notify = Arc::new(Notify::new());

        // Spawn idle watchdog: exits after 60s when no jobs are active and no UI bridge is connected
        {
            let engine = Arc::clone(&engine);
            let subscribers = Arc::clone(&subscribers);
            let shutdown_notify = Arc::clone(&shutdown_notify);
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    if engine.active_count() == 0
                        && subscribers.load(Ordering::SeqCst) == 0
                        && engine.idle_duration() >= Duration::from_secs(60)
                    {
                        info!("Transfer worker idle for 60s; exiting.");
                        shutdown_notify.notify_waiters();
                        break;
                    }
                }
            });
        }

        // Spawn OS termination signal handler
        {
            let shutdown_notify = Arc::clone(&shutdown_notify);
            tokio::spawn(async move {
                wait_for_shutdown_signal().await;
                shutdown_notify.notify_waiters();
            });
        }

        #[cfg(unix)]
        {
            let sock = socket_path(&base_dir);
            if sock.exists() {
                let _ = std::fs::remove_file(&sock);
            }
            let listener = tokio::net::UnixListener::bind(&sock)?;
            info!("Transfer worker listening on {}", sock.display());

            loop {
                tokio::select! {
                    accept_res = listener.accept() => {
                        if let Ok((stream, _)) = accept_res {
                            tokio::spawn(handle_ipc_connection(
                                stream,
                                Arc::clone(&engine),
                                Arc::clone(&subscribers),
                                Arc::clone(&shutdown_notify),
                            ));
                        }
                    }
                    _ = shutdown_notify.notified() => {
                        break;
                    }
                }
            }
            let _ = std::fs::remove_file(&sock);
        }

        #[cfg(windows)]
        {
            use tokio::net::windows::named_pipe::ServerOptions;
            let name = pipe_name(&base_dir);
            info!("Transfer worker listening on {}", name);
            let mut server = ServerOptions::new()
                .first_pipe_instance(true)
                .create(&name)?;

            loop {
                tokio::select! {
                    conn_res = server.connect() => {
                        if conn_res.is_ok() {
                            let connected = server;
                            server = ServerOptions::new().create(&name)?;
                            tokio::spawn(handle_ipc_connection(
                                connected,
                                Arc::clone(&engine),
                                Arc::clone(&subscribers),
                                Arc::clone(&shutdown_notify),
                            ));
                        }
                    }
                    _ = shutdown_notify.notified() => {
                        break;
                    }
                }
            }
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

async fn wait_for_shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigterm = signal(SignalKind::terminate()).ok();
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = async {
                if let Some(ref mut s) = sigterm {
                    let _ = s.recv().await;
                } else {
                    std::future::pending::<()>().await;
                }
            } => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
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

    pub fn new_at(app_data_dir: PathBuf, allow_spawn: bool) -> Arc<Self> {
        // Detect interrupted jobs from power loss / crash right on startup if no worker is alive
        if !is_worker_lock_held(&app_data_dir) {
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
                let already = tokio::task::spawn_blocking(move || is_worker_lock_held(&pre_dir_check))
                    .await
                    .unwrap_or(false);
                if !already {
                    let _ = tokio::task::spawn_blocking(spawn_detached_worker).await;
                    let _ = pre_wake.send(());
                    return;
                }
                let expected_pong = format!("pong:{}", waxlab_shared::COMMIT);
                if let Ok(WorkerEvent::Ack {
                    message: Some(msg), ..
                }) = Self::send_ipc_once(&pre_dir, IpcRequest::Ping).await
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
                let connected_res = connect_ipc(&b_dir).await;
                if let Ok(stream) = connected_res {
                    fast_retries = 0;
                    let (read_half, mut write_half) = tokio::io::split(stream);
                    if let Ok(sub_json) = serde_json::to_string(&IpcRequest::Subscribe) {
                        if write_half
                            .write_all(format!("{sub_json}\n").as_bytes())
                            .await
                            .is_ok()
                        {
                            let mut reader = BufReader::new(read_half);
                            let mut line = String::new();
                            loop {
                                line.clear();
                                match reader.read_line(&mut line).await {
                                    Ok(0) | Err(_) => break,
                                    Ok(_) => {
                                        if let Ok(ev) =
                                            serde_json::from_str::<WorkerEvent>(line.trim())
                                        {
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
        if !is_worker_lock_held(&self.app_data_dir) {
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
        if !is_worker_lock_held(&self.app_data_dir) {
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
        if is_worker_lock_held(&self.app_data_dir) {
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
        if is_worker_lock_held(&self.app_data_dir) {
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
        if is_worker_lock_held(&self.app_data_dir) {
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
        if !is_worker_lock_held(&self.app_data_dir) {
            return;
        }
        let dir = self.app_data_dir.clone();
        // Run on a dedicated OS thread so calling from inside an existing Tokio runtime never panics
        let _ = std::thread::spawn(move || {
            if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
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

        if !is_worker_lock_held(&self.app_data_dir) {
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

    async fn send_ipc_once(app_data_dir: &Path, req: IpcRequest) -> Result<WorkerEvent, Error> {
        let stream = connect_ipc(app_data_dir).await?;
        let (read_half, mut write_half) = tokio::io::split(stream);
        let payload = serde_json::to_string(&req)?;
        write_half.write_all(format!("{payload}\n").as_bytes()).await?;
        write_half.flush().await?;

        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        if line.trim().is_empty() {
            return Err(anyhow!("Empty response from transfer worker"));
        }
        let ev: WorkerEvent = serde_json::from_str(line.trim())?;
        Ok(ev)
    }
}
