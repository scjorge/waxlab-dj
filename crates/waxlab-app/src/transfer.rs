//! Transfer (task 3.14): thin layer over `waxlab-transfer`, whose detached worker process does the
//! copies / moves / deletes (a transfer survives closing the app). Commands are sent to the
//! worker; its events reach every connection as `transferSnapshot`, `transferJobUpdated`,
//! `transferBatchSynced`, `transferJobRemoved`. A command the worker refuses answers `error`.

use crate::context::AppContext;
use crate::events::CommonEvent;
use anyhow::Error;
use serde::Serialize;
use serde_json::Value;
use std::sync::{Arc, OnceLock};
use ts_rs::TS;
use waxlab_transfer::{CreateJobRequest, SyncBatch, TransferBridge, TransferJobSummary, WorkerEvent};

/// Transfer events (every connection gets them)
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum TransferEvent {
    /// Every job
    #[serde(rename = "transferSnapshot")]
    Snapshot { jobs: Vec<TransferJobSummary> },
    #[serde(rename = "transferJobUpdated")]
    JobUpdated { job: TransferJobSummary },
    /// A finished batch of moves / deletes, for the UI to apply
    #[serde(rename = "transferBatchSynced")]
    BatchSynced { batch: SyncBatch },
    #[serde(rename = "transferJobRemoved", rename_all = "camelCase")]
    JobRemoved { job_id: String },
}

crate::event_value!(TransferEvent);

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
        ctx.events.emit(CommonEvent::error(e));
    }
}

/// Queue a copy / move / delete / duplicate (see `explorer::transfer_request`)
pub fn submit(ctx: &AppContext, req: CreateJobRequest) -> tokio::task::JoinHandle<()> {
    let ctx = ctx.clone();
    crate::jobs::spawn_guarded(ctx.events.clone(), "The transfer queue", None, async move {
        let r = match ctx.transfers.bridge() {
            Ok(b) => b.submit_job(req).await.map(|_| ()),
            Err(e) => Err(e),
        };
        report(&ctx, r);
    })
}

pub fn command(ctx: &AppContext, cmd: Command) -> tokio::task::JoinHandle<()> {
    let ctx = ctx.clone();
    crate::jobs::spawn_guarded(ctx.events.clone(), "The transfer queue", None, async move {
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
    Ok(TransferEvent::Snapshot {
        jobs: ctx.transfers.bridge()?.list_jobs()?,
    }
    .into())
}

/// A worker event as the message for the UI (None: nothing to show). A synced batch moved or
/// deleted library files: the similarity cache is dropped.
pub fn event_message(ev: WorkerEvent) -> Option<Value> {
    match ev {
        WorkerEvent::Snapshot { jobs } => Some(TransferEvent::Snapshot { jobs }.into()),
        WorkerEvent::JobUpdated { job } => Some(TransferEvent::JobUpdated { job }.into()),
        WorkerEvent::BatchSynced { batch } => {
            crate::similarity::search::invalidate_vector_cache();
            Some(TransferEvent::BatchSynced { batch }.into())
        }
        WorkerEvent::JobRemoved { job_id } => Some(TransferEvent::JobRemoved { job_id }.into()),
        WorkerEvent::Error { message } => Some(CommonEvent::Error { message }.into()),
        WorkerEvent::Ack { .. } => None,
    }
}
