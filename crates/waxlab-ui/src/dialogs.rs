//! Native dialogs (the interface owns the windows). One file picker at a time: a second request
//! while one is open is ignored.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

static PICKING_FILE: AtomicBool = AtomicBool::new(false);

/// Choose a folder, starting at `initial` (the working folder when missing)
pub fn pick_folder(initial: Option<String>) -> Option<String> {
    let initial = initial
        .filter(|p| !p.is_empty() && Path::new(p).exists())
        .unwrap_or_else(|| ".".to_string());
    tinyfiledialogs::select_folder_dialog("Select path", &initial)
}

/// Choose an audio file. `None`: another picker is already open; `Some(None)`: cancelled.
pub fn pick_audio_file() -> Option<Option<String>> {
    if PICKING_FILE
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return None;
    }
    let picked = tinyfiledialogs::open_file_dialog(
        "Open audio file",
        "",
        Some((
            &["*.mp3", "*.flac", "*.wav", "*.aiff", "*.aif", "*.m4a", "*.ogg"],
            "Audio files",
        )),
    );
    PICKING_FILE.store(false, Ordering::SeqCst);
    Some(picked)
}

/// Where to save an M3U playlist
pub fn save_playlist_path() -> Option<String> {
    let cwd = std::env::current_dir().unwrap_or_default();
    tinyfiledialogs::save_file_dialog_with_filter(
        "Save playlist",
        &cwd.to_string_lossy(),
        &["m3u", "m3u8"],
        "Save playlist",
    )
}
