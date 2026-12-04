//! The single place that knows audio formats and talks to ffmpeg (refactor phase 2).
//!
//! - `process`: locate helper binaries and spawn them hidden;
//! - `formats`: the one list of supported audio formats and extensions;
//! - `presets`: encoding presets, with a fallback when an encoder is missing;
//! - `transcode`: the `Transcoder` port, `FfmpegTranscoder` and `FakeTranscoder`.

pub mod error;
pub mod formats;
pub mod presets;
pub mod process;

pub use error::{MediaError, MediaResult};
pub use process::{command, ffmpeg, ffmpeg_for_test, find_bin};
