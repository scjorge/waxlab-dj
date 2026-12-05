//! System (task 3.17): settings, the log, what `init` answers, the folder browser, external
//! drives, reading a cover image, and the app's self-update. Native dialogs stay in the
//! interface (`waxlab-ui`), which owns the windows.

use crate::browser::FolderBrowser;
use crate::context::AppContext;
use anyhow::Error;
use serde_json::Value;
use std::path::{Path, PathBuf};
use waxlab_shared::{Settings, COMMIT};

/// Unpacking an update archive (tens of MB) on a slow disk
const EXTRACT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

/// Save the UI settings (and the library scope they define)
pub fn save_settings(ui: &Value) -> Result<(), Error> {
    sync_library_scope_from_ui(ui);
    Settings::from_ui(ui).save()
}

/// `loadSettings {settings}`; None when there are none yet (first start: the UI uses defaults)
pub fn load_settings() -> Option<Value> {
    match Settings::load() {
        Ok(settings) => {
            sync_library_scope_from_ui(&settings.ui);
            Some(SystemEvent::LoadSettings { settings: settings.ui }.into())
        }
        Err(e) => {
            error!("Failed loading settings, using defaults. {}", e);
            None
        }
    }
}

/// `defaultCustomPlatformSettings {custom}`
pub fn default_custom_platform_settings() -> Value {
    use waxlab_autotag::TaggerConfigExt;
    SystemEvent::DefaultCustomPlatformSettings {
        custom: waxlab_tagger::TaggerConfig::custom_default().custom,
    }
    .into()
}

/// Today's log: `log {log}`
pub fn log() -> Value {
    log::logger().flush();
    let log = Settings::get_current_log_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    SystemEvent::Log { log }.into()
}

/// What `init` answers: version, platform, renamer docs, folders. The default download and edit
/// folders (in the user's Music folder) are created if missing. `start_context` comes from the
/// interface, and so does `protocol_version` (the fingerprint of the generated TypeScript contract).
pub fn init(ctx: &AppContext, start_context: Value, protocol_version: &str) -> Value {
    let user_dirs = directories::UserDirs::new();
    let music_dir = user_dirs
        .as_ref()
        .and_then(|d| d.audio_dir().map(|p| p.to_path_buf()))
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join("Music"))
        });
    let default_stream_dir = music_dir.as_ref().map(|m| m.join("waxlab").join("stream_downloads"));
    let default_edits_dir = music_dir.as_ref().map(|m| m.join("waxlab").join("edits"));
    for d in [&default_stream_dir, &default_edits_dir].into_iter().flatten() {
        let _ = waxlab_fs::create_dir_all(ctx.fs.as_ref(), d);
    }
    let dir =
        |f: fn(&directories::UserDirs) -> Option<&Path>| user_dirs.as_ref().and_then(|d| f(d).map(Path::to_path_buf));
    SystemEvent::Init(Box::new(InitInfo {
        version: waxlab_shared::VERSION.to_string(),
        protocol_version: protocol_version.to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        custom_platform_compat: waxlab_tagger::custom::CUSTOM_PLATFORM_COMPATIBILITY,
        start_context,
        renamer_docs: waxlab_renamer::docs::FullDocs::get().html(),
        commit: COMMIT.to_string(),
        work_dir: std::env::current_dir().unwrap_or_default(),
        data_dir: Settings::get_folder().unwrap_or_default(),
        system_dirs: SystemDirs {
            music: music_dir,
            downloads: dir(directories::UserDirs::download_dir),
            documents: dir(directories::UserDirs::document_dir),
            desktop: dir(directories::UserDirs::desktop_dir),
            default_stream_dir,
            default_edits_dir,
        },
    }))
    .into()
}

/// Open the app data folder in the file manager
pub fn open_settings_folder(ctx: &AppContext) -> Result<(), Error> {
    ctx.desktop.open(&Settings::get_folder()?);
    Ok(())
}

/// The folder browser: the drive / root list (`base`) or a folder's subfolders:
/// `folderBrowser {entry, base, path}`
pub fn folder_browser(path: &Path, child: &str, base: bool) -> Result<Value, Error> {
    // Windows: "/" lists the drives; a drive is opened by its letter
    let path = if cfg!(windows) && path.to_string_lossy() == "/" {
        if child.is_empty() {
            PathBuf::from("/")
        } else {
            PathBuf::from(format!("{}\\", child))
        }
    } else {
        dunce::canonicalize(path.join(child))?
    };
    let entry = match base {
        true => FolderBrowser::generate_base(&path)?,
        false => FolderBrowser::list_dir(&path)?,
    };
    Ok(SystemEvent::FolderBrowser { entry, base, path }.into())
}

/// The mounted external drives (`externalStorages {storages}`); the library learns which of its
/// roots are online
pub fn external_storages() -> Value {
    let list = list_external_storages();
    let _ = crate::similarity::db::with_db(|db| {
        if db.sync_mounted_roots(None) > 0 {
            crate::similarity::search::invalidate_vector_cache();
        }
        Ok(())
    });
    SystemEvent::ExternalStorages { storages: list }.into()
}

/// A cover image chosen in the in-app picker: `imageFileRead {path, data | error}`
pub fn read_image(path: &str) -> Value {
    let (data, error) = match read_image_data_url(Path::new(path)) {
        Ok(d) => (Some(d), None),
        Err(e) => (None, Some(e)),
    };
    SystemEvent::ImageFileRead {
        path: path.to_string(),
        data,
        error,
    }
    .into()
}

/// `appUpdateStatus {status}` (`downloading`, `restarting`, `error` with `message`)
pub fn update_status(status: &str, message: Option<String>) -> Value {
    SystemEvent::AppUpdateStatus {
        status: status.to_string(),
        message,
    }
    .into()
}

/// Read an image file as a data URL for the tag editor's cover art (max 30 MB).
pub fn read_image_data_url(path: &Path) -> Result<String, String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "heic" => "image/heic",
        _ => return Err("Formato de imagem não suportado".to_string()),
    };
    let len = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if len > 30 * 1024 * 1024 {
        return Err("Imagem muito grande (máx. 30 MB)".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    use base64::Engine;
    Ok(format!(
        "data:{};base64,{}",
        mime,
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// fs-exempt: works only inside its own folder in the system temp dir, then hands over to a
/// shell script that swaps the app bundle/executable after the app exits
#[allow(clippy::disallowed_methods)]
pub fn perform_self_update(url: &str) -> anyhow::Result<()> {
    let tmp_dir = std::env::temp_dir().join("waxlab_dj_update");
    if tmp_dir.exists() {
        std::fs::remove_dir_all(&tmp_dir).ok();
    }
    std::fs::create_dir_all(&tmp_dir)?;

    let client = waxlab_shared::http::blocking()
        .user_agent("WaxLab-DJ-Updater")
        .timeout(std::time::Duration::from_secs(300))
        .build()?;
    let mut resp = client.get(url).send()?.error_for_status()?;

    #[cfg(target_os = "macos")]
    {
        let zip_path = tmp_dir.join("WaxLabDJ-mac.zip");
        let mut file = std::fs::File::create(&zip_path)?;
        std::io::copy(&mut resp, &mut file)?;
        drop(file);

        let extract_dir = tmp_dir.join("extracted");
        std::fs::create_dir_all(&extract_dir)?;
        let status = waxlab_media::output_with_timeout(
            waxlab_media::command("/usr/bin/unzip")
                .args(["-o", "-q"])
                .arg(&zip_path)
                .arg("-d")
                .arg(&extract_dir),
            EXTRACT_TIMEOUT,
        )
        .map(|o| o.status)?;
        if !status.success() {
            return Err(anyhow!("Failed to extract update archive"));
        }

        let new_app = std::fs::read_dir(&extract_dir)?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
            .ok_or_else(|| anyhow!("No .app bundle found in update archive"))?;

        let exe = std::env::current_exe()?;
        let target_app = exe
            .ancestors()
            .find(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
            .ok_or_else(|| anyhow!("App is not running from a .app bundle (use GitHub download)"))?
            .to_path_buf();

        let script = format!(
            "sleep 1 && rm -rf \"{dst}\" && mv \"{src}\" \"{dst}\" && xattr -cr \"{dst}\" 2>/dev/null || true; open -n \"{dst}\"",
            src = new_app.display(),
            dst = target_app.display()
        );
        waxlab_media::command("/bin/sh").args(["-c", &script]).spawn()?;
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        let new_exe = tmp_dir.join("waxlab-dj-new.exe");
        let mut file = std::fs::File::create(&new_exe)?;
        std::io::copy(&mut resp, &mut file)?;
        drop(file);

        let current_exe = std::env::current_exe()?;
        let cmd = format!(
            "ping 127.0.0.1 -n 2 > nul & move /Y \"{src}\" \"{dst}\" & start \"\" \"{dst}\"",
            src = new_exe.display(),
            dst = current_exe.display()
        );
        waxlab_media::command("cmd").args(["/C", &cmd]).spawn()?;
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        let tgz_path = tmp_dir.join("WaxLabDJ-linux.tar.gz");
        let mut file = std::fs::File::create(&tgz_path)?;
        std::io::copy(&mut resp, &mut file)?;
        drop(file);

        let extract_dir = tmp_dir.join("extracted");
        std::fs::create_dir_all(&extract_dir)?;
        let status = waxlab_media::output_with_timeout(
            waxlab_media::command("tar")
                .args(["zxf"])
                .arg(&tgz_path)
                .arg("-C")
                .arg(&extract_dir),
            EXTRACT_TIMEOUT,
        )
        .map(|o| o.status)?;
        if !status.success() {
            return Err(anyhow!("Failed to extract update archive"));
        }
        let new_bin = [extract_dir.join("waxlab-dj"), extract_dir.join("WaxLabDJ")]
            .into_iter()
            .find(|p| p.exists())
            .ok_or_else(|| anyhow!("Updated binary not found in archive"))?;
        let current_exe = std::env::current_exe()?;
        let script = format!(
            "sleep 1 && chmod +x \"{src}\" && mv -f \"{src}\" \"{dst}\" && \"{dst}\" &",
            src = new_bin.display(),
            dst = current_exe.display()
        );
        waxlab_media::command("/bin/sh").args(["-c", &script]).spawn()?;
        return Ok(());
    }

    #[allow(unreachable_code)]
    Err(anyhow!("Unsupported OS for self-update"))
}

/// List external / removable storage volumes (USB drives, external HDDs) per OS
pub fn list_external_storages() -> Vec<ExternalStorage> {
    let mut out = Vec::new();
    #[cfg(target_os = "macos")]
    {
        // Read mount flags (fs type + read-only) once for all /Volumes entries
        let mut mount_info: std::collections::HashMap<String, (String, bool)> = std::collections::HashMap::new();
        if let Ok(m_out) =
            waxlab_media::output_with_timeout(&mut waxlab_media::command("mount"), waxlab_media::HELPER_TIMEOUT)
        {
            let text = String::from_utf8_lossy(&m_out.stdout);
            for line in text.lines() {
                if let Some(on_idx) = line.find(" on ") {
                    let rest = &line[on_idx + 4..];
                    if let Some(paren_idx) = rest.rfind(" (") {
                        let mpath = rest[..paren_idx].trim().to_string();
                        let flags = &rest[paren_idx + 2..rest.len().saturating_sub(1)];
                        let mut parts = flags.split(',').map(|s| s.trim());
                        let fs = parts.next().unwrap_or("").to_uppercase();
                        let ro = flags.split(',').any(|s| s.trim() == "read-only");
                        mount_info.insert(mpath, (fs, ro));
                    }
                }
            }
        }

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
                        let (fs_type, read_only) = mount_info
                            .get(&p_str)
                            .cloned()
                            .unwrap_or_else(|| (String::new(), false));
                        let (total_bytes, free_bytes) = df_space_bytes(&p_str);
                        out.push(ExternalStorage {
                            name: name.into(),
                            path: p_str.into(),
                            fs_type: fs_type,
                            read_only: read_only,
                            total_bytes: total_bytes,
                            free_bytes: free_bytes,
                        });
                    }
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        let mut ro_mounts: std::collections::HashSet<String> = std::collections::HashSet::new();
        if let Ok(mounts) = std::fs::read_to_string("/proc/mounts") {
            for line in mounts.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 4 && cols[3].split(',').any(|o| o == "ro") {
                    ro_mounts.insert(cols[1].to_string());
                }
            }
        }
        let mut roots = vec![std::path::PathBuf::from("/mnt")];
        if let Ok(user) = std::env::var("USER") {
            roots.push(std::path::PathBuf::from(format!("/media/{user}")));
            roots.push(std::path::PathBuf::from(format!("/run/media/{user}")));
        }
        for root in roots {
            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        let p_str = p.to_string_lossy().to_string();
                        let (fs_type, total_bytes, free_bytes) = linux_df_info(&p_str);
                        let read_only = ro_mounts.contains(&p_str);
                        out.push(ExternalStorage {
                            name: name.into(),
                            path: p_str.into(),
                            fs_type: fs_type,
                            read_only: read_only,
                            total_bytes: total_bytes,
                            free_bytes: free_bytes,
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
            let drive_letter = mp.trim_end_matches('\\');
            let display = if label.is_empty() {
                format!("Drive ({drive_letter})")
            } else {
                format!("{label} ({drive_letter})")
            };
            out.push(ExternalStorage {
                name: display.into(),
                path: mp.into(),
                fs_type: d.file_system().to_string_lossy().to_uppercase(),
                read_only: d.is_read_only(),
                total_bytes: d.total_space(),
                free_bytes: d.available_space(),
            });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

#[cfg(target_os = "linux")]
fn linux_df_info(path: &str) -> (String, u64, u64) {
    if let Ok(out) = waxlab_media::output_with_timeout(
        waxlab_media::command("df").args(["-kT", path]),
        waxlab_media::HELPER_TIMEOUT,
    ) {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = text.lines().nth(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 5 {
                let fs = cols[1].to_uppercase();
                let total = cols[2].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                let free = cols[4].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                return (fs, total, free);
            }
        }
    }
    (String::new(), 0, 0)
}

#[cfg(target_os = "macos")]
fn df_space_bytes(path: &str) -> (u64, u64) {
    if let Ok(out) = waxlab_media::output_with_timeout(
        waxlab_media::command("df").args(["-k", path]),
        waxlab_media::HELPER_TIMEOUT,
    ) {
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(line) = text.lines().nth(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            // Filesystem 1024-blocks Used Available Capacity ...
            if cols.len() >= 4 {
                let total = cols[1].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                let free = cols[3].parse::<u64>().unwrap_or(0).saturating_mul(1024);
                return (total, free);
            }
        }
    }
    (0, 0)
}

pub fn sync_library_scope_from_ui(ui: &Value) {
    let has_roots_field = ui.get("libraryRoots").and_then(|v| v.as_array()).is_some();
    let roots: Vec<String> = if has_roots_field {
        ui["libraryRoots"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect()
    } else if let Some(p) = ui.get("path").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        vec![p.to_string()]
    } else {
        Vec::new()
    };
    let excluded: Vec<String> = ui
        .get("libraryExcluded")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    crate::similarity::set_library_scope(roots, excluded);
}

/// A mounted external drive
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ExternalStorage {
    pub name: String,
    pub path: String,
    pub fs_type: String,
    pub read_only: bool,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

/// What `init` answers
#[derive(Debug, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct InitInfo {
    pub version: String,
    /// Fingerprint of the message contract the server speaks; the client compares it with the
    /// `PROTOCOL_VERSION` it was built with
    pub protocol_version: String,
    pub os: String,
    pub arch: String,
    pub custom_platform_compat: i32,
    /// The interface's `StartContext` (how the app was started)
    #[ts(type = "StartContext")]
    pub start_context: Value,
    pub renamer_docs: waxlab_renamer::docs::FullDocs,
    pub commit: String,
    pub work_dir: PathBuf,
    pub data_dir: PathBuf,
    pub system_dirs: SystemDirs,
}

/// The user's folders, and the app's default ones
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SystemDirs {
    pub music: Option<PathBuf>,
    pub downloads: Option<PathBuf>,
    pub documents: Option<PathBuf>,
    pub desktop: Option<PathBuf>,
    pub default_stream_dir: Option<PathBuf>,
    pub default_edits_dir: Option<PathBuf>,
}

/// Events of the app itself: settings, init, log, folders, drives, updates
#[derive(Debug, serde::Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum SystemEvent {
    /// The folder chosen in the system dialog, for the view that asked (`context`)
    Browse {
        path: String,
        context: Option<String>,
    },
    LoadSettings {
        settings: Value,
    },
    DefaultCustomPlatformSettings {
        custom: waxlab_tagger::PlatformTaggerConfig,
    },
    Log {
        log: String,
    },
    Init(Box<InitInfo>),
    FolderBrowser {
        entry: crate::browser::DirectoryEntry,
        base: bool,
        path: PathBuf,
    },
    ExternalStorages {
        storages: Vec<ExternalStorage>,
    },
    ImageFileRead {
        path: String,
        data: Option<String>,
        error: Option<String>,
    },
    AppUpdateStatus {
        status: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        message: Option<String>,
    },
}
crate::event_value!(SystemEvent);
