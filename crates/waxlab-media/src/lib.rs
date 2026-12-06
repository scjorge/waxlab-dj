//! The single place that knows audio formats and talks to ffmpeg (refactor phase 2).
//!
//! - `process`: locate helper binaries and spawn them hidden;
//! - `formats`: the one list of supported audio formats and extensions;
//! - `presets`: encoding presets, with a fallback when an encoder is missing;
//! - `measure`: loudness and peaks of a rendered file;
//! - `transcode`: the `Transcoder` port, `FfmpegTranscoder` and `FakeTranscoder`.

// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod error;
pub mod fake;
pub mod formats;
pub mod measure;
pub mod presets;
pub mod process;
pub mod transcode;
mod tree;

pub use error::{MediaError, MediaResult};
pub use fake::FakeTranscoder;
pub use measure::Level;
pub use process::{command, ffmpeg, ffmpeg_for_test, find_bin, output_with_timeout, HELPER_TIMEOUT};
pub use transcode::{
    capture, run_ffmpeg, stream, Control, FfmpegJob, FfmpegStream, FfmpegTranscoder, PcmSpec, PcmStream, Probe,
    SampleDepth, Transcoder,
};
