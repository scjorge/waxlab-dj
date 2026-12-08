//! `FaultFs`: a `FileSystem` decorator that fails on command, for testing the invariants of the
//! safe operations at **every** step (task 1.4).
//!
//! - `fail_step(n, kind)`: the n-th changing operation (1-based, any type) fails without effect;
//! - `fail_on(op, nth, kind)`: the nth occurrence of `op` fails without effect;
//! - `crash_after(n)`: after n changing operations every further change fails without effect,
//!   including cleanup — what a power loss or an unplugged drive looks like to the code.
//!
//! Reads go through, except the folders given to `deny_read_dir` (a subfolder without permission).
//! `log()` lists the changing operations that were executed.

use crate::error::{FsError, FsResult};
use crate::fs::FileSystem;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    CreateDir,
    CopyFile,
    WriteNew,
    SyncFile,
    SyncDir,
    Rename,
    RemoveFile,
    RemoveDir,
    Symlink,
    Trash,
}

#[derive(Default)]
struct State {
    steps: usize,
    per_op: Vec<(Op, usize)>,
    fail_steps: Vec<(usize, io::ErrorKind)>,
    fail_ops: Vec<(Op, usize, io::ErrorKind)>,
    crash_after: Option<usize>,
    denied_dirs: Vec<PathBuf>,
    corrupt_copies: Vec<usize>,
    ignore_case: bool,
    log: Vec<(Op, PathBuf)>,
}

pub struct FaultFs<F: FileSystem> {
    inner: F,
    state: Mutex<State>,
}

impl<F: FileSystem> FaultFs<F> {
    pub fn new(inner: F) -> Self {
        FaultFs {
            inner,
            state: Mutex::new(State::default()),
        }
    }

    /// The n-th changing operation (1-based) fails
    pub fn fail_step(self, n: usize, kind: io::ErrorKind) -> Self {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .fail_steps
            .push((n, kind));
        self
    }

    /// The nth (1-based) occurrence of `op` fails
    pub fn fail_on(self, op: Op, nth: usize, kind: io::ErrorKind) -> Self {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .fail_ops
            .push((op, nth, kind));
        self
    }

    /// Listing the folder `p` fails with a permission error
    pub fn deny_read_dir(self, p: &Path) -> Self {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .denied_dirs
            .push(p.to_path_buf());
        self
    }

    /// The nth (1-based) file copy succeeds but writes a different first byte, as a failing drive
    /// or a bad cable would: only reading the copy back can tell
    pub fn corrupt_copy(self, nth: usize) -> Self {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .corrupt_copies
            .push(nth);
        self
    }

    /// A disk that ignores case (macOS, Windows, exFAT) on any system: `song.mp3` finds
    /// `Song.mp3`, and a new entry whose name differs from an existing one only in case already
    /// exists. Lets the case-only paths run on the Linux CI too.
    pub fn ignore_case(self) -> Self {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .ignore_case = true;
        self
    }

    /// The entry `p` names on this disk, if any: with `ignore_case`, each part of the path may be
    /// spelled in another case
    fn find(&self, p: &Path) -> Option<PathBuf> {
        if self.inner.symlink_metadata(p).is_ok() {
            return Some(p.to_path_buf());
        }
        if !self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .ignore_case
        {
            return None;
        }
        let dir = self.find(p.parent()?)?;
        let name = p.file_name()?.to_string_lossy().to_lowercase();
        self.inner.read_dir(&dir).ok()?.into_iter().find(|e| {
            e.file_name()
                .is_some_and(|n| n.to_string_lossy().to_lowercase() == name)
        })
    }

    /// The path on this disk: the entry `p` names, or a new one in the folder its parent names
    fn on_disk(&self, p: &Path) -> PathBuf {
        if let Some(found) = self.find(p) {
            return found;
        }
        match (p.parent().and_then(|d| self.find(d)), p.file_name()) {
            (Some(dir), Some(name)) => dir.join(name),
            _ => p.to_path_buf(),
        }
    }

    /// Every changing operation after the first `n` fails (no cleanup possible)
    pub fn crash_after(self, n: usize) -> Self {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .crash_after = Some(n);
        self
    }

    /// Changing operations executed successfully, in order
    pub fn log(&self) -> Vec<(Op, PathBuf)> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .log
            .clone()
    }

    /// Changing operations attempted (failed ones included)
    pub fn steps(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .steps
    }

    /// Decide whether this attempt fails; records it
    fn gate(&self, op: Op, path: &Path) -> FsResult<()> {
        let mut s = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        s.steps += 1;
        let step = s.steps;
        let nth = match s.per_op.iter_mut().find(|(o, _)| *o == op) {
            Some((_, c)) => {
                *c += 1;
                *c
            }
            None => {
                s.per_op.push((op, 1));
                1
            }
        };
        let crashed = s.crash_after.is_some_and(|n| step > n);
        let kind = if crashed {
            Some(io::ErrorKind::Other)
        } else {
            s.fail_steps
                .iter()
                .find(|(n, _)| *n == step)
                .map(|(_, k)| *k)
                .or_else(|| {
                    s.fail_ops
                        .iter()
                        .find(|(o, n, _)| *o == op && *n == nth)
                        .map(|(_, _, k)| *k)
                })
        };
        match kind {
            Some(k) => Err(FsError::from_io(
                io::Error::new(k, format!("injected fault at {op:?} #{step}")),
                path,
            )),
            None => Ok(()),
        }
    }

    fn record(&self, op: Op, path: &Path) {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .log
            .push((op, path.to_path_buf()));
    }

    fn run<T>(&self, op: Op, path: &Path, f: impl FnOnce() -> FsResult<T>) -> FsResult<T> {
        self.gate(op, path)?;
        let r = f()?;
        self.record(op, path);
        Ok(r)
    }
}

/// Change the first byte of a file in place (the corruption of `corrupt_copy`)
fn flip_first_byte(p: &Path) -> io::Result<()> {
    use std::io::{Read, Seek, SeekFrom, Write};
    let mut f = std::fs::OpenOptions::new().read(true).write(true).open(p)?;
    let mut first = [0u8; 1];
    if f.read(&mut first)? == 0 {
        return f.write_all(b"!");
    }
    f.seek(SeekFrom::Start(0))?;
    f.write_all(&[first[0] ^ 0xFF])
}

impl<F: FileSystem> FileSystem for FaultFs<F> {
    fn symlink_metadata(&self, p: &Path) -> FsResult<Metadata> {
        self.inner.symlink_metadata(&self.on_disk(p))
    }
    fn metadata(&self, p: &Path) -> FsResult<Metadata> {
        self.inner.metadata(&self.on_disk(p))
    }
    fn read_dir(&self, p: &Path) -> FsResult<Vec<PathBuf>> {
        let denied = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .denied_dirs
            .iter()
            .any(|d| d == p);
        if denied {
            return Err(FsError::PermissionDenied(p.to_path_buf()));
        }
        self.inner.read_dir(&self.on_disk(p))
    }
    fn read_link(&self, p: &Path) -> FsResult<PathBuf> {
        self.inner.read_link(&self.on_disk(p))
    }
    fn canonicalize(&self, p: &Path) -> FsResult<PathBuf> {
        self.inner.canonicalize(&self.on_disk(p))
    }
    fn same_file(&self, a: &Path, b: &Path) -> bool {
        self.inner.same_file(&self.on_disk(a), &self.on_disk(b))
    }
    fn hard_link_id(&self, p: &Path, meta: &Metadata) -> Option<(u64, u64)> {
        self.inner.hard_link_id(&self.on_disk(p), meta)
    }

    fn create_dir(&self, p: &Path) -> FsResult<()> {
        self.run(Op::CreateDir, p, || self.inner.create_dir(&self.on_disk(p)))
    }
    fn copy_file_new(&self, from: &Path, to: &Path) -> FsResult<u64> {
        let to = &self.on_disk(to);
        let n = self.run(Op::CopyFile, to, || self.inner.copy_file_new(&self.on_disk(from), to))?;
        let corrupt = {
            let s = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let nth = s.per_op.iter().find(|(o, _)| *o == Op::CopyFile).map_or(0, |(_, c)| *c);
            s.corrupt_copies.contains(&nth)
        };
        if corrupt {
            flip_first_byte(to).map_err(|e| FsError::from_io(e, to))?;
        }
        Ok(n)
    }
    fn write_new(&self, p: &Path, data: &[u8]) -> FsResult<()> {
        self.run(Op::WriteNew, p, || self.inner.write_new(&self.on_disk(p), data))
    }
    fn sync_file(&self, p: &Path) -> FsResult<()> {
        self.run(Op::SyncFile, p, || self.inner.sync_file(&self.on_disk(p)))
    }
    fn sync_dir(&self, p: &Path) -> FsResult<()> {
        self.run(Op::SyncDir, p, || self.inner.sync_dir(&self.on_disk(p)))
    }
    fn rename(&self, from: &Path, to: &Path) -> FsResult<()> {
        self.run(Op::Rename, to, || {
            self.inner.rename(&self.on_disk(from), &self.on_disk(to))
        })
    }
    fn remove_file(&self, p: &Path) -> FsResult<()> {
        self.run(Op::RemoveFile, p, || self.inner.remove_file(&self.on_disk(p)))
    }
    fn remove_dir(&self, p: &Path) -> FsResult<()> {
        self.run(Op::RemoveDir, p, || self.inner.remove_dir(&self.on_disk(p)))
    }
    fn symlink(&self, target: &Path, link: &Path, target_is_dir: bool) -> FsResult<()> {
        self.run(Op::Symlink, link, || {
            self.inner.symlink(target, &self.on_disk(link), target_is_dir)
        })
    }
    fn trash(&self, paths: &[PathBuf]) -> FsResult<()> {
        let first = paths.first().cloned().unwrap_or_default();
        self.run(Op::Trash, &first, || self.inner.trash(paths))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::RealFs;

    #[test]
    fn fails_the_requested_step_only() {
        let d = tempfile::tempdir().unwrap();
        let fs = FaultFs::new(RealFs).fail_step(2, io::ErrorKind::PermissionDenied);
        fs.create_dir(&d.path().join("a")).unwrap();
        assert!(matches!(
            fs.create_dir(&d.path().join("b")),
            Err(FsError::PermissionDenied(_))
        ));
        assert!(!d.path().join("b").exists(), "a failed step has no effect");
        fs.create_dir(&d.path().join("c")).unwrap();
        assert_eq!(fs.steps(), 3);
        assert_eq!(fs.log().len(), 2);
    }

    #[test]
    fn crash_blocks_every_later_change() {
        let d = tempfile::tempdir().unwrap();
        let fs = FaultFs::new(RealFs).crash_after(1);
        fs.create_dir(&d.path().join("a")).unwrap();
        assert!(fs.create_dir(&d.path().join("b")).is_err());
        assert!(fs.remove_dir(&d.path().join("a")).is_err());
        assert!(d.path().join("a").exists());
    }

    #[test]
    fn fail_on_counts_occurrences_per_operation() {
        let d = tempfile::tempdir().unwrap();
        let fs = FaultFs::new(RealFs).fail_on(Op::CreateDir, 2, io::ErrorKind::Other);
        fs.write_new(&d.path().join("f"), b"x").unwrap();
        fs.create_dir(&d.path().join("a")).unwrap();
        assert!(fs.create_dir(&d.path().join("b")).is_err());
    }
}
