//! Loudness and peak of a rendered file, from ffmpeg's `ebur128` filter (task: Edit export
//! options). Used to normalize an export exactly, as a gain on a finished mix.

use crate::error::{MediaError, MediaResult};
use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

/// What `Transcoder::measure` reports. `None`: silent or too short to measure.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Level {
    /// Integrated loudness (EBU R128)
    pub integrated_lufs: Option<f64>,
    /// Highest sample, dBFS
    pub sample_peak_db: Option<f64>,
    /// Highest inter-sample peak, dBTP
    pub true_peak_db: Option<f64>,
}

/// A whole mix is measured far faster than real time; this only stops a stalled drive
const MEASURE_TIMEOUT: Duration = Duration::from_secs(20 * 60);

pub(crate) fn measure_with(bin: &OsStr, path: &Path) -> MediaResult<Level> {
    let mut cmd = crate::command(bin);
    cmd.args(["-hide_banner", "-nostdin", "-nostats", "-loglevel", "info", "-i"])
        .arg(path)
        .args([
            "-vn",
            "-af",
            "ebur128=peak=true+sample:framelog=quiet",
            "-f",
            "null",
            "-",
        ]);
    let out = crate::output_with_timeout(&mut cmd, MEASURE_TIMEOUT)?;
    let text = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        return Err(MediaError::Ffmpeg {
            detail: text.lines().rev().take(6).collect::<Vec<_>>().join("\n"),
        });
    }
    Ok(parse_summary(&text))
}

/// Read the `Summary:` block `ebur128` prints when it ends
pub fn parse_summary(text: &str) -> Level {
    let summary = text.rsplit("Summary:").next().unwrap_or_default();
    let mut level = Level::default();
    let mut section = "";
    for line in summary.lines().map(str::trim) {
        match line {
            "Integrated loudness:" | "Sample peak:" | "True peak:" | "Loudness range:" => section = line,
            _ => {
                let value = |prefix: &str| {
                    line.strip_prefix(prefix)
                        .and_then(|v| v.split_whitespace().next())
                        .and_then(|v| v.parse::<f64>().ok())
                        // ebur128 reports silence as -70 LUFS / -inf dBFS
                        .filter(|v| v.is_finite() && *v > -69.9)
                };
                match section {
                    "Integrated loudness:" if level.integrated_lufs.is_none() => level.integrated_lufs = value("I:"),
                    "Sample peak:" if level.sample_peak_db.is_none() => level.sample_peak_db = value("Peak:"),
                    "True peak:" if level.true_peak_db.is_none() => level.true_peak_db = value("Peak:"),
                    _ => {}
                }
            }
        }
    }
    level
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_summary_and_treats_silence_as_unknown() {
        let text = "[Parsed_ebur128_0 @ 0x1] Summary:\n\n  Integrated loudness:\n    I:         -21.8 LUFS\n    Threshold: -31.8 LUFS\n\n  Loudness range:\n    LRA:         0.0 LU\n\n  Sample peak:\n    Peak:      -21.1 dBFS\n\n  True peak:\n    Peak:      -20.9 dBFS\n";
        assert_eq!(
            parse_summary(text),
            Level {
                integrated_lufs: Some(-21.8),
                sample_peak_db: Some(-21.1),
                true_peak_db: Some(-20.9)
            }
        );
        let silent =
            "Summary:\n  Integrated loudness:\n    I:         -70.0 LUFS\n  Sample peak:\n    Peak:       -inf dBFS\n";
        assert_eq!(parse_summary(silent), Level::default());
        assert_eq!(parse_summary("garbage"), Level::default());
    }
}
