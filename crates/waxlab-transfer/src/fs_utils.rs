use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::process::Child;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

#[derive(Debug, Clone, Default)]
pub struct VolumeInfo {
    pub volume_key: String,
    pub label: String,
    pub fs_type: String,
    pub read_only: bool,
    pub total_bytes: Option<u64>,
    pub free_bytes: Option<u64>,
}

pub fn is_fat32(fs_type: &str) -> bool {
    let upper = fs_type.to_uppercase();
    upper == "FAT32" || upper == "MSDOS" || upper == "VFAT" || upper == "FAT"
}

/// Valid name on FAT/exFAT (and every OS): delegates to `waxlab_fs::sanitize_component`
pub fn sanitize_fat_component(name: &str) -> String {
    waxlab_fs::sanitize_component(name, "_")
}

pub fn sanitize_fat_rel_path(rel: &Path) -> (PathBuf, bool) {
    let mut out = PathBuf::new();
    let mut changed = false;
    for comp in rel.components() {
        if let std::path::Component::Normal(os_str) = comp {
            let s = os_str.to_string_lossy();
            let clean = sanitize_fat_component(&s);
            if clean != s.as_ref() {
                changed = true;
            }
            out.push(clean);
        }
    }
    (out, changed)
}

/// Disk changes of the engine go through waxlab-fs primitives (refactor 1.13). The queue, resume
/// and batched durability model stay here; the primitives give typed errors and one audit point.
pub(crate) mod wfs {
    use std::path::Path;
    use waxlab_fs::{FileSystem, FsResult};

    pub fn remove_file(p: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::real().remove_file(p.as_ref())
    }
    /// Only removes an empty folder
    pub fn remove_dir(p: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::real().remove_dir(p.as_ref())
    }
    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::real().rename(from.as_ref(), to.as_ref())
    }
    pub fn create_dir_all(p: impl AsRef<Path>) -> FsResult<()> {
        waxlab_fs::create_dir_all(waxlab_fs::real(), p.as_ref())
    }
    pub fn trash(p: &Path) -> FsResult<()> {
        waxlab_fs::trash(waxlab_fs::real(), &[p.to_path_buf()])
    }
}

/// Destinations already given to items of one job: two items never share one. Case-only names
/// collide on case-insensitive drives and FAT sanitizing can merge two names; with "overwrite"
/// the second item replaced the first. Keys ignore case, so on a case-sensitive drive such a
/// pair gets "(copy)" too: an extra name, never a lost file.
#[derive(Default)]
pub struct ClaimedDests(HashSet<String>);

impl ClaimedDests {
    /// `dst`, or the first free `name (copy)`… no other item claimed and not on disk
    pub fn claim(&mut self, dst: PathBuf, is_dir: bool) -> PathBuf {
        let key = |p: &Path| p.to_string_lossy().to_lowercase();
        let dst = match (dst.parent(), dst.file_name().and_then(|n| n.to_str())) {
            (Some(dir), Some(name)) if self.0.contains(&key(&dst)) => {
                waxlab_fs::unique_dest_path_where(waxlab_fs::real(), dir, name, is_dir, &|p| self.0.contains(&key(p)))
            }
            _ => dst,
        };
        self.0.insert(key(&dst));
        dst
    }
}

/// Free destination name (`name (copy).ext`, `name (copy 2)`…); lives in `waxlab-fs` since 1.10
pub fn unique_dest_path_typed(dst_dir: &Path, name: &str, is_dir: bool) -> PathBuf {
    waxlab_fs::unique_dest_path(waxlab_fs::real(), dst_dir, name, is_dir)
}

pub fn short_job_tag(job_id: &str) -> &str {
    let end = job_id.len().min(8);
    &job_id[..end]
}

pub fn part_path_for(dst: &Path, job_id: &str) -> PathBuf {
    let name = dst.file_name().and_then(|s| s.to_str()).unwrap_or("file");
    let tag = short_job_tag(job_id);
    dst.with_file_name(format!(".{name}.waxlab.{tag}.part"))
}

pub fn is_job_part_file(path: &Path, job_id: &str) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let needle = format!(".waxlab.{}.part", short_job_tag(job_id));
    name.starts_with('.') && name.ends_with(&needle)
}

pub fn cleanup_part_files_under(root: &Path, job_id: &str) {
    if !root.exists() {
        return;
    }
    for entry in WalkDir::new(root).into_iter().flatten() {
        if entry.file_type().is_file() && is_job_part_file(entry.path(), job_id) {
            let _ = waxlab_fs::delete_permanently(waxlab_fs::real(), &entry.path());
        }
    }
}

pub fn mtime_secs(meta: &fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn apply_mtime(file: &File, mtime_sec: i64) {
    if mtime_sec > 0 {
        let ts = UNIX_EPOCH + std::time::Duration::from_secs(mtime_sec as u64);
        let _ = file.set_modified(ts);
    }
}

/// Push a written file's data from the OS cache to the device before it is renamed into place.
/// On macOS std's `sync_data()` issues `F_FULLFSYNC` (a full drive-cache flush per file, which is
/// very slow for thousands of small files), so plain `fsync` is used there and the drive cache is
/// flushed once per batch by [`durability_barrier`].
pub fn light_sync(file: &File) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        if unsafe { libc::fsync(file.as_raw_fd()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        file.sync_data()
    }
}

/// What reading a written `.part` back found
#[derive(Debug, PartialEq, Eq)]
pub enum ReadBack {
    Matches,
    Differs,
    Cancelled,
}

/// Read `file` (the `.part` at `path`, opened for reading too) back from the start and compare its
/// SHA-256 with `expected`, the hash of the bytes read from the source. Stops when `cancelled`
/// turns true. A mismatch means the copy must not replace anything nor let a move delete its source.
pub fn read_back(
    file: &mut File,
    path: &Path,
    expected: &[u8],
    buf: &mut [u8],
    cancelled: &AtomicBool,
) -> std::io::Result<ReadBack> {
    #[cfg(test)]
    fault::corrupt_if_marked(file, path)?;
    #[cfg(not(test))]
    let _ = path;
    file.seek(SeekFrom::Start(0))?;
    let mut hasher = Sha256::new();
    loop {
        if cancelled.load(Ordering::SeqCst) {
            return Ok(ReadBack::Cancelled);
        }
        let n = file.read(buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(if hasher.finalize().as_slice() == expected {
        ReadBack::Matches
    } else {
        ReadBack::Differs
    })
}

/// Make every file renamed into `dirs` survive a power loss: fsync each directory so the renames
/// are on disk, which on macOS (`F_FULLFSYNC`) also flushes the drive's write cache holding the
/// file data pushed by [`light_sync`]. Must run before the DB marks those items done and before
/// a move deletes its sources. Windows: `sync_data()` (FlushFileBuffers) is already durable and
/// NTFS journals renames, and directories cannot be opened for flushing without extra flags.
pub fn durability_barrier(dirs: &mut HashSet<PathBuf>) {
    #[cfg(unix)]
    for dir in dirs.iter() {
        if let Ok(f) = File::open(dir) {
            if let Err(e) = f.sync_all() {
                log::warn!("Directory flush failed for {}: {e}", dir.display());
            }
        }
    }
    dirs.clear();
}

pub fn files_look_identical(dst: &Path, expected_size: u64, expected_mtime_sec: i64) -> bool {
    let Ok(meta) = fs::metadata(dst) else {
        return false;
    };
    if !meta.is_file() || meta.len() != expected_size {
        return false;
    }
    // No known date: size alone is no evidence
    if expected_mtime_sec <= 0 {
        return false;
    }
    let dst_mtime = mtime_secs(&meta);
    // Allow 2-second tolerance because FAT32 has 2-second mtime resolution
    (dst_mtime - expected_mtime_sec).abs() <= 2
}

pub fn same_device(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let ma = existing_ancestor(a).and_then(|p| fs::metadata(p).ok());
        let mb = existing_ancestor(b).and_then(|p| fs::metadata(p).ok());
        match (ma, mb) {
            (Some(x), Some(y)) => x.dev() == y.dev(),
            _ => false,
        }
    }
    #[cfg(windows)]
    {
        let ra = windows_volume_root(a);
        let rb = windows_volume_root(b);
        match (ra, rb) {
            (Some(x), Some(y)) => x.eq_ignore_ascii_case(&y),
            _ => false,
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (a, b);
        false
    }
}

fn existing_ancestor(path: &Path) -> Option<PathBuf> {
    let mut cur = Some(path);
    while let Some(p) = cur {
        if p.exists() {
            return Some(p.to_path_buf());
        }
        cur = p.parent();
    }
    None
}

pub fn volume_queue_key(path: &Path) -> String {
    let info = inspect_volume(path);
    if !info.volume_key.is_empty() {
        info.volume_key
    } else {
        "default".to_string()
    }
}

pub fn inspect_volume(path: &Path) -> VolumeInfo {
    let target = existing_ancestor(path).unwrap_or_else(|| path.to_path_buf());
    #[cfg(target_os = "macos")]
    {
        inspect_volume_macos(&target)
    }
    #[cfg(target_os = "linux")]
    {
        inspect_volume_linux(&target)
    }
    #[cfg(target_os = "windows")]
    {
        inspect_volume_windows(&target)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = target;
        VolumeInfo::default()
    }
}

#[cfg(unix)]
fn statvfs_space(path: &Path) -> (Option<u64>, Option<u64>, Option<bool>) {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let Ok(cpath) = CString::new(path.as_os_str().as_bytes()) else {
        return (None, None, None);
    };
    unsafe {
        let mut st: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(cpath.as_ptr(), &mut st) != 0 {
            return (None, None, None);
        }
        let frsize = if st.f_frsize > 0 {
            st.f_frsize as u64
        } else {
            st.f_bsize as u64
        };
        let total = (st.f_blocks as u64).saturating_mul(frsize);
        let free = (st.f_bavail as u64).saturating_mul(frsize);
        let ro = ((st.f_flag as u64) & (libc::ST_RDONLY as u64)) != 0;
        (Some(total), Some(free), Some(ro))
    }
}

#[cfg(target_os = "macos")]
fn inspect_volume_macos(target: &Path) -> VolumeInfo {
    use std::ffi::{CStr, CString};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;

    let canon = dunce::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let (vfs_total, vfs_free, st_ro) = statvfs_space(&canon);
    let dev_id = fs::metadata(&canon).map(|m| m.dev()).unwrap_or(0);

    let mut best_mount = String::new();
    let mut best_fs = String::new();
    let mut best_ro = st_ro.unwrap_or(false);
    let mut total_bytes = vfs_total;
    let mut free_bytes = vfs_free;

    if let Ok(cpath) = CString::new(canon.as_os_str().as_bytes()) {
        unsafe {
            let mut st: libc::statfs = std::mem::zeroed();
            if libc::statfs(cpath.as_ptr(), &mut st) == 0 {
                best_fs = CStr::from_ptr(st.f_fstypename.as_ptr())
                    .to_string_lossy()
                    .trim()
                    .to_uppercase();
                best_mount = CStr::from_ptr(st.f_mntonname.as_ptr())
                    .to_string_lossy()
                    .trim()
                    .to_string();
                let fs_ro = (st.f_flags & (libc::MNT_RDONLY as u32)) != 0;
                // On macOS Catalina+, `/` may report MNT_RDONLY while statvfs on user dirs reports writable
                best_ro = if best_mount == "/" && st_ro == Some(false) {
                    false
                } else {
                    fs_ro || st_ro.unwrap_or(false)
                };
                if total_bytes.is_none() && st.f_bsize > 0 {
                    let bsize = st.f_bsize as u64;
                    total_bytes = Some((st.f_blocks as u64).saturating_mul(bsize));
                    free_bytes = Some((st.f_bavail as u64).saturating_mul(bsize));
                }
            }
        }
    }

    let label = if best_mount == "/" || best_mount == "/System/Volumes/Data" || best_mount.is_empty() {
        "Macintosh HD".to_string()
    } else {
        Path::new(&best_mount)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&best_mount)
            .to_string()
    };

    VolumeInfo {
        volume_key: format!("dev:{dev_id}"),
        label,
        fs_type: best_fs,
        read_only: best_ro,
        total_bytes,
        free_bytes,
    }
}

#[cfg(target_os = "linux")]
fn inspect_volume_linux(target: &Path) -> VolumeInfo {
    use std::os::unix::fs::MetadataExt;
    let canon = dunce::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let (total_bytes, free_bytes, st_ro) = statvfs_space(&canon);
    let dev_id = fs::metadata(&canon).map(|m| m.dev()).unwrap_or(0);

    let mut best_mount = String::new();
    let mut best_fs = String::new();
    let mut best_ro = st_ro.unwrap_or(false);

    if let Ok(mounts) = fs::read_to_string("/proc/mounts") {
        let canon_str = canon.to_string_lossy();
        for line in mounts.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 4 {
                let mpath = cols[1].replace("\\040", " ");
                let matches = canon_str == mpath || mpath == "/" || canon_str.starts_with(&format!("{mpath}/"));
                if matches && mpath.len() >= best_mount.len() {
                    best_mount = mpath;
                    best_fs = cols[2].to_uppercase();
                    best_ro = cols[3].split(',').any(|o| o == "ro") || st_ro.unwrap_or(false);
                }
            }
        }
    }

    let label = if best_mount == "/" || best_mount.is_empty() {
        "System".to_string()
    } else {
        Path::new(&best_mount)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&best_mount)
            .to_string()
    };

    VolumeInfo {
        volume_key: format!("dev:{dev_id}"),
        label,
        fs_type: best_fs,
        read_only: best_ro,
        total_bytes,
        free_bytes,
    }
}

#[cfg(windows)]
fn windows_volume_root(path: &Path) -> Option<String> {
    let s = dunce::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string();
    let bytes = s.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        Some(format!("{}:\\", (bytes[0] as char).to_ascii_uppercase()))
    } else {
        None
    }
}

#[cfg(windows)]
fn inspect_volume_windows(target: &Path) -> VolumeInfo {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetVolumeInformationW};

    let root = windows_volume_root(target).unwrap_or_else(|| "C:\\".to_string());
    let wide_root: Vec<u16> = std::ffi::OsStr::new(&root)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut avail: u64 = 0;
    let mut total: u64 = 0;
    let mut _free: u64 = 0;
    let (total_bytes, free_bytes) = unsafe {
        if GetDiskFreeSpaceExW(wide_root.as_ptr(), &mut avail, &mut total, &mut _free) != 0 {
            (Some(total), Some(avail))
        } else {
            (None, None)
        }
    };

    let mut vol_name = [0u16; 260];
    let mut fs_name = [0u16; 260];
    let mut flags: u32 = 0;
    let (label, fs_type, read_only) = unsafe {
        if GetVolumeInformationW(
            wide_root.as_ptr(),
            vol_name.as_mut_ptr(),
            vol_name.len() as u32,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut flags,
            fs_name.as_mut_ptr(),
            fs_name.len() as u32,
        ) != 0
        {
            let vlen = vol_name.iter().position(|&c| c == 0).unwrap_or(0);
            let flen = fs_name.iter().position(|&c| c == 0).unwrap_or(0);
            let lbl = String::from_utf16_lossy(&vol_name[..vlen]).trim().to_string();
            let fs = String::from_utf16_lossy(&fs_name[..flen]).trim().to_uppercase();
            const FILE_READ_ONLY_VOLUME: u32 = 0x00080000;
            let ro = (flags & FILE_READ_ONLY_VOLUME) != 0;
            let display = if lbl.is_empty() {
                root.trim_end_matches('\\').to_string()
            } else {
                lbl
            };
            (display, fs, ro)
        } else {
            (root.trim_end_matches('\\').to_string(), String::new(), false)
        }
    };

    VolumeInfo {
        volume_key: root.to_uppercase(),
        label,
        fs_type,
        read_only,
        total_bytes,
        free_bytes,
    }
}

/// Try instant copy-on-write clone on macOS APFS when destination does not yet exist.
#[cfg(target_os = "macos")]
pub fn try_clonefile(src: &Path, dst: &Path) -> bool {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    extern "C" {
        fn clonefile(src: *const libc::c_char, dst: *const libc::c_char, flags: u32) -> libc::c_int;
    }

    let Ok(c_src) = CString::new(src.as_os_str().as_bytes()) else {
        return false;
    };
    let Ok(c_dst) = CString::new(dst.as_os_str().as_bytes()) else {
        return false;
    };
    unsafe { clonefile(c_src.as_ptr(), c_dst.as_ptr(), 0) == 0 }
}

#[cfg(not(target_os = "macos"))]
pub fn try_clonefile(_src: &Path, _dst: &Path) -> bool {
    false
}

/// Clear Windows read-only attribute before overwriting or deleting a file.
pub fn clear_readonly_if_windows(path: &Path) {
    #[cfg(windows)]
    {
        if let Ok(meta) = fs::metadata(path) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = fs::set_permissions(path, perms);
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = path;
    }
}

/// Prevent OS idle sleep while active transfers are running in the worker.
pub struct SleepInhibitor {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    child: Option<Child>,
    #[cfg(windows)]
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(windows)]
    handle: Option<std::thread::JoinHandle<()>>,
}

impl SleepInhibitor {
    pub fn acquire() -> Self {
        #[cfg(target_os = "macos")]
        {
            let pid = std::process::id().to_string();
            let child = waxlab_media::command("caffeinate")
                .args(["-i", "-w", &pid])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok();
            Self { child }
        }
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::process::CommandExt;
            let mut cmd = waxlab_media::command("systemd-inhibit");
            cmd.args([
                "--what=idle",
                "--who=WaxLab DJ",
                "--why=File transfer in progress",
                "sleep",
                "86400",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
            unsafe {
                cmd.pre_exec(|| {
                    libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                    Ok(())
                });
            }
            let child = cmd.spawn().ok();
            Self { child }
        }
        #[cfg(windows)]
        {
            use std::sync::atomic::{AtomicBool, Ordering};
            use std::sync::Arc;
            use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_SYSTEM_REQUIRED};

            let stop = Arc::new(AtomicBool::new(false));
            let stop_cl = Arc::clone(&stop);
            let handle = std::thread::spawn(move || {
                while !stop_cl.load(Ordering::SeqCst) {
                    unsafe {
                        SetThreadExecutionState(ES_SYSTEM_REQUIRED);
                    }
                    for _ in 0..50 {
                        if stop_cl.load(Ordering::SeqCst) {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(500));
                    }
                }
            });
            Self {
                stop,
                handle: Some(handle),
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        {
            Self {}
        }
    }
}

impl Drop for SleepInhibitor {
    fn drop(&mut self) {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(ref mut child) = self.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        #[cfg(windows)]
        {
            self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
        }
    }
}

pub fn send_os_notification(title: &str, body: &str) {
    #[cfg(target_os = "macos")]
    {
        let escaped_title = title.replace('\\', "\\\\").replace('"', "\\\"");
        let escaped_body = body.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!("display notification \"{escaped_body}\" with title \"{escaped_title}\"");
        let _ = waxlab_media::command("osascript")
            .args(["-e", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = waxlab_media::command("notify-send")
            .args([title, body])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = (title, body);
    }
}

pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut u = 0usize;
    while val >= 1024.0 && u < UNITS.len() - 1 {
        val /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.1} {}", UNITS[u])
    }
}

pub fn dir_has_any_entry(dir: &Path) -> bool {
    fs::read_dir(dir).ok().and_then(|mut it| it.next()).is_some()
}

pub fn timestamp_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Test-only fault: flip the first byte of a written `.part` before it is read back, as a bad
/// cable or a failing drive would, to prove a checksum mismatch is caught.
#[cfg(test)]
pub(crate) mod fault {
    use std::fs::File;
    use std::io::{Read, Seek, SeekFrom, Write};
    use std::path::Path;
    use std::sync::{Mutex, PoisonError};

    /// File names whose `.part` gets corrupted (tests run in parallel: each uses its own name)
    static MARKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    pub(crate) fn corrupt_part_of(file_name: &str) {
        MARKED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(file_name.to_string());
    }

    /// The copies of `file_name` are good again (a retry after a bad cable was replaced)
    pub(crate) fn stop_corrupting(file_name: &str) {
        MARKED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|m| m != file_name);
    }

    pub(crate) fn corrupt_if_marked(file: &mut File, part: &Path) -> std::io::Result<()> {
        let name = part
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if !MARKED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|m| name.contains(m.as_str()))
        {
            return Ok(());
        }
        let mut first = [0u8; 1];
        file.seek(SeekFrom::Start(0))?;
        file.read_exact(&mut first)?;
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&[first[0] ^ 0xFF])?;
        file.flush()
    }
}
