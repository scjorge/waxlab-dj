//! Helper processes: locating binaries and spawning them without a console window.
//!
//! Moved from `waxlab-fs::sys` (task 2.1). Every ffmpeg invocation of the app goes through this
//! crate; other crates only spawn OS tools (open a folder, `diskutil`...), see the clippy lock.

#![allow(clippy::disallowed_methods)]

use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

/// `Command` for a background helper process. On Windows the app is a GUI program, so every
/// console child (ffmpeg, cmd...) would flash its own console window: suppress it.
pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Locate a helper binary (ffmpeg, yt-dlp...): next to the executable first (bundled), then the
/// PATH, then the usual install dirs that GUI apps don't get in their PATH (Homebrew on macOS,
/// Snap/Flatpak/local on Linux, Chocolatey/Scoop/winget on Windows).
pub fn find_bin(name: &str) -> Option<String> {
    let exe_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    let mut candidates: Vec<String> = vec![];
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()))
    {
        candidates.push(dir.join(&exe_name).to_string_lossy().to_string());
        // macOS .app bundle: Contents/MacOS/../Resources
        candidates.push(
            dir.join("..")
                .join("Resources")
                .join(&exe_name)
                .to_string_lossy()
                .to_string(),
        );
    }
    candidates.push(name.to_string());
    #[cfg(target_os = "macos")]
    candidates.extend([
        format!("/opt/homebrew/bin/{name}"),
        format!("/usr/local/bin/{name}"),
        format!("/opt/local/bin/{name}"),
    ]);
    #[cfg(target_os = "linux")]
    candidates.extend([
        format!("/usr/bin/{name}"),
        format!("/usr/local/bin/{name}"),
        format!("/snap/bin/{name}"),
    ]);
    #[cfg(windows)]
    {
        if let Ok(pd) = std::env::var("ProgramData") {
            candidates.push(format!("{pd}\\chocolatey\\bin\\{exe_name}"));
        }
        if let Ok(home) = std::env::var("USERPROFILE") {
            candidates.push(format!("{home}\\scoop\\shims\\{exe_name}"));
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            candidates.push(format!("{local}\\Microsoft\\WinGet\\Links\\{exe_name}"));
        }
        candidates.push(format!("C:\\ffmpeg\\bin\\{exe_name}"));
    }
    candidates.into_iter().find(|c| {
        let p = Path::new(c);
        // Absolute candidates must exist; bare names are resolved through the PATH by spawning
        if p.is_absolute() && !p.is_file() {
            return false;
        }
        let ok = |arg: &str| {
            command(c)
                .arg(arg)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        };
        ok("-version") || ok("--version")
    })
}

/// ffmpeg, looked up once per process
pub fn ffmpeg() -> Option<&'static str> {
    static FOUND: OnceLock<Option<String>> = OnceLock::new();
    FOUND.get_or_init(|| find_bin("ffmpeg")).as_deref()
}

/// ffmpeg for tests. Missing: prints a visible `SKIP` and returns None, or panics when
/// `WL_REQUIRE_FFMPEG=1` (CI), so a test can never pass silently without running.
pub fn ffmpeg_for_test(test: &str) -> Option<&'static str> {
    match ffmpeg() {
        Some(f) => Some(f),
        None if std::env::var("WL_REQUIRE_FFMPEG").map(|v| v == "1").unwrap_or(false) => {
            panic!("{test}: ffmpeg is required (WL_REQUIRE_FFMPEG=1) but was not found")
        }
        None => {
            eprintln!("SKIP {test}: ffmpeg not found");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_binary_is_none() {
        assert!(find_bin("definitely-not-a-real-binary-wl").is_none());
    }
}
