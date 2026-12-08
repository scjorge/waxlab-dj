//! The port (`FileSystem`) and the real adapter (`RealFs`).
//!
//! The trait holds **primitive** operations only. The safe operations (`ops`) are written once,
//! generic over the trait, so the exact same code runs against the real disk and against
//! `FaultFs`, which injects a failure at any step.

use crate::error::{FsError, FsResult};
use std::fs::Metadata;
use std::path::{Path, PathBuf};

pub trait FileSystem: Send + Sync {
    // ---- reading ----
    /// Metadata of the path itself (a symlink is reported as a symlink)
    fn symlink_metadata(&self, p: &Path) -> FsResult<Metadata>;
    /// Metadata following symlinks
    fn metadata(&self, p: &Path) -> FsResult<Metadata>;
    /// Children of a directory (full paths, unsorted)
    fn read_dir(&self, p: &Path) -> FsResult<Vec<PathBuf>>;
    fn read_link(&self, p: &Path) -> FsResult<PathBuf>;
    /// Absolute path with symlinks resolved
    fn canonicalize(&self, p: &Path) -> FsResult<PathBuf>;
    /// Both paths name the same existing file (inode / Windows file index)
    fn same_file(&self, a: &Path, b: &Path) -> bool;
    /// The identity (device and inode, or volume and file index) of a file with more than one
    /// hard link, so a walk counts it once; None for the usual single-link file
    fn hard_link_id(&self, p: &Path, meta: &Metadata) -> Option<(u64, u64)> {
        crate::sys::hard_link_id(p, meta)
    }
    /// Whether two files hold the same bytes (reads both)
    fn same_content(&self, a: &Path, b: &Path) -> FsResult<bool> {
        crate::content::same_content(a, b)
    }

    // ---- primitive changes: only `ops` calls these ----
    /// Create one directory (the parent must exist)
    fn create_dir(&self, p: &Path) -> FsResult<()>;
    /// Copy the content (and modification time) of `from` into the new file `to`, which must not
    /// exist. Returns the number of bytes copied.
    fn copy_file_new(&self, from: &Path, to: &Path) -> FsResult<u64>;
    /// Create the new file `p` (must not exist) with `data`
    fn write_new(&self, p: &Path, data: &[u8]) -> FsResult<()>;
    /// Flush a file's data to stable storage
    fn sync_file(&self, p: &Path) -> FsResult<()>;
    /// Persist the entries of a directory (best effort; Unix only)
    fn sync_dir(&self, p: &Path) -> FsResult<()>;
    /// Rename; replaces an existing destination **file** atomically on the same volume
    fn rename(&self, from: &Path, to: &Path) -> FsResult<()>;
    fn remove_file(&self, p: &Path) -> FsResult<()>;
    /// Remove an **empty** directory
    fn remove_dir(&self, p: &Path) -> FsResult<()>;
    fn symlink(&self, target: &Path, link: &Path, target_is_dir: bool) -> FsResult<()>;
    /// Move to the system trash / recycle bin
    fn trash(&self, paths: &[PathBuf]) -> FsResult<()>;
}

/// The real disk
#[derive(Debug, Default, Clone, Copy)]
pub struct RealFs;

/// Copy only the content and the permissions into the new file `to`
fn copy_bytes_only(from: &Path, to: &Path) -> std::io::Result<u64> {
    let mut input = std::fs::File::open(from)?;
    let mut output = std::fs::OpenOptions::new().write(true).create_new(true).open(to)?;
    let n = std::io::copy(&mut input, &mut output)?;
    if let Ok(meta) = std::fs::metadata(from) {
        let _ = std::fs::set_permissions(to, meta.permissions());
    }
    Ok(n)
}

fn io_at<T>(r: std::io::Result<T>, p: &Path) -> FsResult<T> {
    r.map_err(|e| FsError::from_io(e, p))
}

impl FileSystem for RealFs {
    fn symlink_metadata(&self, p: &Path) -> FsResult<Metadata> {
        io_at(std::fs::symlink_metadata(p), p)
    }

    fn metadata(&self, p: &Path) -> FsResult<Metadata> {
        io_at(std::fs::metadata(p), p)
    }

    fn read_dir(&self, p: &Path) -> FsResult<Vec<PathBuf>> {
        let mut out = vec![];
        for entry in io_at(std::fs::read_dir(p), p)? {
            out.push(io_at(entry, p)?.path());
        }
        Ok(out)
    }

    fn read_link(&self, p: &Path) -> FsResult<PathBuf> {
        io_at(std::fs::read_link(p), p)
    }

    fn canonicalize(&self, p: &Path) -> FsResult<PathBuf> {
        io_at(std::fs::canonicalize(p), p)
    }

    fn same_file(&self, a: &Path, b: &Path) -> bool {
        crate::sys::same_file(a, b)
    }

    fn create_dir(&self, p: &Path) -> FsResult<()> {
        io_at(std::fs::create_dir(p), p)
    }

    fn copy_file_new(&self, from: &Path, to: &Path) -> FsResult<u64> {
        if std::fs::symlink_metadata(to).is_ok() {
            return Err(FsError::AlreadyExists(to.to_path_buf()));
        }
        let n = match std::fs::copy(from, to) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(FsError::from_io(e, from)),
            // A full copy also carries extended attributes, and on exFAT/FAT drives those live in
            // `._name` AppleDouble files that are often broken (copied from Windows,
            // half-deleted...): the copy then fails with "Attribute not found". The audio is
            // what matters: retry with just the bytes and permissions.
            Err(e) => {
                log::warn!("full copy of {from:?} failed ({e}), retrying without extended attributes");
                let _ = std::fs::remove_file(to);
                #[cfg(target_os = "macos")]
                if let (Some(dir), Some(name)) = (to.parent(), to.file_name()) {
                    let _ = std::fs::remove_file(dir.join(format!("._{}", name.to_string_lossy())));
                }
                io_at(copy_bytes_only(from, to), to)?
            }
        };
        // Keep the modification time: DJ software and file managers sort by it
        if let Ok(mtime) = std::fs::metadata(from).and_then(|m| m.modified()) {
            if let Ok(f) = std::fs::OpenOptions::new().write(true).open(to) {
                let _ = f.set_modified(mtime);
            }
        }
        Ok(n)
    }

    fn write_new(&self, p: &Path, data: &[u8]) -> FsResult<()> {
        use std::io::Write;
        let mut f = io_at(std::fs::OpenOptions::new().write(true).create_new(true).open(p), p)?;
        io_at(f.write_all(data), p)
    }

    fn sync_file(&self, p: &Path) -> FsResult<()> {
        io_at(crate::sys::sync_file(p), p)
    }

    fn sync_dir(&self, p: &Path) -> FsResult<()> {
        crate::sys::sync_dir(p);
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> FsResult<()> {
        std::fs::rename(from, to).map_err(|e| {
            let at = if e.kind() == std::io::ErrorKind::NotFound {
                from
            } else {
                to
            };
            FsError::from_io(e, at)
        })
    }

    fn remove_file(&self, p: &Path) -> FsResult<()> {
        io_at(std::fs::remove_file(p), p)
    }

    fn remove_dir(&self, p: &Path) -> FsResult<()> {
        io_at(std::fs::remove_dir(p), p)
    }

    fn symlink(&self, target: &Path, link: &Path, target_is_dir: bool) -> FsResult<()> {
        #[cfg(unix)]
        {
            let _ = target_is_dir;
            io_at(std::os::unix::fs::symlink(target, link), link)
        }
        #[cfg(windows)]
        {
            let r = if target_is_dir {
                std::os::windows::fs::symlink_dir(target, link)
            } else {
                std::os::windows::fs::symlink_file(target, link)
            };
            io_at(r, link)
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (target, target_is_dir);
            Err(FsError::Invalid(format!("symlinks unsupported: {}", link.display())))
        }
    }

    fn trash(&self, paths: &[PathBuf]) -> FsResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        for p in paths {
            if std::fs::symlink_metadata(p).is_err() {
                return Err(FsError::NotFound(p.clone()));
            }
            // Windows "deletes" to the trash on drives without a recycle bin (USB sticks, memory
            // cards, network shares) by erasing the file for good: refuse before touching it
            #[cfg(windows)]
            if let Some(reason) = crate::sys::windows_no_recycle_bin(p) {
                return Err(FsError::TrashUnavailable {
                    path: p.clone(),
                    reason: reason.into(),
                });
            }
        }
        trash::delete_all(paths).map_err(|e| FsError::TrashUnavailable {
            path: paths[0].clone(),
            reason: e.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fallback used when a full copy fails on broken extended attributes (exFAT `._` files)
    #[test]
    fn bytes_only_copy_keeps_content_and_permissions_and_never_overwrites() {
        let d = std::env::temp_dir().join(format!("wl_bytes_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (a, b) = (d.join("a.bin"), d.join("b.bin"));
        std::fs::write(&a, b"content").unwrap();
        let mut perms = std::fs::metadata(&a).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&a, perms).unwrap();
        assert_eq!(copy_bytes_only(&a, &b).unwrap(), 7);
        assert_eq!(std::fs::read(&b).unwrap(), b"content");
        assert!(std::fs::metadata(&b).unwrap().permissions().readonly());
        assert!(copy_bytes_only(&a, &b).is_err(), "existing destination refused");
        for p in [&a, &b] {
            let mut perms = std::fs::metadata(p).unwrap().permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perms.set_readonly(false);
            std::fs::set_permissions(p, perms).unwrap();
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn copy_file_new_refuses_an_existing_destination_and_reports_a_missing_source() {
        let d = std::env::temp_dir().join(format!("wl_cfn_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (a, b) = (d.join("a"), d.join("b"));
        std::fs::write(&a, b"a").unwrap();
        std::fs::write(&b, b"b").unwrap();
        assert!(matches!(RealFs.copy_file_new(&a, &b), Err(FsError::AlreadyExists(_))));
        assert!(matches!(
            RealFs.copy_file_new(&d.join("missing"), &d.join("c")),
            Err(FsError::NotFound(_))
        ));
        assert_eq!(std::fs::read(&b).unwrap(), b"b");
        RealFs.trash(&[]).unwrap();
        std::fs::remove_dir_all(&d).unwrap();
    }
}
