#[macro_use] extern crate log;
#[macro_use] extern crate anyhow;

use anyhow::Error;
use ebur128::{EbuR128, Mode};
use waxlab_player::AudioSources;
use waxlab_tag::{AudioFileFormat, Tag, EXTENSIONS};
use serde::{Serialize, Deserialize};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use walkdir::WalkDir;

pub mod apply;

/// Originals are copied here (inside the selected folder) before changing their volume
pub const BACKUP_FOLDER: &str = "_onetagger_backup";

/// ReplayGain 2.0 reference level in LUFS
pub const REPLAYGAIN_REFERENCE: f64 = -18.0;
/// EBU R128 reference level in LUFS (also used for Opus R128_* tags)
pub const EBU_R128_REFERENCE: f64 = -23.0;

/// Tag names (Vorbis / ID3 TXXX form, MP4 uses lowercase iTunes freeform)
const TRACK_GAIN: &str = "REPLAYGAIN_TRACK_GAIN";
const TRACK_PEAK: &str = "REPLAYGAIN_TRACK_PEAK";
const ALBUM_GAIN: &str = "REPLAYGAIN_ALBUM_GAIN";
const ALBUM_PEAK: &str = "REPLAYGAIN_ALBUM_PEAK";
const R128_TRACK_GAIN: &str = "R128_TRACK_GAIN";
const R128_ALBUM_GAIN: &str = "R128_ALBUM_GAIN";

lazy_static::lazy_static! {
    /// Set to true to stop the running analysis
    pub static ref STOP_LOUDNESS: AtomicBool = AtomicBool::new(false);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LoudnessConfig {
    pub path: PathBuf,
    pub subfolders: bool,
    /// Target loudness in LUFS (-18 = ReplayGain 2.0, -23 = EBU R128)
    pub target: f64,
    pub mode: GainMode,
    /// Lower the gain so the (true) peak doesn't go over 0 dBFS
    pub prevent_clipping: bool,
    /// Skip files / folders which already have ReplayGain tags
    pub skip_tagged: bool,
    /// Only analyze, don't write tags
    pub dry_run: bool,
    /// 0 = number of CPUs
    pub threads: usize,
    /// Change the volume of the audio itself (destructive)
    pub apply: ApplyMode,
    /// Copy originals into `BACKUP_FOLDER` before changing their volume
    pub backup: bool,
}

impl Default for LoudnessConfig {
    fn default() -> Self {
        LoudnessConfig {
            path: PathBuf::new(),
            subfolders: true,
            target: REPLAYGAIN_REFERENCE,
            mode: GainMode::Both,
            prevent_clipping: true,
            skip_tagged: false,
            dry_run: false,
            threads: 0,
            apply: ApplyMode::None,
            backup: true,
        }
    }
}

/// Which gain should be calculated & written
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[serde(rename_all = "camelCase")]
pub enum GainMode {
    /// Every track on its own
    Track,
    /// Every folder is treated as an album
    Album,
    Both
}

impl GainMode {
    fn track(&self) -> bool {
        *self != GainMode::Album
    }

    fn album(&self) -> bool {
        *self != GainMode::Track
    }
}

/// Which gain should be applied to the audio data
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "clap", derive(clap::ValueEnum))]
#[serde(rename_all = "camelCase")]
pub enum ApplyMode {
    /// Only write ReplayGain tags
    None,
    /// Every track to the target loudness
    Track,
    /// Every folder (album) as a whole, keeps relative levels
    Album,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrackState {
    Analyzed,
    Written,
    Skipped,
    Failed
}

/// Loudness info about single track
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackLoudness {
    pub path: PathBuf,
    pub folder: PathBuf,
    pub state: TrackState,
    pub error: Option<String>,
    /// Integrated loudness in LUFS
    pub loudness: Option<f64>,
    /// Loudness range in LU
    pub range: Option<f64>,
    /// Sample peak (linear, 1.0 = 0 dBFS)
    pub peak: Option<f64>,
    /// True peak in dBTP
    pub true_peak: Option<f64>,
    /// Gains in dB
    pub track_gain: Option<f64>,
    pub album_gain: Option<f64>,
    pub album_loudness: Option<f64>,
    /// Gain applied to the audio data in dB
    pub applied_gain: Option<f64>,
}

impl TrackLoudness {
    fn new(path: &Path, folder: &Path, state: TrackState) -> TrackLoudness {
        TrackLoudness {
            path: path.to_owned(),
            folder: folder.to_owned(),
            state,
            error: None,
            loudness: None,
            range: None,
            peak: None,
            true_peak: None,
            track_gain: None,
            album_gain: None,
            album_loudness: None,
            applied_gain: None,
        }
    }

    fn failed(path: &Path, folder: &Path, error: impl ToString) -> TrackLoudness {
        let mut t = TrackLoudness::new(path, folder, TrackState::Failed);
        t.error = Some(error.to_string());
        t
    }
}

/// Status sent for every processed track
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoudnessStatus {
    pub track: TrackLoudness,
    /// 0.0 - 1.0
    pub progress: f64,
}

/// Measured values of single file
struct Measurement {
    ebu: EbuR128,
    loudness: f64,
    range: Option<f64>,
    peak: f64,
    true_peak: f64,
}

pub struct Loudness;

impl Loudness {
    /// Start analysis (and tagging) in a separate thread
    pub fn start(config: LoudnessConfig) -> (Receiver<LoudnessStatus>, usize) {
        let files = Self::get_file_list(&config.path, config.subfolders);
        Self::start_files(config, files)
    }

    pub fn start_files(config: LoudnessConfig, files: Vec<PathBuf>) -> (Receiver<LoudnessStatus>, usize) {
        STOP_LOUDNESS.store(false, Ordering::SeqCst);
        let total = files.len();
        let (tx, rx) = channel();
        thread::spawn(move || {
            Self::run(&config, files, tx);
        });
        (rx, total)
    }

    /// Get all supported audio files in folder
    pub fn get_file_list(path: impl AsRef<Path>, subfolders: bool) -> Vec<PathBuf> {
        let mut walker = WalkDir::new(path).sort_by_file_name();
        if !subfolders {
            walker = walker.max_depth(1);
        }
        walker.into_iter()
            // Don't process the backups
            .filter_entry(|e| e.file_name() != BACKUP_FOLDER)
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path())
            .filter(|p| {
                let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                EXTENSIONS.contains(&ext.as_str())
            })
            .collect()
    }

    /// Process all the files, folder by folder (every folder = album)
    fn run(config: &LoudnessConfig, files: Vec<PathBuf>, tx: Sender<LoudnessStatus>) {
        // Group by folder
        let mut folders: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
        for file in files {
            let folder = file.parent().map(|p| p.to_owned()).unwrap_or_default();
            folders.entry(folder).or_default().push(file);
        }

        // Writing counts as separate step
        let total: usize = folders.values().map(|f| f.len()).sum();
        let steps = if config.dry_run { total } else { total * 2 };
        let done = AtomicUsize::new(0);
        let send = |track: TrackLoudness, step: usize| {
            let done = done.fetch_add(step, Ordering::SeqCst) + step;
            tx.send(LoudnessStatus { track, progress: done as f64 / steps.max(1) as f64 }).ok();
        };

        let threads = match config.threads {
            0 => thread::available_parallelism().map(|n| n.get().clamp(2, 4)).unwrap_or(4),
            n => n.clamp(1, 8)
        };

        for (folder, files) in folders {
            if STOP_LOUDNESS.load(Ordering::SeqCst) {
                break;
            }

            // Skip already tagged
            let mut files = files;
            if config.skip_tagged && !config.dry_run {
                let (tagged, untagged): (Vec<_>, Vec<_>) = files.into_iter().partition(|f| Self::has_tags(f, config.mode));
                // Album gain is calculated from all tracks in folder, so in album mode folder is skipped only as a whole
                if untagged.is_empty() || !config.mode.album() {
                    for f in tagged {
                        send(TrackLoudness::new(&f, &folder, TrackState::Skipped), 2);
                    }
                    if !untagged.is_empty() {
                        Self::process_folder(config, &folder, untagged, threads, &send);
                    }
                    continue;
                }
                files = tagged.into_iter().chain(untagged).collect();
            }

            Self::process_folder(config, &folder, files, threads, &send);
        }
    }

    /// Analyze all files of single folder in parallel, then calculate album gain & write tags
    fn process_folder(config: &LoudnessConfig, folder: &Path, files: Vec<PathBuf>, threads: usize, send: &(dyn Fn(TrackLoudness, usize) + Sync)) {
        let queue = Mutex::new(files.iter().cloned().collect::<VecDeque<_>>());
        let results: Mutex<Vec<(PathBuf, Measurement)>> = Mutex::new(vec![]);
        let write_step = if config.dry_run { 0 } else { 1 };

        // Analyze
        thread::scope(|s| {
            for _ in 0..threads.min(files.len()) {
                s.spawn(|| {
                    loop {
                        let Some(path) = queue.lock().unwrap().pop_front() else { break };
                        if STOP_LOUDNESS.load(Ordering::SeqCst) {
                            break;
                        }
                        match Self::analyze_file(&path) {
                            Ok(m) => {
                                let mut track = TrackLoudness::new(&path, folder, TrackState::Analyzed);
                                track.loudness = Some(m.loudness);
                                track.range = m.range;
                                track.peak = Some(m.peak);
                                track.true_peak = Some(m.true_peak);
                                track.track_gain = Some(Self::gain(config, m.loudness, m.true_peak));
                                send(track, 1);
                                results.lock().unwrap().push((path, m));
                            },
                            // Interrupted by stop, not a failure
                            Err(_) if STOP_LOUDNESS.load(Ordering::SeqCst) => break,
                            Err(e) => {
                                warn!("Failed analyzing loudness of {path:?}: {e}");
                                send(TrackLoudness::failed(&path, folder, e), 1 + write_step);
                            }
                        }
                    }
                });
            }
        });
        if STOP_LOUDNESS.load(Ordering::SeqCst) {
            return;
        }

        // Keep original order
        let mut results = results.into_inner().unwrap();
        results.sort_by(|a, b| a.0.cmp(&b.0));

        // Album (folder) values
        let album = match (config.mode.album() || config.apply == ApplyMode::Album) && !results.is_empty() {
            true => {
                let loudness = EbuR128::loudness_global_multiple(results.iter().map(|(_, m)| &m.ebu)).ok().filter(|l| l.is_finite());
                let peak = results.iter().map(|(_, m)| m.peak).fold(0.0, f64::max);
                let true_peak = results.iter().map(|(_, m)| m.true_peak).fold(f64::NEG_INFINITY, f64::max);
                loudness.map(|l| (l, peak, Self::gain(config, l, true_peak), true_peak))
            },
            false => None
        };

        // Write
        for (path, m) in results {
            if STOP_LOUDNESS.load(Ordering::SeqCst) {
                break;
            }
            let mut track = TrackLoudness::new(&path, folder, TrackState::Analyzed);
            track.loudness = Some(m.loudness);
            track.range = m.range;
            track.peak = Some(m.peak);
            track.true_peak = Some(m.true_peak);
            track.track_gain = Some(Self::gain(config, m.loudness, m.true_peak));
            if let Some((loudness, _, gain, _)) = album {
                track.album_loudness = Some(loudness);
                track.album_gain = Some(gain);
            }

            if config.dry_run {
                // Send album info for dry run as well
                if album.is_some() {
                    send(track, 0);
                }
                continue;
            }

            // Change the audio volume
            let mut applied = 0.0;
            if config.apply != ApplyMode::None {
                let (gain, true_peak) = match config.apply {
                    ApplyMode::Album => (album.map(|a| a.2), album.map(|a| a.3).unwrap_or(m.true_peak)),
                    _ => (track.track_gain, m.true_peak),
                };
                if let Some(gain) = gain.filter(|g| g.abs() >= 0.01) {
                    if !apply::is_supported(&path) {
                        track.error = Some("Changing volume of this format is not supported, only tags were written".to_string());
                    } else {
                        match Self::backup(config, &path).and_then(|_| apply::apply_gain(&path, gain, config.prevent_clipping.then_some(true_peak))) {
                            Ok(a) => applied = a,
                            Err(e) => {
                                warn!("Failed changing volume of {path:?}: {e}");
                                track.state = TrackState::Failed;
                                track.error = Some(format!("Failed changing volume: {e}"));
                                send(track, 1);
                                continue;
                            }
                        }
                    }
                }
                track.applied_gain = Some(applied);
            }

            // Tags describe the audio after the volume change (MP3 leaves a residual gain)
            let scale = 10f64.powf(applied / 20.0);
            let track_tags = config.mode.track().then(|| (track.track_gain.unwrap() - applied, m.peak * scale, m.loudness + applied));
            // Per track change makes the measured album values invalid
            let album_valid = config.apply != ApplyMode::Track || applied == 0.0;
            let album_tags = album.filter(|_| config.mode.album() && album_valid).map(|(l, p, g, _)| (g - applied, p * scale, l + applied));
            match Self::write_tags(&path, track_tags, album_tags, !album_valid) {
                Ok(_) => track.state = TrackState::Written,
                Err(e) => {
                    warn!("Failed writing ReplayGain tags to {path:?}: {e}");
                    track.state = TrackState::Failed;
                    track.error = Some(e.to_string());
                }
            }
            send(track, 1);
        }
    }

    /// Measure loudness of a file
    fn analyze_file(path: &Path) -> Result<Measurement, Error> {
        let source = AudioSources::from_path(path)?.get_source()?;
        let channels = source.channels() as u32;
        let mut ebu = EbuR128::new(channels, source.sample_rate(), Mode::I | Mode::LRA | Mode::TRUE_PEAK | Mode::HISTOGRAM)?;

        // Feed in chunks of whole frames
        let chunk = channels as usize * 4096;
        let mut buffer = Vec::with_capacity(chunk);
        for sample in source {
            buffer.push(sample);
            if buffer.len() == chunk {
                ebu.add_frames_i16(&buffer)?;
                buffer.clear();
                if STOP_LOUDNESS.load(Ordering::Relaxed) {
                    return Err(anyhow!("Stopped"));
                }
            }
        }
        let rest = buffer.len() - buffer.len() % channels as usize;
        ebu.add_frames_i16(&buffer[..rest])?;

        let loudness = ebu.loudness_global()?;
        if !loudness.is_finite() {
            return Err(anyhow!("Track is silent or too short"));
        }
        let mut peak: f64 = 0.0;
        let mut true_peak: f64 = 0.0;
        for c in 0..channels {
            peak = peak.max(ebu.sample_peak(c)?);
            true_peak = true_peak.max(ebu.true_peak(c)?);
        }
        Ok(Measurement {
            range: ebu.loudness_range().ok().filter(|r| r.is_finite()),
            loudness,
            peak,
            true_peak: 20.0 * true_peak.max(1e-10).log10(),
            ebu,
        })
    }

    /// Calculate gain in dB for given loudness
    fn gain(config: &LoudnessConfig, loudness: f64, true_peak: f64) -> f64 {
        let mut gain = config.target - loudness;
        // True peak (dBTP) also covers inter-sample peaks, so it's stricter than sample peak
        if config.prevent_clipping {
            gain = gain.min(-true_peak);
        }
        // Round to 0.01 dB like in tags
        (gain * 100.0).round() / 100.0
    }

    /// Check if the file already has ReplayGain tags for this mode
    fn has_tags(path: &Path, mode: GainMode) -> bool {
        let Ok(tag) = Tag::load_file(path, false) else { return false };
        let format = tag.format();
        let tag = tag.tag();
        let has = |name: &str| tag.get_raw(&Self::tag_name(name, &format)).map(|v| !v.is_empty()).unwrap_or(false);
        (!mode.track() || has(TRACK_GAIN)) && (!mode.album() || has(ALBUM_GAIN))
    }

    /// Get tag name for format
    fn tag_name(name: &str, format: &AudioFileFormat) -> String {
        match format {
            AudioFileFormat::MP4 => format!("iTunes:{}", name.to_lowercase()),
            _ => name.to_string()
        }
    }

    /// Copy original into backup folder (only once, so the first original is kept)
    fn backup(config: &LoudnessConfig, path: &Path) -> Result<(), Error> {
        if !config.backup {
            return Ok(());
        }
        let root = if config.path.is_dir() { config.path.as_path() } else { path.parent().unwrap_or(Path::new("")) };
        let relative = path.strip_prefix(root).unwrap_or(Path::new(path.file_name().unwrap_or_default()));
        let target = root.join(BACKUP_FOLDER).join(relative);
        if !target.exists() {
            std::fs::create_dir_all(target.parent().unwrap_or(root))?;
            std::fs::copy(path, &target)?;
        }
        Ok(())
    }

    /// Write ReplayGain tags. Values are (gain dB, sample peak, loudness LUFS)
    pub fn write_tags(path: &Path, track: Option<(f64, f64, f64)>, album: Option<(f64, f64, f64)>, remove_album: bool) -> Result<(), Error> {
        let mut tag_wrap = Tag::load_file(path, true)?;
        let format = tag_wrap.format();
        let opus = path.extension().map(|e| e.eq_ignore_ascii_case("opus")).unwrap_or(false);
        let tag = tag_wrap.tag_mut();

        let mut set = |name: &str, value: String| {
            let name = Self::tag_name(name, &format);
            tag.remove_raw(&name);
            tag.set_raw(&name, vec![value], true);
        };
        if let Some((gain, peak, loudness)) = track {
            set(TRACK_GAIN, format!("{gain:+.2} dB"));
            set(TRACK_PEAK, format!("{peak:.6}"));
            if opus {
                set(R128_TRACK_GAIN, Self::r128_gain(loudness).to_string());
            }
        }
        if let Some((gain, peak, loudness)) = album {
            set(ALBUM_GAIN, format!("{gain:+.2} dB"));
            set(ALBUM_PEAK, format!("{peak:.6}"));
            if opus {
                set(R128_ALBUM_GAIN, Self::r128_gain(loudness).to_string());
            }
        }
        // Stale album values
        if remove_album {
            for name in [ALBUM_GAIN, ALBUM_PEAK, R128_ALBUM_GAIN] {
                tag.remove_raw(&Self::tag_name(name, &format));
            }
        }

        tag.save_file(path)?;
        Ok(())
    }

    /// Opus R128 gain (RFC 7845): Q7.8 fixed point gain to reach -23 LUFS
    fn r128_gain(loudness: f64) -> i16 {
        ((EBU_R128_REFERENCE - loudness) * 256.0).round().clamp(i16::MIN as f64, i16::MAX as f64) as i16
    }

    /// Stop the running analysis
    pub fn stop() {
        STOP_LOUDNESS.store(true, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Write stereo 1 kHz sine at given dBFS into a temp WAV
    fn sine_wav(name: &str, dbfs: f64, seconds: u32) -> PathBuf {
        let dir = std::env::temp_dir().join("onetagger-loudness-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let spec = hound::WavSpec { channels: 2, sample_rate: 48000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        let amp = 10f64.powf(dbfs / 20.0) * i16::MAX as f64;
        for n in 0..48000 * seconds {
            let s = (amp * (2.0 * std::f64::consts::PI * 1000.0 * n as f64 / 48000.0).sin()).round() as i16;
            writer.write_sample(s).unwrap();
            writer.write_sample(s).unwrap();
        }
        writer.finalize().unwrap();
        path
    }

    #[test]
    fn ebu_reference_sine() {
        // EBU Tech 3341: 1 kHz stereo sine at -23 dBFS = -23 LUFS (±0.1 LU)
        let m = Loudness::analyze_file(&sine_wav("ref.wav", -23.0, 10)).unwrap();
        assert!((m.loudness + 23.0).abs() <= 0.1, "loudness {}", m.loudness);
        assert!((m.true_peak + 23.0).abs() <= 0.1, "true peak {}", m.true_peak);
    }

    #[test]
    fn gain_and_clipping() {
        let mut config = LoudnessConfig { prevent_clipping: false, ..Default::default() };
        assert_eq!(Loudness::gain(&config, -30.0, -2.0), 12.0);
        config.prevent_clipping = true;
        // Peak at -2 dBTP allows only +2 dB
        assert_eq!(Loudness::gain(&config, -30.0, -2.0), 2.0);
        // Cutting is never limited
        assert_eq!(Loudness::gain(&config, -8.0, -0.1), -10.0);
    }

    #[test]
    fn r128_gain() {
        assert_eq!(Loudness::r128_gain(-23.0), 0);
        assert_eq!(Loudness::r128_gain(-13.0), -2560);
    }

    #[test]
    fn write_tags_roundtrip() {
        let path = sine_wav("tags.wav", -20.0, 1);
        assert!(!Loudness::has_tags(&path, GainMode::Track));
        Loudness::write_tags(&path, Some((-1.5, 0.5, -16.5)), None, false).unwrap();
        assert!(Loudness::has_tags(&path, GainMode::Track));
        assert!(!Loudness::has_tags(&path, GainMode::Both));

        // Writing again replaces the value instead of adding another frame
        Loudness::write_tags(&path, Some((2.0, 0.25, -20.0)), Some((1.0, 0.5, -19.0)), false).unwrap();
        let tag = Tag::load_file(&path, false).unwrap();
        assert_eq!(tag.tag().get_raw(TRACK_GAIN).unwrap(), vec!["+2.00 dB"]);
        assert_eq!(tag.tag().get_raw(TRACK_PEAK).unwrap(), vec!["0.250000"]);
        assert_eq!(tag.tag().get_raw(ALBUM_GAIN).unwrap(), vec!["+1.00 dB"]);
        assert!(Loudness::has_tags(&path, GainMode::Both));
    }

    #[test]
    fn skip_tagged_album_folder() {
        // Folder with one tagged and one untagged file is processed as whole in album mode
        let dir = std::env::temp_dir().join("onetagger-loudness-tests").join("album");
        std::fs::create_dir_all(&dir).unwrap();
        let a = sine_wav("album/a.wav", -20.0, 3);
        let b = sine_wav("album/b.wav", -30.0, 3);
        Loudness::write_tags(&a, Some((0.0, 0.1, -18.0)), Some((0.0, 0.1, -18.0)), false).unwrap();

        let config = LoudnessConfig { path: dir, skip_tagged: true, ..Default::default() };
        let (rx, total) = Loudness::start(config);
        assert_eq!(total, 2);
        let written: Vec<_> = rx.iter().filter(|s| s.track.state == TrackState::Written).map(|s| s.track.path).collect();
        assert_eq!(written, vec![a, b]);
    }
}
