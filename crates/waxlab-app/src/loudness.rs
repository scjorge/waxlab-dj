//! Loudness (task 3.6): measure, tag and (optionally) change the volume of files, album by album.
//! The analysis itself lives in `waxlab-loudness`; this is the job around it.
//!
//! Events: `loudnessStart {files}`, `loudnessProgress {status}` per step, `loudnessDone {path}`.
//! On Stop the worker ends right after the files in flight (a volume change can't be cut halfway),
//! so `loudnessDone` really means nothing is writing any more.

use crate::context::AppContext;
use crate::jobs::{JobKind, Policy, Ticket};
use serde::Serialize;
use std::path::PathBuf;
use waxlab_loudness::{Loudness, LoudnessConfig, LoudnessStatus};

/// Loudness events
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum LoudnessEvent {
    LoudnessStart {
        files: usize,
    },
    LoudnessProgress {
        status: LoudnessStatus,
    },
    /// The end (also when stopped or nothing started), for the folder of the run
    LoudnessDone {
        path: PathBuf,
    },
}

crate::event_value!(LoudnessEvent);

pub fn start(ctx: &AppContext, config: LoudnessConfig, files: Option<Vec<PathBuf>>) -> tokio::task::JoinHandle<()> {
    // Own token per run, taken before collecting files so a Stop during the scan counts
    let ticket = ctx.jobs.begin(JobKind::Loudness, Policy::Restart);
    let ctx = ctx.clone();
    let done = LoudnessEvent::LoudnessDone {
        path: config.path.clone(),
    };
    crate::jobs::spawn_guarded(ctx.events.clone(), "Loudness", Some(done.into()), async move {
        match ticket {
            Ok(t) => run(ctx, t, config, files).await,
            Err(e) => log::error!("loudness: {e}"),
        }
    })
}

pub fn stop(ctx: &AppContext) {
    ctx.jobs.stop(JobKind::Loudness);
}

/// Files of a run: the explicit list, a playlist, or the folder (without the backup folder)
fn files_of(config: &LoudnessConfig, files: Option<Vec<PathBuf>>) -> Vec<PathBuf> {
    match files {
        Some(list) => list,
        None if crate::scan::is_m3u_file(&config.path) => crate::scan::m3u_audio_files(&config.path),
        None => Loudness::get_file_list(&config.path, config.subfolders),
    }
}

pub async fn run(ctx: AppContext, ticket: Ticket, config: LoudnessConfig, files: Option<Vec<PathBuf>>) {
    // The previous run (stopped by begin) finishes its in-flight files first
    let run = ticket.run().await;
    let request = serde_json::json!({ "config": &config, "files": &files });
    let log_config = config.clone();
    let path = config.path.clone();
    let stop = run.token.stop_token().clone();
    let log = std::sync::Arc::new(crate::tooljobs::JobLog::begin(
        &ctx.tool_jobs,
        crate::tooljobs::ToolKind::Loudness,
        &request,
    ));
    let list_log = log.clone();
    let started = tokio::task::spawn_blocking(move || {
        let list = list_log.remaining(files_of(&config, files));
        Loudness::start_files_with_stop(config, list, stop)
    })
    .await;
    let Ok((rx, total)) = started else {
        log.abandon();
        ctx.events.emit(LoudnessEvent::LoudnessDone { path }.into());
        return;
    };
    if run.token.is_stopped() {
        // Stopped during the scan: the worker sees the token and ends at once; wait for it
        let _ = tokio::task::spawn_blocking(move || while rx.recv().is_ok() {}).await;
        log.abandon();
        ctx.events.emit(LoudnessEvent::LoudnessDone { path }.into());
        return;
    }
    ctx.events.emit(LoudnessEvent::LoudnessStart { files: total }.into());
    log.set_total(total);

    // Forward until the worker ends (its sender drops)
    let events = ctx.events.clone();
    let (fs, worker_log) = (ctx.fs.clone(), log.clone());
    let _ = tokio::task::spawn_blocking(move || {
        while let Ok(status) = rx.recv() {
            worker_log.loudness(fs.as_ref(), &log_config, &status);
            events.emit(LoudnessEvent::LoudnessProgress { status }.into());
        }
    })
    .await;
    log.finish(run.token.is_stopped());
    ctx.events.emit(LoudnessEvent::LoudnessDone { path }.into());
}
