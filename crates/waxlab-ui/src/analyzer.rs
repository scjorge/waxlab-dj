use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use anyhow::{anyhow, Error};
use ort::session::Session;
use ort::value::Tensor;
use serde::{Deserialize, Serialize};
use waxlab_tag::{Field, Tag};

const SKEY_MODEL_BYTES: &[u8] = include_bytes!("../assets/skey.onnx");
const SAMPLE_RATE: usize = 22050;

static SKEY_SESSION: OnceLock<Mutex<Session>> = OnceLock::new();

fn default_true() -> bool { true }
fn default_camelot() -> String { "camelot".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzerConfig {
    pub path: Option<PathBuf>,
    #[serde(default = "default_true")]
    pub subfolders: bool,
    #[serde(default = "default_true")]
    pub analyze_bpm: bool,
    #[serde(default = "default_true")]
    pub analyze_key: bool,
    #[serde(default = "default_camelot")]
    pub key_format: String,
    #[serde(default)]
    pub overwrite_bpm: bool,
    #[serde(default)]
    pub overwrite_key: bool,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default = "default_true")]
    pub round_bpm: bool,
}

#[derive(Debug, Clone, Serialize)]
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
    pub error: Option<String>,
}

/// Exact keyMap order from `musetric/skey-onnx/config.json`:
/// 0..11: A Maj .. G# Maj, 12..23: B min .. Bb min
struct KeyMapping {
    standard: &'static str,
    camelot: &'static str,
    open_key: &'static str,
}

const KEY_MAP: [KeyMapping; 24] = [
    KeyMapping { standard: "A",   camelot: "11B", open_key: "4d" },
    KeyMapping { standard: "Bb",  camelot: "6B",  open_key: "11d" },
    KeyMapping { standard: "B",   camelot: "1B",  open_key: "6d" },
    KeyMapping { standard: "C",   camelot: "8B",  open_key: "1d" },
    KeyMapping { standard: "C#",  camelot: "3B",  open_key: "8d" },
    KeyMapping { standard: "D",   camelot: "10B", open_key: "3d" },
    KeyMapping { standard: "Eb",  camelot: "5B",  open_key: "10d" },
    KeyMapping { standard: "E",   camelot: "12B", open_key: "5d" },
    KeyMapping { standard: "F",   camelot: "7B",  open_key: "12d" },
    KeyMapping { standard: "F#",  camelot: "2B",  open_key: "7d" },
    KeyMapping { standard: "G",   camelot: "9B",  open_key: "2d" },
    KeyMapping { standard: "Ab",  camelot: "4B",  open_key: "9d" },
    KeyMapping { standard: "Bm",  camelot: "10A", open_key: "3m" },
    KeyMapping { standard: "Cm",  camelot: "5A",  open_key: "10m" },
    KeyMapping { standard: "C#m", camelot: "12A", open_key: "5m" },
    KeyMapping { standard: "Dm",  camelot: "7A",  open_key: "12m" },
    KeyMapping { standard: "Ebm", camelot: "2A",  open_key: "7m" },
    KeyMapping { standard: "Em",  camelot: "9A",  open_key: "2m" },
    KeyMapping { standard: "Fm",  camelot: "4A",  open_key: "9m" },
    KeyMapping { standard: "F#m", camelot: "11A", open_key: "4m" },
    KeyMapping { standard: "Gm",  camelot: "6A",  open_key: "11m" },
    KeyMapping { standard: "Abm", camelot: "1A",  open_key: "6m" },
    KeyMapping { standard: "Am",  camelot: "8A",  open_key: "1m" },
    KeyMapping { standard: "Bbm", camelot: "3A",  open_key: "8m" },
];

fn get_session() -> Result<&'static Mutex<Session>, Error> {
    if let Some(s) = SKEY_SESSION.get() {
        return Ok(s);
    }
    let env = ort::init()
        .build()
        .map_err(|e| anyhow!("ORT init failed: {e}"))?;
    let session = Session::builder(&env)
        .map_err(|e| anyhow!("ORT builder failed: {e}"))?
        .commit_from_memory(SKEY_MODEL_BYTES)
        .map_err(|e| anyhow!("Failed loading skey.onnx: {e}"))?;
    let _ = SKEY_SESSION.set(Mutex::new(session));
    Ok(SKEY_SESSION.get().unwrap())
}

/// Decode any audio file to 22050 Hz mono f32 PCM via ffmpeg.
fn decode_mono_22k(path: &Path) -> Result<Vec<f32>, Error> {
    let ffmpeg = crate::find_ffmpeg().ok_or_else(|| anyhow!("ffmpeg not found"))?;
    let out = std::process::Command::new(ffmpeg)
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-vn", "-ac", "1", "-ar", "22050", "-f", "f32le", "pipe:1"])
        .output()?;
    if !out.status.success() || out.stdout.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(anyhow!(if err.is_empty() { "Failed decoding audio".to_string() } else { err }));
    }
    let samples: Vec<f32> = out.stdout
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
    let tensor = Tensor::from_array(([1usize, norm.len()], norm))
        .map_err(|e| anyhow!("Tensor creation failed: {e}"))?;
    let outputs = session.run(ort::inputs!["audio" => tensor])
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
    let session_mutex = get_session()?;
    let mut session = session_mutex.lock().map_err(|_| anyhow!("Session lock poisoned"))?;

    let min_len = SAMPLE_RATE * 4;
    if samples.len() < min_len {
        let probs = run_skey_window(&mut session, samples)?;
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
        if let Ok(probs) = run_skey_window(&mut session, win) {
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
            let local = onset[idx]
                .max(if idx > 0 { onset[idx - 1] * 0.65 } else { 0.0 })
                .max(if idx + 1 < onset.len() { onset[idx + 1] * 0.65 } else { 0.0 });
            s += local;
            k += 1.0;
        }
        if s > best {
            best = s;
        }
    }
    best
}

pub fn analyze_file(path: &Path, config: &AnalyzerConfig) -> AnalyzerFileResult {
    let samples = match decode_mono_22k(path) {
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
                error: Some(e.to_string()),
            };
        }
    };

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
                            error: Some(format!("Failed saving tags: {e}")),
                        };
                    }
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
                    error: Some(format!("Failed opening tags: {e}")),
                };
            }
        }
    }

    AnalyzerFileResult {
        path: path.to_path_buf(),
        state: if config.dry_run || !wrote_any { "analyzed".to_string() } else { "written".to_string() },
        bpm,
        key: chosen_key,
        camelot,
        open_key,
        standard_key,
        confidence,
        error: None,
    }
}
