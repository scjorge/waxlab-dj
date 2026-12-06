//! Library standardize (spec `docs/specs/library-standardize.md`): the batch tools chained in a
//! fixed order (Repair, Auto Tag, Analyzer, Renamer, Converter, Loudness) on the whole library or
//! one folder of it, as one background job.
//!
//! The job is a parent in `tools.db` whose rows are the listing (phase 0) and whose children are
//! the tool jobs of each phase (`ToolJobs::arm_phase`). Each phase runs on the files the phase
//! before handed on, read back from that phase's log: a renamed or converted file goes on under
//! its new path, and a file that failed or was gone leaves the run. The whole run holds the batch
//! slot (one batch at a time, ADR 002), between phases too. Stop ends the current phase; Resume
//! skips the finished phases and resumes the stopped one (the tool jobs' Resume).

mod phases;

use crate::analyzer::{AnalyzerConfig, AnalyzerFileResult};
use crate::autotag::TaggerConfigs;
use crate::context::AppContext;
use crate::converter::ConverterConfig;
use crate::jobs::{JobKind, Policy};
use crate::tooljobs::{ToolJobStatus, ToolKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use waxlab_loudness::LoudnessConfig;
use waxlab_renamer::RenamerConfig;
use waxlab_tag::repair::RepairFileResult;
use waxlab_tag::StopToken;

/// The tools of a profile, each with the config of the tool profile chosen (copied at Start).
/// The order is fixed: it is the order of the fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct StandardizeSteps {
    /// Repair has no profiles: on means probe and fix
    #[serde(default)]
    pub repair: bool,
    pub autotag: Option<TaggerConfigs>,
    pub analyzer: Option<AnalyzerConfig>,
    pub renamer: Option<RenamerConfig>,
    pub converter: Option<ConverterConfig>,
    pub loudness: Option<LoudnessConfig>,
}

impl StandardizeSteps {
    /// The tools that run, in their fixed order
    pub fn plan(&self) -> Vec<ToolKind> {
        [
            (self.repair, ToolKind::Repair),
            (self.autotag.is_some(), ToolKind::Autotag),
            (self.analyzer.is_some(), ToolKind::Analyzer),
            (self.renamer.is_some(), ToolKind::Renamer),
            (self.converter.is_some(), ToolKind::Converter),
            (self.loudness.is_some(), ToolKind::Loudness),
        ]
        .into_iter()
        .filter_map(|(on, kind)| on.then_some(kind))
        .collect()
    }
}

/// Where it runs
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StandardizeScope {
    /// Every library folder (without the excluded ones)
    Library,
    /// One folder inside the library
    Folder { path: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct StandardizeRequest {
    /// The standardize profile's name (shown in the panel)
    pub profile: String,
    pub scope: StandardizeScope,
    pub steps: StandardizeSteps,
    /// Write nothing: the steps with a dry run run it, the others only list their files
    #[serde(default)]
    pub simulate: bool,
}

/// Why Start was refused
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum StandardizeRefusal {
    /// Another batch tool or standardize run is running
    Busy,
    /// No step is on
    NoSteps,
    /// Auto Tag is on without any platform
    NoPlatforms,
    /// The library has no folders
    NoLibrary,
    /// The folder is not inside the library
    OutsideLibrary,
    /// A folder of the scope is not there (drive unplugged)
    FolderGone,
    /// The background tasks log can't be opened (it carries the files between phases)
    Unavailable,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum StandardizeEvent {
    StandardizeRefused {
        reason: StandardizeRefusal,
    },
    /// The run ended: how many files went through every step, how many left on the way
    #[serde(rename_all = "camelCase")]
    StandardizeDone {
        job_id: String,
        stopped: bool,
        simulate: bool,
        #[ts(type = "number")]
        through: u64,
        #[ts(type = "number")]
        left: u64,
    },
}

crate::event_value!(StandardizeEvent);

type RepairProbe = dyn Fn(&Path, bool) -> RepairFileResult + Send + Sync;
type Analyze = dyn Fn(&Path, &AnalyzerConfig, &StopToken) -> AnalyzerFileResult + Send + Sync;

/// The per-file work of the tools that take it injected (tests); the real one by default
#[derive(Clone)]
pub struct Hooks {
    pub repair: Arc<RepairProbe>,
    pub analyze: Arc<Analyze>,
}

impl Default for Hooks {
    fn default() -> Hooks {
        let ffmpeg = waxlab_media::ffmpeg().map(PathBuf::from);
        Hooks {
            repair: Arc::new(move |file, fix| waxlab_tag::repair::probe_and_repair_file(file, fix, ffmpeg.as_deref())),
            analyze: Arc::new(crate::analyzer::analyze_file_stop),
        }
    }
}

fn refused(reason: StandardizeRefusal) -> Option<Value> {
    Some(StandardizeEvent::StandardizeRefused { reason }.into())
}

/// Any batch job (a tool or a standardize run) running now
fn busy(ctx: &AppContext) -> bool {
    ctx.jobs.is_running(JobKind::Standardize)
        || ctx
            .tool_jobs
            .with(|s| s.list_jobs(50))
            .is_some_and(|jobs| jobs.iter().any(|j| j.status == ToolJobStatus::Running))
}

/// The folders of the scope, checked
fn folders(scope: &StandardizeScope) -> Result<Vec<PathBuf>, StandardizeRefusal> {
    let library = crate::similarity::get_library_scope();
    let folders: Vec<PathBuf> = match scope {
        StandardizeScope::Library if library.roots.is_empty() => return Err(StandardizeRefusal::NoLibrary),
        StandardizeScope::Library => library.roots.iter().map(PathBuf::from).collect(),
        StandardizeScope::Folder { path } => {
            if !crate::similarity::is_path_in_library(&path.to_string_lossy()) {
                return Err(StandardizeRefusal::OutsideLibrary);
            }
            vec![path.clone()]
        }
    };
    if folders.iter().any(|f| !f.is_dir()) {
        return Err(StandardizeRefusal::FolderGone);
    }
    Ok(folders)
}

/// Start a run (see the module docs): `None` once it started, else why not
pub fn start(ctx: &AppContext, request: StandardizeRequest) -> Option<Value> {
    start_with(ctx, request, Hooks::default())
}

pub fn start_with(ctx: &AppContext, request: StandardizeRequest, hooks: Hooks) -> Option<Value> {
    let plan = request.steps.plan();
    if plan.is_empty() {
        return refused(StandardizeRefusal::NoSteps);
    }
    if let Some(TaggerConfigs::AutoTagger(c)) = &request.steps.autotag {
        if c.platforms.is_empty() {
            return refused(StandardizeRefusal::NoPlatforms);
        }
    }
    let folders = match folders(&request.scope) {
        Ok(f) => f,
        Err(reason) => return refused(reason),
    };
    if busy(ctx) {
        return refused(StandardizeRefusal::Busy);
    }
    let Ok(ticket) = ctx.jobs.begin(JobKind::Standardize, Policy::Exclusive) else {
        return refused(StandardizeRefusal::Busy);
    };
    let value = serde_json::to_value(&request).unwrap_or(Value::Null);
    let created = ctx.tool_jobs.with(|s| {
        let id = s.create_job(ToolKind::Standardize, &value)?;
        s.set_plan(&id, &plan)?;
        Ok(id)
    });
    let Some(job_id) = created else {
        return refused(StandardizeRefusal::Unavailable);
    };
    phases::spawn(ctx, ticket, job_id, request, folders, hooks);
    None
}

/// Resume an interrupted or stopped run (the tool jobs' Resume checked it can): its finished
/// phases are skipped, the stopped one resumes
pub fn resume(ctx: &AppContext, job_id: &str, request: StandardizeRequest) -> Option<Value> {
    resume_with(ctx, job_id, request, Hooks::default())
}

pub fn resume_with(ctx: &AppContext, job_id: &str, request: StandardizeRequest, hooks: Hooks) -> Option<Value> {
    let folders = match folders(&request.scope) {
        Ok(f) => f,
        Err(reason) => return refused(reason),
    };
    let Ok(ticket) = ctx.jobs.begin(JobKind::Standardize, Policy::Exclusive) else {
        return refused(StandardizeRefusal::Busy);
    };
    if ctx.tool_jobs.with(|s| s.reopen_job(job_id)).flatten().is_none() {
        return refused(StandardizeRefusal::Unavailable);
    }
    phases::spawn(ctx, ticket, job_id.to_string(), request, folders, hooks);
    None
}

/// Stop the run: the phase running now stops as its tool's Stop does, and no phase starts after it
pub fn stop(ctx: &AppContext) {
    ctx.jobs.stop(JobKind::Standardize);
    crate::repair::stop(ctx);
    crate::autotag::stop(ctx);
    crate::analyzer::stop(ctx);
    crate::renamer::stop(ctx);
    crate::converter::stop(ctx);
    crate::loudness::stop(ctx);
}
