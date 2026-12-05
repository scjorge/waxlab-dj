//! Pictures and previews of a track for the UI (phase 3): the player bar's RGB waveform and the
//! Edit view's peaks (both decoded with constant memory), the spectrogram image, and the
//! time-stretched / pitched preview. The HTTP routes of `waxlab-ui` only serve these bytes.
//!
//! Waveforms and peaks are cached per file version (path, size, mtime). A newer waveform request
//! stops an older decode (the player moved on to another track).

use crate::context::AppContext;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use waxlab_player::rodio::Source;
use waxlab_player::AudioSources;

/// Why a picture wasn't made
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewError {
    /// A newer request took over
    Cancelled,
    Failed(String),
}

impl std::fmt::Display for ViewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViewError::Cancelled => write!(f, "cancelled"),
            ViewError::Failed(e) => write!(f, "{e}"),
        }
    }
}

type Cache = Mutex<VecDeque<(String, Arc<Vec<u8>>)>>;

/// Latest waveform request and the last few waveforms (re-opening a long mix doesn't decode again)
#[derive(Default)]
struct Waveforms {
    generation: AtomicU64,
    cache: Cache,
}
const WAVE_CACHE_LEN: usize = 4;

/// Peaks kept, up to a total size (a 5 min track is ~135 KB)
#[derive(Default)]
struct Peaks(Cache);
const PEAK_CACHE_BYTES: usize = 48 * 1024 * 1024;

/// Cache key of a file version
fn cache_key(path: &str) -> String {
    let meta = std::fs::metadata(path).ok();
    let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{path}|{size}|{mtime}")
}

fn cached(cache: &Cache, key: &str) -> Option<Arc<Vec<u8>>> {
    let c = cache.lock().unwrap_or_else(|e| e.into_inner());
    c.iter().find(|(k, _)| k == key).map(|(_, d)| d.clone())
}

/// Store, then drop the oldest entries while `too_big` says so (always keeping the newest)
fn store(cache: &Cache, key: String, data: Arc<Vec<u8>>, too_big: impl Fn(&VecDeque<(String, Arc<Vec<u8>>)>) -> bool) {
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    c.retain(|(k, _)| *k != key);
    c.push_back((key, data));
    while c.len() > 1 && too_big(&c) {
        c.pop_front();
    }
}

/// The player bar waveform of a file (cached); a newer request cancels this one
pub fn waveform(ctx: &AppContext, path: &str) -> Result<Arc<Vec<u8>>, ViewError> {
    let state = ctx.state::<Waveforms>();
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    let key = cache_key(path);
    if let Some(data) = cached(&state.cache, &key) {
        return Ok(data);
    }
    let superseded = || state.generation.load(Ordering::Relaxed) != generation;
    let data = Arc::new(rgb_waveform(path, &superseded)?);
    store(&state.cache, key, data.clone(), |c| c.len() > WAVE_CACHE_LEN);
    Ok(data)
}

/// The Edit view peaks of a file (cached)
pub fn peaks(ctx: &AppContext, path: &str) -> Result<Arc<Vec<u8>>, String> {
    let state = ctx.state::<Peaks>();
    let key = cache_key(path);
    if let Some(data) = cached(&state.0, &key) {
        return Ok(data);
    }
    let data = Arc::new(compute_peaks(path)?);
    store(&state.0, key, data.clone(), |c| {
        c.iter().map(|(_, d)| d.len()).sum::<usize>() > PEAK_CACHE_BYTES
    });
    Ok(data)
}

/// Target bucket rate; the real one is `sample_rate / floor(sample_rate / TARGET)`.
const TARGET_BUCKETS_PER_SEC: u32 = 150;

/// The RGB waveform (same filters / normalisation as the client's computeRgbWave), checking
/// `cancelled` now and then. Output: f32 LE buckets per second, u32 LE count, then
/// `count` × [low, mid, high] as u8.
pub fn rgb_waveform(path: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, ViewError> {
    let fail = |e: anyhow::Error| ViewError::Failed(e.to_string());
    let source = AudioSources::from_path(path).map_err(fail)?;
    let decoder = source.get_source().map_err(fail)?;
    let channels = decoder.channels().max(1) as usize;
    let sr = decoder.sample_rate().max(1) as f32;
    let step = ((sr as u32) / TARGET_BUCKETS_PER_SEC).max(1) as usize;
    let bucket_rate = sr / step as f32;
    let stride = ((sr / 22050.0).floor() as usize).max(1);
    let eff_sr = sr / stride as f32;
    let a_low = (2.0 * std::f32::consts::PI * 220.0) / (eff_sr + 2.0 * std::f32::consts::PI * 220.0);
    let a_high = (2.0 * std::f32::consts::PI * 2200.0) / (eff_sr + 2.0 * std::f32::consts::PI * 2200.0);

    let est = (source.duration() as f32 / 1000.0 * bucket_rate) as usize + 16;
    let mut low: Vec<f32> = Vec::with_capacity(est);
    let mut mid: Vec<f32> = Vec::with_capacity(est);
    let mut high: Vec<f32> = Vec::with_capacity(est);

    let (mut lp1, mut lp2) = (0f32, 0f32);
    let (mut s_l, mut s_m, mut s_h, mut n) = (0f32, 0f32, 0f32, 0u32);
    let mut frame_idx: usize = 0; // frame index inside the current bucket
    let mut ch = 0usize;
    let mut acc = 0f32;
    let mut processed: usize = 0;

    for sample in decoder {
        acc += sample as f32 / 32768.0;
        ch += 1;
        if ch < channels {
            continue;
        }
        let x = acc / channels as f32;
        acc = 0.0;
        ch = 0;

        if frame_idx % stride == 0 {
            lp1 += a_low * (x - lp1);
            lp2 += a_high * (x - lp2);
            let l = lp1;
            let m = lp2 - lp1;
            let h = x - lp2;
            s_l += l * l;
            s_m += m * m;
            s_h += h * h;
            n += 1;
        }
        frame_idx += 1;
        if frame_idx >= step {
            let inv = 1.0 / n.max(1) as f32;
            low.push((s_l * inv).sqrt());
            mid.push((s_m * inv).sqrt());
            high.push((s_h * inv).sqrt());
            s_l = 0.0;
            s_m = 0.0;
            s_h = 0.0;
            n = 0;
            frame_idx = 0;
        }

        processed += 1;
        if processed % 262_144 == 0 && cancelled() {
            return Err(ViewError::Cancelled);
        }
    }
    if n > 0 {
        let inv = 1.0 / n as f32;
        low.push((s_l * inv).sqrt());
        mid.push((s_m * inv).sqrt());
        high.push((s_h * inv).sqrt());
    }

    let mut max_val = 0.001f32;
    for i in 0..low.len() {
        max_val = max_val.max(low[i] + mid[i] + high[i]);
    }
    let scale = 1.0 / max_val;
    let count = low.len();
    let mut out = Vec::with_capacity(8 + count * 3);
    out.extend_from_slice(&bucket_rate.to_le_bytes());
    out.extend_from_slice(&(count as u32).to_le_bytes());
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    for i in 0..count {
        out.push(q(low[i] * scale * 1.45));
        out.push(q(mid[i] * scale * 1.45));
        out.push(q(high[i] * scale * 1.65));
    }
    Ok(out)
}

/// Peaks drawn by the Edit view, at a fixed rate so zooming in stays detailed.
const PEAK_BINS_PER_SEC: usize = 150;

/// Per-bin min/max/RMS of the mono downmix, decoded with constant memory.
/// Output: f32 LE duration (s), u32 LE bins, f32 LE bins per second, then
/// bins × [min i8, max i8, rms u8].
pub fn compute_peaks(path: &str) -> Result<Vec<u8>, String> {
    let source = AudioSources::from_path(path).map_err(|e| e.to_string())?;
    let decoder = source.get_source().map_err(|e| e.to_string())?;
    let channels = decoder.channels().max(1) as usize;
    let sr = decoder.sample_rate().max(1) as usize;
    let frames_per_bin = (sr / PEAK_BINS_PER_SEC).max(1);
    let est = (source.duration() as usize / 1000 + 4) * (sr / frames_per_bin);
    let mut out = Vec::with_capacity(12 + est.min(8_000_000) * 3);
    out.extend_from_slice(&[0u8; 12]);
    let q = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8;
    let (mut mn, mut mx, mut sq) = (1f32, -1f32, 0f32);
    let mut in_bin = 0usize;
    let mut frames = 0usize;
    let mut bins = 0u32;
    let mut ch = 0usize;
    let mut acc = 0f32;
    let push = |out: &mut Vec<u8>, mn: f32, mx: f32, sq: f32, n: usize| {
        let (mn, mx) = if mn > mx { (0.0, 0.0) } else { (mn, mx) };
        out.push(q(mn));
        out.push(q(mx));
        out.push(((sq / n.max(1) as f32).sqrt().clamp(0.0, 1.0) * 255.0).round() as u8);
    };
    for sample in decoder {
        acc += sample as f32 / 32768.0;
        ch += 1;
        if ch < channels {
            continue;
        }
        let x = acc / channels as f32;
        acc = 0.0;
        ch = 0;
        mn = mn.min(x);
        mx = mx.max(x);
        sq += x * x;
        frames += 1;
        in_bin += 1;
        if in_bin >= frames_per_bin {
            push(&mut out, mn, mx, sq, in_bin);
            bins += 1;
            mn = 1.0;
            mx = -1.0;
            sq = 0.0;
            in_bin = 0;
        }
    }
    if in_bin > 0 {
        push(&mut out, mn, mx, sq, in_bin);
        bins += 1;
    }
    if frames == 0 {
        return Err("empty audio".into());
    }
    out[0..4].copy_from_slice(&((frames as f64 / sr as f64) as f32).to_le_bytes());
    out[4..8].copy_from_slice(&bins.to_le_bytes());
    out[8..12].copy_from_slice(&((sr as f32) / frames_per_bin as f32).to_le_bytes());
    Ok(out)
}

/// The spectrogram picture (PNG, 1200×560; `log` frequency scale or linear)
pub fn spectrogram(path: &str, log: bool) -> Result<Vec<u8>, String> {
    let scale = if log { "log" } else { "lin" };
    let filter = format!("showspectrumpic=s=1200x560:mode=combined:color=intensity:legend=1:scale={scale}");
    let job = waxlab_media::FfmpegJob::new().input(Path::new(path)).args([
        "-lavfi",
        &filter,
        "-f",
        "image2pipe",
        "-vcodec",
        "png",
    ]);
    waxlab_media::capture(&job, &waxlab_media::Control::default())
        .map_err(|e| format!("Failed generating spectrogram: {e}"))
}

/// The ffmpeg filter for a preview at `ratio` speed shifted `semitones` (both clamped)
pub fn stretch_filter(ratio: f64, semitones: i32) -> String {
    let r = ratio.clamp(0.25, 4.0);
    let st = semitones.clamp(-12, 12);
    let mut chain = String::new();
    if st != 0 {
        let p = 2.0f64.powf(st as f64 / 12.0);
        chain.push_str(&format!("aresample=44100,asetrate=44100*{p:.6},aresample=44100"));
        crate::edit::append_atempo_chain(&mut chain, r / p);
    } else {
        crate::edit::append_atempo_chain(&mut chain, r);
    }
    chain
}

/// The preview as a WAV, at `ratio` speed shifted `semitones`
pub fn stretched_wav(path: &str, ratio: f64, semitones: i32) -> Result<Vec<u8>, String> {
    let chain = stretch_filter(ratio, semitones);
    let job = waxlab_media::FfmpegJob::new().input(Path::new(path)).args([
        "-filter:a",
        &chain,
        "-f",
        "wav",
        "-c:a",
        "pcm_s16le",
    ]);
    waxlab_media::capture(&job, &waxlab_media::Control::default()).map_err(|e| format!("ffmpeg atempo failed: {e}"))
}
