//! The Backup kind of Export & Sync (spec docs/specs/backups.md): its options and views, the rules
//! that keep its folders safe to mirror, and the preview. The sync itself is in `backup.rs`.

use super::*;

/// A backup: copy folders kept as exact mirrors of the reference folder
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct BackupOptions {
    /// The folder the copies follow (never written)
    pub reference: PathBuf,
    pub copies: Vec<PathBuf>,
    #[serde(default)]
    pub compare: Compare,
    /// Read each copied file back and compare it with the original
    #[serde(default = "yes")]
    pub verify: bool,
    /// Delete removed files for good instead of the trash
    #[serde(default)]
    pub permanent: bool,
}

/// Where a backup's copy folder stands
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum BackupCopyState {
    /// Synced before by this backup
    Ready,
    /// Not synced yet
    New,
    /// Its drive or folder is not there
    Unplugged,
    /// Not the folder synced before, or one of another backup
    OtherFolder,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct BackupCopyView {
    pub path: PathBuf,
    pub state: BackupCopyState,
    /// What the removed-files folder holds (drives without a trash)
    #[ts(type = "number")]
    pub removed_bytes: u64,
    #[ts(type = "number")]
    pub removed_files: u64,
}

/// What a sync would do in one copy of a backup
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct BackupCopyPreview {
    pub path: PathBuf,
    pub state: BackupCopyState,
    /// Why the sync of this copy waits for the user's word
    pub confirm: Option<Confirm>,
    #[ts(type = "number")]
    pub create: u64,
    #[ts(type = "number")]
    pub update: u64,
    #[ts(type = "number")]
    pub rename: u64,
    #[ts(type = "number")]
    pub remove: u64,
    #[ts(type = "number")]
    pub unchanged: u64,
    #[ts(type = "number")]
    pub collisions: u64,
    /// The first files of each list (relative to the copy)
    pub samples: Vec<BackupSample>,
    /// The copy could not be listed
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct BackupSample {
    pub action: PreviewAction,
    pub path: String,
}

pub(super) fn copy_state(dest: &ExportDestination, copy: &Path, synced: &[String]) -> BackupCopyState {
    if !backup::reachable(copy) {
        return BackupCopyState::Unplugged;
    }
    let before = synced.contains(&backup::copy_key(copy));
    match backup::owner(copy, &dest.id) {
        backup::Owner::Ours => BackupCopyState::Ready,
        backup::Owner::Other => BackupCopyState::OtherFolder,
        backup::Owner::None if before => BackupCopyState::OtherFolder,
        backup::Owner::None => BackupCopyState::New,
    }
}

pub(super) fn backup_copies(dest: &ExportDestination) -> Vec<BackupCopyView> {
    let Some(opts) = &dest.backup else { return vec![] };
    let synced: Vec<String> = store::items(&dest.id)
        .unwrap_or_default()
        .into_iter()
        .map(|i| i.key)
        .collect();
    opts.copies
        .iter()
        .map(|c| {
            let (removed_bytes, removed_files) = backup::removed_size(c);
            BackupCopyView {
                path: c.clone(),
                state: copy_state(dest, c, &synced),
                removed_bytes,
                removed_files,
            }
        })
        .collect()
}

/// The folders a backup writes: its copies
pub(super) fn written_folders(o: &BackupOptions) -> Vec<PathBuf> {
    o.copies.clone()
}

/// A drive's root (`/`, `C:\`, a mounted volume) or the home folder: never a whole copy, it would
/// be mirrored (removals included) over everything on it
fn is_root_or_home(p: &Path) -> bool {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    p.parent().is_none()
        || home.is_some_and(|h| norm(&h) == norm(p))
        || crate::volumes::mounted_volume_dirs()
            .iter()
            .any(|(_, mount)| norm(Path::new(mount)) == norm(p))
}

/// A backup's folders are safe to mirror: one reference, copies apart from it, from each other,
/// from drive roots and the home folder, and from what other destinations write
pub(super) fn backup_rules(dest: &ExportDestination) -> Result<(), ExportRefusal> {
    let Some(o) = &dest.backup else {
        return Err(ExportRefusal::NoReference);
    };
    if !o.reference.is_absolute() {
        return Err(ExportRefusal::NoReference);
    }
    if o.copies.is_empty() {
        return Err(ExportRefusal::NoCopies);
    }
    for (i, c) in o.copies.iter().enumerate() {
        if !c.is_absolute() || overlaps(c, &o.reference) || is_root_or_home(c) {
            return Err(ExportRefusal::UnsafeFolder);
        }
        if o.copies[..i].iter().any(|other| overlaps(other, c)) {
            return Err(ExportRefusal::UnsafeFolder);
        }
    }
    let others = store::destinations().unwrap_or_default();
    let others: Vec<_> = others.iter().filter(|d| d.id != dest.id).collect();
    let m3u = others.iter().filter_map(|d| d.m3u.as_ref()).map(|m| m.folder.clone());
    let copies = others
        .iter()
        .filter_map(|d| d.backup.as_ref())
        .flat_map(written_folders);
    let written: Vec<PathBuf> = m3u.chain(copies).collect();
    // Our copies must not touch what others write; our reference must not be mirrored over
    let ours = o.copies.iter().chain(std::iter::once(&o.reference));
    if ours.into_iter().any(|f| written.iter().any(|w| overlaps(w, f))) {
        return Err(ExportRefusal::SameFolder);
    }
    Ok(())
}

pub(super) fn backup_preview(dest: &ExportDestination, opts: &BackupOptions, deps: &Deps) -> Value {
    let event = |copies, refused| -> Value {
        ExportEvent::ExportBackupPreview {
            dest_id: dest.id.clone(),
            copies,
            refused,
        }
        .into()
    };
    let reference = match backup::reference_listing(deps.fs.as_ref(), &opts.reference) {
        Ok(l) => l,
        Err(cause) => return event(vec![], Some(cause)),
    };
    let synced: Vec<String> = store::items(&dest.id)
        .unwrap_or_default()
        .into_iter()
        .map(|i| i.key)
        .collect();
    let copies = opts
        .copies
        .iter()
        .map(|c| {
            let state = copy_state(dest, c, &synced);
            let mut row = BackupCopyPreview {
                path: c.clone(),
                state,
                confirm: None,
                create: 0,
                update: 0,
                rename: 0,
                remove: 0,
                unchanged: 0,
                collisions: 0,
                samples: vec![],
                error: None,
            };
            if state == BackupCopyState::Unplugged {
                return row;
            }
            match backup::plan_copy(deps.fs.as_ref(), opts, &reference.entries, c) {
                Err(e) => row.error = Some(e.to_string()),
                Ok(plan) => {
                    let owner = backup::owner(c, &dest.id);
                    row.confirm = backup::confirm_needed(&owner, synced.contains(&backup::copy_key(c)), &plan);
                    row.create = plan.create.len() as u64;
                    row.update = plan.update.len() as u64;
                    row.rename = plan.rename_case.len() as u64;
                    row.remove = plan.remove.len() as u64;
                    row.unchanged = plan.unchanged;
                    row.collisions = plan.collisions.len() as u64;
                    row.samples = backup_samples(&plan);
                }
            }
            row
        })
        .collect();
    event(copies, None)
}

/// Up to 100 files of each list of a plan, removals first (what the user checks before confirming)
fn backup_samples(plan: &waxlab_export::backup::Plan) -> Vec<BackupSample> {
    const EACH: usize = 100;
    let sample = |action, paths: Vec<&String>| {
        paths
            .into_iter()
            .take(EACH)
            .map(move |p| BackupSample {
                action,
                path: p.clone(),
            })
            .collect::<Vec<_>>()
    };
    let mut out = sample(PreviewAction::Remove, plan.remove.iter().collect());
    out.extend(sample(
        PreviewAction::Create,
        plan.create.iter().map(|p| &p.copy).collect(),
    ));
    out.extend(sample(
        PreviewAction::Update,
        plan.update.iter().map(|p| &p.copy).collect(),
    ));
    out
}

/// Empty the removed-files folders of a backup's copies (deleted for good)
pub fn backup_empty_removed(ctx: &AppContext, id: &str) -> Value {
    backup_empty_removed_with(ctx, id, &Deps::default())
}

pub fn backup_empty_removed_with(ctx: &AppContext, id: &str, deps: &Deps) -> Value {
    let Ok(Some(dest)) = store::destination(id) else {
        return refused(Some(id), ExportRefusal::NotFound);
    };
    if running(ctx).iter().any(|(d, _)| d == id) {
        return refused(Some(id), ExportRefusal::Busy);
    }
    if let Some(opts) = &dest.backup {
        if backup::empty_removed(deps.fs.as_ref(), opts).is_err() {
            return refused(Some(id), ExportRefusal::Unavailable);
        }
    }
    list_with(ctx, deps)
}
