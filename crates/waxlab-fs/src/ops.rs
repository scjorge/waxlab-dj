//! Safe operations, written once over the `FileSystem` port.
//!
//! Invariants kept by every function here (CLAUDE.md, "Disk: only `waxlab-fs`"):
//! 1. at any instant the original is intact **or** the complete result exists;
//! 2. a destination is only replaced atomically, by a complete and flushed new file;
//! 3. folders are merged, never deleted to make room;
//! 4. identity is real (`same_file`): a file is never copied or moved onto itself;
//! 5. across drives a source file is removed only after its copy is verified and flushed;
//! 6. symlinks are copied/moved as symlinks; hard links are copied as independent files;
//! 7. temporaries are hidden (`.<name>.wltmp-…`) and removed on error.

use crate::error::{FsError, FsResult};
use crate::fs::FileSystem;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// What to do when the destination already exists
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conflict {
    /// Keep what is there: existing files are left untouched (folders are still merged, only
    /// the missing files are added)
    Skip,
    /// Merge folders; replace existing files atomically
    Replace,
    /// Give the incoming item a free name: `song (copy).mp3`, `Album (copy 2)`
    KeepBoth,
}

/// Result of a copy or move
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Transfer {
    /// Final path of the top-level item (differs from the requested one with `KeepBoth`)
    pub dest: PathBuf,
    /// Files / symlinks written at the destination
    pub files: u64,
    /// Existing destination files that were replaced
    pub replaced: u64,
    /// Items left alone (conflict `Skip`, or source and destination being the same file)
    pub skipped: u64,
    pub bytes: u64,
}

impl Transfer {
    fn new(dest: &Path) -> Transfer {
        Transfer {
            dest: dest.to_path_buf(),
            ..Default::default()
        }
    }

    /// Nothing was written (everything skipped or already in place)
    pub fn is_noop(&self) -> bool {
        self.files == 0 && self.replaced == 0
    }
}

// ---------------------------------------------------------------------------------------------
// Names and temporaries
// ---------------------------------------------------------------------------------------------

/// Marker inside the name of every temporary created here
const TEMP_MARKER: &str = ".wltmp-";

/// A temporary created by this crate (hidden, `.<name>.wltmp-<pid>-<n>`)
pub fn is_temp_name(name: &str) -> bool {
    name.starts_with('.') && name.contains(TEMP_MARKER)
}

/// A free hidden temporary path next to `target` (same directory = same volume, so the final
/// rename is atomic)
pub fn temp_path_for(target: &Path) -> FsResult<PathBuf> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let dir = parent_of(target)?;
    let name = file_name_of(target)?;
    // Keep the whole name under the usual 255-byte limit
    let mut short = name.as_str();
    while short.len() > 180 {
        let mut cut = short.len() - 1;
        while !short.is_char_boundary(cut) {
            cut -= 1;
        }
        short = &short[..cut];
    }
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    Ok(dir.join(format!(".{short}{TEMP_MARKER}{}-{n}", std::process::id())))
}

/// Marker of the intermediate name of a case-only rename: **not** a disposable temporary
pub const CASE_MARKER: &str = ".wlcase-";

fn case_temp_path(from: &Path) -> FsResult<PathBuf> {
    let plain = temp_path_for(from)?;
    let name = plain
        .file_name()
        .ok_or_else(|| FsError::Invalid(from.display().to_string()))?
        .to_string_lossy()
        .replacen(TEMP_MARKER, CASE_MARKER, 1);
    Ok(plain.with_file_name(name))
}

/// A leftover temporary that is safe to delete: the original stayed intact while it was written
/// (this crate's `.wltmp-` names and the patterns used before waxlab-fs)
pub fn is_leftover_temp(name: &str) -> bool {
    is_temp_name(name)
        || name.ends_with(".onetagger-tmp")
        || name.starts_with('.') && LEGACY_TEMP_MARKERS.iter().any(|m| name.contains(m))
}

fn parent_of(p: &Path) -> FsResult<&Path> {
    match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => Ok(d),
        Some(_) => Ok(Path::new(".")),
        None => Err(FsError::Invalid(format!("no parent directory: {}", p.display()))),
    }
}

fn file_name_of(p: &Path) -> FsResult<String> {
    p.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| FsError::Invalid(format!("no file name: {}", p.display())))
}

/// Validate a single name typed by the user (rename, new folder)
pub fn validate_name(name: &str) -> FsResult<&str> {
    let t = name.trim();
    if t.is_empty() || t == "." || t == ".." || t.contains(['/', '\\', '\0']) {
        return Err(FsError::Invalid(format!("invalid name: {name:?}")));
    }
    Ok(t)
}

fn exists(fs: &dyn FileSystem, p: &Path) -> bool {
    fs.symlink_metadata(p).is_ok()
}

/// `dst_dir/name`, or the first free `name (copy)`, `name (copy 2)`… (the extension is kept for
/// files). On case-insensitive disks `Song.mp3` and `song.mp3` collide, as the disk says.
pub fn unique_dest_path(fs: &dyn FileSystem, dst_dir: &Path, name: &str, is_dir: bool) -> PathBuf {
    unique_dest_path_where(fs, dst_dir, name, is_dir, &|_| false)
}

/// `unique_dest_path`, also skipping the names `taken` reports (e.g. the destinations other
/// items of the same batch already claimed, not yet on disk)
pub fn unique_dest_path_where(
    fs: &dyn FileSystem,
    dst_dir: &Path,
    name: &str,
    is_dir: bool,
    taken: &dyn Fn(&Path) -> bool,
) -> PathBuf {
    let free = |p: &Path| !exists(fs, p) && !taken(p);
    let candidate = dst_dir.join(name);
    if free(&candidate) {
        return candidate;
    }
    for idx in 1..10_000 {
        let next = dst_dir.join(copy_name(name, is_dir, idx));
        if free(&next) {
            return next;
        }
    }
    dst_dir.join(format!("{name}_{}", std::process::id()))
}

/// The `idx`th name [`unique_dest_path`] tries for `name`: `name (copy)`, `name (copy 2)`…
pub fn copy_name(name: &str, is_dir: bool, idx: usize) -> String {
    let p = Path::new(name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let suffix = if idx <= 1 {
        " (copy)".to_string()
    } else {
        format!(" (copy {idx})")
    };
    match p.extension().and_then(|s| s.to_str()) {
        Some(e) if !is_dir => format!("{stem}{suffix}.{e}"),
        _ => format!("{name}{suffix}"),
    }
}

/// `inner` is `outer` or lies inside it (resolving case-insensitive spellings and symlinks)
fn is_inside(fs: &dyn FileSystem, inner: &Path, outer: &Path) -> bool {
    inner.ancestors().any(|a| a == outer || fs.same_file(a, outer))
}

fn remove_temp(fs: &dyn FileSystem, tmp: &Path) {
    if exists(fs, tmp) {
        if let Err(e) = fs.remove_file(tmp) {
            log::warn!("could not remove temporary {}: {e}", tmp.display());
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------------------------

/// Write `data` to `path` atomically: hidden temp → flush → rename over → flush the folder.
/// Meant for app data (settings, indexes); a symlink at `path` is replaced by a regular file.
pub fn write_atomic(fs: &dyn FileSystem, path: &Path, data: &[u8]) -> FsResult<()> {
    let tmp = temp_path_for(path)?;
    let r = fs
        .write_new(&tmp, data)
        .and_then(|_| fs.sync_file(&tmp))
        .and_then(|_| fs.rename(&tmp, path));
    if let Err(e) = r {
        remove_temp(fs, &tmp);
        return Err(e);
    }
    let _ = fs.sync_dir(parent_of(path)?);
    Ok(())
}

/// Copy one file to `to` through a verified, flushed temporary; replaces `to` atomically if it
/// exists. Returns the bytes copied.
fn copy_file_atomic(fs: &dyn FileSystem, from: &Path, to: &Path, verify: bool) -> FsResult<u64> {
    let tmp = temp_path_for(to)?;
    let r = (|| {
        // The byte count reported by the OS copy is not trusted (Wine reports 0): the verified size is
        fs.copy_file_new(from, &tmp)?;
        let expected = fs.metadata(from)?.len();
        let got = fs.metadata(&tmp)?.len();
        if got != expected {
            return Err(FsError::Io {
                path: to.to_path_buf(),
                source: std::io::Error::other(format!("copy incomplete: {got} of {expected} bytes")),
            });
        }
        fs.sync_file(&tmp)?;
        if verify && !fs.same_content(from, &tmp)? {
            return Err(FsError::Mismatch(to.to_path_buf()));
        }
        fs.rename(&tmp, to)?;
        Ok(got)
    })();
    match r {
        Ok(n) => {
            let _ = fs.sync_dir(parent_of(to)?);
            Ok(n)
        }
        Err(e) => {
            remove_temp(fs, &tmp);
            Err(e)
        }
    }
}

/// Copy the file `from` to `to`, replacing a file there atomically: the copy is written under a
/// hidden temporary name, checked for size, flushed and only then renamed over `to`, so `to` is
/// always either the old file or the complete new one. With `verify` the copy is also read back
/// and compared byte for byte with `from` before it takes the name ([`FsError::Mismatch`] if it
/// differs). `to`'s folder must exist; a folder at `to` is refused.
pub fn copy_file_replacing(fs: &dyn FileSystem, from: &Path, to: &Path, verify: bool) -> FsResult<u64> {
    if !fs.symlink_metadata(from)?.is_file() {
        return Err(FsError::Invalid(format!("not a file: {}", from.display())));
    }
    if fs.symlink_metadata(to).is_ok_and(|m| m.is_dir()) {
        return Err(FsError::Conflict {
            path: to.to_path_buf(),
            reason: "a folder exists where the file would go".into(),
        });
    }
    copy_file_atomic(fs, from, to, verify)
}

/// Recreate the symlink `from` at `to` (replacing a file or link there atomically)
fn copy_symlink(fs: &dyn FileSystem, from: &Path, to: &Path) -> FsResult<()> {
    let target = fs.read_link(from)?;
    let target_is_dir = fs.metadata(from).map(|m| m.is_dir()).unwrap_or(false);
    let tmp = temp_path_for(to)?;
    let r = fs
        .symlink(&target, &tmp, target_is_dir)
        .and_then(|_| fs.rename(&tmp, to));
    if let Err(e) = r {
        remove_temp(fs, &tmp);
        return Err(e);
    }
    let _ = fs.sync_dir(parent_of(to)?);
    Ok(())
}

/// Crash-safe in-place rewrite of a user file (tag writes, loudness gain, repair remux).
///
/// The file is cloned (APFS/btrfs: instant; otherwise a real copy) to a hidden temporary in the
/// same folder that **keeps the extension** (format detection in writers relies on it), `edit`
/// changes the temporary, which is flushed and renamed over the original. At any instant the path
/// holds the complete old file or the complete new one.
///
/// - a symlink is resolved first: the real file is rewritten, the link stays a link;
/// - a hard-linked file (Unix, more than one link) is edited in place, since replacing it by
///   rename would split the link (documented trade-off, unchanged from `safe_rewrite`).
pub fn rewrite_in_place<E: From<FsError>>(
    fs: &dyn FileSystem,
    path: &Path,
    edit: impl FnOnce(&Path) -> Result<(), E>,
) -> Result<(), E> {
    let target = fs.canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let meta = fs.metadata(&target)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() > 1 {
            return edit(&target);
        }
    }
    let _ = &meta;
    let tmp = temp_path_keeping_ext(&target)?;
    let result = (|| -> Result<(), E> {
        fs.copy_file_new(&target, &tmp)?;
        edit(&tmp)?;
        fs.sync_file(&tmp)?;
        fs.rename(&tmp, &target)?;
        Ok(())
    })();
    if result.is_err() {
        remove_temp(fs, &tmp);
        return result;
    }
    let _ = fs.sync_dir(parent_of(&target)?);
    Ok(())
}

/// Produce a brand-new file for `target` (ffmpeg output, converted audio, rendered stems):
/// `produce` writes the hidden temporary (same extension as `target`), which must end up
/// non-empty; it is then flushed and renamed over `target` (created or replaced atomically).
/// On any error the temporary is removed and `target` is untouched.
pub fn write_via_temp<E: From<FsError>>(
    fs: &dyn FileSystem,
    target: &Path,
    produce: impl FnOnce(&Path) -> Result<(), E>,
) -> Result<(), E> {
    let tmp = temp_path_keeping_ext(target)?;
    let result = (|| -> Result<(), E> {
        produce(&tmp)?;
        let len = fs.metadata(&tmp)?.len();
        if len == 0 {
            return Err(FsError::Io {
                path: target.to_path_buf(),
                source: std::io::Error::other("produced file is empty"),
            }
            .into());
        }
        fs.sync_file(&tmp)?;
        fs.rename(&tmp, target)?;
        Ok(())
    })();
    if result.is_err() {
        remove_temp(fs, &tmp);
        return result;
    }
    let _ = fs.sync_dir(parent_of(target)?);
    Ok(())
}

/// Like `temp_path_for` but ending with the target's extension: `.<stem>.wltmp-<pid>-<n>.<ext>`
pub fn temp_path_keeping_ext(target: &Path) -> FsResult<PathBuf> {
    let plain = temp_path_for(target)?;
    match target.extension() {
        Some(ext) => {
            let stem = target
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let tag = plain
                .file_name()
                .ok_or_else(|| FsError::Invalid(target.display().to_string()))?
                .to_string_lossy()
                .to_string();
            let suffix = &tag[tag.find(TEMP_MARKER).unwrap_or(0)..];
            let mut short = stem.as_str();
            while short.len() > 170 {
                let mut cut = short.len() - 1;
                while !short.is_char_boundary(cut) {
                    cut -= 1;
                }
                short = &short[..cut];
            }
            Ok(plain.with_file_name(format!(".{short}{suffix}.{}", ext.to_string_lossy())))
        }
        None => Ok(plain),
    }
}

// ---------------------------------------------------------------------------------------------
// Copy
// ---------------------------------------------------------------------------------------------

enum Resolved {
    Go(PathBuf),
    Skip,
}

/// Where an incoming item goes when `to` may exist
fn resolve(fs: &dyn FileSystem, from: &Path, to: &Path, is_dir: bool, conflict: Conflict) -> Resolved {
    let Ok(existing) = fs.symlink_metadata(to) else {
        return Resolved::Go(to.to_path_buf());
    };
    match conflict {
        Conflict::KeepBoth => match (to.parent(), to.file_name()) {
            (Some(dir), Some(name)) => Resolved::Go(unique_dest_path(fs, dir, &name.to_string_lossy(), is_dir)),
            _ => Resolved::Skip,
        },
        // Never write a file onto itself (A4: another spelling on a case-insensitive disk)
        _ if fs.same_file(from, to) => Resolved::Skip,
        Conflict::Replace => Resolved::Go(to.to_path_buf()),
        // Folders are merged even with Skip: only the existing files are left alone
        Conflict::Skip if is_dir && existing.is_dir() => Resolved::Go(to.to_path_buf()),
        Conflict::Skip => Resolved::Skip,
    }
}

/// Optional cancellation and progress for long copies/moves.
///
/// Cancellation is checked **between** files, never in the middle of one: every destination
/// file is then complete or absent, and (for a move) every source file still exists or its
/// copy is complete. The operation returns `FsError::Cancelled`.
#[derive(Clone, Copy, Default)]
pub struct Control<'a> {
    /// Set to true (from any thread) to stop before the next file
    pub cancel: Option<&'a AtomicBool>,
    /// Called after each file is written at the destination: (destination path, bytes)
    pub progress: Option<&'a (dyn Fn(&Path, u64) + Sync)>,
}

impl Control<'_> {
    fn check(&self) -> FsResult<()> {
        match self.cancel {
            Some(c) if c.load(Ordering::SeqCst) => Err(FsError::Cancelled),
            _ => Ok(()),
        }
    }
    fn report(&self, dest: &Path, bytes: u64) {
        if let Some(f) = self.progress {
            f(dest, bytes);
        }
    }
}

/// Copy a file, folder or symlink to `to` (the final path, not the parent folder).
///
/// Folders are copied recursively and merged into an existing folder; `conflict` decides about
/// existing files. Copying a folder into itself is refused.
pub fn copy(fs: &dyn FileSystem, from: &Path, to: &Path, conflict: Conflict) -> FsResult<Transfer> {
    copy_with(fs, from, to, conflict, &Control::default())
}

/// [`copy`] with cancellation and progress
pub fn copy_with(fs: &dyn FileSystem, from: &Path, to: &Path, conflict: Conflict, ctl: &Control) -> FsResult<Transfer> {
    let meta = fs.symlink_metadata(from)?;
    let mut out = Transfer::new(to);
    match resolve(fs, from, to, meta.is_dir(), conflict) {
        Resolved::Skip => out.skipped += 1,
        Resolved::Go(dest) => {
            if meta.is_dir() && is_inside(fs, &dest, from) {
                return Err(FsError::Invalid(format!(
                    "cannot copy a folder into itself: {}",
                    from.display()
                )));
            }
            out.dest = dest.clone();
            copy_tree(fs, from, &dest, conflict, ctl, &mut out)?;
        }
    }
    Ok(out)
}

fn copy_tree(
    fs: &dyn FileSystem,
    from: &Path,
    to: &Path,
    conflict: Conflict,
    ctl: &Control,
    out: &mut Transfer,
) -> FsResult<()> {
    let meta = fs.symlink_metadata(from)?;
    let existing = fs.symlink_metadata(to).ok();
    let dest_is_real_dir = existing.as_ref().is_some_and(|m| m.is_dir());
    if meta.is_dir() {
        match &existing {
            None => fs.create_dir(to)?,
            Some(_) if dest_is_real_dir => {}
            Some(_) => {
                return Err(FsError::Conflict {
                    path: to.to_path_buf(),
                    reason: "a file exists where the folder would go".into(),
                })
            }
        }
        let mut children = fs.read_dir(from)?;
        children.sort();
        for child in children {
            let name = file_name_of(&child)?;
            if is_temp_name(&name) {
                continue;
            }
            let child_is_dir = fs.symlink_metadata(&child)?.is_dir();
            match resolve(fs, &child, &to.join(&name), child_is_dir, conflict) {
                Resolved::Skip => out.skipped += 1,
                Resolved::Go(dest) => copy_tree(fs, &child, &dest, conflict, ctl, out)?,
            }
        }
        return Ok(());
    }
    if dest_is_real_dir {
        return Err(FsError::Conflict {
            path: to.to_path_buf(),
            reason: "a folder exists where the file would go".into(),
        });
    }
    ctl.check()?;
    let bytes = if meta.file_type().is_symlink() {
        copy_symlink(fs, from, to)?;
        0
    } else {
        copy_file_atomic(fs, from, to, false)?
    };
    out.bytes += bytes;
    out.files += 1;
    if existing.is_some() {
        out.replaced += 1;
    }
    ctl.report(to, bytes);
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Move
// ---------------------------------------------------------------------------------------------

/// Move a file, folder or symlink to `to` (the final path).
///
/// - same volume: rename; an existing file is replaced atomically, an existing folder merged;
/// - across volumes: per file copy → verify → flush → remove the source (never the other way);
/// - the same file under another spelling: a case-only rename (or nothing to do);
/// - moving a folder into itself is refused.
pub fn move_(fs: &dyn FileSystem, from: &Path, to: &Path, conflict: Conflict) -> FsResult<Transfer> {
    move_with(fs, from, to, conflict, &Control::default())
}

/// [`move_`] with cancellation and progress
pub fn move_with(fs: &dyn FileSystem, from: &Path, to: &Path, conflict: Conflict, ctl: &Control) -> FsResult<Transfer> {
    let meta = fs.symlink_metadata(from)?;
    let mut out = Transfer::new(to);
    if exists(fs, to) && (from == to || fs.same_file(from, to)) {
        if from.file_name() != to.file_name() {
            rename_case_only(fs, from, to)?;
            out.files += 1;
        } else {
            out.skipped += 1;
        }
        return Ok(out);
    }
    if meta.is_dir() && is_inside(fs, to, from) {
        return Err(FsError::Invalid(format!(
            "cannot move a folder into itself: {}",
            from.display()
        )));
    }
    match resolve(fs, from, to, meta.is_dir(), conflict) {
        Resolved::Skip => out.skipped += 1,
        Resolved::Go(dest) => {
            out.dest = dest.clone();
            move_tree(fs, from, &dest, conflict, false, ctl, &mut out)?;
        }
    }
    Ok(out)
}

fn move_tree(
    fs: &dyn FileSystem,
    from: &Path,
    to: &Path,
    conflict: Conflict,
    cross_device: bool,
    ctl: &Control,
    out: &mut Transfer,
) -> FsResult<()> {
    let meta = fs.symlink_metadata(from)?;
    let existing = fs.symlink_metadata(to).ok();
    let dest_is_real_dir = existing.as_ref().is_some_and(|m| m.is_dir());

    if meta.is_dir() {
        if existing.is_some() && !dest_is_real_dir {
            return Err(FsError::Conflict {
                path: to.to_path_buf(),
                reason: "a file exists where the folder would go".into(),
            });
        }
        if existing.is_none() && !cross_device {
            ctl.check()?;
            match fs.rename(from, to) {
                Ok(()) => {
                    sync_parents(fs, from, to);
                    out.files += 1;
                    ctl.report(to, 0);
                    return Ok(());
                }
                Err(FsError::CrossDevice(_)) => return move_tree(fs, from, to, conflict, true, ctl, out),
                Err(e) => return Err(e),
            }
        }
        // Merge (or rebuild on the other drive) entry by entry
        if existing.is_none() {
            fs.create_dir(to)?;
        }
        let mut children = fs.read_dir(from)?;
        children.sort();
        for child in children {
            let name = file_name_of(&child)?;
            let child_is_dir = fs.symlink_metadata(&child)?.is_dir();
            match resolve(fs, &child, &to.join(&name), child_is_dir, conflict) {
                Resolved::Skip => out.skipped += 1,
                Resolved::Go(dest) => move_tree(fs, &child, &dest, conflict, cross_device, ctl, out)?,
            }
        }
        // Only an emptied source folder goes away; skipped items keep it
        if fs.read_dir(from)?.is_empty() {
            fs.remove_dir(from)?;
            let _ = fs.sync_dir(parent_of(from)?);
        }
        return Ok(());
    }

    if dest_is_real_dir {
        return Err(FsError::Conflict {
            path: to.to_path_buf(),
            reason: "a folder exists where the file would go".into(),
        });
    }
    ctl.check()?;
    if !cross_device {
        match fs.rename(from, to) {
            Ok(()) => {
                sync_parents(fs, from, to);
                out.files += 1;
                if existing.is_some() {
                    out.replaced += 1;
                }
                ctl.report(to, if meta.file_type().is_symlink() { 0 } else { meta.len() });
                return Ok(());
            }
            Err(FsError::CrossDevice(_)) => {}
            Err(e) => return Err(e),
        }
    }
    // Other drive: the source goes only after the copy is complete and flushed
    let bytes = if meta.file_type().is_symlink() {
        copy_symlink(fs, from, to)?;
        0
    } else {
        copy_file_atomic(fs, from, to, false)?
    };
    fs.remove_file(from)?;
    let _ = fs.sync_dir(parent_of(from)?);
    out.bytes += bytes;
    out.files += 1;
    if existing.is_some() {
        out.replaced += 1;
    }
    ctl.report(to, bytes);
    Ok(())
}

fn sync_parents(fs: &dyn FileSystem, from: &Path, to: &Path) {
    if let Ok(d) = parent_of(to) {
        let _ = fs.sync_dir(d);
    }
    if let Ok(d) = parent_of(from) {
        if Some(d) != to.parent() {
            let _ = fs.sync_dir(d);
        }
    }
}

/// `song.mp3` → `Song.mp3` on a disk where both spell the same file. Some filesystems (exFAT,
/// SMB shares, Wine) ignore a direct rename, so it goes through a hidden temporary name.
///
/// The intermediate name holds the user's **only** copy between the two renames, so it uses its
/// own marker (`CASE_MARKER`), which is never treated as a disposable temporary.
fn rename_case_only(fs: &dyn FileSystem, from: &Path, to: &Path) -> FsResult<()> {
    let tmp = case_temp_path(from)?;
    fs.rename(from, &tmp)?;
    if let Err(e) = fs.rename(&tmp, to) {
        if let Err(back) = fs.rename(&tmp, from) {
            log::error!("case rename: {} left at {} ({back})", from.display(), tmp.display());
        }
        return Err(e);
    }
    let _ = fs.sync_dir(parent_of(to)?);
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Rename, create, delete
// ---------------------------------------------------------------------------------------------

/// Rename `path` to `new_name` in the same folder. Never overwrites: an existing different entry
/// is an `AlreadyExists` error; a case-only change of the same entry is applied.
pub fn rename(fs: &dyn FileSystem, path: &Path, new_name: &str) -> FsResult<PathBuf> {
    let name = validate_name(new_name)?;
    let dst = parent_of(path)?.join(name);
    if dst == path {
        return Ok(dst);
    }
    fs.symlink_metadata(path)?;
    if exists(fs, &dst) {
        if fs.same_file(path, &dst) && !is_distinct_link(fs, path, &dst) {
            rename_case_only(fs, path, &dst)?;
            return Ok(dst);
        }
        return Err(FsError::AlreadyExists(dst));
    }
    fs.rename(path, &dst)?;
    let _ = fs.sync_dir(parent_of(&dst)?);
    Ok(dst)
}

/// `same_file` follows symlinks: a link and its target are distinct entries
fn is_distinct_link(fs: &dyn FileSystem, a: &Path, b: &Path) -> bool {
    let link = |p: &Path| {
        fs.symlink_metadata(p)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
    };
    link(a) != link(b)
}

/// Create the folder `parent/name`; refuses invalid names and existing entries
pub fn create_dir(fs: &dyn FileSystem, parent: &Path, name: &str) -> FsResult<PathBuf> {
    let target = parent.join(validate_name(name)?);
    if exists(fs, &target) {
        return Err(FsError::AlreadyExists(target));
    }
    fs.create_dir(&target)?;
    let _ = fs.sync_dir(parent);
    Ok(target)
}

/// Create `p` and its missing parents
pub fn create_dir_all(fs: &dyn FileSystem, p: &Path) -> FsResult<()> {
    match fs.symlink_metadata(p) {
        Ok(m) if m.is_dir() => return Ok(()),
        Ok(_) => return Err(FsError::AlreadyExists(p.to_path_buf())),
        Err(_) => {}
    }
    if let Some(parent) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
        create_dir_all(fs, parent)?;
    }
    match fs.create_dir(p) {
        Err(FsError::AlreadyExists(_)) if fs.metadata(p).is_ok_and(|m| m.is_dir()) => Ok(()),
        r => r,
    }
}

/// Delete permanently (no trash). Folders recursively; symlinks are removed, never followed.
pub fn delete_permanently(fs: &dyn FileSystem, path: &Path) -> FsResult<()> {
    let meta = fs.symlink_metadata(path)?;
    if meta.is_dir() {
        for child in fs.read_dir(path)? {
            delete_permanently(fs, &child)?;
        }
        fs.remove_dir(path)?;
    } else {
        fs.remove_file(path)?;
    }
    if let Ok(d) = parent_of(path) {
        let _ = fs.sync_dir(d);
    }
    Ok(())
}

/// Remove a leftover temporary of this app (`is_leftover_temp`). Refuses any other name, so a scanner can never delete user files.
/// Returns false when the name is not a temporary.
pub fn remove_temp_file(fs: &dyn FileSystem, p: &Path) -> FsResult<bool> {
    let name = file_name_of(p)?;
    if !is_leftover_temp(&name) {
        return Ok(false);
    }
    if !fs.symlink_metadata(p)?.is_file() {
        return Ok(false);
    }
    fs.remove_file(p)?;
    Ok(true)
}

/// Temporary name patterns used before waxlab-fs (still found on users' drives)
/// (never the case-rename intermediates `.wl-case-` / `.wlcase-`, which hold the real file)
pub const LEGACY_TEMP_MARKERS: &[&str] = &[".wltmp", ".wlconv.", ".waxlab_repair.", ".edit-tmp."];

/// Move to the system trash / recycle bin
pub fn trash(fs: &dyn FileSystem, paths: &[PathBuf]) -> FsResult<()> {
    fs.trash(paths)
}
