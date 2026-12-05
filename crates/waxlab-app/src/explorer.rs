//! Explorer (task 3.4): list folders, rename, create folders, trash, copy / move / duplicate /
//! delete, open and reveal. Long copies, moves and deletes from the UI run in the transfer worker;
//! [`transfer_request`] builds its job with the Explorer's rules. The direct operations below are
//! for the CLI and for small, synchronous changes.
//!
//! Every change goes through `waxlab-fs` on `ctx.fs` and tells the library what moved or went away.

use crate::context::AppContext;
use crate::events::CommonEvent;
use anyhow::{anyhow, Error};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use ts_rs::TS;
use waxlab_fs::{Conflict, Transfer};
use waxlab_playlist::PLAYLIST_EXTENSIONS;
use waxlab_transfer::{ConflictPolicy, CreateJobRequest, TransferJobOptions, TransferOp};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerEntry {
    pub path: PathBuf,
    pub filename: String,
    pub dir: bool,
    pub playlist: bool,
    pub is_audio: bool,
    pub ext: String,
    pub size: u64,
    pub mtime_sec: i64,
    pub readonly: bool,
}

/// The folder shown when none is given: Music, else home
pub fn default_dir() -> Option<PathBuf> {
    let dirs = directories::UserDirs::new()?;
    Some(
        dirs.audio_dir()
            .map(|p| p.to_owned())
            .unwrap_or_else(|| dirs.home_dir().to_owned()),
    )
}

/// Entries of `path` (default folder when None), folders first then by name, ignoring case.
/// Returns the resolved folder, which is what the pane shows.
pub fn list(
    ctx: &AppContext,
    path: Option<PathBuf>,
    show_hidden: bool,
) -> Result<(PathBuf, Vec<ExplorerEntry>), Error> {
    let target = match path {
        Some(p) => p,
        None => default_dir().ok_or_else(|| anyhow!("Invalid home dir!"))?,
    };
    let canon = ctx
        .fs
        .canonicalize(&target)
        .map(|p| dunce::simplified(&p).to_path_buf())
        .unwrap_or(target);
    if !ctx.fs.metadata(&canon).map(|m| m.is_dir()).unwrap_or(false) {
        return Err(anyhow!("Not a directory: {}", canon.display()));
    }

    let mut entries = Vec::new();
    for p in ctx.fs.read_dir(&canon)? {
        let Some(filename) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) else {
            continue;
        };
        if !show_hidden && filename.starts_with('.') {
            continue;
        }
        let Ok(meta) = ctx.fs.metadata(&p) else { continue };
        let dir = meta.is_dir();
        let ext = if dir {
            String::new()
        } else {
            p.extension()
                .and_then(|s| s.to_str())
                .map(|s| s.to_lowercase())
                .unwrap_or_default()
        };
        let lower = filename.to_lowercase();
        let playlist = !dir && PLAYLIST_EXTENSIONS.iter().any(|e| lower.ends_with(e));
        let is_audio = !dir && waxlab_media::formats::is_supported(&ext);
        let mtime_sec = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        entries.push(ExplorerEntry {
            path: p,
            filename,
            dir,
            playlist,
            is_audio,
            ext,
            size: if dir { 0 } else { meta.len() },
            mtime_sec,
            readonly: meta.permissions().readonly(),
        });
    }
    entries.sort_by_cached_key(|e| (!e.dir, e.filename.to_lowercase()));
    Ok((canon, entries))
}

fn lossy(p: &Path) -> String {
    p.to_string_lossy().to_string()
}

/// Rename in place; never overwrites, applies case-only changes (R-015). Returns `(old, new)`.
pub fn rename(ctx: &AppContext, path: &Path, new_name: &str) -> Result<(String, String), Error> {
    let dst = waxlab_fs::rename(ctx.fs.as_ref(), path, new_name)?;
    let pair = (lossy(path), lossy(&dst));
    ctx.library.paths_moved(std::slice::from_ref(&pair));
    Ok(pair)
}

/// New folder `name` inside `parent` (never reuses an existing one)
pub fn mkdir(ctx: &AppContext, parent: &Path, name: &str) -> Result<PathBuf, Error> {
    Ok(waxlab_fs::create_dir(ctx.fs.as_ref(), parent, name)?)
}

/// Explorer events
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum ExplorerEvent {
    /// A pane's folder listing
    #[serde(rename = "explorerList", rename_all = "camelCase")]
    List {
        pane_id: Option<String>,
        path: PathBuf,
        entries: Vec<ExplorerEntry>,
    },
    /// A listing that failed: still answers the pane, so it never stays stuck loading
    #[serde(rename = "explorerList", rename_all = "camelCase")]
    ListFailed {
        pane_id: Option<String>,
        path: Option<PathBuf>,
        error: String,
    },
    /// A rename (`op: "rename"`, `pairs: [[old, new]]`) or a new folder (`op: "mkdir"`, `createdPath`)
    #[serde(rename = "explorerOpDone", rename_all = "camelCase")]
    OpDone {
        op: ExplorerOp,
        pane_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        pairs: Option<Vec<(String, String)>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        created_path: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ExplorerOp {
    Rename,
    Mkdir,
}

crate::event_value!(ExplorerEvent);

/// `explorerList {paneId, path, entries}`. A failure still answers the pane (with `error`) so it
/// never stays stuck loading.
pub fn list_reply(
    ctx: &AppContext,
    path: Option<PathBuf>,
    show_hidden: bool,
    pane_id: Option<String>,
) -> serde_json::Value {
    match list(ctx, path.clone(), show_hidden) {
        Ok((path, entries)) => ExplorerEvent::List { pane_id, path, entries }.into(),
        Err(e) => list_error_reply(pane_id, path, &e.to_string()),
    }
}

/// `explorerList` for a listing that failed
pub fn list_error_reply(pane_id: Option<String>, path: Option<PathBuf>, error: &str) -> serde_json::Value {
    ExplorerEvent::ListFailed {
        pane_id,
        path,
        error: error.to_string(),
    }
    .into()
}

/// `explorerOpDone {op: rename, pairs: [[old, new]]}`, or `error`
pub fn rename_reply(ctx: &AppContext, path: &Path, new_name: &str, pane_id: Option<String>) -> serde_json::Value {
    match rename(ctx, path, new_name) {
        Ok(pair) => ExplorerEvent::OpDone {
            op: ExplorerOp::Rename,
            pane_id,
            pairs: Some(vec![pair]),
            created_path: None,
        }
        .into(),
        Err(e) => CommonEvent::failure(&e),
    }
}

/// `explorerOpDone {op: mkdir, createdPath}`, or `error`
pub fn mkdir_reply(ctx: &AppContext, parent: &Path, name: &str, pane_id: Option<String>) -> serde_json::Value {
    match mkdir(ctx, parent, name) {
        Ok(created) => ExplorerEvent::OpDone {
            op: ExplorerOp::Mkdir,
            pane_id,
            pairs: None,
            created_path: Some(created),
        }
        .into(),
        Err(e) => CommonEvent::failure(&e),
    }
}

/// Move to the trash (`DeleteFiles`: Tag editor, Converter...). Refuses on drives without a
/// trash instead of deleting for good (R-024).
pub fn trash_files(ctx: &AppContext, paths: &[String]) -> Result<(), Error> {
    let list: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    waxlab_fs::trash(ctx.fs.as_ref(), &list)?;
    ctx.library.files_deleted(paths);
    Ok(())
}

fn conflict(overwrite: bool) -> Conflict {
    if overwrite {
        Conflict::Replace
    } else {
        Conflict::KeepBoth
    }
}

fn source_name(src: &Path) -> Result<&str, Error> {
    src.file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("Invalid source filename: {}", src.display()))
}

fn pair(src: &Path, t: &Transfer) -> Option<(String, String)> {
    // Only the item was skipped (same file, nothing to do): no pair to report
    if t.files == 0 && t.replaced == 0 && t.skipped > 0 {
        return None;
    }
    Some((lossy(src), lossy(&t.dest)))
}

fn exists(ctx: &AppContext, p: &Path) -> bool {
    ctx.fs.symlink_metadata(p).is_ok()
}

fn require_dir(ctx: &AppContext, dir: &Path) -> Result<(), Error> {
    if ctx.fs.metadata(dir).map(|m| m.is_dir()).unwrap_or(false) {
        Ok(())
    } else {
        Err(anyhow!("Destination is not a directory: {}", dir.display()))
    }
}

/// Copy into `dst_dir`. `overwrite`: merge folders and replace files atomically; otherwise the
/// incoming item gets a free name (`song (copy).mp3`).
pub fn copy(
    ctx: &AppContext,
    sources: &[PathBuf],
    dst_dir: &Path,
    overwrite: bool,
) -> Result<Vec<(String, String)>, Error> {
    require_dir(ctx, dst_dir)?;
    let mut pairs = Vec::new();
    for src in sources.iter().filter(|p| exists(ctx, p)) {
        let t = waxlab_fs::copy(
            ctx.fs.as_ref(),
            src,
            &dst_dir.join(source_name(src)?),
            conflict(overwrite),
        )?;
        pairs.extend(pair(src, &t));
    }
    Ok(pairs)
}

/// Move into `dst_dir`. `overwrite`: merge folders (never deleting the destination first, A1) and
/// replace files atomically; otherwise the incoming item gets a free name.
pub fn move_entries(
    ctx: &AppContext,
    sources: &[PathBuf],
    dst_dir: &Path,
    overwrite: bool,
) -> Result<Vec<(String, String)>, Error> {
    require_dir(ctx, dst_dir)?;
    let mut pairs = Vec::new();
    let result = sources.iter().filter(|p| exists(ctx, p)).try_for_each(|src| {
        let dst = dst_dir.join(source_name(src)?);
        let t = waxlab_fs::move_(ctx.fs.as_ref(), src, &dst, conflict(overwrite))?;
        pairs.extend(pair(src, &t));
        Ok::<(), Error>(())
    });
    // Also when an item failed: the ones before it did move
    ctx.library.paths_moved(&pairs);
    result.map(|()| pairs)
}

/// Copy next to the source with a free name
pub fn duplicate(ctx: &AppContext, sources: &[PathBuf]) -> Result<Vec<(String, String)>, Error> {
    let mut pairs = Vec::new();
    for src in sources.iter().filter(|p| exists(ctx, p)) {
        let t = waxlab_fs::copy(ctx.fs.as_ref(), src, src, Conflict::KeepBoth)?;
        pairs.extend(pair(src, &t));
    }
    Ok(pairs)
}

/// Trash (or delete for good) the paths that exist; returns them
pub fn delete(ctx: &AppContext, paths: &[PathBuf], permanent: bool) -> Result<Vec<String>, Error> {
    let existing: Vec<PathBuf> = paths.iter().filter(|p| exists(ctx, p)).cloned().collect();
    if existing.is_empty() {
        return Ok(Vec::new());
    }
    if !permanent {
        waxlab_fs::trash(ctx.fs.as_ref(), &existing)?;
        let gone: Vec<String> = existing.iter().map(|p| lossy(p)).collect();
        ctx.library.files_deleted(&gone);
        return Ok(gone);
    }
    let mut gone = Vec::new();
    let result = existing.iter().try_for_each(|p| {
        waxlab_fs::delete_permanently(ctx.fs.as_ref(), p)?;
        gone.push(lossy(p));
        Ok::<(), Error>(())
    });
    // Also when an item failed: the ones before it are gone
    ctx.library.files_deleted(&gone);
    result.map(|()| gone)
}

pub fn open(ctx: &AppContext, path: &Path) {
    ctx.desktop.open(path);
}

pub fn reveal(ctx: &AppContext, path: &Path) {
    ctx.desktop.reveal(path);
}

/// Options of an Explorer copy / move / duplicate as the UI sends them
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct TransferOptions {
    /// Old clients: true = overwrite, false = keep both
    pub overwrite: Option<bool>,
    pub conflict_policy: Option<ConflictPolicy>,
    pub verify_checksum: Option<bool>,
    pub sanitize_fat_names: Option<bool>,
}

/// The transfer-worker job for an Explorer operation. Defaults: keep both on conflict, no
/// checksum, FAT-safe names.
pub fn transfer_request(
    op: TransferOp,
    sources: Vec<PathBuf>,
    dest_dir: Option<PathBuf>,
    pane_id: Option<String>,
    opts: TransferOptions,
) -> CreateJobRequest {
    let options = match op {
        TransferOp::Delete | TransferOp::DeletePermanent => TransferJobOptions::default(),
        _ => TransferJobOptions {
            conflict_policy: opts.conflict_policy.unwrap_or(if opts.overwrite.unwrap_or(false) {
                ConflictPolicy::Overwrite
            } else {
                ConflictPolicy::Rename
            }),
            verify_checksum: opts.verify_checksum.unwrap_or(false),
            sanitize_fat_names: opts.sanitize_fat_names.unwrap_or(true),
        },
    };
    CreateJobRequest {
        op,
        sources,
        dest_dir,
        pane_id,
        options,
    }
}
