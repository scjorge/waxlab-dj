//! `JobRunner` (task 3.2): the one implementation of what every long job needs, replacing the
//! `STOP_*` signals, `*_RUN` locks, `MANUAL_TAG_GEN` and the copies of "drain the JoinSet".
//!
//! A run goes through two steps:
//! 1. [`JobRunner::begin`], synchronous, in the handler: takes the run's [`JobToken`] right away, so a
//!    Stop that arrives while the run is still scanning folders stops it;
//! 2. [`Ticket::run`], in the spawned task: waits until the previous run of the same kind has
//!    drained (nothing of it is writing any more), then holds the slot until dropped.
//!
//! Runs get the slot in the order they began (R-028): `begin` takes the place in line, so a
//! stopped older run can't end after the newer one and report "stopped" over its result.
//!
//! Policies: [`Policy::Restart`] stops the previous run (Start while running = start over; the old
//! generation's late results are recognisable through [`JobToken::is_current`]);
//! [`Policy::Exclusive`] refuses a new run while one is active.

use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::OwnedMutexGuard;
use waxlab_tag::StopToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JobKind {
    Converter,
    Loudness,
    Analyzer,
    Repair,
    Renamer,
    LibraryScan,
    Tagging,
    Stems,
    /// A library standardize run (all its phases)
    Standardize,
    /// An Export & Sync run of one destination (all its phases)
    Export,
    /// An export of the Edit screen (clip or mixdown)
    EditRender,
    /// Tests and one-off jobs
    Other(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// A new run stops the previous one and starts once it has drained
    Restart,
    /// A new run is refused while one is active
    Exclusive,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum JobError {
    #[error("a {0:?} job is already running")]
    Busy(JobKind),
}

struct Slot {
    current: Mutex<Option<StopToken>>,
    run: Arc<tokio::sync::Mutex<()>>,
    generation: AtomicU64,
}

/// One run's stop flag and generation. Cheap to clone into workers.
#[derive(Clone)]
pub struct JobToken {
    stop: StopToken,
    generation: u64,
    kind: JobKind,
    slot: Arc<Slot>,
}

impl JobToken {
    pub fn is_stopped(&self) -> bool {
        self.stop.is_stopped()
    }
    /// Stop this run (e.g. its source drive disappeared)
    pub fn stop(&self) {
        self.stop.stop()
    }
    /// For the domain crates that take a `StopToken`
    pub fn stop_token(&self) -> &StopToken {
        &self.stop
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    /// The run's name in the log (5.6): `Converter#3`
    pub fn label(&self) -> String {
        match self.kind {
            JobKind::Other(name) => format!("{name}#{}", self.generation),
            kind => format!("{kind:?}#{}", self.generation),
        }
    }
    /// No newer run of this kind has begun: results of an older one must be discarded
    pub fn is_current(&self) -> bool {
        self.slot.generation.load(Ordering::SeqCst) == self.generation
    }
}

type SlotWait = std::pin::Pin<Box<dyn std::future::Future<Output = OwnedMutexGuard<()>> + Send>>;

/// A begun run that hasn't got its slot yet
pub struct Ticket {
    token: JobToken,
    guard: Option<OwnedMutexGuard<()>>,
    /// Its place in the slot's (first come, first served) line
    queued: Option<SlotWait>,
}

/// Ask for the slot now, keeping the place in line: the lock future is polled once (a waiting
/// lock joins tokio's FIFO queue on its first poll and keeps its place while it lives)
fn queue_for(slot: &Slot) -> (Option<OwnedMutexGuard<()>>, Option<SlotWait>) {
    use std::task::{Context, Poll, Waker};
    let mut wait: SlotWait = Box::pin(slot.run.clone().lock_owned());
    match wait.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(g) => (Some(g), None),
        Poll::Pending => (None, Some(wait)),
    }
}

impl Ticket {
    pub fn token(&self) -> &JobToken {
        &self.token
    }

    /// Wait for the previous run to drain, then hold the slot until the returned `Run` drops
    pub async fn run(self) -> Run {
        let guard = match (self.guard, self.queued) {
            (Some(g), _) => g,
            (None, Some(wait)) => wait.await,
            (None, None) => self.token.slot.run.clone().lock_owned().await,
        };
        log::info!("job {} started", self.token.label());
        Run {
            token: self.token,
            started: std::time::Instant::now(),
            _guard: guard,
        }
    }
}

/// An active run; dropping it frees the slot
pub struct Run {
    pub token: JobToken,
    started: std::time::Instant,
    _guard: OwnedMutexGuard<()>,
}

impl Drop for Run {
    fn drop(&mut self) {
        let how = if self.token.is_stopped() { "stopped" } else { "finished" };
        log::info!(
            "job {} {how} after {:.1}s",
            self.token.label(),
            self.started.elapsed().as_secs_f64()
        );
    }
}

#[derive(Default)]
pub struct JobRunner {
    slots: Mutex<HashMap<JobKind, Arc<Slot>>>,
}

impl JobRunner {
    pub fn new() -> JobRunner {
        JobRunner::default()
    }

    fn slot(&self, kind: JobKind) -> Arc<Slot> {
        self.slots
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(kind)
            .or_insert_with(|| {
                Arc::new(Slot {
                    current: Mutex::new(None),
                    run: Arc::new(tokio::sync::Mutex::new(())),
                    generation: AtomicU64::new(0),
                })
            })
            .clone()
    }

    /// Begin a run of `kind` (see the module docs)
    pub fn begin(&self, kind: JobKind, policy: Policy) -> Result<Ticket, JobError> {
        let slot = self.slot(kind);
        let mut current = slot.current.lock().unwrap_or_else(|e| e.into_inner());
        let (guard, queued) = match policy {
            Policy::Restart => {
                if let Some(old) = current.take() {
                    old.stop();
                }
                // In line while `current` is held: the line follows the order of `begin`
                queue_for(&slot)
            }
            // Take the slot now: two quick Starts can't both pass the check
            Policy::Exclusive => (
                Some(slot.run.clone().try_lock_owned().map_err(|_| JobError::Busy(kind))?),
                None,
            ),
        };
        let stop = StopToken::default();
        *current = Some(stop.clone());
        let generation = slot.generation.fetch_add(1, Ordering::SeqCst) + 1;
        drop(current);
        Ok(Ticket {
            token: JobToken {
                stop,
                generation,
                kind,
                slot,
            },
            guard,
            queued,
        })
    }

    /// Signal the current run of `kind` to stop (returns at once)
    pub fn stop(&self, kind: JobKind) {
        let slot = self.slot(kind);
        let current = slot.current.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = current.as_ref() {
            t.stop();
        }
    }

    /// Wait until no run of `kind` is active
    pub async fn drain(&self, kind: JobKind) {
        let run = self.slot(kind).run.clone();
        drop(run.lock().await);
    }

    /// Stop the current run and wait until it has drained
    pub async fn stop_and_drain(&self, kind: JobKind) {
        self.stop(kind);
        self.drain(kind).await;
    }

    pub fn is_running(&self, kind: JobKind) -> bool {
        self.slot(kind).run.try_lock().is_err()
    }
}

/// Standard progress of a batch job (the wire format per feature is unified in phase 4)
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub done: usize,
    pub total: usize,
    pub current: Option<PathBuf>,
    pub state: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PoolOutcome {
    /// Results handed to `on_result`
    pub finished: usize,
    /// Workers that panicked (logged, no result)
    pub panicked: usize,
    /// Items never started because the run was stopped
    pub skipped: usize,
    pub stopped: bool,
}

/// Run `work` over `items` on up to `workers` blocking threads. After a stop no new item starts;
/// the ones in flight are **drained** (they see the stop through the token and end at their next
/// checkpoint) and their results still reach `on_result`, which decides what to report. When this
/// returns nothing of the batch is running any more.
pub async fn run_pool<I, R, W, F>(
    items: impl IntoIterator<Item = I>,
    workers: usize,
    token: &JobToken,
    work: W,
    mut on_result: F,
) -> PoolOutcome
where
    I: Send + 'static,
    R: Send + 'static,
    W: Fn(I, &JobToken) -> R + Send + Sync + 'static,
    F: FnMut(R),
{
    let work = Arc::new(work);
    let mut iter = items.into_iter();
    let mut set = tokio::task::JoinSet::new();
    let mut out = PoolOutcome::default();
    let spawn = |set: &mut tokio::task::JoinSet<R>, item: I| {
        let work = work.clone();
        let t = token.clone();
        set.spawn_blocking(move || work(item, &t));
    };
    for _ in 0..workers.max(1) {
        if token.is_stopped() {
            break;
        }
        match iter.next() {
            Some(item) => spawn(&mut set, item),
            None => break,
        }
    }
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(r) => {
                out.finished += 1;
                on_result(r);
            }
            Err(e) => {
                let detail = match e.try_into_panic() {
                    Ok(payload) => panic_message(&*payload),
                    Err(e) => e.to_string(),
                };
                log::error!("job {}: a worker failed: {detail}", token.label());
                out.panicked += 1;
            }
        }
        if !token.is_stopped() {
            if let Some(item) = iter.next() {
                spawn(&mut set, item);
            }
        }
    }
    out.skipped = iter.count();
    out.stopped = token.is_stopped();
    out
}

/// The message of a panic payload (`panic!("..")` gives a `&str` or a `String`)
pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".to_string())
}

/// What the user is told when a job hits a bug
fn unexpected(what: &str, detail: &str) -> serde_json::Value {
    crate::events::CommonEvent::error(format!("{what} stopped unexpectedly: {detail}"))
}

/// Spawn a job's task (phase 5.5). A panic inside it becomes `error {message}` followed by `done`
/// (the event that tells the UI the job ended), instead of a feature that silently stops
/// answering. Its run slot is released while unwinding, so the next run starts normally.
pub fn spawn_guarded<F>(
    events: crate::events::Events,
    what: &'static str,
    done: Option<serde_json::Value>,
    fut: F,
) -> tokio::task::JoinHandle<()>
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    tokio::spawn(async move {
        if let Err(e) = tokio::spawn(fut).await {
            if e.is_panic() {
                let detail = panic_message(&*e.into_panic());
                log::error!("{what} panicked: {detail}");
                events.emit(unexpected(what, &detail));
                if let Some(done) = done {
                    events.emit(done);
                }
            }
        }
    })
}

/// `spawn_blocking` with the same guarantee as [`spawn_guarded`]
pub fn spawn_blocking_guarded<F>(
    events: crate::events::Events,
    what: &'static str,
    done: Option<serde_json::Value>,
    work: F,
) -> tokio::task::JoinHandle<()>
where
    F: FnOnce() + Send + 'static,
{
    spawn_guarded(events, what, done, async move {
        if let Err(e) = tokio::task::spawn_blocking(work).await {
            if e.is_panic() {
                std::panic::resume_unwind(e.into_panic());
            }
        }
    })
}

/// Tell the user about pool workers that panicked (their files have no result)
pub fn report_panicked(events: &crate::events::Events, what: &str, out: &PoolOutcome) {
    if out.panicked > 0 {
        events.emit(unexpected(
            what,
            &format!("{} file(s) hit an internal error (see the log)", out.panicked),
        ));
    }
}
