//! The ports a use case may use (task 3.1). Built once by the interface (GUI or CLI) with the real
//! adapters; tests build it with `FaultFs`, `FakeTranscoder`, a recording library and
//! `RecordingSink`.

use crate::events::Events;
use crate::jobs::JobRunner;
use std::path::Path;
use std::sync::Arc;
use waxlab_fs::FileSystem;
use waxlab_media::Transcoder;

/// What use cases need from the library database. It grows as features move in (3.12 puts the
/// SQLite adapter behind it); keep each method one business operation.
pub trait LibraryRepo: Send + Sync {
    /// A file was moved, renamed or converted: carry its analysis and playlist entries over.
    /// `keep_old`: the old file still exists (copy / convert keeping the original).
    fn file_moved(&self, old: &Path, new: &Path, keep_old: bool);
}

/// No library (CLI without a database, tests that don't look at it)
pub struct NoLibrary;

impl LibraryRepo for NoLibrary {
    fn file_moved(&self, _old: &Path, _new: &Path, _keep_old: bool) {}
}

#[derive(Clone)]
pub struct AppContext {
    pub fs: Arc<dyn FileSystem>,
    pub media: Arc<dyn Transcoder>,
    pub library: Arc<dyn LibraryRepo>,
    pub events: Events,
    pub jobs: Arc<JobRunner>,
}

impl AppContext {
    /// Real disk and ffmpeg
    pub fn real(library: Arc<dyn LibraryRepo>, events: Events) -> AppContext {
        AppContext {
            fs: Arc::new(waxlab_fs::RealFs),
            media: Arc::new(waxlab_media::FfmpegTranscoder::default()),
            library,
            events,
            jobs: Arc::new(JobRunner::new()),
        }
    }
}
