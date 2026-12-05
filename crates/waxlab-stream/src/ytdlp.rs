//! Managed `yt-dlp` binary inside OneTagger's settings folder (`<Settings>/bin/`).
//! Automatically downloads on first use or startup and checks for updates on launch.

/// `yt-dlp -U` downloads its new version
const SELF_UPDATE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

use anyhow::Error;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use waxlab_shared::Settings;

static YTDLP_LOCK: Mutex<()> = Mutex::new(());
/// Minimum interval between startup update checks (12 hours)
const UPDATE_CHECK_INTERVAL_SECS: u64 = 12 * 3600;

fn platform_asset() -> (&'static str, &'static str) {
    if cfg!(target_os = "windows") {
        ("yt-dlp.exe", "yt-dlp.exe")
    } else if cfg!(target_os = "macos") {
        ("yt-dlp", "yt-dlp_macos")
    } else if cfg!(target_arch = "aarch64") {
        ("yt-dlp", "yt-dlp_linux_aarch64")
    } else {
        ("yt-dlp", "yt-dlp_linux")
    }
}

fn bin_dir() -> Result<PathBuf, Error> {
    let dir = Settings::get_folder()?.join("bin");
    waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
    Ok(dir)
}

pub fn ytdlp_path() -> Result<PathBuf, Error> {
    let (local_name, _) = platform_asset();
    Ok(bin_dir()?.join(local_name))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn download_latest_binary(dest: &Path) -> Result<(), Error> {
    let (_, asset_name) = platform_asset();
    let url = format!("https://github.com/yt-dlp/yt-dlp/releases/latest/download/{asset_name}");
    info!("Downloading yt-dlp from {url}");

    let client = waxlab_shared::http::blocking()
        .user_agent("OneTagger/1.7")
        .timeout(Duration::from_secs(180))
        .build()?;
    let mut resp = client
        .get(&url)
        .send()
        .map_err(|e| anyhow!("Can't download yt-dlp: {}", crate::network_error(&e)))?;
    if !resp.status().is_success() {
        return Err(anyhow!("Failed to download yt-dlp (HTTP {})", resp.status()));
    }

    waxlab_fs::write_via_temp(waxlab_fs::real(), dest, |tmp| -> Result<(), Error> {
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(tmp)?;
        std::io::copy(&mut resp, &mut file)?;
        file.flush()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(tmp)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(tmp, perms)?;
        }
        Ok(())
    })?;
    info!("yt-dlp installed at {}", dest.display());
    Ok(())
}

/// Ensure the managed `yt-dlp` binary exists, downloading it if missing.
pub fn ensure_ytdlp() -> Result<PathBuf, Error> {
    let _guard = YTDLP_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let path = ytdlp_path()?;
    if path.exists() {
        return Ok(path);
    }
    download_latest_binary(&path)?;
    Ok(path)
}

/// Check for `yt-dlp` updates (download if missing, else `yt-dlp -U`), throttled to every 12h.
pub fn ensure_and_update() -> Result<(), Error> {
    let _guard = YTDLP_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = bin_dir()?;
    let path = ytdlp_path()?;
    let stamp = dir.join(".ytdlp_checked");

    if !path.exists() {
        download_latest_binary(&path)?;
        let _ = waxlab_fs::write_atomic(waxlab_fs::real(), &stamp, now_secs().to_string().as_bytes());
        return Ok(());
    }

    let last_check = std::fs::read_to_string(&stamp)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    if now_secs().saturating_sub(last_check) < UPDATE_CHECK_INTERVAL_SECS {
        return Ok(());
    }

    let output = waxlab_media::output_with_timeout(waxlab_media::command(&path).arg("-U"), SELF_UPDATE_TIMEOUT)?;
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        debug!("yt-dlp update check: {}", stdout.trim());
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        warn!("yt-dlp self-update returned {}: {}", output.status, stderr.trim());
    }
    let _ = waxlab_fs::write_atomic(waxlab_fs::real(), &stamp, now_secs().to_string().as_bytes());
    Ok(())
}

/// Return installed `yt-dlp` version string if present, or `None` if not installed.
pub fn ytdlp_version() -> Result<Option<String>, Error> {
    let path = ytdlp_path()?;
    if !path.exists() {
        return Ok(None);
    }
    let output = waxlab_media::output_with_timeout(
        waxlab_media::command(&path).arg("--version"),
        waxlab_media::HELPER_TIMEOUT,
    )?;
    if !output.status.success() {
        return Ok(None);
    }
    let v = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(if v.is_empty() { None } else { Some(v) })
}

/// Immediately install or update `yt-dlp` and return the resulting version string.
pub fn update_now() -> Result<Option<String>, Error> {
    let _guard = YTDLP_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = bin_dir()?;
    let path = ytdlp_path()?;
    let stamp = dir.join(".ytdlp_checked");

    if !path.exists() {
        download_latest_binary(&path)?;
    } else {
        let output = waxlab_media::output_with_timeout(waxlab_media::command(&path).arg("-U"), SELF_UPDATE_TIMEOUT)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("yt-dlp update failed ({}): {}", output.status, stderr.trim()));
        }
    }
    let _ = waxlab_fs::write_atomic(waxlab_fs::real(), &stamp, now_secs().to_string().as_bytes());
    let ver_out = waxlab_media::output_with_timeout(
        waxlab_media::command(&path).arg("--version"),
        waxlab_media::HELPER_TIMEOUT,
    )?;
    let v = String::from_utf8_lossy(&ver_out.stdout).trim().to_string();
    Ok(if v.is_empty() { None } else { Some(v) })
}

/// Spawn background thread on app startup to ensure & update `yt-dlp`.
pub fn update_in_background() {
    std::thread::spawn(|| {
        if let Err(e) = ensure_and_update() {
            warn!("yt-dlp background setup/update failed: {e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_name_non_empty() {
        let (local, asset) = platform_asset();
        assert!(!local.is_empty());
        assert!(asset.starts_with("yt-dlp"));
    }
}
