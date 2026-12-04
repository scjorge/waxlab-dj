//! Fallback decoder through an `ffmpeg` child process, for formats the native decoders can't
//! read (Opus, Speex, Opus-in-.ogg, unusual M4A/ALAC...). Decodes to 16-bit PCM on a pipe.

use anyhow::Error;
use lofty::file::AudioFile;
use rodio::Source;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;
use waxlab_media::{FfmpegTranscoder, PcmSpec, PcmStream, Transcoder};

use crate::AudioSource;

/// Output rate: Opus is always 48 kHz internally, and it's a safe rate for everything else
const RATE: u32 = 48000;

/// ffmpeg binary, if installed
pub fn find_ffmpeg() -> Option<&'static str> {
    waxlab_media::ffmpeg()
}

pub struct FfmpegSource {
    path: PathBuf,
    duration: Duration,
    channels: u16,
}

impl FfmpegSource {
    pub fn new(path: impl AsRef<Path>) -> Result<FfmpegSource, Error> {
        let path = path.as_ref().to_path_buf();
        find_ffmpeg().ok_or_else(|| anyhow!("ffmpeg not found"))?;
        // Duration/channels from the container when lofty can read it, else from ffmpeg
        let opts = lofty::config::ParseOptions::new()
            .read_tags(false)
            .parsing_mode(lofty::config::ParsingMode::Relaxed);
        let probed = lofty::probe::Probe::open(&path)
            .ok()
            .and_then(|p| p.options(opts).read().ok())
            .map(|f| (f.properties().duration(), f.properties().channels()));
        let (duration, channels) = match probed {
            Some((d, ch)) if !d.is_zero() => (d, ch.unwrap_or(2)),
            _ => {
                let p = FfmpegTranscoder::default()
                    .probe(&path)
                    .map_err(|e| anyhow!("ffmpeg can't read this file: {e}"))?;
                let ms = p.duration_ms.ok_or_else(|| anyhow!("ffmpeg can't read this file"))?;
                (Duration::from_millis(ms), p.channels.unwrap_or(2) as u8)
            }
        };
        Ok(FfmpegSource {
            path,
            duration,
            channels: channels.clamp(1, 2) as u16,
        })
    }
}

impl AudioSource for FfmpegSource {
    fn duration(&self) -> u128 {
        self.duration.as_millis()
    }

    fn get_source(&self) -> Result<Box<dyn Source<Item = i16> + Send>, Error> {
        self.get_source_from(0)
    }

    /// ffmpeg seeks itself (-ss before -i): no decoding of everything before the position
    fn get_source_from(&self, pos_ms: u64) -> Result<Box<dyn Source<Item = i16> + Send>, Error> {
        let spec = PcmSpec {
            sample_rate: RATE,
            channels: self.channels,
        };
        // Dropping the stream (stop, seek, next track) kills the decoder
        let pcm = FfmpegTranscoder::default().decode_pcm(&self.path, spec, pos_ms)?;
        Ok(Box::new(FfmpegStream {
            reader: BufReader::with_capacity(1 << 16, pcm),
            channels: self.channels,
        }))
    }
}

struct FfmpegStream {
    reader: BufReader<PcmStream>,
    channels: u16,
}

impl Iterator for FfmpegStream {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        let mut b = [0u8; 2];
        self.reader.read_exact(&mut b).ok()?;
        Some(i16::from_le_bytes(b))
    }
}

impl Source for FfmpegStream {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        self.channels
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_opus_and_seeks() {
        let Some(ff) = waxlab_media::ffmpeg_for_test("decodes_opus_and_seeks") else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("wl_player_ff_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let opus = dir.join("t.opus");
        assert!(std::process::Command::new(ff)
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=4",
                "-ac",
                "2",
                "-c:a",
                "libopus"
            ])
            .arg(&opus)
            .status()
            .unwrap()
            .success());

        // Native path can't decode it, the wrapper must pick ffmpeg
        let src = crate::AudioSources::from_path(&opus).unwrap();
        assert!((src.duration() as i64 - 4000).abs() < 100, "{}", src.duration());
        let s = src.get_source().unwrap();
        assert_eq!(s.sample_rate(), RATE);
        let ch = s.channels() as usize;
        let n = s.count();
        assert!((n as f64 / (RATE as f64 * ch as f64) - 4.0).abs() < 0.1, "{n}");

        // Seeking skips in ffmpeg: ~1 s left after seeking to 3 s
        let rest = src.get_source_from(3000).unwrap().count();
        assert!((rest as f64 / (RATE as f64 * ch as f64) - 1.0).abs() < 0.1, "{rest}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ogg_holding_opus_falls_back_to_ffmpeg() {
        let Some(ff) = waxlab_media::ffmpeg_for_test("ogg_holding_opus_falls_back_to_ffmpeg") else {
            return;
        };
        let dir = std::env::temp_dir().join(format!("wl_player_ogg_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ogg = dir.join("opus-inside.ogg");
        assert!(std::process::Command::new(ff)
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=330:duration=3",
                "-c:a",
                "libopus",
                "-f",
                "ogg"
            ])
            .arg(&ogg)
            .status()
            .unwrap()
            .success());
        let src = crate::AudioSources::from_path(&ogg).unwrap();
        assert!((src.duration() as i64 - 3000).abs() < 100, "{}", src.duration());
        let s = src.get_source().unwrap();
        let per_sec = s.sample_rate() as f64 * s.channels() as f64;
        let n = s.count();
        assert!((n as f64 / per_sec - 3.0).abs() < 0.1, "{n}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ADR 005: formats without a native decoder (aac, wma) used to fail; they play via ffmpeg
    #[test]
    fn aac_and_wma_play_through_ffmpeg() {
        let Some(ff) = waxlab_media::ffmpeg_for_test("aac_and_wma_play_through_ffmpeg") else {
            return;
        };
        let encoders = waxlab_media::presets::available_encoders(ff).expect("encoders");
        let dir = tempfile_dir("wl_player_aac");
        for (ext, codec) in [("aac", "aac"), ("wma", "wmav2")] {
            if !encoders.contains(codec) {
                eprintln!("SKIP {ext}: no {codec} encoder");
                continue;
            }
            let file = dir.join(format!("t.{ext}"));
            let job = waxlab_media::FfmpegJob::new()
                .input_with(["-f", "lavfi"], "sine=frequency=440:duration=2")
                .args(["-c:a", codec]);
            FfmpegTranscoder::default()
                .transcode(&job, &file, &waxlab_media::Control::default())
                .unwrap();
            let src = crate::AudioSources::from_path(&file).unwrap_or_else(|e| panic!("{ext}: {e}"));
            assert!((src.duration() as i64 - 2000).abs() < 150, "{ext}: {}", src.duration());
            let s = src.get_source().unwrap();
            let per_sec = s.sample_rate() as f64 * s.channels() as f64;
            let n = s.count();
            assert!((n as f64 / per_sec - 2.0).abs() < 0.15, "{ext}: {n}");
        }
        let _ = waxlab_fs::delete_permanently(waxlab_fs::real(), &dir);
    }

    fn tempfile_dir(prefix: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("{prefix}_{}", std::process::id()));
        let _ = waxlab_fs::delete_permanently(waxlab_fs::real(), &d);
        waxlab_fs::create_dir_all(waxlab_fs::real(), &d).unwrap();
        d
    }
}
