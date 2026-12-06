//! Repair (task 3.9): find and fix broken tags / headers, folder by folder. The probe and the fix
//! live in `waxlab-tag::repair` (the fix rewrites through a temporary file); this is the job.
//!
//! Events: `repairScanning {filesFound, currentDir}`, `repairStart {files, dryRun}`,
//! `repairProgressBatch {okDelta, items}` (every ≤120 ms or 40 items; "ok" files are only counted,
//! with up to 100 samples), `repairDone {stopped, fixedCount}`. A fix in flight is never cut: on
//! Stop it finishes and is recorded, so a fixed file can't miss its library update.

use crate::context::AppContext;
use crate::jobs::{JobKind, Policy, Ticket};
use crate::scan::ScanJob;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use waxlab_tag::repair::RepairFileResult;

/// Repair events (`repairScanning` comes from `scan`)
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum RepairEvent {
    #[serde(rename_all = "camelCase")]
    RepairStart { files: usize, dry_run: bool },
    /// Files checked since the last batch: the ok ones only counted (a sample listed), the others
    /// all listed
    #[serde(rename_all = "camelCase")]
    RepairProgressBatch {
        ok_delta: usize,
        items: Vec<RepairFileResult>,
    },
    #[serde(rename_all = "camelCase")]
    RepairDone { stopped: bool, fixed_count: usize },
}

crate::event_value!(RepairEvent);

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct RepairConfig {
    pub path: Option<PathBuf>,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub subfolders: bool,
    /// Only report, change nothing
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub dry_run: bool,
}

fn default_true() -> bool {
    true
}

pub fn start(ctx: &AppContext, config: RepairConfig, files: Option<Vec<PathBuf>>) -> tokio::task::JoinHandle<()> {
    let ticket = ctx.jobs.begin(JobKind::Repair, Policy::Restart);
    let ctx = ctx.clone();
    let ffmpeg = waxlab_media::ffmpeg().map(PathBuf::from);
    let done = RepairEvent::RepairDone {
        stopped: false,
        fixed_count: 0,
    };
    crate::jobs::spawn_guarded(ctx.events.clone(), "Repair", Some(done.into()), async move {
        match ticket {
            Ok(t) => {
                let fix = !config.dry_run;
                let probe = move |file: &Path| waxlab_tag::repair::probe_and_repair_file(file, fix, ffmpeg.as_deref());
                run_with(ctx, t, config, files, probe).await
            }
            Err(e) => log::error!("repair: {e}"),
        }
    })
}

pub fn stop(ctx: &AppContext) {
    log::info!("RepairStop requested");
    ctx.jobs.stop(JobKind::Repair);
}

/// The run, with the per-file probe / fix injectable (tests)
pub async fn run_with<W>(ctx: AppContext, ticket: Ticket, config: RepairConfig, files: Option<Vec<PathBuf>>, probe: W)
where
    W: Fn(&Path) -> RepairFileResult + Send + Sync + 'static,
{
    let run = ticket.run().await;
    let token = run.token.clone();
    let events = ctx.events.clone();
    let request = serde_json::json!({ "config": &config, "files": &files });
    let list = match files {
        Some(f) => f,
        None => {
            crate::scan::scan_reporting(
                &events,
                ScanJob::Repair,
                config.path.clone(),
                config.subfolders,
                token.stop_token().clone(),
            )
            .await
        }
    };
    if token.is_stopped() {
        events.emit(
            RepairEvent::RepairDone {
                stopped: true,
                fixed_count: 0,
            }
            .into(),
        );
        return;
    }
    let log = crate::tooljobs::JobLog::begin(&ctx.tool_jobs, crate::tooljobs::ToolKind::Repair, &request);
    let list = log.remaining(list);
    events.emit(
        RepairEvent::RepairStart {
            files: list.len(),
            dry_run: config.dry_run,
        }
        .into(),
    );
    log.set_total(list.len());
    let mut fixed: Vec<PathBuf> = Vec::new();
    let mut items: Vec<RepairFileResult> = Vec::new();
    let mut ok_delta = 0usize;
    let mut ok_samples = 0usize;
    let mut last_flush = Instant::now();
    let pool_events = events.clone();
    let out = crate::jobs::run_pool(
        list,
        2,
        &token,
        move |file: PathBuf, _| probe(&file),
        |status| {
            log.repair(ctx.fs.as_ref(), &status);
            let stopped = token.is_stopped();
            if status.state == "fixed" {
                fixed.push(status.path.clone());
            }
            if status.state == "ok" {
                ok_delta += 1;
                if ok_samples < 100 && !stopped {
                    ok_samples += 1;
                    items.push(status);
                }
            } else {
                items.push(status);
            }
            // After a Stop the files in flight are reported together at the end
            if !stopped && (last_flush.elapsed() >= Duration::from_millis(120) || items.len() >= 40) {
                events.emit(
                    RepairEvent::RepairProgressBatch {
                        ok_delta,
                        items: std::mem::take(&mut items),
                    }
                    .into(),
                );
                ok_delta = 0;
                last_flush = Instant::now();
            }
        },
    )
    .await;
    crate::jobs::report_panicked(&pool_events, "Repair", &out);
    log.finish(token.is_stopped());
    if ok_delta > 0 || !items.is_empty() {
        events.emit(RepairEvent::RepairProgressBatch { ok_delta, items }.into());
    }

    let fixed_count = fixed.len();
    if !fixed.is_empty() {
        let library = ctx.library.clone();
        let _ = tokio::task::spawn_blocking(move || {
            for p in &fixed {
                library.tags_updated(p);
            }
        })
        .await;
    }
    events.emit(
        RepairEvent::RepairDone {
            stopped: token.is_stopped(),
            fixed_count,
        }
        .into(),
    );
    drop(run);
}
