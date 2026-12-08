//! Typed file errors (invariant 8): the UI shows a clear message instead of a raw OS string.

use std::io;
use std::path::{Path, PathBuf};

pub type FsResult<T> = Result<T, FsError>;

#[derive(Debug, thiserror::Error)]
pub enum FsError {
    #[error("not found: {0}")]
    NotFound(PathBuf),
    #[error("already exists: {0}")]
    AlreadyExists(PathBuf),
    #[error("permission denied: {0}")]
    PermissionDenied(PathBuf),
    /// Windows sharing violation / Unix EBUSY: another program holds the file
    #[error("in use by another program: {0}")]
    InUse(PathBuf),
    #[error("no space left on the drive: {0}")]
    NoSpace(PathBuf),
    /// A rename across volumes: callers fall back to copy + remove
    #[error("source and destination are on different drives: {0}")]
    CrossDevice(PathBuf),
    /// The operation would destroy data it was not asked to (e.g. replacing a folder by a file)
    #[error("conflict at {path}: {reason}")]
    Conflict { path: PathBuf, reason: String },
    #[error("invalid name or path: {0}")]
    Invalid(String),
    #[error("cancelled")]
    Cancelled,
    /// The drive has no trash / recycle bin (USB stick on Windows, network share...) or the
    /// system refused to move the item there. Nothing was deleted.
    #[error("this drive has no trash, nothing was deleted ({reason}): {path}")]
    TrashUnavailable { path: PathBuf, reason: String },
    /// A copy read back did not hold the same bytes as its source (a failing drive, a bad
    /// cable): the copy was discarded and nothing was replaced
    #[error("the copy differs from the source: {0}")]
    Mismatch(PathBuf),
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
}

impl FsError {
    /// Classify an `io::Error` raised while working on `path`
    pub fn from_io(err: io::Error, path: impl AsRef<Path>) -> FsError {
        let path = path.as_ref().to_path_buf();
        if let Some(code) = err.raw_os_error() {
            if let Some(e) = classify_os(code, &path) {
                return e;
            }
        }
        match err.kind() {
            io::ErrorKind::NotFound => FsError::NotFound(path),
            io::ErrorKind::AlreadyExists => FsError::AlreadyExists(path),
            io::ErrorKind::PermissionDenied => FsError::PermissionDenied(path),
            io::ErrorKind::StorageFull => FsError::NoSpace(path),
            io::ErrorKind::CrossesDevices => FsError::CrossDevice(path),
            io::ErrorKind::ResourceBusy => FsError::InUse(path),
            _ => FsError::Io { path, source: err },
        }
    }

    /// Stable key for the UI translations (`fs.error.*`), independent of the English text
    pub fn i18n_key(&self) -> &'static str {
        match self {
            FsError::NotFound(_) => "fs.error.not_found",
            FsError::AlreadyExists(_) => "fs.error.already_exists",
            FsError::PermissionDenied(_) => "fs.error.permission_denied",
            FsError::InUse(_) => "fs.error.in_use",
            FsError::NoSpace(_) => "fs.error.no_space",
            FsError::CrossDevice(_) => "fs.error.cross_device",
            FsError::Conflict { .. } => "fs.error.conflict",
            FsError::Invalid(_) => "fs.error.invalid",
            FsError::Cancelled => "fs.error.cancelled",
            FsError::TrashUnavailable { .. } => "fs.error.trash_unavailable",
            FsError::Mismatch(_) => "fs.error.mismatch",
            FsError::Io { .. } => "fs.error.io",
        }
    }

    pub fn is_not_found(&self) -> bool {
        matches!(self, FsError::NotFound(_))
    }
}

#[cfg(unix)]
fn classify_os(code: i32, path: &Path) -> Option<FsError> {
    // Values shared by Linux and macOS
    const EBUSY: i32 = 16;
    const EXDEV: i32 = 18;
    const ETXTBSY: i32 = 26;
    const ENOSPC: i32 = 28;
    #[cfg(target_os = "linux")]
    const EDQUOT: i32 = 122;
    #[cfg(not(target_os = "linux"))]
    const EDQUOT: i32 = 69;
    let p = path.to_path_buf();
    Some(match code {
        EBUSY | ETXTBSY => FsError::InUse(p),
        EXDEV => FsError::CrossDevice(p),
        ENOSPC | EDQUOT => FsError::NoSpace(p),
        _ => return None,
    })
}

#[cfg(windows)]
fn classify_os(code: i32, path: &Path) -> Option<FsError> {
    const ERROR_NOT_SAME_DEVICE: i32 = 17;
    const ERROR_SHARING_VIOLATION: i32 = 32;
    const ERROR_LOCK_VIOLATION: i32 = 33;
    const ERROR_HANDLE_DISK_FULL: i32 = 39;
    const ERROR_DISK_FULL: i32 = 112;
    let p = path.to_path_buf();
    Some(match code {
        ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION => FsError::InUse(p),
        ERROR_NOT_SAME_DEVICE => FsError::CrossDevice(p),
        ERROR_DISK_FULL | ERROR_HANDLE_DISK_FULL => FsError::NoSpace(p),
        _ => return None,
    })
}

#[cfg(not(any(unix, windows)))]
fn classify_os(_code: i32, _path: &Path) -> Option<FsError> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_common_kinds() {
        let p = Path::new("x");
        let e = |k| FsError::from_io(io::Error::from(k), p);
        assert!(matches!(e(io::ErrorKind::NotFound), FsError::NotFound(_)));
        assert!(matches!(e(io::ErrorKind::AlreadyExists), FsError::AlreadyExists(_)));
        assert!(matches!(
            e(io::ErrorKind::PermissionDenied),
            FsError::PermissionDenied(_)
        ));
        assert!(matches!(e(io::ErrorKind::Other), FsError::Io { .. }));
    }

    #[cfg(unix)]
    #[test]
    fn classifies_unix_codes() {
        let p = Path::new("x");
        let e = |c| FsError::from_io(io::Error::from_raw_os_error(c), p);
        assert!(matches!(e(28), FsError::NoSpace(_)));
        assert!(matches!(e(18), FsError::CrossDevice(_)));
        assert!(matches!(e(16), FsError::InUse(_)));
        assert_eq!(e(28).i18n_key(), "fs.error.no_space");
    }

    #[cfg(windows)]
    #[test]
    fn classifies_windows_codes() {
        let p = Path::new("x");
        let e = |c| FsError::from_io(io::Error::from_raw_os_error(c), p);
        assert!(matches!(e(32), FsError::InUse(_)));
        assert!(matches!(e(112), FsError::NoSpace(_)));
        assert!(matches!(e(17), FsError::CrossDevice(_)));
        assert!(matches!(e(5), FsError::PermissionDenied(_)));
    }
}
