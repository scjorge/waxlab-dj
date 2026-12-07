// Moved from waxlab-ui (refactor 3.8-3.12)

use anyhow::{anyhow, Error};
use ort::session::Session;
use ort::value::Tensor;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use ts_rs::TS;
use waxlab_tag::{Field, Tag, TagImpl};

const SKEY_MODEL_BYTES: &[u8] = include_bytes!("../assets/skey.onnx");
const SAMPLE_RATE: usize = 22050;

mod bpm;
use bpm::detect_bpm;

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

/// Sets `field` to `value` unless the file already has a value and `overwrite` is off, or it
/// already holds exactly this value. True when the tag changed and the file must be saved.
fn set_tag(t: &mut dyn TagImpl, field: Field, value: String, overwrite: bool) -> bool {
    let current = t.get_field(field.clone()).unwrap_or_default();
    let has_value = current.iter().any(|v| !v.trim().is_empty());
    if (has_value && !overwrite) || current == [value.as_str()] {
        return false;
    }
    t.set_field(field, vec![value], true);
    true
}

/// How long decoding a file of `file_size` bytes may take before it counts as hung: 35 s, plus
/// 1 s per 2 MB so a long DJ mix on a slow drive still finishes, at most 15 minutes.
fn decode_deadline(file_size: u64) -> std::time::Duration {
    let secs = 35 + file_size / (2 * 1024 * 1024);
    std::time::Duration::from_secs(secs.min(15 * 60))
}

/// Decode any audio file to 22050 Hz mono f32 PCM via ffmpeg, within `decode_deadline`.
fn decode_mono_22k(path: &Path, stop: &waxlab_tag::StopToken) -> Result<Vec<f32>, Error> {
    use std::time::Instant;
    let limit = decode_deadline(std::fs::metadata(path).map(|m| m.len()).unwrap_or(0));
    let deadline = Instant::now() + limit;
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
            return Err(anyhow!("ffmpeg decode timeout (>{}s)", limit.as_secs()))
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
    let (mut bpm_written, mut key_written) = (false, false);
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
                    bpm_written = set_tag(&mut **t, Field::BPM, bpm_str, config.overwrite_bpm);
                }
                if let Some(ref k) = chosen_key {
                    key_written = set_tag(&mut **t, Field::Key, k.clone(), config.overwrite_key);
                }
                wrote_any = bpm_written || key_written;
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
        // The library shows what the file says: a detected value only where it was written or
        // the file had none (A9)
        if bpm.is_some() && (bpm_written || meta.bpm.is_none()) {
            meta.bpm = bpm;
        }
        if key_written || meta.key.is_none() {
            if camelot.is_some() {
                meta.key = camelot.clone();
            } else if chosen_key.is_some() {
                meta.key = chosen_key.clone();
            }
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
            db.save_wave_of(&tid, &samples);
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
                            let changed = set_tag(
                                &mut **tag_file.tag_mut(),
                                Field::Genre,
                                detected_genre.clone(),
                                config.overwrite_genre,
                            );
                            // When the file keeps its genre there is nothing to save
                            if changed {
                                if let Err(e) = tag_file.tag_mut().save_file(path) {
                                    warn!("Failed saving model genre for {}: {e}", path.display());
                                } else {
                                    info!("Analyzer saved model genre '{}' to {}", detected_genre, path.display());
                                    db.on_track_tags_updated(path);
                                    genre_written = Some(detected_genre);
                                }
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
mod tests {
    use super::decode_deadline;
    use std::time::Duration;

    /// A long DJ mix (here 300 MB) gets more than the 35 s a single track needs, but a hung
    /// decode is still stopped after 15 minutes.
    #[test]
    fn the_decode_deadline_grows_with_the_file_up_to_a_cap() {
        assert_eq!(decode_deadline(10 * 1024 * 1024), Duration::from_secs(40));
        assert_eq!(decode_deadline(300 * 1024 * 1024), Duration::from_secs(185));
        assert_eq!(decode_deadline(u64::MAX), Duration::from_secs(900));
    }
}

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
    let request = serde_json::json!({ "config": &config, "files": &files });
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
    let log = crate::tooljobs::JobLog::begin(&ctx.tool_jobs, crate::tooljobs::ToolKind::Analyzer, &request);
    let list = log.remaining(list);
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
    log.set_total(total);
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
            log.analyzer(ctx.fs.as_ref(), &status);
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
    log.finish(was_stopped);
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
