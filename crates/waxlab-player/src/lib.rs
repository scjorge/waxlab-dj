#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;

use anyhow::Error;
use hound::{SampleFormat, WavSpec, WavWriter};
use rodio::{Sink, Source};
use std::io::Cursor;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

pub mod aiff;
pub mod alac;
pub mod ffmpeg;
pub mod flac;
pub mod mp3;
pub mod mp4;
pub mod ogg;
pub mod wav;

pub use ffmpeg::find_ffmpeg;

/// Re-Export to prevent dependency issues
pub use rodio;

pub struct AudioPlayer {
    tx: Sender<PlayerAction>,
    rx: Receiver<bool>,
}

impl AudioPlayer {
    /// Create new instance
    pub fn new() -> AudioPlayer {
        // Create thread, becuase for some reason it stops working after closure ends
        let (tx_main, rx) = channel();
        let (tx, rx_main) = channel();
        thread::spawn(move || {
            let mut volume = 0.5f32;
            let mut source: Option<Box<dyn AudioSource + Send + 'static>> = None;
            let mut stream: Option<(rodio::OutputStream, rodio::OutputStreamHandle)> = None;
            let mut sink: Option<Sink> = None;
            let mut is_playing = false;
            let mut play_started_at: Option<Instant> = None;
            let mut accumulated_ms: u64 = 0;
            let mut last_activity = Instant::now();
            let mut last_wall = SystemTime::now();

            fn did_os_sleep_or_idle(last_activity: Instant, last_wall: SystemTime) -> bool {
                last_activity.elapsed() >= Duration::from_secs(60)
                    || last_wall
                        .elapsed()
                        .map(|d| d >= Duration::from_secs(60))
                        .unwrap_or(true)
            }

            fn open_output(volume: f32) -> Option<(rodio::OutputStream, rodio::OutputStreamHandle, Sink)> {
                match rodio::OutputStream::try_default() {
                    Ok((st, handle)) => match Sink::try_new(&handle) {
                        Ok(s) => {
                            s.set_volume(volume);
                            s.pause();
                            Some((st, handle, s))
                        }
                        Err(e) => {
                            error!("Failed creating audio Sink: {e}");
                            None
                        }
                    },
                    Err(e) => {
                        error!("Failed opening audio OutputStream: {e}");
                        None
                    }
                }
            }

            fn append_source_at(sink: &Sink, src: &dyn AudioSource, pos_ms: u64) {
                if let Ok(s) = src.get_source_from(pos_ms) {
                    sink.append(s);
                }
            }

            loop {
                match rx.recv_timeout(Duration::from_secs(15)) {
                    Ok(action) => {
                        let idle_or_slept = did_os_sleep_or_idle(last_activity, last_wall);
                        last_activity = Instant::now();
                        last_wall = SystemTime::now();
                        match action {
                            PlayerAction::Volume(v) => {
                                volume = v;
                                if let Some(ref s) = sink {
                                    s.set_volume(v);
                                }
                            }
                            PlayerAction::Stop => {
                                if let Some(ref s) = sink {
                                    s.stop();
                                }
                                is_playing = false;
                                play_started_at = None;
                                accumulated_ms = 0;
                            }
                            PlayerAction::Play => {
                                if idle_or_slept && !is_playing && stream.is_some() {
                                    if let Some(old_s) = sink.take() {
                                        old_s.stop();
                                    }
                                    stream = None;
                                }
                                if stream.is_none() || sink.is_none() {
                                    if let Some((st, handle, new_sink)) = open_output(volume) {
                                        if let Some(ref src) = source {
                                            append_source_at(&new_sink, src.as_ref(), accumulated_ms);
                                        }
                                        stream = Some((st, handle));
                                        sink = Some(new_sink);
                                    }
                                }
                                if let Some(ref s) = sink {
                                    s.play();
                                    if !is_playing {
                                        is_playing = true;
                                        play_started_at = Some(Instant::now());
                                    }
                                }
                            }
                            PlayerAction::Pause => {
                                if is_playing {
                                    if let Some(started) = play_started_at.take() {
                                        accumulated_ms =
                                            accumulated_ms.saturating_add(started.elapsed().as_millis() as u64);
                                    }
                                    is_playing = false;
                                }
                                if let Some(ref s) = sink {
                                    s.pause();
                                }
                            }
                            PlayerAction::Load(audio_source) => {
                                is_playing = false;
                                play_started_at = None;
                                accumulated_ms = 0;

                                // Always drop stale sink and re-open output if missing or idle/slept
                                if let Some(old_s) = sink.take() {
                                    old_s.stop();
                                }
                                if idle_or_slept {
                                    stream = None;
                                }
                                if stream.is_none() {
                                    if let Some((st, handle, new_sink)) = open_output(volume) {
                                        stream = Some((st, handle));
                                        sink = Some(new_sink);
                                    }
                                } else if let Some((_, ref handle)) = stream {
                                    match Sink::try_new(handle) {
                                        Ok(new_sink) => {
                                            new_sink.set_volume(volume);
                                            new_sink.pause();
                                            sink = Some(new_sink);
                                        }
                                        Err(_) => {
                                            stream = None;
                                            if let Some((st, h, new_sink)) = open_output(volume) {
                                                stream = Some((st, h));
                                                sink = Some(new_sink);
                                            }
                                        }
                                    }
                                }
                                if let Some(ref s) = sink {
                                    append_source_at(s, audio_source.as_ref(), 0);
                                }
                                source = Some(audio_source);
                            }
                            PlayerAction::Seek(pos) => {
                                accumulated_ms = pos;
                                if is_playing {
                                    play_started_at = Some(Instant::now());
                                }
                                if source.is_some() {
                                    if let Some(old_s) = sink.take() {
                                        old_s.stop();
                                    }
                                    if idle_or_slept && !is_playing {
                                        stream = None;
                                    }
                                    if stream.is_none() {
                                        if let Some((st, handle, new_sink)) = open_output(volume) {
                                            stream = Some((st, handle));
                                            sink = Some(new_sink);
                                        }
                                    } else if let Some((_, ref handle)) = stream {
                                        if let Ok(new_sink) = Sink::try_new(handle) {
                                            new_sink.set_volume(volume);
                                            sink = Some(new_sink);
                                        }
                                    }
                                    if let (Some(ref s), Some(ref src)) = (&sink, &source) {
                                        if !is_playing {
                                            s.pause();
                                        }
                                        append_source_at(s, src.as_ref(), pos);
                                        if is_playing {
                                            s.play();
                                        }
                                    }
                                    tx.send(is_playing).ok();
                                } else {
                                    tx.send(false).ok();
                                }
                            }
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        // Release OS audio stream after 60s of idle/pause or OS sleep so macOS/Windows/Linux
                        // never leave a dead/suspended OutputStream attached.
                        let idle = !is_playing || sink.as_ref().map(|s| s.empty()).unwrap_or(true);
                        if idle && stream.is_some() && did_os_sleep_or_idle(last_activity, last_wall) {
                            if let Some(old_s) = sink.take() {
                                old_s.stop();
                            }
                            stream = None;
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        AudioPlayer {
            tx: tx_main,
            rx: rx_main,
        }
    }

    // Load file
    pub fn load_file(&self, source: Box<dyn AudioSource + Send + 'static>) {
        self.tx.send(PlayerAction::Load(source)).ok();
    }

    pub fn play(&self) {
        self.tx.send(PlayerAction::Play).ok();
    }

    pub fn pause(&self) {
        self.tx.send(PlayerAction::Pause).ok();
    }

    pub fn seek(&self, pos: u64) -> bool {
        self.tx.send(PlayerAction::Seek(pos)).ok();
        // Wait for ready
        self.rx.recv().unwrap()
    }

    pub fn volume(&self, volume: f32) {
        self.tx.send(PlayerAction::Volume(volume)).ok();
    }

    pub fn stop(&self) {
        self.tx.send(PlayerAction::Stop).ok();
    }
}

enum PlayerAction {
    Play,
    Pause,
    Load(Box<dyn AudioSource + Send + 'static>),
    /// ms
    Seek(u64),
    /// 0.0 - 1.0
    Volume(f32),
    Stop,
}

/// Wrapper for getting audio sources
pub struct AudioSources {}
impl AudioSources {
    pub fn from_path(path: impl AsRef<Path>) -> Result<Box<dyn AudioSource + Send + 'static>, Error> {
        let path = path.as_ref();
        let p = path
            .extension()
            .ok_or(anyhow!("Missing extension"))?
            .to_ascii_lowercase();
        // Opus / Speex: the native OGG decoder is Vorbis only
        if p == "opus" || p == "spx" {
            return Ok(Box::new(ffmpeg::FfmpegSource::new(path)?));
        }
        match Self::native(path, &p) {
            // Container parsed, but make sure the codec really decodes (".ogg" holding Opus,
            // M4A variants...); otherwise fall back to ffmpeg
            Ok(src) => match src.get_source() {
                Ok(_) => Ok(src),
                Err(e) => ffmpeg::FfmpegSource::new(path)
                    .map(|f| Box::new(f) as Box<dyn AudioSource + Send + 'static>)
                    .map_err(|fe| anyhow!("{e} (ffmpeg fallback: {fe})")),
            },
            Err(e)
                if p != "mp3"
                    && p != "flac"
                    && p != "wav"
                    && p != "aif"
                    && p != "aiff"
                    && p != "m4a"
                    && p != "mp4"
                    && p != "ogg"
                    && p != "oga" =>
            {
                Err(e)
            }
            Err(e) => ffmpeg::FfmpegSource::new(path)
                .map(|f| Box::new(f) as Box<dyn AudioSource + Send + 'static>)
                .map_err(|fe| anyhow!("{e} (ffmpeg fallback: {fe})")),
        }
    }

    fn native(path: &Path, p: &std::ffi::OsStr) -> Result<Box<dyn AudioSource + Send + 'static>, Error> {
        // MP3
        if p == "mp3" {
            return Ok(Box::new(mp3::MP3Source::new(path)?));
        }
        // FLAC
        if p == "flac" {
            return Ok(Box::new(flac::FLACSource::new(path)?));
        }
        // AIFF
        if p == "aif" || p == "aiff" {
            return Ok(Box::new(aiff::AIFFSource::new(path)?));
        }
        // MP4
        if p == "m4a" || p == "mp4" {
            return Ok(Box::new(mp4::MP4Source::new(path)?));
        }
        // WAV
        if p == "wav" {
            return Ok(Box::new(wav::WAVSource::new(path)?));
        }
        // OGG (Vorbis)
        if p == "ogg" || p == "oga" {
            return Ok(Box::new(ogg::OGGSource::new(path)?));
        }
        Err(anyhow!("Unsupported format!"))
    }
}

pub trait AudioSource {
    /// Duration in ms
    fn duration(&self) -> u128;
    /// Rodio Source
    fn get_source(&self) -> Result<Box<dyn Source<Item = i16> + Send>, Error>;

    /// Source starting at `pos_ms` (default: decode and drop everything before it)
    fn get_source_from(&self, pos_ms: u64) -> Result<Box<dyn Source<Item = i16> + Send>, Error> {
        let mut s = self.get_source()?;
        if pos_ms > 0 {
            let n_skip = s.sample_rate() as f32 * s.channels() as f32 * pos_ms as f32 / 1000.0;
            for _ in 0..n_skip as u64 {
                if s.next().is_none() {
                    break;
                }
            }
        }
        Ok(s)
    }

    /// Stream generate 2D waveform, in thread, stream
    fn generate_waveform(&self, bars: i16) -> Result<(Receiver<f32>, Sender<bool>), Error> {
        let source = self.get_source()?;
        // Calculate n samples per bar
        let sample_rate = source.sample_rate() as f32;
        let channels = source.channels() as f32;
        let duration = self.duration() as f32 / 1000.0;
        let n_samples = (sample_rate * channels * (duration / bars as f32)).round() as usize;

        // Create thread
        let (tx, rx) = channel();
        let (tx1, rx1) = channel();
        thread::spawn(move || {
            // Get samples
            let mut samples: Vec<i16> = vec![];
            for sample in source {
                // Cancel
                if rx1.try_recv().is_ok() {
                    break;
                }

                samples.push(sample);

                // Buffer full
                if samples.len() >= n_samples {
                    let sum: i64 = samples.iter().fold(0, |s, v| s + *v as i64);
                    let wave: f64 = sum as f64 / samples.len() as f64;
                    tx.send(((wave.abs() + 1.0).log2() / 10.0) as f32).ok();
                    samples = vec![];
                }
            }
        });

        // tx1 = for canceling
        Ok((rx, tx1))
    }

    /// Generate wav for streaming in browser
    fn generate_wav(&self) -> Result<Vec<u8>, Error> {
        let source = self.get_source()?;
        let spec = WavSpec {
            channels: source.channels(),
            sample_rate: source.sample_rate(),
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        // Generate wav
        let mut buf = vec![];
        {
            let mut cursor = Cursor::new(&mut buf);
            let mut writer = WavWriter::new(&mut cursor, spec)?;
            for s in source {
                writer.write_sample(s)?;
            }
            writer.finalize()?;
        }
        Ok(buf)
    }
}
