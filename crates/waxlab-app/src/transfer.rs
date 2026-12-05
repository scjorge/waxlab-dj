//! Transfer (task 3.14): thin layer over `waxlab-transfer`, whose detached worker process does the
//! copies / moves / deletes (a transfer survives closing the app). Commands are sent to the
//! worker; its events reach every connection as `transferSnapshot`, `transferJobUpdated`,
//! `transferBatchSynced`, `transferJobRemoved`. A command the worker refuses answers `error`.

use crate::context::AppContext;
use anyhow::Error;
use serde_json::{json, Value};
use std::sync::{Arc, OnceLock};
use waxlab_transfer::{CreateJobRequest, TransferBridge, WorkerEvent};

/// The connection to the transfer worker, made on first use
#[derive(Default)]
pub struct Transfers(OnceLock<Arc<TransferBridge>>);

impl Transfers {
    pub fn new() -> Transfers {
        Transfers::default()
    }

    /// Over a given bridge (tests: a worker in a temporary folder)
    pub fn with(bridge: Arc<TransferBridge>) -> Transfers {
        let t = Transfers::default();
        let _ = t.0.set(bridge);
        t
    }

    pub fn bridge(&self) -> Result<Arc<TransferBridge>, Error> {
        if let Some(b) = self.0.get() {
            return Ok(b.clone());
        }
        let b = TransferBridge::new_default()?;
        Ok(self.0.get_or_init(|| b).clone())
    }

    /// On app exit: ask an idle detached worker (if one runs) to exit cleanly
    pub fn shutdown_if_idle(&self) {
        match self.bridge() {
            Ok(b) => b.shutdown_worker_if_idle(),
            Err(e) => log::warn!("transfer worker: {e}"),
        }
    }
}

/// A command for the jobs in the queue
#[derive(Debug, Clone)]
pub enum Command {
    Pause(String),
    Resume(String),
    Prioritize(String),
    Cancel {
        job_id: String,
        cleanup_partial: bool,
    },
    RetryFailed(String),
    Dismiss(String),
    ClearFinished,
    /// The UI has applied a finished job's result (bookkeeping only, errors ignored)
    MarkUiSynced(String),
}

fn report(ctx: &AppContext, r: Result<(), Error>) {
    if let Err(e) = r {
        ctx.events.emit(json!({ "action": "error", "message": e.to_string() }));
    }
}

/// Queue a copy / move / delete / duplicate (see `explorer::transfer_request`)
pub fn submit(ctx: &AppContext, req: CreateJobRequest) -> tokio::task::JoinHandle<()> {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let r = match ctx.transfers.bridge() {
            Ok(b) => b.submit_job(req).await.map(|_| ()),
            Err(e) => Err(e),
        };
        report(&ctx, r);
    })
}

pub fn command(ctx: &AppContext, cmd: Command) -> tokio::task::JoinHandle<()> {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let b = match ctx.transfers.bridge() {
            Ok(b) => b,
            Err(e) => return report(&ctx, Err(e)),
        };
        let r = match cmd {
            Command::Pause(id) => b.pause_job(&id).await,
            Command::Resume(id) => b.resume_job(&id).await,
            Command::Prioritize(id) => b.prioritize_job(&id).await,
            Command::Cancel {
                job_id,
                cleanup_partial,
            } => b.cancel_job(&job_id, cleanup_partial).await,
            Command::RetryFailed(id) => b.retry_failed(&id).await,
            Command::Dismiss(id) => b.dismiss_job(&id).await,
            Command::ClearFinished => b.clear_finished().await,
            Command::MarkUiSynced(id) => {
                let _ = b.mark_ui_synced(&id).await;
                Ok(())
            }
        };
        report(&ctx, r);
    })
}

/// Every job: `transferSnapshot {jobs}`
pub fn snapshot(ctx: &AppContext) -> Result<Value, Error> {
    Ok(json!({ "action": "transferSnapshot", "jobs": ctx.transfers.bridge()?.list_jobs()? }))
}

/// A worker event as the message for the UI (None: nothing to show). A synced batch moved or
/// deleted library files: the similarity cache is dropped.
pub fn event_message(ev: WorkerEvent) -> Option<Value> {
    match ev {
        WorkerEvent::Snapshot { jobs } => Some(json!({ "action": "transferSnapshot", "jobs": jobs })),
        WorkerEvent::JobUpdated { job } => Some(json!({ "action": "transferJobUpdated", "job": job })),
        WorkerEvent::BatchSynced { batch } => {
            crate::similarity::search::invalidate_vector_cache();
            Some(json!({ "action": "transferBatchSynced", "batch": batch }))
        }
        WorkerEvent::JobRemoved { job_id } => Some(json!({ "action": "transferJobRemoved", "jobId": job_id })),
        WorkerEvent::Error { message } => Some(json!({ "action": "error", "message": message })),
        WorkerEvent::Ack { .. } => None,
    }
}
