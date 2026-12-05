// Moved from waxlab-ui (refactor 3.8-3.12)

use anyhow::{anyhow, Error};
use ort::session::Session;
use ort::value::Tensor;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use ts_rs::TS;
use waxlab_tag::{Field, Tag};

const SKEY_MODEL_BYTES: &[u8] = include_bytes!("../assets/skey.onnx");
const SAMPLE_RATE: usize = 22050;

static SKEY_SESSION: Mutex<Option<Session>> = Mutex::new(None);
static ORT_ENV: OnceLock<ort::environment::Environment> = OnceLock::new();

pub fn get_ort_env() -> Result<&'static ort::environment::Environment, Error> {
    if let Some(env) = ORT_ENV.get() {
        return Ok(env);
    }
    let env = ort::init().build().map_err(|e| anyhow!("ORT init failed: {e}"))?;
    let _ = ORT_ENV.set(env);
    ORT_ENV.get().ok_or_else(|| anyhow!("ORT environment not initialized"))
}

fn default_true() -> bool {
    true
}
fn default_camelot() -> String {
    "camelot".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct AnalyzerConfig {
    pub path: Option<PathBuf>,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub subfolders: bool,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub analyze_bpm: bool,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub analyze_key: bool,
    #[serde(default = "default_camelot")]
    #[ts(as = "Option<String>", optional)]
    pub key_format: String,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub overwrite_bpm: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub overwrite_key: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub dry_run: bool,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub round_bpm: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub analyze_similarity: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub force_reanalyze_similarity: bool,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub use_discogs_effnet: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub save_genre_from_model: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub overwrite_genre: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzerFileResult {
    pub path: PathBuf,
    pub state: String,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub camelot: Option<String>,
    pub open_key: Option<String>,
    pub standard_key: Option<String>,
    pub confidence: Option<f32>,
    pub detected_genre: Option<String>,
    pub similarity_status: Option<String>,
    pub track_id: Option<String>,
    pub error: Option<String>,
}

/// Analyzer events (`analyzerScanning` comes from `scan`)
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum AnalyzerEvent {
    AnalyzerStart {
        files: usize,
    },
    AnalyzerProgress {
        status: AnalyzerFileResult,
    },
    /// The end; `disconnected` when the folder went away (a drive unplugged) during the run
    AnalyzerDone {
        stopped: bool,
        disconnected: bool,
    },
}

crate::event_value!(AnalyzerEvent);

/// Exact keyMap order from `musetric/skey-onnx/config.json`:
/// 0..11: A Maj .. G# Maj, 12..23: B min .. Bb min
struct KeyMapping {
    standard: &'static str,
    camelot: &'static str,
    open_key: &'static str,
}

const KEY_MAP: [KeyMapping; 24] = [
    KeyMapping {
        standard: "A",
        camelot: "11B",
        open_key: "4d",
    },
    KeyMapping {
        standard: "Bb",
        camelot: "6B",
        open_key: "11d",
    },
    KeyMapping {
        standard: "B",
        camelot: "1B",
        open_key: "6d",
    },
    KeyMapping {
        standard: "C",
        camelot: "8B",
        open_key: "1d",
    },
    KeyMapping {
        standard: "C#",
        camelot: "3B",
        open_key: "8d",
    },
    KeyMapping {
        standard: "D",
        camelot: "10B",
        open_key: "3d",
    },
    KeyMapping {
        standard: "Eb",
        camelot: "5B",
        open_key: "10d",
    },
    KeyMapping {
        standard: "E",
        camelot: "12B",
        open_key: "5d",
    },
    KeyMapping {
        standard: "F",
        camelot: "7B",
        open_key: "12d",
    },
    KeyMapping {
        standard: "F#",
        camelot: "2B",
        open_key: "7d",
    },
    KeyMapping {
        standard: "G",
        camelot: "9B",
        open_key: "2d",
    },
    KeyMapping {
        standard: "Ab",
        camelot: "4B",
        open_key: "9d",
    },
    KeyMapping {
        standard: "Bm",
        camelot: "10A",
        open_key: "3m",
    },
    KeyMapping {
        standard: "Cm",
        camelot: "5A",
        open_key: "10m",
    },
    KeyMapping {
        standard: "C#m",
        camelot: "12A",
        open_key: "5m",
    },
    KeyMapping {
        standard: "Dm",
        camelot: "7A",
        open_key: "12m",
    },
    KeyMapping {
        standard: "Ebm",
        camelot: "2A",
        open_key: "7m",
    },
    KeyMapping {
        standard: "Em",
        camelot: "9A",
        open_key: "2m",
    },
    KeyMapping {
        standard: "Fm",
        camelot: "4A",
        open_key: "9m",
    },
    KeyMapping {
        standard: "F#m",
        camelot: "11A",
        open_key: "4m",
    },
    KeyMapping {
        standard: "Gm",
        camelot: "6A",
        open_key: "11m",
    },
    KeyMapping {
        standard: "Abm",
        camelot: "1A",
        open_key: "6m",
    },
    KeyMapping {
        standard: "Am",
        camelot: "8A",
        open_key: "1m",
    },
    KeyMapping {
        standard: "Bbm",
        camelot: "3A",
        open_key: "8m",
    },
];

fn with_skey_session<T>(f: impl FnOnce(&mut Session) -> Result<T, Error>) -> Result<T, Error> {
    let mut guard = SKEY_SESSION.lock().map_err(|_| anyhow!("Session lock poisoned"))?;
    if guard.is_none() {
        let env = get_ort_env()?;
        let session = Session::builder(env)
            .map_err(|e| anyhow!("ORT builder failed: {e}"))?
            .with_intra_threads(2)
            .map_err(|e| anyhow!("ORT intra threads failed: {e}"))?
            .commit_from_memory(SKEY_MODEL_BYTES)
            .map_err(|e| anyhow!("Failed loading skey.onnx: {e}"))?;
        *guard = Some(session);
    }
    f(guard.as_mut().ok_or_else(|| anyhow!("key model session not loaded"))?)
}

pub fn release_skey_session() {
    if let Ok(mut guard) = SKEY_SESSION.lock() {
        *guard = None;
    }
}

/// Decode any audio file to 22050 Hz mono f32 PCM via ffmpeg with a 35s timeout per file.
fn decode_mono_22k(path: &Path, stop: &waxlab_tag::StopToken) -> Result<Vec<f32>, Error> {
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(35);
    let timed_out = std::sync::atomic::AtomicBool::new(false);
    let cancel = || {
        if Instant::now() >= deadline {
            timed_out.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        stop.is_stopped() || timed_out.load(std::sync::atomic::Ordering::Relaxed)
    };
    let ctl = waxlab_media::Control {
        cancel: Some(&cancel),
        progress: None,
    };
    let job = waxlab_media::FfmpegJob::new()
        .input(path)
        .args(["-vn", "-ac", "1", "-ar", "22050", "-f", "f32le"]);
    let out_bytes = match waxlab_media::capture(&job, &ctl) {
        Ok(b) => b,
        Err(waxlab_media::MediaError::Cancelled) if timed_out.load(std::sync::atomic::Ordering::Relaxed) => {
            return Err(anyhow!("ffmpeg decode timeout (>35s)"))
        }
        Err(e) => return Err(e.into()),
    };
    let samples: Vec<f32> = out_bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    Ok(samples)
}

fn run_skey_window(session: &mut Session, slice: &[f32]) -> Result<[f32; 24], Error> {
    let peak = slice.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
    if peak < 1e-6 {
        return Err(anyhow!("Silent slice"));
    }
    let norm: Vec<f32> = slice.iter().map(|&v| v / peak).collect();
    let tensor =
        Tensor::from_array(([1usize, norm.len()], norm)).map_err(|e| anyhow!("Tensor creation failed: {e}"))?;
    let outputs = session
        .run(ort::inputs!["audio" => tensor])
        .map_err(|e| anyhow!("ONNX inference failed: {e}"))?;
    let (_, data) = outputs["probs"]
        .try_extract_tensor::<f32>()
        .map_err(|e| anyhow!("Failed extracting probs: {e}"))?;
    if data.len() != 24 {
        return Err(anyhow!("Unexpected probs length: {}", data.len()));
    }
    let mut probs = [0.0f32; 24];
    probs.copy_from_slice(data);
    Ok(probs)
}

/// Multi-window S-KEY inference: skips percussion-only intros/outros and weights
/// each window by its top1-top2 margin so harmonic sections dominate (great for Hip Hop + EDM).
fn detect_key_skey(samples: &[f32]) -> Result<(usize, f32), Error> {
    with_skey_session(|session| {
        let min_len = SAMPLE_RATE * 4;
        if samples.len() < min_len {
            let probs = run_skey_window(session, samples)?;
            return Ok(pick_best_key(&probs));
        }

        let win_len = SAMPLE_RATE * 25;
        let windows: Vec<&[f32]> = if samples.len() <= SAMPLE_RATE * 55 {
            vec![samples]
        } else {
            [0.20f32, 0.48, 0.72]
                .iter()
                .filter_map(|&frac| {
                    let start = ((samples.len().saturating_sub(win_len)) as f32 * frac) as usize;
                    let end = (start + win_len).min(samples.len());
                    (end > start + min_len).then(|| &samples[start..end])
                })
                .collect()
        };

        let mut weighted = [0.0f32; 24];
        let mut weight_sum = 0.0f32;
        for win in windows {
            if let Ok(probs) = run_skey_window(session, win) {
                let mut sorted = probs;
                sorted.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
                let margin = (sorted[0] - sorted[1]).max(0.0005);
                for i in 0..24 {
                    weighted[i] += probs[i] * margin;
                }
                weight_sum += margin;
            }
        }

        if weight_sum <= 0.0 {
            return Err(anyhow!("Audio is silent"));
        }
        for v in &mut weighted {
            *v /= weight_sum;
        }
        Ok(pick_best_key(&weighted))
    })
}

fn pick_best_key(probs: &[f32; 24]) -> (usize, f32) {
    let mut best_idx = 0;
    let mut best_val = f32::NEG_INFINITY;
    let mut second_val = f32::NEG_INFINITY;
    for (i, &p) in probs.iter().enumerate() {
        if p > best_val {
            second_val = best_val;
            best_val = p;
            best_idx = i;
        } else if p > second_val {
            second_val = p;
        }
    }
    // Calibrated display confidence from softmax margin (since S-KEY double-softmaxes)
    let margin = (best_val - second_val).max(0.0);
    let conf = ((margin / 0.035) * 100.0).clamp(15.0, 99.0);
    (best_idx, conf)
}

/// Multi-band onset + comb/grid + 2x/0.5x/3:2 refinement BPM detector on 22050 Hz mono PCM.
fn detect_bpm(samples: &[f32], round_int: bool) -> Option<f32> {
    let duration = samples.len() as f32 / SAMPLE_RATE as f32;
    if duration < 3.0 {
        return None;
    }
    let slice_sec = 25.0f32.min(duration);
    let slice_samples = (slice_sec * SAMPLE_RATE as f32) as usize;
    let hop = (SAMPLE_RATE / 100).max(1); // 100 Hz onset resolution
    let frame_rate = SAMPLE_RATE as f32 / hop as f32;

    let positions: Vec<usize> = if duration > 55.0 {
        [0.22f32, 0.48, 0.72]
            .iter()
            .map(|&f| ((samples.len().saturating_sub(slice_samples)) as f32 * f) as usize)
            .collect()
    } else {
        vec![samples.len().saturating_sub(slice_samples) / 2]
    };

    let onsets: Vec<Vec<f32>> = positions
        .into_iter()
        .map(|pos| compute_band_onset(&samples[pos..(pos + slice_samples).min(samples.len())], hop))
        .filter(|o| o.iter().any(|&v| v > 0.05))
        .collect();

    if onsets.is_empty() {
        return None;
    }

    let mut scores: Vec<(f32, f32)> = Vec::new();
    let mut b = 60.0f32;
    while b <= 185.0 {
        let mut total = 0.0f32;
        for onset in &onsets {
            total += score_comb(onset, frame_rate, b);
        }
        scores.push((b, total * tempo_prior(b)));
        b += 0.25;
    }
    scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut candidates: Vec<f32> = Vec::new();
    for &(bpm, _) in &scores {
        if candidates.len() >= 14 {
            break;
        }
        if !candidates.iter().any(|&c| (c - bpm).abs() < 1.5) {
            for cand in [
                bpm,
                bpm * 2.0,
                bpm * 0.5,
                bpm * (2.0 / 3.0),
                bpm * 1.5,
                bpm * 0.75,
                bpm * (4.0 / 3.0),
            ] {
                if (60.0..=185.0).contains(&cand) {
                    candidates.push((cand * 100.0).round() / 100.0);
                }
            }
        }
    }

    let mut best_bpm = scores.first().map(|x| x.0).unwrap_or(120.0);
    let mut best_total = -1.0f32;
    for cand in candidates {
        let mut total_comb = 0.0f32;
        let mut total_grid = 0.0f32;
        for onset in &onsets {
            total_comb += score_comb(onset, frame_rate, cand);
            total_grid += score_grid(onset, frame_rate, cand);
        }
        let n = onsets.len() as f32;
        let combined = ((total_comb / n) * 2.5 + (total_grid / n) * 1.8) * tempo_prior(cand);
        if combined > best_total {
            best_total = combined;
            best_bpm = cand;
        }
    }

    let mut fine_bpm = best_bpm;
    let mut fine_score = -1.0f32;
    let start_b = (best_bpm - 0.5).max(60.0);
    let end_b = (best_bpm + 0.5).min(185.0);
    let mut bf = start_b;
    while bf <= end_b {
        let mut s = 0.0f32;
        for onset in &onsets {
            s += score_grid(onset, frame_rate, bf);
        }
        if s > fine_score {
            fine_score = s;
            fine_bpm = bf;
        }
        bf += 0.02;
    }

    if round_int || (fine_bpm - fine_bpm.round()).abs() <= 0.14 {
        Some(fine_bpm.round())
    } else {
        Some((fine_bpm * 10.0).round() / 10.0)
    }
}

fn compute_band_onset(slice: &[f32], hop: usize) -> Vec<f32> {
    let n = slice.len() / hop;
    if n < 8 {
        return Vec::new();
    }
    // 3-band crossover: Low (<180 Hz), Mid (180..2200 Hz), High (>2200 Hz)
    let sr = SAMPLE_RATE as f32;
    let two_pi = 2.0 * std::f32::consts::PI;
    let a_low = (two_pi * 180.0) / (sr + two_pi * 180.0);
    let a_high = (two_pi * 2200.0) / (sr + two_pi * 2200.0);
    let mut e_low = vec![0.0f32; n];
    let mut e_mid = vec![0.0f32; n];
    let mut e_high = vec![0.0f32; n];
    let mut lp1 = 0.0f32;
    let mut lp2 = 0.0f32;
    for f in 0..n {
        let base = f * hop;
        let mut s_l = 0.0f32;
        let mut s_m = 0.0f32;
        let mut s_h = 0.0f32;
        for i in 0..hop {
            let x = slice[base + i];
            lp1 += a_low * (x - lp1);
            lp2 += a_high * (x - lp2);
            let low = lp1;
            let mid = lp2 - lp1;
            let high = x - lp2;
            s_l += low * low;
            s_m += mid * mid;
            s_h += high * high;
        }
        e_low[f] = (120.0 * (s_l / hop as f32).sqrt()).ln_1p();
        e_mid[f] = (120.0 * (s_m / hop as f32).sqrt()).ln_1p();
        e_high[f] = (120.0 * (s_h / hop as f32).sqrt()).ln_1p();
    }

    let mut onset = vec![0.0f32; n];
    for f in 1..n {
        let d_l = (e_low[f] - e_low[f - 1]).max(0.0);
        let d_m = (e_mid[f] - e_mid[f - 1]).max(0.0);
        let d_h = (e_high[f] - e_high[f - 1]).max(0.0);
        onset[f] = 1.5 * d_l + 1.0 * d_m + 0.65 * d_h;
    }

    let mean_win = 15isize;
    let mut filtered = vec![0.0f32; n];
    for f in 0..n {
        let a = (f as isize - mean_win).max(0) as usize;
        let b = (f + mean_win as usize + 1).min(n);
        let avg: f32 = onset[a..b].iter().sum::<f32>() / (b - a) as f32;
        filtered[f] = (onset[f] - avg * 1.15).max(0.0);
    }
    let peak = filtered.iter().copied().fold(0.0f32, f32::max);
    if peak > 0.0 {
        for v in &mut filtered {
            *v /= peak;
        }
    }
    filtered
}

fn tempo_prior(bpm: f32) -> f32 {
    if (80.0..=145.0).contains(&bpm) {
        1.0
    } else if bpm < 80.0 {
        0.82 + 0.18 * ((bpm - 60.0) / 20.0).max(0.0)
    } else {
        0.82 + 0.18 * ((185.0 - bpm) / 40.0).max(0.0)
    }
}

fn score_comb(onset: &[f32], frame_rate: f32, bpm: f32) -> f32 {
    let lag = (60.0 / bpm) * frame_rate;
    let n = onset.len();
    let max_lag = (lag * 8.0) as usize;
    if n <= max_lag + 2 {
        return 0.0;
    }
    let mut score = 0.0f32;
    for (k, &w) in [1.0f32, 0.85, 0.7, 0.55].iter().enumerate() {
        let m = (k + 1) as f32;
        let center = m * lag;
        let l0 = (center.floor() as usize).saturating_sub(1);
        let l1 = (center.ceil() as usize + 1).min(n - 1);
        let mut best_k = 0.0f32;
        for l in l0..=l1 {
            let mut s = 0.0f32;
            for t in 0..(n - l) {
                s += onset[t] * onset[t + l];
            }
            if s > best_k {
                best_k = s;
            }
        }
        score += w * best_k;
    }
    score
}

fn score_grid(onset: &[f32], frame_rate: f32, bpm: f32) -> f32 {
    let beat = (60.0 / bpm) * frame_rate;
    let mut best = 0.0f32;
    let max_phase = beat.ceil() as usize;
    for p in 0..max_phase {
        let mut s = 0.0f32;
        let mut k = 0.0f32;
        loop {
            let idx = (p as f32 + k * beat).round() as usize;
            if idx >= onset.len() {
                break;
            }
            let local =
                onset[idx]
                    .max(if idx > 0 { onset[idx - 1] * 0.65 } else { 0.0 })
                    .max(if idx + 1 < onset.len() {
                        onset[idx + 1] * 0.65
                    } else {
                        0.0
                    });
            s += local;
            k += 1.0;
        }
        if s > best {
            best = s;
        }
    }
    best
}

/// Analyze one file outside of a batch run (never cancelled)
pub fn analyze_file(path: &Path, config: &AnalyzerConfig) -> AnalyzerFileResult {
    analyze_file_stop(path, config, &waxlab_tag::StopToken::never())
}

pub fn analyze_file_stop(path: &Path, config: &AnalyzerConfig, stop: &waxlab_tag::StopToken) -> AnalyzerFileResult {
    if stop.is_stopped() {
        return AnalyzerFileResult {
            path: path.to_path_buf(),
            state: "cancelled".to_string(),
            bpm: None,
            key: None,
            camelot: None,
            open_key: None,
            standard_key: None,
            confidence: None,
            detected_genre: None,
            similarity_status: None,
            track_id: None,
            error: Some("Cancelled".to_string()),
        };
    }
    let (file_size, mtime_sec) = crate::similarity::identity::get_file_stat(path);
    let spec = crate::similarity::model_spec(config.use_discogs_effnet);

    // 1. Ultra-fast O(1) skip: unchanged (path, file_size, mtime_sec) with completed embedding
    //    Also skips when BPM/Key are enabled as long as overwrite is OFF and values already exist.
    if config.analyze_similarity
        && !config.force_reanalyze_similarity
        && !config.save_genre_from_model
        && (!config.analyze_bpm || !config.overwrite_bpm)
        && (!config.analyze_key || !config.overwrite_key)
    {
        if let Ok(Some((tid, bpm, key))) =
            crate::similarity::db::with_db(|db| Ok(db.try_fast_skip_unchanged(path, file_size, mtime_sec, spec)))
        {
            let bpm_ok = !config.analyze_bpm || (!config.overwrite_bpm && bpm.is_some());
            let key_ok = !config.analyze_key || (!config.overwrite_key && key.is_some());
            if bpm_ok && key_ok {
                return AnalyzerFileResult {
                    path: path.to_path_buf(),
                    state: "reused".to_string(),
                    bpm,
                    key,
                    camelot: None,
                    open_key: None,
                    standard_key: None,
                    confidence: None,
                    detected_genre: None,
                    similarity_status: Some("reused".to_string()),
                    track_id: Some(tid),
                    error: None,
                };
            }
        }
    }

    let fast_hash_opt = if config.analyze_similarity {
        crate::similarity::identity::compute_partial_fast_hash(path, file_size).ok()
    } else {
        None
    };
    let mut file_hash_opt: Option<String> = None;

    // 2. Fast pre-decode relink: try partial fast_hash first (192 KB) before full SHA-256
    if config.analyze_similarity
        && !config.force_reanalyze_similarity
        && !config.save_genre_from_model
        && (!config.analyze_bpm || !config.overwrite_bpm)
        && (!config.analyze_key || !config.overwrite_key)
    {
        let meta = crate::similarity::identity::read_track_metadata(path, 0.0);
        let bpm_ok = !config.analyze_bpm || (!config.overwrite_bpm && meta.bpm.is_some());
        let key_ok = !config.analyze_key || (!config.overwrite_key && meta.key.is_some());
        if bpm_ok && key_ok {
            let fast_h = fast_hash_opt.as_deref().unwrap_or("");
            if let Ok(Some(tid)) = crate::similarity::db::with_db(|db| {
                Ok(db
                    .try_reuse_by_fast_or_file_hash(path, fast_h, "", file_size, mtime_sec, &meta, spec)
                    .filter(|tid| db.track_has_energy(tid)))
            }) {
                return AnalyzerFileResult {
                    path: path.to_path_buf(),
                    state: "reused".to_string(),
                    bpm: meta.bpm,
                    key: meta.key,
                    camelot: None,
                    open_key: None,
                    standard_key: None,
                    confidence: None,
                    detected_genre: None,
                    similarity_status: Some("reused".to_string()),
                    track_id: Some(tid),
                    error: None,
                };
            }
            let fhash = crate::similarity::identity::compute_file_hash(path).ok();
            if let Ok(Some(tid)) = crate::similarity::db::with_db(|db| {
                Ok(db
                    .try_reuse_by_fast_or_file_hash(
                        path,
                        "",
                        fhash.as_deref().unwrap_or(""),
                        file_size,
                        mtime_sec,
                        &meta,
                        spec,
                    )
                    .filter(|tid| db.track_has_energy(tid)))
            }) {
                return AnalyzerFileResult {
                    path: path.to_path_buf(),
                    state: "reused".to_string(),
                    bpm: meta.bpm,
                    key: meta.key,
                    camelot: None,
                    open_key: None,
                    standard_key: None,
                    confidence: None,
                    detected_genre: None,
                    similarity_status: Some("reused".to_string()),
                    track_id: Some(tid),
                    error: None,
                };
            }
            file_hash_opt = fhash;
        }
    }

    let samples = match decode_mono_22k(path, stop) {
        Ok(s) => s,
        Err(e) => {
            return AnalyzerFileResult {
                path: path.to_path_buf(),
                state: "failed".to_string(),
                bpm: None,
                key: None,
                camelot: None,
                open_key: None,
                standard_key: None,
                confidence: None,
                detected_genre: None,
                similarity_status: None,
                track_id: None,
                error: Some(e.to_string()),
            };
        }
    };

    if stop.is_stopped() {
        return AnalyzerFileResult {
            path: path.to_path_buf(),
            state: "cancelled".to_string(),
            bpm: None,
            key: None,
            camelot: None,
            open_key: None,
            standard_key: None,
            confidence: None,
            detected_genre: None,
            similarity_status: None,
            track_id: None,
            error: Some("Cancelled".to_string()),
        };
    }

    let bpm = if config.analyze_bpm {
        detect_bpm(&samples, config.round_bpm)
    } else {
        None
    };

    let mut standard_key = None;
    let mut camelot = None;
    let mut open_key = None;
    let mut chosen_key = None;
    let mut confidence = None;

    if config.analyze_key {
        match detect_key_skey(&samples) {
            Ok((idx, conf)) => {
                let km = &KEY_MAP[idx];
                standard_key = Some(km.standard.to_string());
                camelot = Some(km.camelot.to_string());
                open_key = Some(km.open_key.to_string());
                chosen_key = Some(match config.key_format.as_str() {
                    "openkey" => km.open_key.to_string(),
                    "standard" => km.standard.to_string(),
                    _ => km.camelot.to_string(),
                });
                confidence = Some(conf.round());
            }
            Err(e) => {
                return AnalyzerFileResult {
                    path: path.to_path_buf(),
                    state: "failed".to_string(),
                    bpm,
                    key: None,
                    camelot: None,
                    open_key: None,
                    standard_key: None,
                    confidence: None,
                    detected_genre: None,
                    similarity_status: None,
                    track_id: None,
                    error: Some(e.to_string()),
                };
            }
        }
    }

    let mut wrote_any = false;
    if !config.dry_run && (bpm.is_some() || chosen_key.is_some()) {
        match Tag::load_file(path, true) {
            Ok(mut tag_file) => {
                let t = tag_file.tag_mut();
                if let Some(b) = bpm {
                    let bpm_str = if (b - b.round()).abs() < 0.05 {
                        format!("{}", b.round() as i32)
                    } else {
                        format!("{b:.1}")
                    };
                    t.set_field(Field::BPM, vec![bpm_str], config.overwrite_bpm);
                    wrote_any = true;
                }
                if let Some(ref k) = chosen_key {
                    t.set_field(Field::Key, vec![k.clone()], config.overwrite_key);
                    wrote_any = true;
                }
                if wrote_any {
                    if let Err(e) = tag_file.tag_mut().save_file(path) {
                        return AnalyzerFileResult {
                            path: path.to_path_buf(),
                            state: "failed".to_string(),
                            bpm,
                            key: chosen_key,
                            camelot,
                            open_key,
                            standard_key,
                            confidence,
                            detected_genre: None,
                            similarity_status: None,
                            track_id: None,
                            error: Some(format!("Failed saving tags: {e}")),
                        };
                    }
                    // BPM/Key changed on disk: refresh Library/Playlists/Tag cache right away
                    // (when similarity is off nothing else would touch the DB row).
                    let _ = crate::similarity::db::with_db(|db| {
                        db.on_track_tags_updated(path);
                        Ok(())
                    });
                }
            }
            Err(e) => {
                return AnalyzerFileResult {
                    path: path.to_path_buf(),
                    state: "failed".to_string(),
                    bpm,
                    key: chosen_key,
                    camelot,
                    open_key,
                    standard_key,
                    confidence,
                    detected_genre: None,
                    similarity_status: None,
                    track_id: None,
                    error: Some(format!("Failed opening tags: {e}")),
                };
            }
        }
    }

    let mut similarity_status: Option<String> = None;
    let mut track_id: Option<String> = None;
    let mut written_genre: Option<String> = None;

    if config.analyze_similarity {
        let (file_size, mtime_sec, fast_h, fhash) = if wrote_any {
            let (sz, mt) = crate::similarity::identity::get_file_stat(path);
            let fh = crate::similarity::identity::compute_partial_fast_hash(path, sz).unwrap_or_default();
            let full_h = crate::similarity::identity::compute_file_hash(path).unwrap_or_default();
            (sz, mt, fh, full_h)
        } else {
            let full_h = file_hash_opt
                .unwrap_or_else(|| crate::similarity::identity::compute_file_hash(path).unwrap_or_default());
            (file_size, mtime_sec, fast_hash_opt.unwrap_or_default(), full_h)
        };
        let duration_sec = samples.len() as f32 / SAMPLE_RATE as f32;
        let decoded_hash = crate::similarity::identity::compute_decoded_audio_hash(&samples);
        let fp = crate::similarity::identity::compute_acoustic_fingerprint(&samples, SAMPLE_RATE);
        let energy = crate::similarity::embedding::compute_energy_score(&samples);
        let mut meta = crate::similarity::identity::read_track_metadata(path, duration_sec);
        if bpm.is_some() {
            meta.bpm = bpm;
        }
        if camelot.is_some() {
            meta.key = camelot.clone();
        } else if chosen_key.is_some() {
            meta.key = chosen_key.clone();
        }

        let force = config.force_reanalyze_similarity;
        let sim_res = crate::similarity::db::with_db(|db| {
            let (tid, has_emb) = db.resolve_identity(
                path,
                file_size,
                mtime_sec,
                &fast_h,
                &fhash,
                &decoded_hash,
                &fp,
                &meta,
                energy,
                spec,
            )?;
            let mut top_styles_for_genre: Vec<crate::similarity::effnet::EffnetStyleScore> = Vec::new();
            let mut genre_written: Option<String> = None;
            let need_styles_for_genre = config.save_genre_from_model && !config.dry_run && spec.is_effnet;
            let cached_styles = if need_styles_for_genre && has_emb && !force {
                db.get_effnet_styles(&tid)
                    .and_then(|s| serde_json::from_str::<Vec<crate::similarity::effnet::EffnetStyleScore>>(&s).ok())
            } else {
                None
            };

            let status = if !has_emb || force || (need_styles_for_genre && cached_styles.is_none()) {
                let (emb, top_styles) = if spec.is_effnet {
                    let out = crate::similarity::effnet::extract_effnet_full(&samples, SAMPLE_RATE)?;
                    (out.embedding, out.top_styles)
                } else {
                    (
                        crate::similarity::embedding::extract_embedding(&samples, SAMPLE_RATE),
                        Vec::new(),
                    )
                };
                if !top_styles.is_empty() {
                    if let Ok(sj) = serde_json::to_string(&top_styles) {
                        db.update_effnet_styles(&tid, &sj);
                    }
                    top_styles_for_genre = top_styles;
                }
                if !has_emb || force {
                    let emb_path = crate::similarity::embedding::save_embedding_atomic(
                        &db.base_dir,
                        spec.name,
                        spec.version,
                        &tid,
                        &emb,
                    )?;
                    db.record_analysis(&tid, &decoded_hash, &emb_path, spec)?;
                    "computed".to_string()
                } else {
                    "reused".to_string()
                }
            } else {
                if let Some(cs) = cached_styles {
                    top_styles_for_genre = cs;
                }
                "reused".to_string()
            };

            if need_styles_for_genre {
                info!(
                    "Analyzer genre check for {}: styles_count={}, overwrite_genre={}",
                    path.display(),
                    top_styles_for_genre.len(),
                    config.overwrite_genre
                );
            }
            if need_styles_for_genre && !top_styles_for_genre.is_empty() {
                let raw_style = &top_styles_for_genre[0].style;
                let detected_genre = raw_style.split("---").last().unwrap_or(raw_style).trim().to_string();
                if !detected_genre.is_empty() {
                    match Tag::load_file(path, true) {
                        Ok(mut tag_file) => {
                            tag_file.tag_mut().set_field(
                                Field::Genre,
                                vec![detected_genre.clone()],
                                config.overwrite_genre,
                            );
                            if let Err(e) = tag_file.tag_mut().save_file(path) {
                                warn!("Failed saving model genre for {}: {e}", path.display());
                            } else {
                                info!("Analyzer saved model genre '{}' to {}", detected_genre, path.display());
                                db.on_track_tags_updated(path);
                                genre_written = Some(detected_genre);
                            }
                        }
                        Err(e) => {
                            warn!("Failed loading tag for model genre {}: {e}", path.display());
                        }
                    }
                }
            }
            db.save_atomic()?;
            Ok((tid, status, genre_written))
        });

        match sim_res {
            Ok((tid, status, gw)) => {
                track_id = Some(tid);
                similarity_status = Some(status);
                if gw.is_some() {
                    written_genre = gw;
                    wrote_any = true;
                }
            }
            Err(e) => {
                error!("Similarity analysis failed for {}: {e}", path.display());
                similarity_status = Some(format!("failed: {e}"));
            }
        }
    }

    let final_state = if !config.dry_run && wrote_any {
        "written"
    } else if similarity_status.as_deref() == Some("reused") && !config.analyze_bpm && !config.analyze_key {
        "reused"
    } else {
        "analyzed"
    };

    AnalyzerFileResult {
        path: path.to_path_buf(),
        state: final_state.to_string(),
        bpm,
        key: chosen_key,
        camelot,
        open_key,
        standard_key,
        confidence,
        detected_genre: written_genre,
        similarity_status,
        track_id,
        error: None,
    }
}

/// Calibration helper (read-only): `WL_ENERGY_LIST=<file with "path|genre|old_energy" lines>
/// cargo test -p waxlab-ui energy_calibration -- --ignored --nocapture`
#[cfg(test)]
mod energy_calibration {
    #[test]
    #[ignore]
    fn energy_calibration() {
        let Ok(list) = std::env::var("WL_ENERGY_LIST") else {
            return;
        };
        let text = std::fs::read_to_string(list).unwrap();
        let never = waxlab_tag::StopToken::never();
        for line in text.lines() {
            let mut it = line.split('|');
            let (Some(path), genre, old) = (it.next(), it.next().unwrap_or(""), it.next().unwrap_or("")) else {
                continue;
            };
            match super::decode_mono_22k(std::path::Path::new(path), &never) {
                Ok(samples) => {
                    let (db, punch, score) = crate::similarity::embedding::energy_components(&samples);
                    println!(
                        "E|{score:.3}|{db:.2}|{punch:.3}|{old}|{genre}|{}",
                        path.rsplit('/').next().unwrap_or(path)
                    );
                }
                Err(e) => println!("ERR|{path}|{e}"),
            }
        }
    }
}

// ---- Use case (task 3.9): the Analyzer batch job ----
//
// Events: `analyzerScanning {filesFound, currentDir}` (folder / playlist scan), `analyzerStart
// {files}`, `analyzerProgress {status}` per file, `analyzerDone {stopped, disconnected}`. Two files
// are analyzed at a time. On Stop the files in flight end at their next checkpoint (ffmpeg is
// killed) and are drained before `analyzerDone`, so nothing keeps writing after it. When the source
// folder disappears (drive unplugged) the run stops with `disconnected: true`.

/// Start a run; a running one is stopped and drained first (it can't release the model sessions
/// while the new run uses them)
pub fn start(
    ctx: &crate::AppContext,
    config: AnalyzerConfig,
    files: Option<Vec<PathBuf>>,
) -> tokio::task::JoinHandle<()> {
    let ticket = ctx
        .jobs
        .begin(crate::jobs::JobKind::Analyzer, crate::jobs::Policy::Restart);
    let ctx = ctx.clone();
    let done = AnalyzerEvent::AnalyzerDone {
        stopped: false,
        disconnected: false,
    };
    crate::jobs::spawn_guarded(ctx.events.clone(), "The analyzer", Some(done.into()), async move {
        match ticket {
            Ok(t) => run_with(ctx, t, config, files, analyze_file_stop).await,
            Err(e) => log::error!("analyzer: {e}"),
        }
    })
}

pub fn stop(ctx: &crate::AppContext) {
    info!("AnalyzerStop requested");
    ctx.jobs.stop(crate::jobs::JobKind::Analyzer);
}

/// The run, with the per-file analysis injectable (tests)
pub async fn run_with<W>(
    ctx: crate::AppContext,
    ticket: crate::jobs::Ticket,
    config: AnalyzerConfig,
    files: Option<Vec<PathBuf>>,
    analyze: W,
) where
    W: Fn(&Path, &AnalyzerConfig, &waxlab_tag::StopToken) -> AnalyzerFileResult + Send + Sync + 'static,
{
    let run = ticket.run().await;
    let token = run.token.clone();
    let events = ctx.events.clone();
    let list = match files {
        Some(f) => f,
        None => {
            crate::scan::scan_reporting(
                &events,
                crate::scan::ScanJob::Analyzer,
                config.path.clone(),
                config.subfolders,
                token.stop_token().clone(),
            )
            .await
        }
    };
    if token.is_stopped() {
        events.emit(
            AnalyzerEvent::AnalyzerDone {
                stopped: true,
                disconnected: false,
            }
            .into(),
        );
        return;
    }
    let total = list.len();
    info!(
        "AnalyzerStart: files={}, analyze_sim={}, effnet={}, save_genre={}, overwrite_genre={}, dry_run={}",
        total,
        config.analyze_similarity,
        config.use_discogs_effnet,
        config.save_genre_from_model,
        config.overwrite_genre,
        config.dry_run
    );
    events.emit(AnalyzerEvent::AnalyzerStart { files: total }.into());
    let keep_awake = crate::power::KeepAwake::start();

    let mut disconnected = false;
    let root = config.path.clone();
    let cfg = config.clone();
    let pool_events = events.clone();
    let out = crate::jobs::run_pool(
        list,
        2,
        &token,
        move |file: PathBuf, t| analyze(&file, &cfg, t.stop_token()),
        |status| {
            // Files cut short by the Stop are not results
            if !(token.is_stopped() && status.state == "cancelled") {
                events.emit(AnalyzerEvent::AnalyzerProgress { status }.into());
            }
            if !token.is_stopped() && root.as_ref().is_some_and(|r| !r.exists()) {
                disconnected = true;
                token.stop();
            }
        },
    )
    .await;
    crate::jobs::report_panicked(&pool_events, "The analyzer", &out);

    let was_stopped = token.is_stopped();
    if config.analyze_similarity && !was_stopped {
        let _ = tokio::task::spawn_blocking(crate::similarity::search::rebuild_index).await;
    }
    drop(keep_awake);
    release_skey_session();
    crate::similarity::effnet::release_effnet_session();
    events.emit(
        AnalyzerEvent::AnalyzerDone {
            stopped: was_stopped,
            disconnected,
        }
        .into(),
    );
    drop(run);
}
