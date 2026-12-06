//! Detached background worker processes (ADR 002): what the transfer worker and the tools worker
//! share.
//!
//! A worker is the app's own executable started with a flag (`--transfer-worker`, …), detached
//! from the window. An [`Endpoint`] names it inside the app data folder and gives:
//! - a single-instance lock (`<name>.lock`, kernel-enforced, released if the process dies);
//! - a local socket (`<name>.sock`, or a named pipe on Windows) carrying one JSON message per line;
//! - the accept loop for the worker side and one-shot requests for the window side.
//!
//! What a worker does with each connection (its requests, events and jobs) stays in its own crate.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use log::info;
use serde::{de::DeserializeOwned, Serialize};
use std::fs::{File, OpenOptions};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::Notify;

#[derive(Debug, thiserror::Error)]
pub enum WorkerError {
    #[error("worker connection: {0}")]
    Io(#[from] std::io::Error),
    #[error("worker message: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Fs(#[from] waxlab_fs::FsError),
    #[error("empty response from the {0} worker")]
    EmptyResponse(&'static str),
    #[error("cannot start the {0} worker: {1}")]
    Spawn(&'static str, std::io::Error),
}

pub type WorkerResult<T> = Result<T, WorkerError>;

/// Any connection a worker or its client reads and writes: a Unix socket, or either end of a
/// Windows named pipe
pub trait Conn: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Conn for T {}
pub type BoxConn = Box<dyn Conn>;

/// Held while this process is the one running worker; the lock is released when dropped or when
/// the process dies
pub struct LockGuard {
    _file: File,
}

/// Where one worker lives: its name (`transfer`, `tools`) inside an app data folder
#[derive(Debug, Clone)]
pub struct Endpoint {
    dir: PathBuf,
    name: &'static str,
}

impl Endpoint {
    pub fn new(dir: impl Into<PathBuf>, name: &'static str) -> Endpoint {
        Endpoint { dir: dir.into(), name }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn lock_path(&self) -> PathBuf {
        self.dir.join(format!("{}.lock", self.name))
    }

    /// A short hash of the folder, for names that must be global (pipes, the long-path socket)
    fn dir_hash(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(self.dir.to_string_lossy().as_bytes());
        let hex = format!("{:x}", hasher.finalize());
        hex[..16].to_string()
    }

    /// `<dir>/<name>.sock`, or a fixed-length path in `/tmp` when that one is too long for a Unix
    /// socket address (about 104 bytes on macOS)
    #[cfg(unix)]
    pub fn socket_path(&self) -> PathBuf {
        let candidate = self.dir.join(format!("{}.sock", self.name));
        if candidate.as_os_str().len() <= 95 {
            return candidate;
        }
        PathBuf::from(format!("/tmp/waxlab-dj-{}-{}.sock", self.name, self.dir_hash()))
    }

    #[cfg(windows)]
    pub fn pipe_name(&self) -> String {
        format!(r"\\.\pipe\waxlab-dj-{}-{}", self.name, self.dir_hash())
    }

    /// Take the single-instance lock without waiting: `None` when another process holds it
    pub fn acquire_lock(&self) -> WorkerResult<Option<LockGuard>> {
        waxlab_fs::create_dir_all(waxlab_fs::real(), &self.dir)?;
        let path = self.lock_path();
        #[cfg(unix)]
        {
            use std::os::unix::io::AsRawFd;
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&path)?;
            // SAFETY: a plain syscall on a descriptor this function owns
            let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            if rc != 0 {
                return Ok(None);
            }
            Ok(Some(LockGuard { _file: file }))
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            match OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .share_mode(0)
                .open(&path)
            {
                Ok(file) => Ok(Some(LockGuard { _file: file })),
                Err(e) if e.raw_os_error() == Some(32) => Ok(None), // ERROR_SHARING_VIOLATION
                Err(e) => Err(e.into()),
            }
        }
        #[cfg(not(any(unix, windows)))]
        {
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&path)?;
            Ok(Some(LockGuard { _file: file }))
        }
    }

    /// Whether a worker holds the lock right now (checked without waiting)
    pub fn is_running(&self) -> bool {
        if !self.lock_path().exists() {
            return false;
        }
        match self.acquire_lock() {
            Ok(Some(guard)) => {
                drop(guard);
                false
            }
            Ok(None) => true,
            Err(_) => false,
        }
    }

    /// Connect to the running worker
    pub async fn connect(&self) -> WorkerResult<BoxConn> {
        #[cfg(unix)]
        {
            let stream = tokio::net::UnixStream::connect(self.socket_path()).await?;
            Ok(Box::new(stream))
        }
        #[cfg(windows)]
        {
            use tokio::net::windows::named_pipe::ClientOptions;
            let name = self.pipe_name();
            let mut attempt = 0;
            loop {
                match ClientOptions::new().open(&name) {
                    Ok(client) => return Ok(Box::new(client)),
                    // ERROR_PIPE_BUSY: the next server instance is being created
                    Err(e) if e.raw_os_error() == Some(231) && attempt < 19 => {
                        attempt += 1;
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        }
    }

    /// Send one request and read its one-line response
    pub async fn request<Req: Serialize, Resp: DeserializeOwned>(&self, req: &Req) -> WorkerResult<Resp> {
        let stream = self.connect().await?;
        let (read_half, mut write_half) = tokio::io::split(stream);
        write_line(&mut write_half, req).await?;
        let mut reader = BufReader::new(read_half);
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        if line.trim().is_empty() {
            return Err(WorkerError::EmptyResponse(self.name));
        }
        Ok(serde_json::from_str(line.trim())?)
    }

    /// Worker side: accept connections and hand each one to `handler` in its own task, until
    /// `shutdown` is notified. On Unix the socket file is removed before binding and after.
    pub async fn serve<F, Fut>(&self, shutdown: Arc<Notify>, handler: F) -> WorkerResult<()>
    where
        F: Fn(BoxConn) -> Fut,
        Fut: Future<Output = ()> + Send + 'static,
    {
        #[cfg(unix)]
        {
            let sock = self.socket_path();
            if sock.exists() {
                let _ = waxlab_fs::FileSystem::remove_file(waxlab_fs::real(), &sock);
            }
            let listener = tokio::net::UnixListener::bind(&sock)?;
            info!("{} worker listening on {}", self.name, sock.display());
            loop {
                tokio::select! {
                    accepted = listener.accept() => {
                        if let Ok((stream, _)) = accepted {
                            tokio::spawn(handler(Box::new(stream)));
                        }
                    }
                    _ = shutdown.notified() => break,
                }
            }
            let _ = waxlab_fs::FileSystem::remove_file(waxlab_fs::real(), &sock);
        }
        #[cfg(windows)]
        {
            use tokio::net::windows::named_pipe::ServerOptions;
            let name = self.pipe_name();
            info!("{} worker listening on {}", self.name, name);
            let mut server = ServerOptions::new().first_pipe_instance(true).create(&name)?;
            loop {
                tokio::select! {
                    connected = server.connect() => {
                        if connected.is_ok() {
                            let conn = server;
                            server = ServerOptions::new().create(&name)?;
                            tokio::spawn(handler(Box::new(conn)));
                        }
                    }
                    _ = shutdown.notified() => break,
                }
            }
        }
        Ok(())
    }
}

/// Write one message as a JSON line
pub async fn write_line<W: AsyncWrite + Unpin, T: Serialize>(w: &mut W, msg: &T) -> WorkerResult<()> {
    let mut s = serde_json::to_string(msg)?;
    s.push('\n');
    w.write_all(s.as_bytes()).await?;
    w.flush().await?;
    Ok(())
}

/// Start this executable again with `flag`, detached from the window: its own session on Unix, no
/// console and its own process group on Windows. It does not wait for the child.
pub fn spawn_detached(flag: &str, name: &'static str) -> WorkerResult<()> {
    use std::process::Stdio;
    let exe = std::env::current_exe().map_err(|e| WorkerError::Spawn(name, e))?;
    let mut cmd = waxlab_media::command(&exe);
    cmd.arg(flag)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setsid is async-signal-safe and runs in the child between fork and exec
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    cmd.spawn().map_err(|e| WorkerError::Spawn(name, e))?;
    Ok(())
}

/// Notify `shutdown` once `is_idle` says so, checking every `every`
pub fn spawn_idle_watchdog<F>(name: &'static str, every: Duration, is_idle: F, shutdown: Arc<Notify>)
where
    F: Fn() -> bool + Send + 'static,
{
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(every).await;
            if is_idle() {
                info!("{name} worker idle; exiting.");
                shutdown.notify_waiters();
                break;
            }
        }
    });
}

/// Notify `shutdown` on Ctrl-C, or SIGTERM on Unix
pub fn spawn_signal_handler(shutdown: Arc<Notify>) {
    tokio::spawn(async move {
        wait_for_shutdown_signal().await;
        shutdown.notify_waiters();
    });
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

#[cfg(test)]
mod tests;
