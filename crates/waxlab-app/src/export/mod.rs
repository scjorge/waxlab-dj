//! Export & Sync (spec `docs/specs/library-export.md`, ADR 003): destinations (an M3U folder, Apple
//! Music on macOS) synced with the whole library or a selection of playlists, as background jobs.
//! A Backup destination (spec `docs/specs/backups.md`) mirrors a reference folder into copy
//! folders instead (`backup`).
//!
//! A destination keeps, per item it exported, a fingerprint (pending changes are the difference
//! with the plan now) and what it owns there (a file, a Music playlist). A sync is a parent job in
//! `tools.db` whose phases are tool jobs (`run`); it holds the batch slot from start to end.

mod backup;
mod backups;
mod m3u;
mod music;
mod note;
mod run;
mod source;
mod store;
mod tally;

use backups::{backup_copies, backup_preview, backup_rules, written_folders};
pub use backups::{
    backup_empty_removed, backup_empty_removed_with, BackupCopyPreview, BackupCopyState, BackupCopyView, BackupOptions,
    BackupSample,
};
pub use note::ExportNote;
pub use tally::{Problem, ProblemCause, SyncResult, SyncSummary};

use crate::context::AppContext;
use crate::jobs::{JobKind, Policy};
use crate::tooljobs::{ToolJobStatus, ToolKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
pub use waxlab_export::backup::{Compare, Confirm};
use waxlab_export::m3u::{Format, PathStyle};
use waxlab_export::music::MusicDriver;
use waxlab_export::names::Layout;
use waxlab_export::plan::{self, Change};
pub use waxlab_export::plan::{PlaylistChoice, Selection};
use waxlab_fs::FileSystem;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum DestinationKind {
    M3u,
    AppleMusic,
    Backup,
}

/// What to do with a file of the same name the destination did not write
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ExportConflict {
    #[default]
    Skip,
    Replace,
    KeepBoth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct M3uOptions {
    pub folder: PathBuf,
    #[serde(default)]
    pub format: Format,
    #[serde(default)]
    pub paths: PathStyle,
    #[serde(default)]
    pub layout: Layout,
    #[serde(default)]
    pub conflict: ExportConflict,
}

fn yes() -> bool {
    true
}

fn default_music_folder() -> String {
    "WaxLab DJ".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct AppleMusicOptions {
    /// The folder playlist in Music that holds everything this destination syncs
    #[serde(default = "default_music_folder")]
    pub folder_name: String,
    /// With the whole library: also a "Library" playlist in that folder
    #[serde(default = "yes")]
    pub library_playlist: bool,
    /// Make Music read the tags of files changed since the last sync
    #[serde(default = "yes")]
    pub refresh: bool,
}

/// A destination as the user set it up
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct ExportDestination {
    /// Empty for a new one (the backend gives it an id)
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub kind: DestinationKind,
    pub selection: Selection,
    pub m3u: Option<M3uOptions>,
    pub music: Option<AppleMusicOptions>,
    #[serde(default)]
    pub backup: Option<BackupOptions>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum DestinationState {
    Never,
    UpToDate,
    Pending,
    Warnings,
    Failed,
    Stopped,
    Running,
    Unavailable,
}

/// Why a destination can't sync now
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum Unavailable {
    /// The folder and its parent are not there (drive unplugged)
    FolderGone,
    /// Apple Music on a system other than macOS
    NotSupported,
    MusicNotInstalled,
    /// A backup's reference folder is not there
    ReferenceGone,
}

/// A destination with where it stands, for the screen
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DestinationView {
    pub destination: ExportDestination,
    pub state: DestinationState,
    pub unavailable: Option<Unavailable>,
    /// What changed since the last sync
    pub changes: Vec<Change>,
    /// Chosen folders and playlists that were deleted
    pub missing_choices: Vec<String>,
    pub last: Option<SyncSummary>,
    /// The sync running now
    pub running_job: Option<String>,
    /// A backup's copy folders
    pub copies: Vec<BackupCopyView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ExportRefusal {
    /// Another batch job (a tool, standardize, a sync) is running
    Busy,
    NotFound,
    Unavailable,
    NoName,
    NoFolder,
    /// Another destination uses that folder, or one inside or around it
    SameFolder,
    /// Apple Music on a system other than macOS
    NotSupported,
    /// The last sync has no failed items
    NothingToRetry,
    /// Neither the library nor any playlist is chosen
    NothingChosen,
    /// The background tasks log or the library database can't be opened
    StoreUnavailable,
    /// A saved destination keeps its type (its files or Music playlists are not the other's)
    KindChanged,
    /// A backup without a reference folder
    NoReference,
    /// A backup without a copy folder
    NoCopies,
    /// A backup copy that is the reference or inside it (or the reverse), two copies on the same
    /// folder, or a copy at a drive's root or the home folder
    UnsafeFolder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum PreviewAction {
    Create,
    Update,
    Remove,
    Keep,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRow {
    pub action: PreviewAction,
    pub label: String,
    #[ts(type = "number")]
    pub tracks: u64,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum ExportEvent {
    /// Every destination with its state, and the destination types this system supports
    ExportDestinations {
        destinations: Vec<DestinationView>,
        kinds: Vec<DestinationKind>,
    },
    #[serde(rename_all = "camelCase")]
    ExportHistory { dest_id: String, history: Vec<SyncSummary> },
    #[serde(rename_all = "camelCase")]
    ExportPreview { dest_id: String, rows: Vec<PreviewRow> },
    /// What a backup's sync would do in each copy
    #[serde(rename_all = "camelCase")]
    ExportBackupPreview {
        dest_id: String,
        copies: Vec<BackupCopyPreview>,
        /// Why nothing would happen at all (the reference is gone or empty)
        refused: Option<ProblemCause>,
    },
    #[serde(rename_all = "camelCase")]
    ExportRefused {
        dest_id: Option<String>,
        reason: ExportRefusal,
    },
    /// To the window that saved: the destination it saved (every window gets the new list)
    #[serde(rename_all = "camelCase")]
    ExportSaved { dest_id: String },
    #[serde(rename_all = "camelCase")]
    ExportDone {
        dest_id: String,
        name: String,
        summary: SyncSummary,
    },
}

crate::event_value!(ExportEvent);

/// The request a sync job keeps (Resume reads it back)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub destination: String,
    /// Only these items (a retry of the failed ones); empty: everything
    #[serde(default)]
    pub retry: Vec<String>,
    /// Apple Music: check that every track added before is still in Music (else weekly)
    #[serde(default)]
    pub full_check: bool,
    /// Backup: the user confirmed the copies that wait for it
    #[serde(default)]
    pub confirm: bool,
}

/// Where a sync writes: the disk and Music (fakes in tests)
#[derive(Clone)]
pub struct Deps {
    pub fs: Arc<dyn FileSystem>,
    pub music: Option<Arc<dyn MusicDriver>>,
}

impl Default for Deps {
    fn default() -> Deps {
        #[cfg(target_os = "macos")]
        let music: Option<Arc<dyn MusicDriver>> = Some(Arc::new(waxlab_export::AppleScriptMusic));
        #[cfg(not(target_os = "macos"))]
        let music: Option<Arc<dyn MusicDriver>> = None;
        Deps {
            fs: Arc::new(waxlab_fs::RealFs),
            music,
        }
    }
}

impl Deps {
    /// The destination types these deps can sync
    pub fn kinds(&self) -> Vec<DestinationKind> {
        let mut kinds = vec![DestinationKind::M3u];
        if self.music.is_some() {
            kinds.push(DestinationKind::AppleMusic);
        }
        kinds.push(DestinationKind::Backup);
        kinds
    }
}

fn refused(dest_id: Option<&str>, reason: ExportRefusal) -> Value {
    ExportEvent::ExportRefused {
        dest_id: dest_id.map(str::to_string),
        reason,
    }
    .into()
}

/// Any batch job (a tool, standardize, a sync) running now
fn busy(ctx: &AppContext) -> bool {
    ctx.jobs.is_running(JobKind::Export)
        || ctx.jobs.is_running(JobKind::Standardize)
        || ctx
            .tool_jobs
            .with(|s| s.list_jobs(50))
            .is_some_and(|jobs| jobs.iter().any(|j| j.status == ToolJobStatus::Running))
}

/// The running sync job of each destination
fn running(ctx: &AppContext) -> Vec<(String, String)> {
    let jobs = ctx.tool_jobs.with(|s| s.list_jobs(50)).unwrap_or_default();
    jobs.into_iter()
        .filter(|j| j.kind == ToolKind::Export && j.status == ToolJobStatus::Running)
        .filter_map(|j| {
            let req = ctx.tool_jobs.with(|s| s.request(&j.job_id)).flatten()?;
            let req: ExportRequest = serde_json::from_value(req).ok()?;
            Some((req.destination, j.job_id))
        })
        .collect()
}

fn unavailable(dest: &ExportDestination, deps: &Deps) -> Option<Unavailable> {
    match dest.kind {
        DestinationKind::M3u => {
            let folder = dest.m3u.as_ref().map(|o| o.folder.as_path()).unwrap_or(Path::new(""));
            let reachable = folder.is_dir() || folder.parent().is_some_and(Path::is_dir);
            (!reachable).then_some(Unavailable::FolderGone)
        }
        DestinationKind::AppleMusic => match &deps.music {
            None => Some(Unavailable::NotSupported),
            Some(m) if !m.installed() => Some(Unavailable::MusicNotInstalled),
            Some(_) => None,
        },
        DestinationKind::Backup => match &dest.backup {
            Some(o) if !o.reference.is_dir() => Some(Unavailable::ReferenceGone),
            Some(o) if !o.copies.iter().any(|c| backup::reachable(c)) => Some(Unavailable::FolderGone),
            Some(_) => None,
            None => Some(Unavailable::FolderGone),
        },
    }
}

/// Whether the destination keeps this item as a list of its own: Apple Music adds the library's
/// tracks without a library playlist when that option is off
pub(super) fn listed(item_key: &str, music: Option<&AppleMusicOptions>) -> bool {
    item_key != plan::LIBRARY_KEY || music.is_none_or(|m| m.library_playlist)
}

/// The selection as the destination lists it (see [`listed`])
fn listed_source(dest: &ExportDestination) -> source::Source {
    let mut source = source::load(&dest.selection).unwrap_or_default();
    source.items.retain(|i| listed(&i.key, dest.music.as_ref()));
    source
}

fn view(dest: ExportDestination, deps: &Deps, running: &[(String, String)]) -> DestinationView {
    // A backup mirrors folders: no playlists to compare
    let source = match dest.kind {
        DestinationKind::Backup => source::Source::default(),
        _ => listed_source(&dest),
    };
    let copies = backup_copies(&dest);
    let synced: Vec<_> = store::items(&dest.id)
        .unwrap_or_default()
        .iter()
        .map(|i| i.synced())
        .collect();
    let planned: Vec<_> = source.items.iter().map(|i| i.planned()).collect();
    // Music keeps its own folders and root as items: only playlists count as changes
    let synced: Vec<_> = synced
        .into_iter()
        .filter(|s| s.key.starts_with("playlist:") || s.key == plan::LIBRARY_KEY)
        .collect();
    let changes = plan::changes(&planned, &synced);
    let last = store::last_sync(&dest.id).ok().flatten();
    let unavailable = unavailable(&dest, deps);
    let running_job = running.iter().find(|(d, _)| *d == dest.id).map(|(_, j)| j.clone());
    let state = if running_job.is_some() {
        DestinationState::Running
    } else if unavailable.is_some() {
        DestinationState::Unavailable
    } else {
        match &last {
            None => DestinationState::Never,
            Some(l) if l.result == SyncResult::Failed => DestinationState::Failed,
            Some(l) if l.result == SyncResult::Stopped => DestinationState::Stopped,
            Some(_) if !changes.is_empty() => DestinationState::Pending,
            Some(l) if l.result == SyncResult::Warnings => DestinationState::Warnings,
            Some(_) => DestinationState::UpToDate,
        }
    };
    DestinationView {
        destination: dest,
        state,
        unavailable,
        changes,
        missing_choices: source.missing_choices,
        last,
        running_job,
        copies,
    }
}

/// Every destination with its state
pub fn list(ctx: &AppContext) -> Value {
    list_with(ctx, &Deps::default())
}

pub fn list_with(ctx: &AppContext, deps: &Deps) -> Value {
    let running = running(ctx);
    let destinations = store::destinations()
        .unwrap_or_default()
        .into_iter()
        .map(|d| view(d, deps, &running))
        .collect();
    ExportEvent::ExportDestinations {
        destinations,
        kinds: deps.kinds(),
    }
    .into()
}

/// Folders of two destinations that would write over each other's files
/// A folder as compared: `/` separators, no trailing one, any case where the disks usually ignore it
pub(crate) fn norm(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_string();
    if cfg!(any(windows, target_os = "macos")) {
        s.to_lowercase()
    } else {
        s
    }
}

fn overlaps(a: &Path, b: &Path) -> bool {
    let (a, b) = (norm(a), norm(b));
    a == b || a.starts_with(&format!("{b}/")) || b.starts_with(&format!("{a}/"))
}

/// Add or change a destination: the list again, or why not
pub fn save(ctx: &AppContext, dest: ExportDestination) -> Value {
    save_with(ctx, dest, &Deps::default())
}

pub fn save_with(ctx: &AppContext, mut dest: ExportDestination, deps: &Deps) -> Value {
    let given = dest.id.clone();
    let id = (!given.is_empty()).then_some(given.as_str());
    dest.name = dest.name.trim().to_string();
    if dest.name.is_empty() {
        return refused(id, ExportRefusal::NoName);
    }
    if !deps.kinds().contains(&dest.kind) {
        return refused(id, ExportRefusal::NotSupported);
    }
    if dest.selection.is_empty() && dest.kind != DestinationKind::Backup {
        return refused(id, ExportRefusal::NothingChosen);
    }
    let existing = id.and_then(|i| store::destination(i).ok().flatten());
    if existing.as_ref().is_some_and(|e| e.kind != dest.kind) {
        return refused(id, ExportRefusal::KindChanged);
    }
    match dest.kind {
        DestinationKind::M3u => {
            let Some(o) = &dest.m3u else {
                return refused(id, ExportRefusal::NoFolder);
            };
            if !o.folder.is_absolute() {
                return refused(id, ExportRefusal::NoFolder);
            }
            let others = store::destinations().unwrap_or_default();
            let clash = others.iter().filter(|d| d.id != dest.id).filter_map(|d| d.m3u.as_ref());
            if clash.into_iter().any(|other| overlaps(&other.folder, &o.folder)) {
                return refused(id, ExportRefusal::SameFolder);
            }
            let backups = others
                .iter()
                .filter(|d| d.id != dest.id)
                .filter_map(|d| d.backup.as_ref());
            if backups.flat_map(written_folders).any(|f| overlaps(&f, &o.folder)) {
                return refused(id, ExportRefusal::SameFolder);
            }
            dest.music = None;
            dest.backup = None;
        }
        DestinationKind::AppleMusic => {
            let music = dest.music.get_or_insert(AppleMusicOptions {
                folder_name: default_music_folder(),
                library_playlist: true,
                refresh: true,
            });
            music.folder_name = waxlab_fs::sanitize_component(music.folder_name.trim(), "WaxLab DJ");
            dest.m3u = None;
        }
        DestinationKind::Backup => {
            if let Err(reason) = backup_rules(&dest) {
                return refused(id, reason);
            }
            dest.m3u = None;
            dest.music = None;
        }
    }
    let Ok(saved) = store::save(dest) else {
        return refused(id, ExportRefusal::StoreUnavailable);
    };
    if moved_folder(existing.as_ref(), &saved).is_err() {
        return refused(id, ExportRefusal::StoreUnavailable);
    }
    ctx.events.emit(list_with(ctx, deps));
    ExportEvent::ExportSaved { dest_id: saved.id }.into()
}

/// An M3U destination saved in another folder: the old one is cleaned at the next sync, which
/// starts afresh in the new one (a folder it moves back to is its own again)
fn moved_folder(before: Option<&ExportDestination>, now: &ExportDestination) -> anyhow::Result<()> {
    let folder = |d: &ExportDestination| d.m3u.as_ref().map(|o| o.folder.clone());
    let (Some(old), Some(new)) = (before.and_then(folder), folder(now)) else {
        return Ok(());
    };
    if norm(&old) == norm(&new) {
        return Ok(());
    }
    store::set_retired(&now.id, &old, true)?;
    for gone in store::retired(&now.id)?.iter().filter(|f| norm(f) == norm(&new)) {
        store::set_retired(&now.id, gone, false)?;
    }
    store::forget_items(&now.id)
}

/// Delete a destination and its sync state (nothing in the destination itself is touched)
pub fn delete(ctx: &AppContext, id: &str) -> Value {
    if running(ctx).iter().any(|(d, _)| d == id) {
        return refused(Some(id), ExportRefusal::Busy);
    }
    if store::delete(id).is_err() {
        return refused(Some(id), ExportRefusal::StoreUnavailable);
    }
    list(ctx)
}

pub fn history(id: &str) -> Value {
    ExportEvent::ExportHistory {
        dest_id: id.to_string(),
        history: store::history(id).unwrap_or_default(),
    }
    .into()
}

/// What a sync would do now, writing nothing
pub fn preview(id: &str) -> Value {
    preview_with(id, &Deps::default())
}

pub fn preview_with(id: &str, deps: &Deps) -> Value {
    let Ok(Some(dest)) = store::destination(id) else {
        return refused(Some(id), ExportRefusal::NotFound);
    };
    if let (DestinationKind::Backup, Some(opts)) = (dest.kind, &dest.backup) {
        return backup_preview(&dest, opts, deps);
    }
    let source = listed_source(&dest);
    let before = store::items(id).unwrap_or_default();
    let mut rows: Vec<PreviewRow> = source
        .items
        .iter()
        .map(|item| {
            let action = match before.iter().find(|b| b.key == item.key) {
                None => PreviewAction::Create,
                Some(b) if b.fingerprint != item.fingerprint() => PreviewAction::Update,
                Some(_) => PreviewAction::Keep,
            };
            PreviewRow {
                action,
                label: item.label.clone(),
                tracks: item.tracks.len() as u64,
            }
        })
        .collect();
    rows.extend(
        before
            .iter()
            .filter(|b| b.key.starts_with("playlist:") || b.key == plan::LIBRARY_KEY)
            .filter(|b| !source.items.iter().any(|i| i.key == b.key))
            .map(|b| PreviewRow {
                action: PreviewAction::Remove,
                label: b.label.clone(),
                tracks: b.tracks,
            }),
    );
    ExportEvent::ExportPreview {
        dest_id: id.to_string(),
        rows,
    }
    .into()
}

/// Start a sync (only the failed items of the last one with `retry_failed`): `None` once it
/// started, else why not. `confirm`: a backup's copies that wait for the user go ahead.
pub fn sync(ctx: &AppContext, id: &str, retry_failed: bool, full_check: bool, confirm: bool) -> Option<Value> {
    start_with(ctx, id, retry_failed, full_check, confirm, Deps::default())
}

pub fn sync_with(ctx: &AppContext, id: &str, retry_failed: bool, deps: Deps) -> Option<Value> {
    start_with(ctx, id, retry_failed, false, false, deps)
}

/// A backup sync with the user's confirmation for the copies that wait for it
pub fn sync_confirmed_with(ctx: &AppContext, id: &str, deps: Deps) -> Option<Value> {
    start_with(ctx, id, false, false, true, deps)
}

/// A sync that checks every track the Apple Music destination added (the "Check every track" action)
pub fn full_check_with(ctx: &AppContext, id: &str, deps: Deps) -> Option<Value> {
    start_with(ctx, id, false, true, false, deps)
}

fn start_with(
    ctx: &AppContext,
    id: &str,
    retry_failed: bool,
    full_check: bool,
    confirm: bool,
    deps: Deps,
) -> Option<Value> {
    let Ok(Some(dest)) = store::destination(id) else {
        return Some(refused(Some(id), ExportRefusal::NotFound));
    };
    let retry = if retry_failed {
        let keys = store::last_sync(id)
            .ok()
            .flatten()
            .map(|l| l.failed_keys)
            .unwrap_or_default();
        if keys.is_empty() {
            return Some(refused(Some(id), ExportRefusal::NothingToRetry));
        }
        keys
    } else {
        vec![]
    };
    if unavailable(&dest, &deps).is_some() {
        return Some(refused(Some(id), ExportRefusal::Unavailable));
    }
    if busy(ctx) {
        return Some(refused(Some(id), ExportRefusal::Busy));
    }
    let Ok(ticket) = ctx.jobs.begin(JobKind::Export, Policy::Exclusive) else {
        return Some(refused(Some(id), ExportRefusal::Busy));
    };
    let request = ExportRequest {
        destination: dest.id.clone(),
        retry,
        full_check,
        confirm,
    };
    let value = serde_json::to_value(&request).unwrap_or(Value::Null);
    let phases = run::phases(dest.kind);
    let created = ctx.tool_jobs.with(|s| {
        let job = s.create_job(ToolKind::Export, &value)?;
        s.set_plan(&job, &phases)?;
        Ok(job)
    });
    let Some(job_id) = created else {
        return Some(refused(Some(id), ExportRefusal::StoreUnavailable));
    };
    run::spawn(ctx, ticket, job_id, dest, request, deps);
    None
}

/// Resume an interrupted or stopped sync: finished phases are skipped, the stopped one resumes
pub fn resume(ctx: &AppContext, job_id: &str, request: ExportRequest) -> Option<Value> {
    resume_with(ctx, job_id, request, Deps::default())
}

pub fn resume_with(ctx: &AppContext, job_id: &str, request: ExportRequest, deps: Deps) -> Option<Value> {
    let id = request.destination.clone();
    let Ok(Some(dest)) = store::destination(&id) else {
        return Some(refused(Some(&id), ExportRefusal::NotFound));
    };
    if unavailable(&dest, &deps).is_some() {
        return Some(refused(Some(&id), ExportRefusal::Unavailable));
    }
    if busy(ctx) {
        return Some(refused(Some(&id), ExportRefusal::Busy));
    }
    let Ok(ticket) = ctx.jobs.begin(JobKind::Export, Policy::Exclusive) else {
        return Some(refused(Some(&id), ExportRefusal::Busy));
    };
    if ctx.tool_jobs.with(|s| s.reopen_job(job_id)).flatten().is_none() {
        return Some(refused(Some(&id), ExportRefusal::StoreUnavailable));
    }
    run::spawn(ctx, ticket, job_id.to_string(), dest, request, deps);
    None
}

/// Stop the running sync: its current phase stops between items, no later phase starts
pub fn stop(ctx: &AppContext) {
    ctx.jobs.stop(JobKind::Export);
}
