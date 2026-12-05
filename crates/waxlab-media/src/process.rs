//! Helper processes: locating binaries and spawning them without a console window.
//!
//! Moved from `waxlab-fs::sys` (task 2.1). Every ffmpeg invocation of the app goes through this
//! crate; other crates only spawn OS tools (open a folder, `diskutil`...), see the clippy lock.

#![allow(clippy::disallowed_methods)]

use std::io::Read;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use crate::tree::ProcessTree;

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

/// Deadline for a quick OS tool or version check (`df`, `diskutil`, `ffmpeg -version`)
pub const HELPER_TIMEOUT: Duration = Duration::from_secs(30);

/// Run a helper to the end and collect its output (5.7). Past `timeout` it is killed, with
/// everything it started, and the result is an `io::ErrorKind::TimedOut` error. Use instead of
/// `Command::output/status` (clippy lock): a stalled network drive makes `df`/`mount` hang, an
/// updater may wait on the network forever.
pub fn output_with_timeout(cmd: &mut Command, timeout: Duration) -> std::io::Result<Output> {
    let program = cmd.get_program().to_string_lossy().into_owned();
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut tree = ProcessTree::spawn(cmd)?;
    let child = tree.child()?;
    // Read both pipes on their own threads: a full pipe would block the helper forever
    let (tx, rx) = std::sync::mpsc::channel();
    for (i, pipe) in [
        child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>),
        child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>),
    ]
    .into_iter()
    .enumerate()
    {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut buf = vec![];
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut buf);
            }
            let _ = tx.send((i, buf));
        });
    }
    let deadline = Instant::now() + timeout;
    let timed_out = || {
        std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            format!("{program} did not finish within {}s", timeout.as_secs()),
        )
    };
    let status = loop {
        if let Some(status) = tree.child()?.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            tree.kill();
            return Err(timed_out());
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    // Something the helper started may still hold the pipes: wait for them only until the deadline
    let mut out = [vec![], vec![]];
    for _ in 0..2 {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok((i, buf)) => out[i] = buf,
            Err(_) => {
                tree.kill();
                return Err(timed_out());
            }
        }
    }
    let [stdout, stderr] = out;
    Ok(Output { status, stdout, stderr })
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
            output_with_timeout(command(c).arg(arg), HELPER_TIMEOUT)
                .map(|o| o.status.success())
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

    fn shell(script: &str) -> Command {
        let mut cmd = if cfg!(windows) { command("cmd") } else { command("sh") };
        cmd.args([if cfg!(windows) { "/C" } else { "-c" }, script]);
        cmd
    }

    #[test]
    fn a_helper_that_finishes_gives_its_output() {
        let out = output_with_timeout(&mut shell("echo hello"), Duration::from_secs(20)).unwrap();
        assert!(out.status.success());
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "hello");
    }

    /// 5.7: a helper that never ends (a stalled network drive) is killed at the deadline
    #[test]
    fn a_helper_that_hangs_is_killed_at_the_deadline() {
        let script = if cfg!(windows) {
            "ping -n 30 127.0.0.1 >NUL"
        } else {
            "sleep 30"
        };
        let t = Instant::now();
        let err = output_with_timeout(&mut shell(script), Duration::from_millis(500)).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
        assert!(t.elapsed() < Duration::from_secs(10), "took {:?}", t.elapsed());
    }

    #[test]
    fn missing_binary_is_none() {
        assert!(find_bin("definitely-not-a-real-binary-wl").is_none());
    }
}
