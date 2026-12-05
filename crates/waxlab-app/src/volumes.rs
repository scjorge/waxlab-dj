//! The volumes mounted besides the system disk (pen drives, external disks), found by the folders
//! they are mounted at. Used by the Explorer's "External storage" list (`system`) and by the
//! library roots on removable volumes (`similarity::roots`).

/// (name, mount path) of each mounted volume:
/// - macOS: the folders of `/Volumes`, without the system's own and without links (the startup
///   disk appears there as a link to `/`);
/// - Linux: the folders of `/mnt`, `/media/$USER` and `/run/media/$USER`;
/// - Windows: none (drives come from `sysinfo`).
pub(crate) fn mounted_volume_dirs() -> Vec<(String, String)> {
    #[allow(unused_mut)]
    let mut out = Vec::new();
    #[cfg(target_os = "macos")]
    {
        if let Ok(entries) = std::fs::read_dir("/Volumes") {
            for entry in entries.flatten() {
                let p = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.')
                    || name == "Macintosh HD"
                    || name == "Recovery"
                    || name == "Preboot"
                    || name == "VM"
                {
                    continue;
                }
                if let Ok(meta) = std::fs::symlink_metadata(&p) {
                    if !meta.file_type().is_symlink() && p.is_dir() {
                        out.push((name, p.to_string_lossy().to_string()));
                    }
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        use std::path::PathBuf;
        let mut roots = vec![PathBuf::from("/mnt")];
        if let Ok(user) = std::env::var("USER") {
            roots.push(PathBuf::from(format!("/media/{user}")));
            roots.push(PathBuf::from(format!("/run/media/{user}")));
        }
        for root in roots {
            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        out.push((name, p.to_string_lossy().to_string()));
                    }
                }
            }
        }
    }
    out
}
