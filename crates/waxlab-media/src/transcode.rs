//! The `Transcoder` port (task 2.4) and its ffmpeg adapter.
//!
//! Every ffmpeg run of the app goes through [`run_ffmpeg`]:
//! - the process is hidden (no console window on Windows) and killed, with anything it started (R-026), on cancel **and** on drop;
//! - progress comes from `-progress pipe:1`;
//! - a failure carries the last lines of ffmpeg's stderr;
//! - [`Transcoder::transcode`] writes through `waxlab_fs::write_via_temp`: the output appears
//!   complete or not at all, and an existing file is replaced atomically.

use crate::error::{MediaError, MediaResult};
use crate::tree::ProcessTree;
use std::collections::VecDeque;
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

/// Reading the stream info takes milliseconds; past this the file is unreachable
const PROBE_TIMEOUT: Duration = Duration::from_secs(60);

/// Cancellation and progress for one ffmpeg run
#[derive(Clone, Copy, Default)]
pub struct Control<'a> {
    /// Polled while ffmpeg runs; true stops it (the process is killed)
    pub cancel: Option<&'a (dyn Fn() -> bool + Sync)>,
    /// Position reached in the output, as reported by ffmpeg
    pub progress: Option<&'a (dyn Fn(Duration) + Sync)>,
}

impl Control<'_> {
    fn cancelled(&self) -> bool {
        self.cancel.is_some_and(|c| c())
    }
}

/// An ffmpeg command line, minus the binary, the global flags and the output path
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FfmpegJob {
    args: Vec<OsString>,
}

impl FfmpegJob {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an input file
    pub fn input(self, path: impl AsRef<OsStr>) -> Self {
        self.arg("-i").arg(path)
    }

    /// Add an input file with options that apply to it (`-ss`, `-t`, `-f`…)
    pub fn input_with<S: AsRef<OsStr>>(self, options: impl IntoIterator<Item = S>, path: impl AsRef<OsStr>) -> Self {
        self.args(options).input(path)
    }

    pub fn arg(mut self, a: impl AsRef<OsStr>) -> Self {
        self.args.push(a.as_ref().to_os_string());
        self
    }

    pub fn args<S: AsRef<OsStr>>(mut self, a: impl IntoIterator<Item = S>) -> Self {
        self.args.extend(a.into_iter().map(|s| s.as_ref().to_os_string()));
        self
    }

    /// Output codec from a preset (`-vn -c:a …`)
    pub fn encoding(self, e: &crate::presets::Encoding) -> Self {
        self.args(e.args.iter())
    }

    pub fn as_args(&self) -> &[OsString] {
        &self.args
    }
}

/// How the decoded samples of a file are stored: integer bits or floating point
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleDepth {
    Int(u8),
    Float,
}

/// What `probe` reports about an audio file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probe {
    pub duration_ms: Option<u64>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    pub depth: Option<SampleDepth>,
}

/// Raw PCM layout requested from `decode_pcm` (signed 16-bit little-endian, interleaved)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmSpec {
    pub sample_rate: u32,
    pub channels: u16,
}

pub type PcmStream = Box<dyn Read + Send>;

/// The port: use cases depend on this, tests swap in [`crate::FakeTranscoder`]
pub trait Transcoder: Send + Sync {
    /// Run `job` and write its result to `output` atomically. `before_commit` runs on the finished
    /// temporary (e.g. copy the tags) before it replaces `output`.
    fn transcode_with(
        &self,
        job: &FfmpegJob,
        output: &Path,
        ctl: &Control,
        before_commit: &dyn Fn(&Path) -> MediaResult<()>,
    ) -> MediaResult<()>;

    fn transcode(&self, job: &FfmpegJob, output: &Path, ctl: &Control) -> MediaResult<()> {
        self.transcode_with(job, output, ctl, &|_| Ok(()))
    }

    fn probe(&self, path: &Path) -> MediaResult<Probe>;

    /// A preset id (`"same"`: the source's format, at its `depth`) made concrete for this
    /// transcoder's encoders
    fn resolve(
        &self,
        preset: &str,
        src_ext: &str,
        depth: Option<SampleDepth>,
    ) -> MediaResult<crate::presets::Encoding> {
        crate::presets::resolve(preset, src_ext, depth)
    }

    /// `resolve` for one source file: `"same"` probes it, so a 24-bit or float file keeps its
    /// resolution (C1)
    fn resolve_for(&self, preset: &str, path: &Path) -> MediaResult<crate::presets::Encoding> {
        let src_ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
        let depth = if preset == "same" {
            self.probe(path).ok().and_then(|p| p.depth)
        } else {
            None
        };
        self.resolve(preset, src_ext, depth)
    }

    /// Decoded PCM of `path` from `from_ms` on. Dropping the stream stops the decoder.
    fn decode_pcm(&self, path: &Path, spec: PcmSpec, from_ms: u64) -> MediaResult<PcmStream>;

    /// Integrated loudness and peaks of `path` (EBU R128)
    fn measure(&self, path: &Path) -> MediaResult<crate::measure::Level>;
}

/// The real adapter
#[derive(Debug, Clone, Default)]
pub struct FfmpegTranscoder {
    /// Binary to use; None = the one `crate::ffmpeg()` finds
    pub ffmpeg: Option<PathBuf>,
}

impl FfmpegTranscoder {
    fn bin(&self) -> MediaResult<OsString> {
        match &self.ffmpeg {
            Some(p) => Ok(p.as_os_str().to_os_string()),
            None => crate::ffmpeg().map(OsString::from).ok_or(MediaError::FfmpegMissing),
        }
    }
}

impl Transcoder for FfmpegTranscoder {
    fn transcode_with(
        &self,
        job: &FfmpegJob,
        output: &Path,
        ctl: &Control,
        before_commit: &dyn Fn(&Path) -> MediaResult<()>,
    ) -> MediaResult<()> {
        let bin = self.bin()?;
        waxlab_fs::write_via_temp(waxlab_fs::real(), output, |tmp| {
            let mut args = job.as_args().to_vec();
            args.push(tmp.as_os_str().to_os_string());
            run_ffmpeg(&bin, &args, ctl)?;
            before_commit(tmp)
        })
    }

    fn probe(&self, path: &Path) -> MediaResult<Probe> {
        let bin = self.bin()?;
        // Without an output ffmpeg prints the stream info and exits with an error: expected
        let mut cmd = crate::command(&bin);
        cmd.args([
            OsStr::new("-hide_banner"),
            OsStr::new("-nostdin"),
            OsStr::new("-i"),
            path.as_os_str(),
        ]);
        // A file on a stalled network drive must not hang the job (5.7)
        let out = crate::output_with_timeout(&mut cmd, PROBE_TIMEOUT)?;
        let text = String::from_utf8_lossy(&out.stderr);
        let p = parse_probe(&text);
        if p.duration_ms.is_none() && p.sample_rate.is_none() {
            return Err(MediaError::Ffmpeg {
                detail: tail_lines(&text, 5),
            });
        }
        Ok(p)
    }

    fn decode_pcm(&self, path: &Path, spec: PcmSpec, from_ms: u64) -> MediaResult<PcmStream> {
        let bin = self.bin()?;
        let mut cmd = crate::command(&bin);
        cmd.args(["-hide_banner", "-nostdin", "-loglevel", "error"]);
        if from_ms > 0 {
            cmd.arg("-ss").arg(format!("{:.3}", from_ms as f64 / 1000.0));
        }
        cmd.arg("-i")
            .arg(path)
            .args(["-vn", "-f", "s16le", "-acodec", "pcm_s16le"])
            .arg("-ac")
            .arg(spec.channels.to_string())
            .arg("-ar")
            .arg(spec.sample_rate.to_string())
            .arg("pipe:1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut tree = ProcessTree::spawn(&mut cmd)?;
        let stdout = tree
            .child()?
            .stdout
            .take()
            .ok_or_else(|| std::io::Error::other("ffmpeg stdout is not piped"))?;
        Ok(Box::new(PcmReader { stdout, _guard: tree }))
    }

    fn measure(&self, path: &Path) -> MediaResult<crate::measure::Level> {
        crate::measure::measure_with(&self.bin()?, path)
    }
}

/// Reading side of `decode_pcm`; the decoder dies with it
struct PcmReader {
    stdout: std::process::ChildStdout,
    _guard: ProcessTree,
}

impl Read for PcmReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.stdout.read(buf)
    }
}

/// Run ffmpeg with `args` (ending with the output) under `ctl`. The single place that runs it.
pub fn run_ffmpeg(bin: &OsStr, args: &[OsString], ctl: &Control) -> MediaResult<()> {
    run(bin, args, ctl, false).map(|_| ())
}

/// Run `job` writing to stdout (`pipe:1` is appended) and return everything it wrote: decoded
/// PCM for analysis, a rendered image... Cancel (or a deadline in `ctl.cancel`) kills it.
pub fn capture(job: &FfmpegJob, ctl: &Control) -> MediaResult<Vec<u8>> {
    let bin = crate::ffmpeg().ok_or(MediaError::FfmpegMissing)?;
    let mut args = job.as_args().to_vec();
    args.push("pipe:1".into());
    let out = run(OsStr::new(bin), &args, ctl, true)?;
    if out.is_empty() {
        return Err(MediaError::Ffmpeg {
            detail: "no output".into(),
        });
    }
    Ok(out)
}

/// Start `job` writing to stdout (`pipe:1` is appended) and read it as it comes (large decodes
/// that are processed on the fly). Dropping the stream kills ffmpeg.
pub fn stream(job: &FfmpegJob) -> MediaResult<FfmpegStream> {
    let bin = crate::ffmpeg().ok_or(MediaError::FfmpegMissing)?;
    let mut cmd = crate::command(bin);
    cmd.args(["-hide_banner", "-nostdin", "-loglevel", "error"])
        .args(job.as_args())
        .arg("pipe:1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut guard = ProcessTree::spawn(&mut cmd)?;
    let stdout = guard
        .child()?
        .stdout
        .take()
        .ok_or_else(|| std::io::Error::other("ffmpeg stdout is not piped"))?;
    let stderr = guard
        .child()?
        .stderr
        .take()
        .ok_or_else(|| std::io::Error::other("ffmpeg stderr is not piped"))?;
    let err = std::thread::spawn(move || stderr_tail(stderr));
    Ok(FfmpegStream {
        stdout,
        guard,
        err: Some(err),
    })
}

pub struct FfmpegStream {
    stdout: std::process::ChildStdout,
    guard: ProcessTree,
    err: Option<std::thread::JoinHandle<String>>,
}

impl Read for FfmpegStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.stdout.read(buf)
    }
}

impl FfmpegStream {
    /// Wait for ffmpeg to end (after reading everything); its error, with stderr, if it failed
    pub fn finish(mut self) -> MediaResult<()> {
        let status = self.guard.child()?.wait()?;
        let tail = self.err.take().and_then(|h| h.join().ok()).unwrap_or_default();
        if status.success() {
            Ok(())
        } else {
            Err(MediaError::Ffmpeg {
                detail: if tail.trim().is_empty() {
                    format!("exit status {status}")
                } else {
                    tail
                },
            })
        }
    }

    /// Stop ffmpeg now (reading failed or was cancelled); returns what it printed on stderr
    pub fn abort(mut self) -> String {
        self.guard.kill();
        self.err.take().and_then(|h| h.join().ok()).unwrap_or_default()
    }
}

/// The last lines ffmpeg printed on stderr
fn stderr_tail(stderr: impl Read) -> String {
    let mut tail = VecDeque::new();
    for line in BufReader::new(stderr).lines().map_while(Result::ok) {
        if tail.len() == 12 {
            tail.pop_front();
        }
        tail.push_back(line);
    }
    Vec::from(tail).join("\n")
}

fn run(bin: &OsStr, args: &[OsString], ctl: &Control, capture: bool) -> MediaResult<Vec<u8>> {
    let progress = if capture { None } else { ctl.progress };
    let mut cmd = crate::command(bin);
    cmd.args(["-hide_banner", "-nostdin", "-y", "-loglevel", "error"]);
    if progress.is_some() {
        cmd.args(["-progress", "pipe:1", "-nostats"]);
    }
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(if progress.is_some() || capture {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stderr(Stdio::piped());
    if ctl.cancelled() {
        return Err(MediaError::Cancelled);
    }
    let mut guard = ProcessTree::spawn(&mut cmd)?;
    let stdout = guard.child()?.stdout.take();
    let stderr = guard.child()?.stderr.take();

    std::thread::scope(|s| {
        let err_tail = s.spawn(move || stderr.map(stderr_tail).unwrap_or_default());
        let captured = s.spawn(move || {
            let mut buf = Vec::new();
            let Some(mut out) = stdout else { return buf };
            match progress {
                None => {
                    let _ = out.read_to_end(&mut buf);
                }
                Some(progress) => {
                    for line in BufReader::new(out).lines().map_while(Result::ok) {
                        // out_time_us (and the misnamed out_time_ms) are microseconds
                        if let Some(v) = line
                            .strip_prefix("out_time_us=")
                            .or_else(|| line.strip_prefix("out_time_ms="))
                        {
                            if let Ok(us) = v.trim().parse::<u64>() {
                                progress(Duration::from_micros(us));
                            }
                        }
                    }
                }
            }
            buf
        });
        let status = loop {
            if ctl.cancelled() {
                guard.kill();
                return Err(MediaError::Cancelled);
            }
            match guard.child()?.try_wait()? {
                Some(st) => break st,
                None => std::thread::sleep(Duration::from_millis(25)),
            }
        };
        let tail = err_tail.join().unwrap_or_default();
        let out = captured.join().unwrap_or_default();
        if status.success() {
            Ok(out)
        } else {
            Err(MediaError::Ffmpeg {
                detail: if tail.trim().is_empty() {
                    format!("exit status {status}")
                } else {
                    tail
                },
            })
        }
    })
}

fn tail_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// Parse `ffmpeg -i` output: `Duration: 00:03:21.47, …` and `Stream #0:0…: Audio: …, 44100 Hz, stereo, …`
fn parse_probe(text: &str) -> Probe {
    let duration_ms = text.split("Duration: ").nth(1).and_then(|rest| {
        let t = rest.split(',').next()?.trim();
        let mut secs = 0.0f64;
        for part in t.split(':') {
            secs = secs * 60.0 + part.parse::<f64>().ok()?;
        }
        Some((secs * 1000.0).round() as u64)
    });
    let audio = text.lines().find(|l| l.contains("Stream #") && l.contains("Audio:"));
    let (mut sample_rate, mut channels, mut depth) = (None, None, None);
    if let Some(line) = audio {
        for field in line.split(',').map(str::trim) {
            if let Some(hz) = field.strip_suffix(" Hz") {
                sample_rate = hz.trim().parse().ok();
            } else if channels.is_some() && depth.is_none() {
                depth = parse_depth(field);
            } else if sample_rate.is_some() && channels.is_none() {
                channels = match field.split('(').next().unwrap_or("").trim() {
                    "mono" => Some(1),
                    "stereo" | "downmix" => Some(2),
                    "2.1" | "3.0" => Some(3),
                    "quad" | "4.0" => Some(4),
                    "5.0" => Some(5),
                    "5.1" | "6.0" => Some(6),
                    "7.1" => Some(8),
                    other => other.strip_suffix(" channels").and_then(|n| n.trim().parse().ok()),
                };
            }
        }
    }
    Probe {
        duration_ms,
        sample_rate,
        channels,
        depth,
    }
}

/// The sample format after the channel layout: `s16`, `s32 (24 bit)`, `fltp`, `dbl`…
fn parse_depth(field: &str) -> Option<SampleDepth> {
    let bits = field
        .split('(')
        .nth(1)
        .and_then(|r| r.strip_suffix(" bit)"))
        .and_then(|n| n.trim().parse().ok());
    if let Some(b) = bits {
        return Some(SampleDepth::Int(b));
    }
    match field.trim().trim_end_matches('p') {
        "u8" => Some(SampleDepth::Int(8)),
        "s16" => Some(SampleDepth::Int(16)),
        "s32" => Some(SampleDepth::Int(32)),
        "s64" => Some(SampleDepth::Int(64)),
        "flt" | "dbl" => Some(SampleDepth::Float),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ffmpeg_stream_info() {
        let text = "Input #0, wav, from 'a.wav':\n  Duration: 00:01:02.50, bitrate: 705 kb/s\n  Stream #0:0: Audio: pcm_s16le ([1][0][0][0] / 0x0001), 44100 Hz, mono, s16, 705 kb/s\n";
        let p = parse_probe(text);
        assert_eq!(p.duration_ms, Some(62_500));
        assert_eq!(p.sample_rate, Some(44_100));
        assert_eq!(p.channels, Some(1));
        assert_eq!(p.depth, Some(SampleDepth::Int(16)));
        let p = parse_probe(
            "  Stream #0:0: Audio: pcm_s24le ([1][0][0][0] / 0x0001), 44100 Hz, stereo, s32 (24 bit), 2116 kb/s\n",
        );
        assert_eq!(p.depth, Some(SampleDepth::Int(24)));
        let text = "  Duration: N/A, bitrate: N/A\n  Stream #0:0(und): Audio: opus, 48000 Hz, 5.1(side), fltp\n";
        let p = parse_probe(text);
        assert_eq!(p.duration_ms, None);
        assert_eq!((p.sample_rate, p.channels), (Some(48_000), Some(6)));
        assert_eq!(p.depth, Some(SampleDepth::Float));
        let p = parse_probe("  Stream #0:1: Audio: flac, 96000 Hz, 3 channels, s32\n");
        assert_eq!(p.channels, Some(3));
        assert_eq!(p.depth, Some(SampleDepth::Int(32)));
    }

    #[test]
    fn job_builds_the_command_line_in_order() {
        let e = crate::presets::preset("flac").unwrap().resolve_with(|_| true).unwrap();
        let job = FfmpegJob::new()
            .input_with(["-ss", "1.5"], "in.wav")
            .args(["-af", "volume=2"])
            .encoding(&e);
        let args: Vec<_> = job.as_args().iter().map(|a| a.to_string_lossy().to_string()).collect();
        assert_eq!(
            args,
            ["-ss", "1.5", "-i", "in.wav", "-af", "volume=2", "-vn", "-c:a", "flac"]
        );
    }
}
