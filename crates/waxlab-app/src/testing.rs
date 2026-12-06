//! A context of fakes for use-case tests: any `FileSystem` (usually `FaultFs` over a temporary
//! folder, or `RealFs`), `FakeTranscoder`, and recorders for events, library and desktop.

use crate::context::{AppContext, RecordingDesktop, RecordingLibrary};
use crate::events::RecordingSink;
use crate::jobs::JobRunner;
use std::sync::Arc;
use waxlab_fs::FileSystem;
use waxlab_media::FakeTranscoder;

pub struct TestApp {
    pub ctx: AppContext,
    pub events: Arc<RecordingSink>,
    pub library: Arc<RecordingLibrary>,
    pub desktop: Arc<RecordingDesktop>,
    pub media: Arc<FakeTranscoder>,
}

impl TestApp {
    /// Real disk (point it at a temporary folder only), fake everything else
    pub fn new() -> TestApp {
        TestApp::with_fs(Arc::new(waxlab_fs::RealFs))
    }

    pub fn with_fs(fs: Arc<dyn FileSystem>) -> TestApp {
        TestApp::with(fs, FakeTranscoder::default())
    }

    /// Real disk and the installed ffmpeg (tests that need real audio)
    pub fn real_media() -> TestApp {
        let mut app = TestApp::new();
        app.ctx.media = Arc::new(waxlab_media::FfmpegTranscoder::default());
        app
    }

    pub fn with(fs: Arc<dyn FileSystem>, media: FakeTranscoder) -> TestApp {
        let events = RecordingSink::new();
        let library = RecordingLibrary::new();
        let desktop = RecordingDesktop::new();
        let media = Arc::new(media);
        TestApp {
            ctx: AppContext {
                fs,
                media: media.clone(),
                library: library.clone(),
                desktop: desktop.clone(),
                events: events.clone(),
                jobs: Arc::new(JobRunner::new()),
                claims: Arc::new(crate::claims::Claims::new()),
                transfers: Arc::new(crate::transfer::Transfers::new()),
                states: Arc::new(crate::context::States::default()),
                // Tests that look at the log give it a folder of their own
                tool_jobs: Arc::new(crate::tooljobs::ToolJobs::disabled()),
            },
            events,
            library,
            desktop,
            media,
        }
    }
}

impl Default for TestApp {
    fn default() -> Self {
        TestApp::new()
    }
}
