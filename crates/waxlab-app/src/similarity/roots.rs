use directories::UserDirs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedRoot {
    pub root_id: String,
    pub volume_uuid: String,
    pub label: String,
    pub mount_path: String,
    pub kind: String, // "system" | "volume" | "custom"
}

/// Normalize relative path to forward slashes for cross-OS portability.
pub fn normalize_rel_path(rel: &Path) -> String {
    rel.components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Join a relative forward-slash path onto a mount root using native OS separators.
pub fn join_rel_path(mount_path: &str, rel_path: &str) -> PathBuf {
    let mut out = PathBuf::from(mount_path);
    for part in rel_path.split(['/', '\\']).filter(|s| !s.is_empty() && *s != ".") {
        out.push(part);
    }
    out
}

/// Detect system logical roots (@music, @downloads, @documents, @desktop, @stream_downloads)
/// plus mounted external/secondary volumes with their OS Volume UUID.
pub fn detect_known_roots(stream_download_dir: Option<&str>) -> Vec<DetectedRoot> {
    let mut roots = Vec::new();

    if let Some(dir) = stream_download_dir.map(str::trim).filter(|s| !s.is_empty()) {
        roots.push(DetectedRoot {
            root_id: "@stream_downloads".to_string(),
            volume_uuid: String::new(),
            label: "Download Stream".to_string(),
            mount_path: dir.to_string(),
            kind: "system".to_string(),
        });
    }

    if let Some(ud) = UserDirs::new() {
        if let Some(p) = ud.audio_dir() {
            roots.push(DetectedRoot {
                root_id: "@music".to_string(),
                volume_uuid: String::new(),
                label: "Music".to_string(),
                mount_path: p.to_string_lossy().to_string(),
                kind: "system".to_string(),
            });
        }
        if let Some(p) = ud.download_dir() {
            roots.push(DetectedRoot {
                root_id: "@downloads".to_string(),
                volume_uuid: String::new(),
                label: "Downloads".to_string(),
                mount_path: p.to_string_lossy().to_string(),
                kind: "system".to_string(),
            });
        }
        if let Some(p) = ud.document_dir() {
            roots.push(DetectedRoot {
                root_id: "@documents".to_string(),
                volume_uuid: String::new(),
                label: "Documents".to_string(),
                mount_path: p.to_string_lossy().to_string(),
                kind: "system".to_string(),
            });
        }
        if let Some(p) = ud.desktop_dir() {
            roots.push(DetectedRoot {
                root_id: "@desktop".to_string(),
                volume_uuid: String::new(),
                label: "Desktop".to_string(),
                mount_path: p.to_string_lossy().to_string(),
                kind: "system".to_string(),
            });
        }
    }

    roots.extend(detect_volume_roots());
    roots
}

fn detect_volume_roots() -> Vec<DetectedRoot> {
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
                        let p_str = p.to_string_lossy().to_string();
                        let uuid = macos_volume_uuid(&p_str).unwrap_or_default();
                        let root_id = if !uuid.is_empty() {
                            format!("vol:{uuid}")
                        } else {
                            format!("vol-name:{name}")
                        };
                        out.push(DetectedRoot {
                            root_id,
                            volume_uuid: uuid,
                            label: name,
                            mount_path: p_str,
                            kind: "volume".to_string(),
                        });
                    }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let dev_to_uuid = linux_dev_uuid_map();
        let mut mount_to_dev = std::collections::HashMap::<String, String>::new();
        if let Ok(mounts) = std::fs::read_to_string("/proc/mounts") {
            for line in mounts.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 2 {
                    mount_to_dev.insert(cols[1].to_string(), cols[0].to_string());
                }
            }
        }
        let mut scan_roots = vec![PathBuf::from("/mnt")];
        if let Ok(user) = std::env::var("USER") {
            scan_roots.push(PathBuf::from(format!("/media/{user}")));
            scan_roots.push(PathBuf::from(format!("/run/media/{user}")));
        }
        for sr in scan_roots {
            if let Ok(entries) = std::fs::read_dir(&sr) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        let p_str = p.to_string_lossy().to_string();
                        let uuid = mount_to_dev
                            .get(&p_str)
                            .and_then(|dev| std::fs::canonicalize(dev).ok())
                            .and_then(|canon| dev_to_uuid.get(&canon).cloned())
                            .unwrap_or_default();
                        let root_id = if !uuid.is_empty() {
                            format!("vol:{uuid}")
                        } else {
                            format!("vol-name:{name}")
                        };
                        out.push(DetectedRoot {
                            root_id,
                            volume_uuid: uuid,
                            label: name,
                            mount_path: p_str,
                            kind: "volume".to_string(),
                        });
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();
        for d in disks.list() {
            let mp = d.mount_point().to_string_lossy().to_string();
            if mp.eq_ignore_ascii_case("C:\\") {
                continue;
            }
            let label = d.name().to_string_lossy().trim().to_string();
            let letter = mp.trim_end_matches('\\').to_string();
            let serial = windows_volume_serial(&letter).unwrap_or_default();
            let root_id = if !serial.is_empty() {
                format!("vol:{serial}")
            } else {
                format!("drive:{letter}")
            };
            out.push(DetectedRoot {
                root_id,
                volume_uuid: serial,
                label: if label.is_empty() { letter } else { label },
                mount_path: mp,
                kind: "volume".to_string(),
            });
        }
    }

    out
}

#[cfg(target_os = "macos")]
fn macos_volume_uuid(mount_path: &str) -> Option<String> {
    let out = waxlab_media::output_with_timeout(
        waxlab_media::command("diskutil").args(["info", mount_path]),
        waxlab_media::HELPER_TIMEOUT,
    )
    .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut part_uuid: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Volume UUID:") {
            let u = rest.trim().to_string();
            if !u.is_empty() {
                return Some(u);
            }
        }
        if let Some(rest) = trimmed.strip_prefix("Disk / Partition UUID:") {
            let u = rest.trim().to_string();
            if !u.is_empty() {
                part_uuid = Some(u);
            }
        }
    }
    part_uuid
}

#[cfg(target_os = "linux")]
fn linux_dev_uuid_map() -> std::collections::HashMap<PathBuf, String> {
    let mut map = std::collections::HashMap::new();
    if let Ok(entries) = std::fs::read_dir("/dev/disk/by-uuid") {
        for entry in entries.flatten() {
            let uuid = entry.file_name().to_string_lossy().to_string();
            if let Ok(target) = std::fs::canonicalize(entry.path()) {
                map.insert(target, uuid);
            }
        }
    }
    map
}

#[cfg(target_os = "windows")]
fn windows_volume_serial(drive_no_slash: &str) -> Option<String> {
    let out = waxlab_media::output_with_timeout(
        waxlab_media::command("cmd").args(["/C", "vol", drive_no_slash]),
        waxlab_media::HELPER_TIMEOUT,
    )
    .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(idx) = trimmed.rfind(' ') {
            let cand = trimmed[idx + 1..].trim();
            if cand.len() == 9 && cand.as_bytes()[4] == b'-' {
                return Some(cand.to_string());
            }
        }
    }
    None
}

/// Find the best (longest-prefix) matching root for `file_path` and compute its normalized relative path.
pub fn decompose_path(file_path: &Path, roots: &[DetectedRoot]) -> Option<(DetectedRoot, String)> {
    let mut best: Option<(usize, &DetectedRoot, String)> = None;
    for r in roots {
        let mp = Path::new(&r.mount_path);
        if let Ok(rel) = file_path.strip_prefix(mp) {
            let score = r.mount_path.len();
            if best.as_ref().map(|b| score > b.0).unwrap_or(true) {
                best = Some((score, r, normalize_rel_path(rel)));
            }
        }
    }
    best.map(|(_, r, rel)| (r.clone(), rel))
}
