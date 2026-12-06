//! `FakeTranscoder` (task 2.6): use-case tests run without ffmpeg.

use crate::error::{MediaError, MediaResult};
use crate::transcode::{Control, FfmpegJob, PcmSpec, PcmStream, Probe, Transcoder};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Records every call, writes `output_bytes` as the "encoded" file (through the same temporary +
/// atomic replace as the real adapter) and can be told to fail.
pub struct FakeTranscoder {
    pub output_bytes: Vec<u8>,
    pub probe: Probe,
    /// Make the next transcodes fail with this message (as an ffmpeg error)
    pub fail_with: Mutex<Option<String>>,
    /// (arguments, output) of every transcode
    pub calls: Mutex<Vec<(Vec<String>, PathBuf)>>,
    /// Make the transcodes panic with this message (a bug inside a job, phase 5.5)
    pub panic_with: Option<String>,
    /// What `measure` reports
    pub level: crate::measure::Level,
    /// Fail the transcode with this index (0-based, counting every call) and only that one
    pub fail_call: Option<usize>,
    /// Ask for a stop (through `stop`) when the transcode with this index starts
    pub stop_at_call: Option<(usize, std::sync::Arc<std::sync::atomic::AtomicBool>)>,
}

impl Default for FakeTranscoder {
    fn default() -> Self {
        FakeTranscoder {
            output_bytes: b"fake audio".to_vec(),
            probe: Probe {
                duration_ms: Some(1000),
                sample_rate: Some(44_100),
                channels: Some(2),
                depth: Some(crate::transcode::SampleDepth::Int(16)),
            },
            fail_with: Mutex::new(None),
            calls: Mutex::new(vec![]),
            panic_with: None,
            level: crate::measure::Level {
                integrated_lufs: Some(-20.0),
                sample_peak_db: Some(-10.0),
                true_peak_db: Some(-9.8),
            },
            fail_call: None,
            stop_at_call: None,
        }
    }
}

impl FakeTranscoder {
    pub fn failing(message: &str) -> Self {
        let f = Self::default();
        *f.fail_with.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(message.to_string());
        f
    }

    /// Every transcode panics: stands for a bug inside a job
    pub fn panicking(message: &str) -> Self {
        FakeTranscoder {
            panic_with: Some(message.to_string()),
            ..Self::default()
        }
    }

    pub fn calls(&self) -> Vec<(Vec<String>, PathBuf)> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl Transcoder for FakeTranscoder {
    fn transcode_with(
        &self,
        job: &FfmpegJob,
        output: &Path,
        ctl: &Control,
        before_commit: &dyn Fn(&Path) -> MediaResult<()>,
    ) -> MediaResult<()> {
        if let Some(msg) = &self.panic_with {
            panic!("{msg}");
        }
        let args = job.as_args().iter().map(|a| a.to_string_lossy().to_string()).collect();
        let index = {
            let mut calls = self.calls.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            calls.push((args, output.to_path_buf()));
            calls.len() - 1
        };
        if let Some((at, stop)) = &self.stop_at_call {
            if *at == index {
                stop.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
        let fail_now = self.fail_call == Some(index);
        waxlab_fs::write_via_temp(waxlab_fs::real(), output, |tmp| {
            let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(tmp)?;
            if ctl.cancel.is_some_and(|c| c()) {
                f.write_all(&self.output_bytes[..self.output_bytes.len() / 2])?;
                return Err(MediaError::Cancelled);
            }
            if let Some(msg) = self
                .fail_with
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
            {
                return Err(MediaError::Ffmpeg { detail: msg });
            }
            if fail_now {
                f.write_all(&self.output_bytes[..self.output_bytes.len() / 2])?;
                return Err(MediaError::Ffmpeg {
                    detail: "No space left on device".to_string(),
                });
            }
            f.write_all(&self.output_bytes)?;
            if let (Some(p), Some(ms)) = (ctl.progress, self.probe.duration_ms) {
                p(std::time::Duration::from_millis(ms));
            }
            drop(f);
            before_commit(tmp)
        })
    }

    fn probe(&self, _path: &Path) -> MediaResult<Probe> {
        Ok(self.probe)
    }

    /// Every encoder exists
    fn resolve(
        &self,
        preset: &str,
        src_ext: &str,
        depth: Option<crate::transcode::SampleDepth>,
    ) -> MediaResult<crate::presets::Encoding> {
        crate::presets::preset_for(preset, src_ext, depth)?.resolve_with(|_| true)
    }

    fn measure(&self, _path: &Path) -> MediaResult<crate::measure::Level> {
        Ok(self.level)
    }

    /// Silence of the probed duration
    fn decode_pcm(&self, _path: &Path, spec: PcmSpec, from_ms: u64) -> MediaResult<PcmStream> {
        let ms = self.probe.duration_ms.unwrap_or(0).saturating_sub(from_ms);
        let bytes = ms * spec.sample_rate as u64 * spec.channels as u64 * 2 / 1000;
        Ok(Box::new(std::io::Cursor::new(vec![0u8; bytes as usize])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_writes_atomically_records_and_fails_on_request() {
        let d = tempfile::tempdir().unwrap();
        let out = d.path().join("o.mp3");
        let fake = FakeTranscoder::default();
        let job = FfmpegJob::new().input("in.wav");
        fake.transcode(&job, &out, &Control::default()).unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"fake audio");
        assert_eq!(fake.calls()[0].0, ["-i", "in.wav"]);

        let failing = FakeTranscoder::failing("no encoder");
        assert!(matches!(
            failing.transcode(&job, &out, &Control::default()),
            Err(MediaError::Ffmpeg { .. })
        ));
        let stop = || true;
        let ctl = Control {
            cancel: Some(&stop),
            progress: None,
        };
        assert!(matches!(fake.transcode(&job, &out, &ctl), Err(MediaError::Cancelled)));
        // The earlier output is untouched and nothing else is left
        assert_eq!(std::fs::read(&out).unwrap(), b"fake audio");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);

        let mut pcm = Vec::new();
        let spec = PcmSpec {
            sample_rate: 1000,
            channels: 1,
        };
        std::io::Read::read_to_end(&mut fake.decode_pcm(&out, spec, 500).unwrap(), &mut pcm).unwrap();
        assert_eq!(pcm.len(), 1000);
    }
}
