//! What the Background tasks panel asks and hears (spec `docs/specs/background-tools.md`): the job
//! list, pages of a job's log, Stop, Clear, and live updates of the running job. Updates go to every
//! window (each connection subscribes to [`super::ToolJobs::subscribe`]), throttled by the log's
//! batching: a few per second, never one per file.

use super::{ItemQuery, ToolJobItem, ToolJobStatus, ToolJobSummary, ToolKind};
use crate::context::AppContext;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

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
    /// Resume did not start (the job resumes through its own `toolJobUpdated` otherwise)
    #[serde(rename_all = "camelCase")]
    ToolJobResumeRefused { job_id: String, reason: ResumeRefusal },
}

/// Why a job can't be resumed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ResumeRefusal {
    /// Another batch tool is running (one at a time, ADR 002)
    Busy,
    /// Gone, running or completed: only interrupted and stopped jobs resume
    NotResumable,
    /// Its request can't be read back (a job of an older version)
    BadRequest,
}

/// What a batch tool was started with (the request each tool records)
#[derive(Deserialize)]
struct Request<C> {
    config: C,
    files: Option<Vec<PathBuf>>,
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
    // A phase stops its whole run (no later phase starts)
    if let Some(parent) = &job.parent_id {
        let kind = ctx.tool_jobs.with(|s| s.job(parent)).flatten().map(|p| p.kind);
        return match kind {
            Some(ToolKind::Export) => crate::export::stop(ctx),
            _ => crate::standardize::stop(ctx),
        };
    }
    match job.kind {
        ToolKind::Converter => crate::converter::stop(ctx),
        ToolKind::Loudness => crate::loudness::stop(ctx),
        ToolKind::Renamer => crate::renamer::stop(ctx),
        ToolKind::Repair => crate::repair::stop(ctx),
        ToolKind::Analyzer => crate::analyzer::stop(ctx),
        ToolKind::Autotag => crate::autotag::stop(ctx),
        ToolKind::Standardize => crate::standardize::stop(ctx),
        ToolKind::Export | ToolKind::ExportTracks | ToolKind::ExportPlaylists | ToolKind::ExportBackup => {
            crate::export::stop(ctx)
        }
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

/// Start an interrupted or stopped job again from where it stopped (see the module docs):
/// `None` once it started, else why not
pub fn resume(ctx: &AppContext, job_id: &str) -> Option<Value> {
    let refused = |reason| {
        Some(
            ToolJobsEvent::ToolJobResumeRefused {
                job_id: job_id.to_string(),
                reason,
            }
            .into(),
        )
    };
    let found = ctx.tool_jobs.with(|s| {
        let job = s.job(job_id)?;
        let busy = s
            .list_jobs(LISTED_JOBS)?
            .iter()
            .any(|j| j.status == ToolJobStatus::Running);
        Ok((job, busy, s.request(job_id)?))
    });
    let Some((Some(job), busy, Some(request))) = found else {
        return refused(ResumeRefusal::NotResumable);
    };
    // A phase resumes with its standardize run, not alone
    if job.parent_id.is_some() || !matches!(job.status, ToolJobStatus::Interrupted | ToolJobStatus::Stopped) {
        return refused(ResumeRefusal::NotResumable);
    }
    if busy {
        return refused(ResumeRefusal::Busy);
    }
    let started = match job.kind {
        ToolKind::Converter => restart(ctx, &job, request, |c, f| drop(crate::converter::start(ctx, c, f))),
        ToolKind::Loudness => restart(ctx, &job, request, |c, f| drop(crate::loudness::start(ctx, c, f))),
        ToolKind::Renamer => restart(ctx, &job, request, |c, f| drop(crate::renamer::start(ctx, c, f))),
        ToolKind::Repair => restart(ctx, &job, request, |c, f| drop(crate::repair::start(ctx, c, f))),
        ToolKind::Analyzer => restart(ctx, &job, request, |c, f| drop(crate::analyzer::start(ctx, c, f))),
        ToolKind::Autotag => restart(ctx, &job, request, |c, f| {
            if let Err(e) = crate::autotag::start_files(ctx, c, f.unwrap_or_default()) {
                ctx.events.emit(crate::events::CommonEvent::error(e));
            }
        }),
        // Its phases resume one by one, from the one that stopped
        ToolKind::Standardize => match serde_json::from_value(request) {
            Ok(request) => {
                drop(crate::standardize::resume(ctx, &job.job_id, request));
                true
            }
            Err(_) => false,
        },
        ToolKind::Export => match serde_json::from_value(request) {
            Ok(request) => {
                drop(crate::export::resume(ctx, &job.job_id, request));
                true
            }
            Err(_) => false,
        },
        // Phases resume with their run (refused above)
        ToolKind::ExportTracks | ToolKind::ExportPlaylists | ToolKind::ExportBackup => false,
    };
    if started {
        None
    } else {
        refused(ResumeRefusal::BadRequest)
    }
}

/// Arm the job and start its tool with the request read back; false when it can't be read
fn restart<C: DeserializeOwned>(
    ctx: &AppContext,
    job: &ToolJobSummary,
    request: Value,
    start: impl FnOnce(C, Option<Vec<PathBuf>>),
) -> bool {
    let Ok(Request { config, files }) = serde_json::from_value::<Request<C>>(request.clone()) else {
        return false;
    };
    ctx.tool_jobs.arm_resume(job.kind, &job.job_id, request);
    start(config, files);
    true
}
