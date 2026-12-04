//! Small cross-platform helpers (Windows / macOS / Linux) for durable files.
//! Child processes (ffmpeg, yt-dlp...) live in `waxlab-media` (phase 2).

use std::path::Path;

/// Flush a file's data to stable storage.
///
/// Unix: fsync works on a read-only handle, so read-only files (copied from a locked card, mode
/// 0444) can be flushed too.
///
/// Windows' FlushFileBuffers needs a handle with write access: `File::open(..).sync_all()`
/// fails there with "Access is denied", so the file is opened writable (never truncated). A file
/// with the read-only attribute gets it cleared for the flush and restored afterwards.
pub fn sync_file(path: impl AsRef<Path>) -> std::io::Result<()> {
    let path = path.as_ref();
    #[cfg(not(windows))]
    {
        std::fs::File::open(path)?.sync_all()
    }
    #[cfg(windows)]
    {
        let open_write = || std::fs::OpenOptions::new().write(true).open(path);
        match open_write() {
            Ok(f) => f.sync_all(),
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                let mut perms = std::fs::metadata(path)?.permissions();
                if !perms.readonly() {
                    return Err(e);
                }
                perms.set_readonly(false);
                std::fs::set_permissions(path, perms.clone())?;
                let r = open_write().and_then(|f| f.sync_all());
                perms.set_readonly(true);
                let _ = std::fs::set_permissions(path, perms);
                r
            }
            Err(e) => Err(e),
        }
    }
}

/// Persist renames/creations inside `dir` (Unix). Windows can't open directories for flushing
/// without extra flags, and NTFS journals renames already: no-op there.
pub fn sync_dir(dir: impl AsRef<Path>) {
    #[cfg(unix)]
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// Both paths name the same existing file (case-insensitive disks, symlinks, `..`)
pub fn same_file(a: impl AsRef<Path>, b: impl AsRef<Path>) -> bool {
    let (a, b) = (a.as_ref(), b.as_ref());
    if a == b {
        return true;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (std::fs::metadata(a), std::fs::metadata(b)) {
            (Ok(x), Ok(y)) => x.dev() == y.dev() && x.ino() == y.ino(),
            _ => false,
        }
    }
    #[cfg(windows)]
    {
        // Same volume serial + file index = same file (the Windows inode)
        match (win_file_id(a), win_file_id(b)) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
            (Ok(x), Ok(y)) => x == y,
            _ => false,
        }
    }
}

#[cfg(windows)]
fn win_file_id(p: &Path) -> Option<(u32, u64)> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS,
    };
    // No access rights needed to query; backup semantics also allows directories
    let f = std::fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(p)
        .ok()?;
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { GetFileInformationByHandle(f.as_raw_handle() as _, &mut info) } == 0 {
        return None;
    }
    Some((
        info.dwVolumeSerialNumber,
        ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64,
    ))
}

/// Why the drive holding `p` has no recycle bin (removable or network drive), or None when it
/// has one. Unknown drive types count as having one: `trash` then reports its own error.
#[cfg(windows)]
pub fn windows_no_recycle_bin(p: &Path) -> Option<&'static str> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumePathNameW};
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_REMOTE: u32 = 4;
    let wide: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut root = [0u16; 1024];
    if unsafe { GetVolumePathNameW(wide.as_ptr(), root.as_mut_ptr(), root.len() as u32) } == 0 {
        return None;
    }
    match unsafe { GetDriveTypeW(root.as_ptr()) } {
        DRIVE_REMOVABLE => Some("removable drive"),
        DRIVE_REMOTE => Some("network drive"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_file_works_on_existing_file() {
        let p = std::env::temp_dir().join(format!("wl_sync_{}.bin", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        sync_file(&p).unwrap();
        // Must not truncate
        assert_eq!(std::fs::read(&p).unwrap(), b"abc");
        sync_dir(p.parent().unwrap());
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn sync_file_works_on_read_only_file() {
        let p = std::env::temp_dir().join(format!("wl_sync_ro_{}.bin", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        let mut perms = std::fs::metadata(&p).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&p, perms.clone()).unwrap();
        sync_file(&p).unwrap();
        assert!(
            std::fs::metadata(&p).unwrap().permissions().readonly(),
            "read-only kept"
        );
        assert_eq!(std::fs::read(&p).unwrap(), b"abc");
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        std::fs::set_permissions(&p, perms).unwrap();
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn same_file_detects_identity() {
        let d = std::env::temp_dir().join(format!("wl_same_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let a = d.join("Song.mp3");
        std::fs::write(&a, b"x").unwrap();
        assert!(same_file(&a, d.join(".").join("Song.mp3")));
        let b = d.join("other.mp3");
        std::fs::write(&b, b"y").unwrap();
        assert!(!same_file(&a, &b));
        assert!(!same_file(&a, d.join("missing.mp3")));
        // Case-insensitive disks (macOS default, Windows): another spelling is the same file
        let upper = d.join("SONG.MP3");
        if upper.exists() {
            assert!(same_file(&a, &upper));
        }
        std::fs::remove_dir_all(&d).unwrap();
    }
}
