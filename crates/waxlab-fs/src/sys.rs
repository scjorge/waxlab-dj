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

/// The identity of a file with more than one hard link (see `FileSystem::hard_link_id`)
pub fn hard_link_id(p: &Path, meta: &std::fs::Metadata) -> Option<(u64, u64)> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let _ = p;
        (meta.nlink() > 1).then(|| (meta.dev(), meta.ino()))
    }
    #[cfg(windows)]
    {
        let _ = meta;
        let (volume, index, links) = win_file_info(p)?;
        (links > 1).then_some((u64::from(volume), index))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (p, meta);
        None
    }
}

#[cfg(windows)]
fn win_file_id(p: &Path) -> Option<(u32, u64)> {
    win_file_info(p).map(|(volume, index, _)| (volume, index))
}

/// Volume serial, file index and hard-link count
#[cfg(windows)]
fn win_file_info(p: &Path) -> Option<(u32, u64, u32)> {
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
        info.nNumberOfLinks,
    ))
}

/// Why the drive holding `p` has no recycle bin (removable or network drive), or None when it
/// has one. A drive whose type cannot be read counts as having none: refusing the trash keeps
/// the file, while Windows would erase it for good on a drive without a recycle bin.
#[cfg(windows)]
pub fn windows_no_recycle_bin(p: &Path) -> Option<&'static str> {
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    const DRIVE_UNKNOWN: u32 = 0;
    const DRIVE_NO_ROOT_DIR: u32 = 1;
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_REMOTE: u32 = 4;
    let Some(root) = volume_root(p) else {
        return Some("drive type unknown");
    };
    match unsafe { GetDriveTypeW(root.as_ptr()) } {
        DRIVE_REMOVABLE => Some("removable drive"),
        DRIVE_REMOTE => Some("network drive"),
        DRIVE_UNKNOWN | DRIVE_NO_ROOT_DIR => Some("drive type unknown"),
        _ => None,
    }
}

/// The root of the volume holding `p` (`C:\`, `\\server\share\`, a mount folder), NUL ended.
///
/// A5: past `MAX_PATH` the API only takes the extended form (`\\?\C:\…`), the one the standard
/// library uses internally for long paths; before this, a long path on a USB stick read as "has
/// a recycle bin" and the trash erased the file.
#[cfg(windows)]
fn volume_root(p: &Path) -> Option<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetVolumePathNameW;
    let abs = std::path::absolute(p).ok()?;
    let plain = abs.as_os_str().to_string_lossy().into_owned();
    let extended = if plain.starts_with(r"\\?\") {
        plain.clone()
    } else if let Some(unc) = plain.strip_prefix(r"\\") {
        format!(r"\\?\UNC\{unc}")
    } else {
        format!(r"\\?\{plain}")
    };
    for candidate in [plain, extended] {
        let wide: Vec<u16> = std::ffi::OsStr::new(&candidate).encode_wide().chain(Some(0)).collect();
        let mut root = [0u16; 1024];
        if unsafe { GetVolumePathNameW(wide.as_ptr(), root.as_mut_ptr(), root.len() as u32) } == 0 {
            continue;
        }
        let len = root.iter().position(|&c| c == 0).unwrap_or(root.len());
        let root = String::from_utf16_lossy(&root[..len]);
        // `GetDriveTypeW` wants the plain root (`C:\`, `\\server\share\`)
        let root = match root.strip_prefix(r"\\?\UNC\") {
            Some(unc) => format!(r"\\{unc}"),
            None => root.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(root),
        };
        return Some(std::ffi::OsStr::new(&root).encode_wide().chain(Some(0)).collect());
    }
    None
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

    /// A5: the drive of a path longer than `MAX_PATH` is found (it decides whether the trash is
    /// safe), and it is the drive of its short parent
    #[cfg(windows)]
    #[test]
    fn a5_the_drive_of_a_long_path_is_found() {
        let base = std::env::temp_dir().join(format!("wl_long_{}", std::process::id()));
        let mut deep = base.clone();
        while deep.as_os_str().len() <= 300 {
            deep = deep.join("a folder name long enough to pass max path quickly");
        }
        std::fs::create_dir_all(&deep).unwrap();
        let short = volume_root(&base).expect("root of the short path");
        assert_eq!(volume_root(&deep), Some(short));
        assert_eq!(windows_no_recycle_bin(&deep), windows_no_recycle_bin(&base));
        std::fs::remove_dir_all(&base).unwrap();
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
