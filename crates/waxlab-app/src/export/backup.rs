//! Backups (spec `docs/specs/backups.md`): each copy folder becomes an exact mirror of the
//! reference folder. The plan is pure (`waxlab_export::backup`); this module lists both sides,
//! applies the guards and does the work through `waxlab-fs`:
//!
//! 1. copies, updates (each atomic, optionally read back and compared), case renames, folders;
//! 2. only when all of that succeeded in a copy, its removals: to the trash, or into the hidden
//!    removed-files folder on a drive without one, or deleted for good when the user chose so.
//!
//! The reference is never written. A copy folder carries a hidden marker naming its backup, so
//! a different drive mounted at the same place is never mirrored without the user's word.

use super::m3u::Phase;
use super::note::{Change, ExportNote, RemovedTo};
use super::store::{self, ItemState};
use super::tally::ProblemCause;
use super::BackupOptions;
use crate::tooljobs::ItemState as Row;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use waxlab_export::backup::{self, Confirm, Entry, Plan, MARKER, REMOVED_DIR};
use waxlab_fs::{Conflict, FileSystem, FsError};

/// What a listing found besides the entries
#[derive(Debug, Default)]
pub(crate) struct Listing {
    pub entries: Vec<Entry>,
    /// Symbolic links (not followed)
    pub links: u64,
}

fn secs(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64)
}

/// Everything under `root` but the ignored names; any folder that cannot be read is an error
/// (a half listing would look like files to remove)
pub(crate) fn list(fs: &dyn FileSystem, root: &Path) -> Result<Listing, FsError> {
    let mut out = Listing::default();
    let mut pending = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, rel)) = pending.pop() {
        for child in fs.read_dir(&dir)? {
            let Some(name) = child.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            if backup::ignored(&name) {
                continue;
            }
            let meta = fs.symlink_metadata(&child)?;
            let child_rel = if rel.is_empty() { name } else { format!("{rel}/{name}") };
            if meta.file_type().is_symlink() {
                out.links += 1;
            } else if meta.is_dir() {
                out.entries.push(Entry {
                    rel: child_rel.clone(),
                    is_dir: true,
                    size: 0,
                    mtime: 0,
                });
                pending.push((child, child_rel));
            } else {
                out.entries.push(Entry {
                    rel: child_rel,
                    is_dir: false,
                    size: meta.len(),
                    mtime: secs(&meta),
                });
            }
        }
    }
    Ok(out)
}

fn at(root: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(root.to_path_buf(), |p, part| p.join(part))
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct MarkerFile {
    #[serde(default)]
    backup: String,
}

/// Who owns a copy folder, by its marker
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Owner {
    Ours,
    None,
    Other,
}

pub(crate) fn owner(copy: &Path, dest_id: &str) -> Owner {
    match std::fs::read(copy.join(MARKER)) {
        Err(_) => Owner::None,
        Ok(bytes) => match serde_json::from_slice::<MarkerFile>(&bytes) {
            Ok(m) if m.backup == dest_id => Owner::Ours,
            _ => Owner::Other,
        },
    }
}

fn write_marker(fs: &dyn FileSystem, copy: &Path, dest_id: &str) -> Result<(), FsError> {
    let json = serde_json::to_vec(&MarkerFile {
        backup: dest_id.to_string(),
    })
    .unwrap_or_default();
    waxlab_fs::write_atomic(fs, &copy.join(MARKER), &json)
}

/// The store key that says a copy was synced before
pub(crate) fn copy_key(copy: &Path) -> String {
    format!("copy:{}", super::norm(copy))
}

/// A copy's folder is there, or can be made (its parent is): a drive not plugged in is neither
pub(crate) fn reachable(copy: &Path) -> bool {
    copy.is_dir() || copy.parent().is_some_and(Path::is_dir)
}

/// Why this copy waits for the user: another folder than before, the first sync over files the
/// reference lacks, or many removals
pub(crate) fn confirm_needed(owner: &Owner, synced_before: bool, plan: &Plan) -> Option<Confirm> {
    match owner {
        Owner::Other => Some(Confirm::OtherFolder),
        Owner::None if synced_before => Some(Confirm::OtherFolder),
        Owner::None if !plan.remove.is_empty() => Some(Confirm::FirstSync),
        _ if plan.many_removals() => Some(Confirm::ManyRemovals),
        _ => None,
    }
}

/// The plan for one copy (listing it when it exists)
pub(crate) fn plan_copy(
    fs: &dyn FileSystem,
    opts: &BackupOptions,
    reference: &[Entry],
    copy: &Path,
) -> Result<Plan, FsError> {
    let copied = if copy.is_dir() { list(fs, copy)?.entries } else { vec![] };
    let same = |p: &backup::Pair| {
        fs.same_content(&at(&opts.reference, &p.reference), &at(copy, &p.copy))
            .unwrap_or(false)
    };
    Ok(backup::plan(reference, &copied, opts.compare, &same))
}

/// The reference's listing, or why the sync must not go on
pub(crate) fn reference_listing(fs: &dyn FileSystem, reference: &Path) -> Result<Listing, ProblemCause> {
    if !reference.is_dir() {
        return Err(ProblemCause::ReferenceGone);
    }
    let listing = list(fs, reference).map_err(|_| ProblemCause::ReferenceGone)?;
    if !listing.entries.iter().any(|e| !e.is_dir) {
        return Err(ProblemCause::ReferenceEmpty);
    }
    Ok(listing)
}

struct Copy<'a, 'p> {
    fs: &'a dyn FileSystem,
    opts: &'a BackupOptions,
    root: &'a Path,
    key: String,
    ph: &'a mut Phase<'p>,
    failed: bool,
}

impl Copy<'_, '_> {
    fn fail(&mut self, path: &Path, e: &FsError) {
        self.failed = true;
        let cause = match e {
            FsError::Mismatch(_) => ProblemCause::ChecksumMismatch,
            _ => ProblemCause::WriteFailed,
        };
        self.ph.tally.fail(&self.key, cause, &path.to_string_lossy());
        self.ph
            .log
            .file(path, Row::Failed, ExportNote::failed(e).message(), None);
    }

    fn file(&mut self, pair: &backup::Pair, change: Change) {
        let (from, to) = (at(&self.opts.reference, &pair.reference), at(self.root, &pair.copy));
        let parent = to.parent().unwrap_or(self.root).to_path_buf();
        let done = waxlab_fs::create_dir_all(self.fs, &parent)
            .and_then(|()| waxlab_fs::copy_file_replacing(self.fs, &from, &to, self.opts.verify));
        match done {
            Err(e) => self.fail(&to, &e),
            Ok(_) => {
                match change {
                    Change::Created => self.ph.tally.created += 1,
                    _ => self.ph.tally.updated += 1,
                }
                let note = ExportNote::BackupCopied { change };
                self.ph.log.file(&to, Row::Done, note.message(), Some(&from));
            }
        }
    }

    fn rename(&mut self, rel: &str, new_name: &str) {
        let path = at(self.root, rel);
        match waxlab_fs::rename(self.fs, &path, new_name) {
            Ok(to) => self
                .ph
                .log
                .file(&to, Row::Done, ExportNote::BackupRenamed.message(), None),
            Err(e) => self.fail(&path, &e),
        }
    }

    /// A file the reference no longer has: trash, the removed-files folder, or deleted
    fn remove(&mut self, rel: &str) {
        let path = at(self.root, rel);
        let removed = if self.opts.permanent {
            waxlab_fs::delete_permanently(self.fs, &path).map(|()| RemovedTo::Deleted)
        } else {
            match waxlab_fs::trash(self.fs, std::slice::from_ref(&path)) {
                Ok(()) => Ok(RemovedTo::Trash),
                Err(FsError::TrashUnavailable { .. }) => {
                    let kept = at(&self.root.join(REMOVED_DIR), rel);
                    let parent = kept.parent().unwrap_or(self.root).to_path_buf();
                    waxlab_fs::create_dir_all(self.fs, &parent)
                        .and_then(|()| waxlab_fs::move_(self.fs, &path, &kept, Conflict::KeepBoth))
                        .map(|_| RemovedTo::Folder)
                }
                Err(e) => Err(e),
            }
        };
        match removed {
            Ok(to) => {
                self.ph.tally.removed += 1;
                let note = ExportNote::BackupRemoved { to };
                self.ph.log.file(&path, Row::Done, note.message(), None);
            }
            Err(e) => self.fail(&path, &e),
        }
    }

    /// A folder the reference does not have, once nothing is left in it
    fn remove_dir(&mut self, rel: &str) {
        let path = at(self.root, rel);
        if self.fs.read_dir(&path).is_ok_and(|c| c.is_empty()) {
            if let Err(e) = waxlab_fs::delete_permanently(self.fs, &path) {
                self.fail(&path, &e);
            }
        }
    }

    /// Run the plan; true when stopped
    fn run(&mut self, plan: &Plan) -> bool {
        let stop = self.ph.stop;
        for (rel, name) in &plan.rename_case {
            self.rename(rel, name);
        }
        for rel in &plan.make_dirs {
            if let Err(e) = waxlab_fs::create_dir_all(self.fs, &at(self.root, rel)) {
                self.fail(&at(self.root, rel), &e);
            }
        }
        for (pairs, change) in [(&plan.create, Change::Created), (&plan.update, Change::Updated)] {
            for pair in pairs {
                if stop() {
                    return true;
                }
                self.file(pair, change);
            }
        }
        if self.failed {
            // Nothing goes from a copy that is not complete
            let held = plan.remove.len() as u64;
            self.ph
                .tally
                .problem(ProblemCause::RemovalsHeld, &self.root.to_string_lossy(), held);
            if held > 0 {
                let note = ExportNote::BackupRemovalsHeld { count: held };
                self.ph.log.file(self.root, Row::Skipped, note.message(), None);
            }
            return false;
        }
        for rel in &plan.remove {
            if stop() {
                return true;
            }
            self.remove(rel);
        }
        for rel in &plan.remove_dirs {
            self.remove_dir(rel);
        }
        false
    }
}

/// Sync every copy of a backup; true when stopped
pub(crate) fn sync(fs: &dyn FileSystem, dest_id: &str, opts: &BackupOptions, confirm: bool, ph: &mut Phase) -> bool {
    let reference = match reference_listing(fs, &opts.reference) {
        Ok(l) => l,
        Err(cause) => {
            ph.tally.fatal = Some(cause);
            ph.tally.problem(cause, &opts.reference.to_string_lossy(), 1);
            return false;
        }
    };
    ph.tally.problem(
        ProblemCause::LinkSkipped,
        &opts.reference.to_string_lossy(),
        reference.links,
    );
    let before: Vec<String> = store::items(dest_id)
        .unwrap_or_default()
        .into_iter()
        .map(|i| i.key)
        .collect();
    let mut plans = vec![];
    for root in &opts.copies {
        if !reachable(root) {
            ph.tally
                .problem(ProblemCause::CopyUnavailable, &root.to_string_lossy(), 1);
            ph.log
                .file(root, Row::Missing, ExportNote::BackupUnavailable.message(), None);
            continue;
        }
        match plan_copy(fs, opts, &reference.entries, root) {
            Ok(plan) => plans.push((root, plan)),
            Err(e) => {
                ph.tally
                    .fail(&copy_key(root), ProblemCause::WriteFailed, &root.to_string_lossy());
                ph.log.file(root, Row::Failed, ExportNote::failed(&e).message(), None);
            }
        }
    }
    let actions: usize = plans
        .iter()
        .map(|(_, p)| p.create.len() + p.update.len() + p.remove.len() + p.rename_case.len())
        .sum();
    ph.log.set_total(actions);
    for (root, plan) in plans {
        if (ph.stop)() {
            return true;
        }
        let key = copy_key(root);
        let owner = owner(root, dest_id);
        if let Some(reason) = confirm_needed(&owner, before.contains(&key), &plan).filter(|_| !confirm) {
            ph.tally
                .problem(ProblemCause::NeedsConfirmation, &root.to_string_lossy(), 1);
            let note = ExportNote::BackupConfirm { reason };
            ph.log.file(root, Row::Skipped, note.message(), None);
            continue;
        }
        let ready = waxlab_fs::create_dir_all(fs, root).and_then(|()| match owner {
            Owner::Ours => Ok(()),
            _ => write_marker(fs, root, dest_id),
        });
        if let Err(e) = ready {
            ph.tally.fail(&key, ProblemCause::WriteFailed, &root.to_string_lossy());
            ph.log.file(root, Row::Failed, ExportNote::failed(&e).message(), None);
            continue;
        }
        ph.tally.unchanged += plan.unchanged;
        ph.tally.problem(
            ProblemCause::NameCollision,
            plan.collisions.first().map_or("", String::as_str),
            plan.collisions.len() as u64,
        );
        ph.tally.problem(
            ProblemCause::Deferred,
            plan.deferred.first().map_or("", String::as_str),
            plan.deferred.len() as u64,
        );
        let mut copy = Copy {
            fs,
            opts,
            root,
            key: key.clone(),
            ph: &mut *ph,
            failed: false,
        };
        if copy.run(&plan) {
            return true;
        }
        let files = plan.unchanged + (plan.create.len() + plan.update.len()) as u64;
        ph.tally.set.push(ItemState {
            key,
            label: root.to_string_lossy().into_owned(),
            fingerprint: String::new(),
            tracks: files,
            external_id: String::new(),
        });
    }
    false
}

/// The size of a copy's removed-files folder (bytes, files)
pub(crate) fn removed_size(root: &Path) -> (u64, u64) {
    let mut total = (0, 0);
    let _ = waxlab_fs::walk(waxlab_fs::real(), &root.join(REMOVED_DIR), &mut |v| {
        if let waxlab_fs::Visit::File { len, .. } = v {
            total.0 += len;
            total.1 += 1;
        }
        std::ops::ControlFlow::Continue(())
    });
    total
}

/// Empty the removed-files folder of each copy
pub(crate) fn empty_removed(fs: &dyn FileSystem, opts: &BackupOptions) -> Result<(), FsError> {
    for root in &opts.copies {
        let dir = root.join(REMOVED_DIR);
        if dir.is_dir() {
            waxlab_fs::delete_permanently(fs, &dir)?;
        }
    }
    Ok(())
}
