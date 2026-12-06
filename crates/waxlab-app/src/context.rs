//! The ports a use case may use (task 3.1). Built once by the interface (GUI or CLI) with the real
//! adapters; tests build it with `FaultFs`, `FakeTranscoder`, a recording library and desktop, and
//! `RecordingSink`.

use crate::claims::Claims;
use crate::events::Events;
use crate::jobs::JobRunner;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use waxlab_fs::FileSystem;
use waxlab_media::Transcoder;

/// What use cases need from the library database. It grows as features move in (3.12 puts the
/// SQLite adapter behind it); keep each method one business operation.
pub trait LibraryRepo: Send + Sync {
    /// A file was moved, renamed or converted: carry its analysis and playlist entries over.
    /// `keep_old`: the old file still exists (copy / convert keeping the original).
    fn file_moved(&self, old: &Path, new: &Path, keep_old: bool);
    /// Files or folders were renamed / moved (`(old, new)` pairs; a folder moves its contents)
    fn paths_moved(&self, pairs: &[(String, String)]);
    /// Files or folders are gone (trash, delete)
    fn files_deleted(&self, paths: &[String]);
    /// The tags of a file were rewritten (Quick Tag, Tag Editor, manual tagger): refresh its row
    fn tags_updated(&self, path: &Path);
}

/// No library (CLI without a database, tests that don't look at it)
pub struct NoLibrary;

impl LibraryRepo for NoLibrary {
    fn file_moved(&self, _old: &Path, _new: &Path, _keep_old: bool) {}
    fn paths_moved(&self, _pairs: &[(String, String)]) {}
    fn files_deleted(&self, _paths: &[String]) {}
    fn tags_updated(&self, _path: &Path) {}
}

/// Records every library call, for tests
#[derive(Default)]
pub struct RecordingLibrary(Mutex<Vec<String>>);

impl RecordingLibrary {
    pub fn new() -> Arc<RecordingLibrary> {
        Arc::new(RecordingLibrary::default())
    }
    pub fn calls(&self) -> Vec<String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    fn push(&self, s: String) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push(s);
    }
}

impl LibraryRepo for RecordingLibrary {
    fn file_moved(&self, old: &Path, new: &Path, keep_old: bool) {
        self.push(format!("moved {} -> {} keep={keep_old}", old.display(), new.display()));
    }
    fn paths_moved(&self, pairs: &[(String, String)]) {
        for (a, b) in pairs {
            self.push(format!("moved {a} -> {b}"));
        }
    }
    fn files_deleted(&self, paths: &[String]) {
        for p in paths {
            self.push(format!("deleted {p}"));
        }
    }
    fn tags_updated(&self, path: &Path) {
        self.push(format!("tags {}", path.display()));
    }
}

/// The desktop the app runs on: open files/folders with their default app, show a file in the
/// system file manager
pub trait Desktop: Send + Sync {
    fn open(&self, path: &Path);
    /// Show `path` selected in Finder / Explorer (its folder on Linux)
    fn reveal(&self, path: &Path);
}

/// The real desktop
pub struct SystemDesktop;

impl Desktop for SystemDesktop {
    fn open(&self, path: &Path) {
        if let Err(e) = opener::open(path) {
            log::warn!("open {}: {e}", path.display());
        }
    }

    fn reveal(&self, path: &Path) {
        #[cfg(target_os = "macos")]
        {
            let _ = waxlab_media::command("open").arg("-R").arg(path).spawn();
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            // explorer needs `/select,"path"` as one raw argument (paths with spaces)
            let _ = waxlab_media::command("explorer")
                .raw_arg(format!("/select,\"{}\"", path.display()))
                .spawn();
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let target = if path.is_dir() {
                path
            } else {
                path.parent().unwrap_or(path)
            };
            let _ = opener::open(target);
        }
    }
}

/// Records what would be opened, for tests
#[derive(Default)]
pub struct RecordingDesktop(Mutex<Vec<(String, PathBuf)>>);

impl RecordingDesktop {
    pub fn new() -> Arc<RecordingDesktop> {
        Arc::new(RecordingDesktop::default())
    }
    pub fn calls(&self) -> Vec<(String, PathBuf)> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Desktop for RecordingDesktop {
    fn open(&self, path: &Path) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(("open".into(), path.to_path_buf()));
    }
    fn reveal(&self, path: &Path) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(("reveal".into(), path.to_path_buf()));
    }
}

/// Process-wide state of the use cases, one value per type, created on first use (job registries,
/// "once per run" flags). Part of the context, so each test context starts empty.
#[derive(Default)]
pub struct States(Mutex<std::collections::HashMap<std::any::TypeId, Arc<dyn std::any::Any + Send + Sync>>>);

impl States {
    pub fn get<T: Default + Send + Sync + 'static>(&self) -> Arc<T> {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let entry = map
            .entry(std::any::TypeId::of::<T>())
            .or_insert_with(|| Arc::new(T::default()));
        match entry.clone().downcast::<T>() {
            Ok(v) => v,
            // Unreachable: the key is the type
            Err(_) => Arc::new(T::default()),
        }
    }
}

#[derive(Clone)]
pub struct AppContext {
    pub fs: Arc<dyn FileSystem>,
    pub media: Arc<dyn Transcoder>,
    pub library: Arc<dyn LibraryRepo>,
    pub desktop: Arc<dyn Desktop>,
    pub events: Events,
    pub jobs: Arc<JobRunner>,
    /// Output names being written by running jobs
    pub claims: Arc<Claims>,
    /// The transfer worker (connected on first use)
    pub transfers: Arc<crate::transfer::Transfers>,
    /// See [`States`]
    pub states: Arc<States>,
    /// The log of batch tool jobs (`tools.db`, opened on first use)
    pub tool_jobs: Arc<crate::tooljobs::ToolJobs>,
}

impl AppContext {
    /// Real disk, ffmpeg and desktop
    pub fn real(library: Arc<dyn LibraryRepo>, events: Events) -> AppContext {
        AppContext {
            fs: Arc::new(waxlab_fs::RealFs),
            media: Arc::new(waxlab_media::FfmpegTranscoder::default()),
            library,
            desktop: Arc::new(SystemDesktop),
            events,
            jobs: Arc::new(JobRunner::new()),
            claims: Arc::new(Claims::new()),
            transfers: Arc::new(crate::transfer::Transfers::new()),
            states: Arc::new(States::default()),
            tool_jobs: Arc::new(crate::tooljobs::ToolJobs::default_location()),
        }
    }

    /// The process-wide `T` of this context (see [`States`])
    pub fn state<T: Default + Send + Sync + 'static>(&self) -> Arc<T> {
        self.states.get::<T>()
    }

    /// Same ports and jobs, events to another receiver (one websocket connection)
    pub fn with_events(&self, events: Events) -> AppContext {
        AppContext { events, ..self.clone() }
    }
}
