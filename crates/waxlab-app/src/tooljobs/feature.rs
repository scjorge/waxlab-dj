//! What the Background tasks panel asks and hears (spec `docs/specs/background-tools.md`): the job
//! list, pages of a job's log, Stop, Clear, and live updates of the running job. Updates go to every
//! window (each connection subscribes to [`super::ToolJobs::subscribe`]), throttled by the log's
//! batching: a few per second, never one per file.

use super::{ItemQuery, ToolJobItem, ToolJobStatus, ToolJobSummary, ToolKind};
use crate::context::AppContext;
use serde::Serialize;
use serde_json::Value;

/// How many jobs the panel lists
const LISTED_JOBS: usize = 50;
/// Rows per page of a job's log
pub const PAGE_ROWS: usize = 200;

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum ToolJobsEvent {
    /// The jobs, newest first (the panel opening, a window connecting)
    ToolJobsList { jobs: Vec<ToolJobSummary> },
    /// A job started, progressed or ended; `current` is the latest file it finished
    #[serde(rename_all = "camelCase")]
    ToolJobUpdated {
        job: ToolJobSummary,
        current: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ToolJobRemoved { job_id: String },
    /// A page of a job's log: the rows after `afterSeq` for that filter; `end` when there are no
    /// more rows after these
    #[serde(rename_all = "camelCase")]
    ToolJobItems {
        job_id: String,
        #[ts(type = "number | null")]
        after_seq: Option<i64>,
        items: Vec<ToolJobItem>,
        end: bool,
    },
}

crate::event_value!(ToolJobsEvent);

pub fn list(ctx: &AppContext) -> Value {
    let jobs = ctx.tool_jobs.with(|s| s.list_jobs(LISTED_JOBS)).unwrap_or_default();
    ToolJobsEvent::ToolJobsList { jobs }.into()
}

pub fn items(ctx: &AppContext, job_id: String, mut query: ItemQuery) -> Value {
    if query.limit == 0 {
        query.limit = PAGE_ROWS;
    }
    let items = ctx
        .tool_jobs
        .with(|s| s.items_page(&job_id, &query))
        .unwrap_or_default();
    ToolJobsEvent::ToolJobItems {
        end: items.len() < query.limit,
        job_id,
        after_seq: query.after_seq,
        items,
    }
    .into()
}

/// Stop the job's run (its tool's Stop); the job ends as stopped once nothing is writing
pub fn stop(ctx: &AppContext, job_id: &str) {
    let Some(job) = ctx.tool_jobs.with(|s| s.job(job_id)).flatten() else {
        return;
    };
    if job.status != ToolJobStatus::Running {
        return;
    }
    match job.kind {
        ToolKind::Converter => crate::converter::stop(ctx),
        ToolKind::Loudness => crate::loudness::stop(ctx),
        ToolKind::Renamer => crate::renamer::stop(ctx),
        ToolKind::Repair => crate::repair::stop(ctx),
        ToolKind::Analyzer => crate::analyzer::stop(ctx),
        ToolKind::Autotag => crate::autotag::stop(ctx),
    }
}

/// Delete a finished job and its log; a running one is refused with an error
pub fn delete(ctx: &AppContext, job_id: String) -> Value {
    match ctx.tool_jobs.try_with(|s| s.delete_job(&job_id)) {
        Ok(()) => {
            ctx.tool_jobs
                .publish(ToolJobsEvent::ToolJobRemoved { job_id: job_id.clone() });
            ToolJobsEvent::ToolJobRemoved { job_id }.into()
        }
        Err(e) => crate::events::CommonEvent::error(e),
    }
}

/// Delete every finished job and its log
pub fn clear_finished(ctx: &AppContext) -> Value {
    let _ = ctx.tool_jobs.try_with(|s| s.clear_finished().map(|_| ()));
    let jobs = ctx.tool_jobs.with(|s| s.list_jobs(LISTED_JOBS)).unwrap_or_default();
    let event = ToolJobsEvent::ToolJobsList { jobs };
    ctx.tool_jobs.publish(event.clone());
    event.into()
}
