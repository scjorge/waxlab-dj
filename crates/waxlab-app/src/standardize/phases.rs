//! The run of a standardize job: the listing (phase 0), then each tool on the files the phase
//! before handed on (see the module docs of `standardize`).

use super::{Hooks, StandardizeEvent, StandardizeRequest, StandardizeScope, StandardizeSteps};
use crate::context::AppContext;
use crate::jobs::{JobKind, Policy, Ticket};
use crate::tooljobs::{ItemState, JobLog, NewItem, ToolJobStatus, ToolJobSummary, ToolJobsEvent, ToolKind};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The message of the rows of a simulated step that has no dry run
const NOT_SIMULATED: &str = "would be processed (this tool has no simulation)";

pub(super) fn spawn(
    ctx: &AppContext,
    ticket: Ticket,
    job_id: String,
    request: StandardizeRequest,
    folders: Vec<PathBuf>,
    hooks: Hooks,
) {
    let ctx = ctx.clone();
    let done = StandardizeEvent::StandardizeDone {
        job_id: job_id.clone(),
        stopped: true,
        simulate: request.simulate,
        through: 0,
        left: 0,
    };
    crate::jobs::spawn_guarded(ctx.events.clone(), "Standardize", Some(done.into()), async move {
        let run = ticket.run().await;
        let mut parent = Parent {
            ctx: ctx.clone(),
            id: job_id,
            finished: false,
        };
        run_phases(&mut parent, &run.token, &request, &folders, &hooks).await;
        drop(run);
    });
}

/// The parent job; dropped before it finished (a panic), it is marked interrupted
struct Parent {
    ctx: AppContext,
    id: String,
    finished: bool,
}

impl Parent {
    fn publish(&self) {
        if let Some(job) = self.ctx.tool_jobs.with(|s| s.job(&self.id)).flatten() {
            self.ctx
                .tool_jobs
                .publish(ToolJobsEvent::ToolJobUpdated { job, current: None });
        }
    }

    fn phase(&self, phase: u32) -> Option<ToolJobSummary> {
        let children = self.ctx.tool_jobs.with(|s| s.children(&self.id)).unwrap_or_default();
        children.into_iter().filter(|c| c.phase == Some(phase)).last()
    }

    fn finish(&mut self, stopped: bool, counts: [u64; 4]) {
        self.finished = true;
        self.ctx.tool_jobs.with(|s| {
            s.set_counts(&self.id, counts)?;
            s.finish_job(&self.id, stopped)
        });
        self.publish();
    }
}

impl Drop for Parent {
    fn drop(&mut self) {
        if !self.finished {
            self.ctx.tool_jobs.with(|s| s.interrupt_job(&self.id));
            self.publish();
        }
    }
}

async fn run_phases(
    parent: &mut Parent,
    token: &crate::jobs::JobToken,
    request: &StandardizeRequest,
    folders: &[PathBuf],
    hooks: &Hooks,
) {
    let ctx = parent.ctx.clone();
    let mut files = listing(parent, &request.scope, folders).await;
    parent.publish();
    let root = scope_root(folders);
    let plan = request.steps.plan();
    let mut stopped = token.is_stopped();
    let mut left = [0u64; 2];
    for (i, kind) in plan.iter().copied().enumerate() {
        if stopped || token.is_stopped() {
            stopped = true;
            break;
        }
        let phase = i as u32 + 1;
        let earlier = parent.phase(phase);
        let finished = earlier
            .as_ref()
            .is_some_and(|c| matches!(c.status, ToolJobStatus::Completed | ToolJobStatus::CompletedWithErrors));
        if !finished {
            let (config, input) = match &earlier {
                // A phase that stopped resumes with what it was started with
                Some(child) => {
                    let Some(req) = ctx.tool_jobs.with(|s| s.request(&child.job_id)).flatten() else {
                        break;
                    };
                    ctx.tool_jobs.arm_resume(kind, &child.job_id, req.clone());
                    let input = serde_json::from_value(req["files"].clone()).unwrap_or_else(|_| files.clone());
                    (req["config"].clone(), input)
                }
                None => {
                    ctx.tool_jobs.arm_phase(kind, &parent.id, phase);
                    (config_for(&request.steps, kind, &root, request.simulate), files.clone())
                }
            };
            run_tool(&ctx, kind, config, input.clone(), request.simulate, hooks).await;
            files = input;
        }
        let Some(child) = parent.phase(phase) else {
            stopped = true;
            break;
        };
        if !matches!(
            child.status,
            ToolJobStatus::Completed | ToolJobStatus::CompletedWithErrors
        ) {
            stopped = true;
            break;
        }
        if kind != ToolKind::Autotag {
            left[0] += child.failed;
        }
        left[1] += child.missing;
        files = survivors(&ctx, &child.job_id, kind, &files, request.simulate);
        parent.publish();
    }
    let through = if stopped { 0 } else { files.len() as u64 };
    parent.finish(stopped, [through, 0, left[0], left[1]]);
    ctx.events.emit(
        StandardizeEvent::StandardizeDone {
            job_id: parent.id.clone(),
            stopped,
            simulate: request.simulate,
            through,
            left: left[0] + left[1],
        }
        .into(),
    );
}

/// Phase 0: the files of the scope, written once as the parent's rows (a resumed run reads them
/// back, so every phase works on the same snapshot)
async fn listing(parent: &Parent, scope: &StandardizeScope, folders: &[PathBuf]) -> Vec<PathBuf> {
    let id = parent.id.clone();
    let jobs = parent.ctx.tool_jobs.clone();
    let mut saved = vec![];
    jobs.with(|s| s.for_each_path(&id, |p| saved.push(PathBuf::from(p))));
    if !saved.is_empty() {
        return saved;
    }
    let (scope, folders) = (scope.clone(), folders.to_vec());
    tokio::task::spawn_blocking(move || {
        let mut seen = HashSet::new();
        let files: Vec<PathBuf> = folders
            .iter()
            .flat_map(|f| crate::scan::audio_files(f, true))
            // The library's excluded folders stay out
            .filter(|p| {
                scope != StandardizeScope::Library || crate::similarity::is_path_in_library(&p.to_string_lossy())
            })
            .filter(|p| seen.insert(p.clone()))
            .collect();
        let rows: Vec<NewItem> = files
            .iter()
            .enumerate()
            .map(|(seq, p)| NewItem {
                seq: seq as i64,
                state: ItemState::Done,
                path: p.to_string_lossy().into_owned(),
                message: None,
                output: None,
            })
            .collect();
        jobs.with(|s| {
            s.append_items(&id, &rows)?;
            s.set_total(&id, rows.len() as u64)
        });
        files
    })
    .await
    .unwrap_or_default()
}

/// The folder the tools are given as their input folder: the scope's folder, or the deepest
/// folder holding every library folder (the Renamer and Converter keep subfolders relative to it)
fn scope_root(folders: &[PathBuf]) -> PathBuf {
    let Some(first) = folders.first() else {
        return PathBuf::new();
    };
    let mut root = first.clone();
    while !folders.iter().all(|f| f.starts_with(&root)) {
        if !root.pop() {
            return first.clone();
        }
    }
    root
}

/// The tool profile's config, pointed at the scope; a simulation turns the dry runs on
fn config_for(steps: &StandardizeSteps, kind: ToolKind, root: &Path, simulate: bool) -> Value {
    match kind {
        ToolKind::Repair => json!({ "path": root, "subfolders": true, "dryRun": simulate }),
        ToolKind::Autotag => steps
            .autotag
            .as_ref()
            .map(|c| {
                let crate::autotag::TaggerConfigs::AutoTagger(c) = c;
                let mut c = c.clone();
                c.path = Some(root.to_path_buf());
                to_json(&crate::autotag::TaggerConfigs::AutoTagger(c))
            })
            .unwrap_or(Value::Null),
        ToolKind::Analyzer => steps
            .analyzer
            .clone()
            .map(|mut c| {
                c.path = Some(root.to_path_buf());
                c.dry_run |= simulate;
                to_json(&c)
            })
            .unwrap_or(Value::Null),
        ToolKind::Renamer => steps
            .renamer
            .clone()
            .map(|mut c| {
                c.path = root.to_path_buf();
                // Without an output folder each file is renamed in its own folder
                if c.out_dir.as_ref().is_none_or(|d| d.as_os_str().is_empty()) {
                    c.out_dir = None;
                    c.keep_subfolders = true;
                }
                to_json(&c)
            })
            .unwrap_or(Value::Null),
        ToolKind::Converter => steps
            .converter
            .clone()
            .map(|mut c| {
                c.path = Some(root.to_path_buf());
                to_json(&c)
            })
            .unwrap_or(Value::Null),
        ToolKind::Loudness => steps
            .loudness
            .clone()
            .map(|mut c| {
                c.path = root.to_path_buf();
                c.dry_run |= simulate;
                to_json(&c)
            })
            .unwrap_or(Value::Null),
        ToolKind::Standardize => Value::Null,
    }
}

/// A tool's config as JSON (each tool's config is a different type)
fn to_json<T: Serialize>(config: &T) -> Value {
    serde_json::to_value(config).unwrap_or(Value::Null)
}

fn parse<C: DeserializeOwned>(config: Value) -> Option<C> {
    serde_json::from_value(config).ok()
}

/// Run one phase's tool on `files` and wait for it; its job is the armed phase (or the resumed one)
async fn run_tool(ctx: &AppContext, kind: ToolKind, config: Value, files: Vec<PathBuf>, simulate: bool, hooks: &Hooks) {
    let ticket = |k: JobKind| ctx.jobs.begin(k, Policy::Restart).ok();
    match kind {
        ToolKind::Repair => {
            let (Some(c), Some(t)) = (parse::<crate::repair::RepairConfig>(config), ticket(JobKind::Repair)) else {
                return;
            };
            let (probe, fix) = (hooks.repair.clone(), !c.dry_run);
            crate::repair::run_with(ctx.clone(), t, c, Some(files), move |f: &Path| probe(f, fix)).await;
        }
        ToolKind::Analyzer => {
            let (Some(c), Some(t)) = (parse(config), ticket(JobKind::Analyzer)) else {
                return;
            };
            let analyze = hooks.analyze.clone();
            crate::analyzer::run_with(ctx.clone(), t, c, Some(files), move |f, c, s| analyze(f, c, s)).await;
        }
        ToolKind::Renamer if simulate => {
            if let Some(c) = parse(config) {
                simulate_renamer(ctx, c, files).await;
            }
        }
        ToolKind::Renamer => {
            let (Some(c), Some(t)) = (parse(config), ticket(JobKind::Renamer)) else {
                return;
            };
            crate::renamer::run(ctx.clone(), t, c, Some(files)).await;
        }
        ToolKind::Converter if simulate => list_only::<ConverterCfg>(ctx, kind, config, files),
        ToolKind::Converter => {
            let (Some(c), Some(t)) = (parse(config), ticket(JobKind::Converter)) else {
                return;
            };
            crate::converter::run(ctx.clone(), t, c, Some(files)).await;
        }
        ToolKind::Loudness => {
            let (Some(c), Some(t)) = (parse(config), ticket(JobKind::Loudness)) else {
                return;
            };
            crate::loudness::run(ctx.clone(), t, c, Some(files)).await;
        }
        ToolKind::Autotag if simulate => list_only::<crate::autotag::TaggerConfigs>(ctx, kind, config, files),
        ToolKind::Autotag => {
            let Some(c) = parse(config) else { return };
            let ctx = ctx.clone();
            let _ = tokio::task::spawn_blocking(move || match crate::autotag::start_files(&ctx, c, files) {
                Ok(handle) => {
                    let _ = handle.join();
                }
                Err(e) => ctx.events.emit(crate::events::CommonEvent::error(e)),
            })
            .await;
        }
        ToolKind::Standardize => {}
    }
}

type ConverterCfg = crate::converter::ConverterConfig;

/// A simulated step without a dry run: its files are listed, nothing runs
fn list_only<C: DeserializeOwned + Serialize>(ctx: &AppContext, kind: ToolKind, config: Value, files: Vec<PathBuf>) {
    let Some(config) = parse::<C>(config) else { return };
    let log = JobLog::begin(
        &ctx.tool_jobs,
        kind,
        &json!({ "config": config, "files": Some(&files) }),
    );
    let files = log.remaining(files);
    log.set_total(files.len());
    for f in &files {
        log.file(f, ItemState::Skipped, Some(NOT_SIMULATED.to_string()), None);
    }
    log.finish(false);
}

/// The Renamer's preview as a phase: each file's new name, nothing renamed
async fn simulate_renamer(ctx: &AppContext, config: waxlab_renamer::RenamerConfig, files: Vec<PathBuf>) {
    let ctx = ctx.clone();
    let _ = tokio::task::spawn_blocking(move || {
        let log = JobLog::begin(
            &ctx.tool_jobs,
            ToolKind::Renamer,
            &json!({ "config": &config, "files": Some(&files) }),
        );
        let files = log.remaining(files);
        log.set_total(files.len());
        let pairs = crate::renamer::plan_files(&config, Some(files.clone())).unwrap_or_default();
        let named: HashSet<&PathBuf> = pairs.iter().map(|(from, _)| from).collect();
        for (from, to) in &pairs {
            let state = if from == to {
                ItemState::Skipped
            } else {
                ItemState::Done
            };
            log.file(from, state, None, Some(to));
        }
        for f in files.iter().filter(|f| !named.contains(f)) {
            let state = crate::tooljobs::record::failure(ctx.fs.as_ref(), f);
            log.file(f, state, Some("tags could not be read".to_string()), None);
        }
        log.finish(false);
    })
    .await;
}

/// The files a finished phase hands on: those done or skipped, under the path it left them at (a
/// simulation changed nothing: the same path). Auto Tag hands on every file still there: a file
/// no platform matched is not damaged.
fn survivors(ctx: &AppContext, child: &str, kind: ToolKind, input: &[PathBuf], simulate: bool) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut gone = HashSet::new();
    ctx.tool_jobs.with(|s| {
        s.for_each_row(child, |state, path, output| match (kind, state) {
            (ToolKind::Autotag, ItemState::Missing) => {
                gone.insert(PathBuf::from(path));
            }
            (ToolKind::Autotag, _) => {}
            (_, ItemState::Done | ItemState::Skipped) => {
                let at = if simulate { path } else { output.unwrap_or(path) };
                out.push(PathBuf::from(at));
            }
            _ => {}
        })
    });
    if kind == ToolKind::Autotag {
        return input.iter().filter(|f| !gone.contains(*f)).cloned().collect();
    }
    out
}
