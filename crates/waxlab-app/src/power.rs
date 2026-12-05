//! Keep the computer awake during long jobs (batch analysis, stem separation on 400 GB+ drives).

/// While alive, macOS doesn't idle-sleep (`caffeinate -i -w <pid>`, which also ends with the
/// app). Elsewhere it does nothing.
pub struct KeepAwake {
    #[cfg(target_os = "macos")]
    child: Option<std::process::Child>,
}

impl KeepAwake {
    pub fn start() -> KeepAwake {
        KeepAwake {
            #[cfg(target_os = "macos")]
            child: waxlab_media::command("caffeinate")
                .args(["-i", "-w", &std::process::id().to_string()])
                .spawn()
                .ok(),
        }
    }
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
