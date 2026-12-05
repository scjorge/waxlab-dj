//! Typed media errors: the UI shows what went wrong instead of a raw ffmpeg dump.

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("ffmpeg not found")]
    FfmpegMissing,
    #[error("unknown encoding preset: {0}")]
    UnknownPreset(String),
    /// None of the encoders a preset can use exists in this ffmpeg build
    #[error("this ffmpeg has no encoder for {preset} (tried: {tried})")]
    EncoderMissing { preset: String, tried: String },
    /// ffmpeg ran and failed; `detail` holds the last lines of its stderr
    #[error("ffmpeg failed: {detail}")]
    Ffmpeg { detail: String },
    #[error("cancelled")]
    Cancelled,
    #[error(transparent)]
    Fs(#[from] waxlab_fs::FsError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type MediaResult<T> = Result<T, MediaError>;
