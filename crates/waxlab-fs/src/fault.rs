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

impl<F: FileSystem> FileSystem for FaultFs<F> {
    fn symlink_metadata(&self, p: &Path) -> FsResult<Metadata> {
        self.inner.symlink_metadata(p)
    }
    fn metadata(&self, p: &Path) -> FsResult<Metadata> {
        self.inner.metadata(p)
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
        self.inner.read_dir(p)
    }
    fn read_link(&self, p: &Path) -> FsResult<PathBuf> {
        self.inner.read_link(p)
    }
    fn canonicalize(&self, p: &Path) -> FsResult<PathBuf> {
        self.inner.canonicalize(p)
    }
    fn same_file(&self, a: &Path, b: &Path) -> bool {
        self.inner.same_file(a, b)
    }
    fn hard_link_id(&self, p: &Path, meta: &Metadata) -> Option<(u64, u64)> {
        self.inner.hard_link_id(p, meta)
    }

    fn create_dir(&self, p: &Path) -> FsResult<()> {
        self.run(Op::CreateDir, p, || self.inner.create_dir(p))
    }
    fn copy_file_new(&self, from: &Path, to: &Path) -> FsResult<u64> {
        self.run(Op::CopyFile, to, || self.inner.copy_file_new(from, to))
    }
    fn write_new(&self, p: &Path, data: &[u8]) -> FsResult<()> {
        self.run(Op::WriteNew, p, || self.inner.write_new(p, data))
    }
    fn sync_file(&self, p: &Path) -> FsResult<()> {
        self.run(Op::SyncFile, p, || self.inner.sync_file(p))
    }
    fn sync_dir(&self, p: &Path) -> FsResult<()> {
        self.run(Op::SyncDir, p, || self.inner.sync_dir(p))
    }
    fn rename(&self, from: &Path, to: &Path) -> FsResult<()> {
        self.run(Op::Rename, to, || self.inner.rename(from, to))
    }
    fn remove_file(&self, p: &Path) -> FsResult<()> {
        self.run(Op::RemoveFile, p, || self.inner.remove_file(p))
    }
    fn remove_dir(&self, p: &Path) -> FsResult<()> {
        self.run(Op::RemoveDir, p, || self.inner.remove_dir(p))
    }
    fn symlink(&self, target: &Path, link: &Path, target_is_dir: bool) -> FsResult<()> {
        self.run(Op::Symlink, link, || self.inner.symlink(target, link, target_is_dir))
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
