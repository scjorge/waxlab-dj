// Moved from waxlab-ui (refactor 3.8-3.12)

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use anyhow::{anyhow, Error};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use waxlab_shared::Settings;

mod inference;
pub use inference::{active_provider_for_model, release_cached_session};

const STEM_SAMPLE_RATE: usize = 44100;

#[derive(Debug, Clone, Copy)]
pub enum StemArch {
    HTDemucs,
    MdxNet {
        n_fft: usize,
        hop: usize,
        dim_f: usize,
        dim_t: usize,
        compensate: f32,
        primary_stem: &'static str,
        secondary_stem: &'static str,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct StemModelSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub filename: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    pub stems: &'static [&'static str],
    pub arch: StemArch,
    pub primary_url: &'static str,
    pub fallback_url: &'static str,
}

pub const STEM_MODELS: &[StemModelSpec] = &[
    StemModelSpec {
        id: "htdemucs-4s-fp16",
        name: "HTDemucs v4 (4 Stems)",
        category: "4-stems",
        description: "4 stems equilibrado (Drums, Bass, Other, Vocals)",
        filename: "htdemucs_fp16weights.onnx",
        bytes: 165_612_636,
        sha256: "d05c269d0178d2a72ad484b10b11dd370193fc923201c3b27a99f848745db70a",
        stems: &["drums", "bass", "other", "vocals"],
        arch: StemArch::HTDemucs,
        primary_url: "https://github.com/scjorge/waxlab-dj/releases/download/models-v1/htdemucs_fp16weights.onnx",
        fallback_url: "https://huggingface.co/StemSplitio/htdemucs-onnx/resolve/main/htdemucs_fp16weights.onnx",
    },
    StemModelSpec {
        id: "uvr-mdx-voc-ft",
        name: "UVR MDX-Net Voc FT (Vocal Pro)",
        category: "2-stems-vocal",
        description: "2 stems rápido focado em Acapella limpa (Vocals / Instrumental)",
        filename: "UVR-MDX-NET-Voc_FT.onnx",
        bytes: 66_762_490,
        sha256: "534b2070fcc7df514b13ef660dc8cbb328679c2374d04354a5c42bb14ecce111",
        stems: &["vocals", "instrumental"],
        arch: StemArch::MdxNet {
            n_fft: 7680,
            hop: 1024,
            dim_f: 3072,
            dim_t: 256,
            compensate: 1.021,
            primary_stem: "vocals",
            secondary_stem: "instrumental",
        },
        primary_url: "https://github.com/scjorge/waxlab-dj/releases/download/models-v1/UVR-MDX-NET-Voc_FT.onnx",
        fallback_url: "https://huggingface.co/aaatmy/uvr-mdx-net-onnx/resolve/main/UVR-MDX-NET-Voc_FT.onnx",
    },
    StemModelSpec {
        id: "uvr-mdx-inst-hq4",
        name: "UVR MDX-Net Inst HQ 4 (Instrumental Pro)",
        category: "2-stems-inst",
        description: "2 stems rápido focado em Instrumental limpo (Instrumental / Vocals)",
        filename: "UVR-MDX-NET-Inst_HQ_4.onnx",
        bytes: 59_074_342,
        sha256: "3c4b5b9b05090fdf238f38ba5046813982d50e2a652e9cb3324ea79720c3c9c8",
        stems: &["instrumental", "vocals"],
        arch: StemArch::MdxNet {
            n_fft: 5120,
            hop: 1024,
            dim_f: 2560,
            dim_t: 256,
            compensate: 1.019,
            primary_stem: "instrumental",
            secondary_stem: "vocals",
        },
        primary_url: "https://github.com/scjorge/waxlab-dj/releases/download/models-v1/UVR-MDX-NET-Inst_HQ_4.onnx",
        fallback_url: "https://huggingface.co/aaatmy/uvr-mdx-net-onnx/resolve/main/UVR-MDX-NET-Inst_HQ_4.onnx",
    },
];

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct StemModelInfo {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub filename: String,
    pub bytes: u64,
    pub stems: Vec<String>,
    pub downloaded: bool,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct StemFileOutput {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StemProgress {
    pub stage: String,
    pub progress: f32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Default)]
struct StemsCancels(Mutex<HashMap<String, Arc<AtomicBool>>>);

fn register_cancel(ctx: &crate::AppContext, job_id: &str) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = ctx.state::<StemsCancels>().0.lock() {
        map.insert(job_id.to_string(), flag.clone());
    }
    flag
}

pub fn cancel_job(ctx: &crate::AppContext, job_id: &str) {
    if let Ok(map) = ctx.state::<StemsCancels>().0.lock() {
        if let Some(flag) = map.get(job_id) {
            flag.store(true, Ordering::SeqCst);
        }
    }
}

fn finish_job_cancel(ctx: &crate::AppContext, job_id: &str) {
    if let Ok(mut map) = ctx.state::<StemsCancels>().0.lock() {
        map.remove(job_id);
    }
}

pub fn find_model(model_id: &str) -> Result<&'static StemModelSpec, Error> {
    STEM_MODELS
        .iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| anyhow!("Unknown stem model: {model_id}"))
}

pub fn models_dir() -> Result<PathBuf, Error> {
    let dir = Settings::get_folder()?.join("models");
    waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
    Ok(dir)
}

pub fn stems_cache_dir() -> Result<PathBuf, Error> {
    let dir = Settings::get_folder()?.join("stems_cache");
    waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
    Ok(dir)
}

fn is_model_present(spec: &StemModelSpec) -> bool {
    let Ok(dir) = models_dir() else { return false };
    let path = dir.join(spec.filename);
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    meta.is_file() && meta.len() == spec.bytes
}

pub fn list_models() -> Vec<StemModelInfo> {
    STEM_MODELS
        .iter()
        .map(|m| StemModelInfo {
            id: m.id.to_string(),
            name: m.name.to_string(),
            category: m.category.to_string(),
            description: m.description.to_string(),
            filename: m.filename.to_string(),
            bytes: m.bytes,
            stems: m.stems.iter().map(|s| (*s).to_string()).collect(),
            downloaded: is_model_present(m),
        })
        .collect()
}

pub fn cache_dir_for(audio_path: &Path, model_id: &str) -> Result<PathBuf, Error> {
    let canon = dunce::canonicalize(audio_path).unwrap_or_else(|_| audio_path.to_path_buf());
    let meta = std::fs::metadata(audio_path)?;
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut hasher = Sha256::new();
    hasher.update(canon.to_string_lossy().as_bytes());
    hasher.update(size.to_le_bytes());
    hasher.update(mtime.to_le_bytes());
    let hex = format!("{:x}", hasher.finalize());
    let short_hash = &hex[..16];
    Ok(stems_cache_dir()?.join(format!("{short_hash}_{model_id}")))
}

/// The stems of a file already in the cache (all of them, complete), or None
pub fn check_cache(audio_path: &Path, model_id: &str) -> Result<Option<Vec<StemFileOutput>>, Error> {
    cached_stems(audio_path, find_model(model_id)?)
}

fn cached_stems(audio_path: &Path, spec: &StemModelSpec) -> Result<Option<Vec<StemFileOutput>>, Error> {
    let model_id = spec.id;
    if !audio_path.is_file() {
        return Ok(None);
    }
    let dir = cache_dir_for(audio_path, model_id)?;
    if !dir.is_dir() {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(spec.stems.len());
    for stem in spec.stems {
        let wav_path = dir.join(format!("{stem}.wav"));
        let Ok(meta) = std::fs::metadata(&wav_path) else {
            return Ok(None);
        };
        if !meta.is_file() || meta.len() < 44 {
            return Ok(None);
        }
        out.push(StemFileOutput {
            name: (*stem).to_string(),
            path: wav_path.to_string_lossy().to_string(),
        });
    }
    Ok(Some(out))
}

fn sha256_file_hex(path: &Path) -> Result<String, Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn download_with_verify(
    url: &str,
    dest: &Path,
    expected_sha256: &str,
    expected_bytes: u64,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(StemProgress),
) -> Result<(), Error> {
    if cancel.load(Ordering::SeqCst) {
        return Err(anyhow!("Cancelled"));
    }
    let client = reqwest::blocking::Client::builder()
        .user_agent("WaxLabDJ/0.1")
        .timeout(Duration::from_secs(600))
        .build()?;
    let mut resp = client.get(url).send()?.error_for_status()?;
    let total = resp.content_length().unwrap_or(expected_bytes);

    // Downloaded into a waxlab-fs temp, swapped in only once complete and SHA-256 verified
    waxlab_fs::write_via_temp(waxlab_fs::real(), dest, |tmp| -> Result<(), Error> {
        let mut out = OpenOptions::new().write(true).create_new(true).open(tmp)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut downloaded: u64 = 0;
        let mut last_emit = Instant::now() - Duration::from_secs(1);

        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(anyhow!("Cancelled"));
            }
            let n = resp.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            hasher.update(&buf[..n]);
            downloaded += n as u64;
            if last_emit.elapsed() >= Duration::from_millis(200) || downloaded >= total {
                last_emit = Instant::now();
                let pct = if total > 0 {
                    (downloaded as f32 / total as f32).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                on_progress(StemProgress {
                    stage: "downloading".to_string(),
                    progress: pct,
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                });
            }
        }
        out.sync_all()?;
        drop(out);

        let actual_sha = format!("{:x}", hasher.finalize());
        if actual_sha != expected_sha256 {
            return Err(anyhow!(
                "SHA-256 mismatch for {}: expected {}, got {}",
                dest.display(),
                expected_sha256,
                actual_sha
            ));
        }
        Ok(())
    })
}

pub fn ensure_model_downloaded(
    spec: &StemModelSpec,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(StemProgress),
) -> Result<PathBuf, Error> {
    let dest = models_dir()?.join(spec.filename);
    if let Ok(meta) = std::fs::metadata(&dest) {
        if meta.is_file() && meta.len() == spec.bytes {
            if let Ok(sha) = sha256_file_hex(&dest) {
                if sha == spec.sha256 {
                    return Ok(dest);
                }
            }
            warn!("Cached model {} failed SHA-256 check, re-downloading", spec.filename);
            let _ = waxlab_fs::delete_permanently(waxlab_fs::real(), &dest);
        }
    }

    on_progress(StemProgress {
        stage: "downloading".to_string(),
        progress: 0.0,
        downloaded_bytes: 0,
        total_bytes: spec.bytes,
    });

    info!(
        "Downloading stem model {} from primary URL: {}",
        spec.filename, spec.primary_url
    );
    match download_with_verify(spec.primary_url, &dest, spec.sha256, spec.bytes, cancel, on_progress) {
        Ok(()) => return Ok(dest),
        Err(e) => {
            if cancel.load(Ordering::SeqCst) {
                return Err(e);
            }
            warn!(
                "Primary download failed for {}: {}. Trying fallback URL...",
                spec.filename, e
            );
        }
    }

    info!(
        "Downloading stem model {} from fallback URL: {}",
        spec.filename, spec.fallback_url
    );
    download_with_verify(spec.fallback_url, &dest, spec.sha256, spec.bytes, cancel, on_progress)?;
    Ok(dest)
}

fn decode_stereo_44k1(path: &Path) -> Result<[Vec<f32>; 2], Error> {
    let deadline = Instant::now() + Duration::from_secs(120);
    let cancel = || Instant::now() >= deadline;
    let ctl = waxlab_media::Control {
        cancel: Some(&cancel),
        progress: None,
    };
    let job = waxlab_media::FfmpegJob::new()
        .input(path)
        .args(["-vn", "-ac", "2", "-ar", "44100", "-f", "f32le"]);
    let out_bytes = match waxlab_media::capture(&job, &ctl) {
        Ok(b) => b,
        Err(waxlab_media::MediaError::Cancelled) => return Err(anyhow!("ffmpeg decode timeout (>120s)")),
        Err(e) => return Err(anyhow!("ffmpeg decode failed: {e}")),
    };

    let n_frames = out_bytes.len() / 8;
    if n_frames == 0 {
        return Err(anyhow!("Decoded audio is empty"));
    }

    let mut left = Vec::with_capacity(n_frames);
    let mut right = Vec::with_capacity(n_frames);
    for frame in out_bytes.chunks_exact(8) {
        left.push(f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]));
        right.push(f32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]));
    }
    Ok([left, right])
}

fn write_stereo_wav_atomic(path: &Path, left: &[f32], right: &[f32]) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        waxlab_fs::create_dir_all(waxlab_fs::real(), parent)?;
    }
    waxlab_fs::write_via_temp(waxlab_fs::real(), path, |tmp| -> Result<(), Error> {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: STEM_SAMPLE_RATE as u32,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(tmp, spec)?;
        let n = left.len().min(right.len());
        for i in 0..n {
            let l = (left[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
            let r = (right[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
            writer.write_sample(l)?;
            writer.write_sample(r)?;
        }
        writer.finalize()?;
        Ok(())
    })
}

/// Separate a file with a model into stems in the cache (`force`: even when they're cached)
pub fn separate_track(
    audio_path: &Path,
    model_id: &str,
    force: bool,
    cancel: &AtomicBool,
    on_progress: impl FnMut(StemProgress),
) -> Result<Vec<StemFileOutput>, Error> {
    separate_track_with(
        audio_path,
        find_model(model_id)?,
        force,
        cancel,
        on_progress,
        inference::infer,
    )
}

/// The separated stems of a decoded mix
pub type Stems = Vec<(&'static str, [Vec<f32>; 2])>;

/// `separate_track` with the model spec and the inference given (tests: a local model server and
/// a fake inference). Downloads the model if needed, decodes the file, separates it, and writes
/// every stem (each WAV swapped in whole) in the file's cache folder.
pub fn separate_track_with(
    audio_path: &Path,
    spec: &StemModelSpec,
    force: bool,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(StemProgress),
    infer: impl FnOnce(
        &StemModelSpec,
        &Path,
        &[Vec<f32>; 2],
        &AtomicBool,
        &mut dyn FnMut(StemProgress),
    ) -> Result<Stems, Error>,
) -> Result<Vec<StemFileOutput>, Error> {
    let model_id = spec.id;
    if !audio_path.is_file() {
        return Err(anyhow!("Audio file not found: {}", audio_path.display()));
    }

    if !force {
        if let Some(cached) = cached_stems(audio_path, spec)? {
            return Ok(cached);
        }
    }

    let model_path = ensure_model_downloaded(spec, cancel, &mut on_progress)?;
    if cancel.load(Ordering::SeqCst) {
        return Err(anyhow!("Cancelled"));
    }

    on_progress(StemProgress {
        stage: "decoding".to_string(),
        progress: 0.0,
        downloaded_bytes: 0,
        total_bytes: 0,
    });
    let mix = decode_stereo_44k1(audio_path)?;
    if cancel.load(Ordering::SeqCst) {
        return Err(anyhow!("Cancelled"));
    }

    on_progress(StemProgress {
        stage: "separating".to_string(),
        progress: 0.0,
        downloaded_bytes: 0,
        total_bytes: 0,
    });
    let stems = infer(spec, &model_path, &mix, cancel, &mut on_progress)?;

    if cancel.load(Ordering::SeqCst) {
        return Err(anyhow!("Cancelled"));
    }

    on_progress(StemProgress {
        stage: "saving".to_string(),
        progress: 1.0,
        downloaded_bytes: 0,
        total_bytes: 0,
    });

    let out_dir = cache_dir_for(audio_path, model_id)?;
    waxlab_fs::create_dir_all(waxlab_fs::real(), &out_dir)?;

    let mut result = Vec::with_capacity(stems.len());
    for (stem_name, [left, right]) in stems {
        let wav_path = out_dir.join(format!("{stem_name}.wav"));
        write_stereo_wav_atomic(&wav_path, &left, &right)?;
        result.push(StemFileOutput {
            name: stem_name.to_string(),
            path: wav_path.to_string_lossy().to_string(),
        });
    }

    Ok(result)
}

// ---- Use case (task 3.11): stem separation jobs ----
//
// Several separations can run at once (one per clip); each has its own `jobId` for progress and
// cancel. Events: `stemsStart`, `stemsProgress {stage, progress, downloadedBytes, totalBytes}`
// (on every stage change and at most every 250 ms), then `stemsDone {stems}` or
// `stemsError {cancelled, error}`.

/// Stems events. A separation job echoes `context` and `clipId` so the UI knows which view asked.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum StemsEvent {
    StemsModels {
        models: Vec<StemModelInfo>,
    },
    /// Stems already separated for a file and model
    #[serde(rename_all = "camelCase")]
    StemsCacheResult {
        path: PathBuf,
        model_id: String,
        ready: bool,
        stems: Vec<StemFileOutput>,
    },
    #[serde(rename_all = "camelCase")]
    StemsStart {
        job_id: String,
        path: PathBuf,
        model_id: String,
        context: Option<String>,
        clip_id: Option<String>,
    },
    /// On every stage change and at most every 250 ms
    #[serde(rename_all = "camelCase")]
    StemsProgress {
        job_id: String,
        context: Option<String>,
        clip_id: Option<String>,
        stage: String,
        progress: f32,
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    #[serde(rename_all = "camelCase")]
    StemsDone {
        job_id: String,
        path: PathBuf,
        model_id: String,
        context: Option<String>,
        clip_id: Option<String>,
        stems: Vec<StemFileOutput>,
    },
    #[serde(rename_all = "camelCase")]
    StemsError {
        job_id: String,
        context: Option<String>,
        clip_id: Option<String>,
        cancelled: bool,
        error: String,
    },
}

crate::event_value!(StemsEvent);

/// `stemsModels {models}`
pub fn models_reply() -> serde_json::Value {
    StemsEvent::StemsModels { models: list_models() }.into()
}

/// Stems already separated for this file and model: `stemsCacheResult {ready, stems}`
pub fn cache_reply(path: &Path, model_id: &str) -> serde_json::Value {
    let stems = check_cache(path, model_id).ok().flatten();
    StemsEvent::StemsCacheResult {
        path: path.to_path_buf(),
        model_id: model_id.to_string(),
        ready: stems.is_some(),
        stems: stems.unwrap_or_default(),
    }
    .into()
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct SeparateRequest {
    pub path: PathBuf,
    pub model_id: String,
    pub job_id: String,
    /// Echoed back so the UI knows which view asked
    #[serde(default)]
    pub context: Option<String>,
    #[serde(default)]
    pub clip_id: Option<String>,
    /// Separate again even when cached
    #[serde(default)]
    pub force: Option<bool>,
}

/// Start a separation in the background
pub fn separate(ctx: &crate::AppContext, req: SeparateRequest) -> tokio::task::JoinHandle<()> {
    separate_with(ctx, req, |path, model, force, cancel, on_progress| {
        separate_track(path, model, force, cancel, on_progress)
    })
}

/// [`separate`] with the separation itself injectable (tests)
pub fn separate_with<S>(ctx: &crate::AppContext, req: SeparateRequest, separate: S) -> tokio::task::JoinHandle<()>
where
    S: FnOnce(&Path, &str, bool, &AtomicBool, &mut dyn FnMut(StemProgress)) -> Result<Vec<StemFileOutput>, Error>
        + Send
        + 'static,
{
    let events = ctx.events.clone();
    let cancel = register_cancel(ctx, &req.job_id);
    let job_ctx = ctx.clone();
    events.emit(
        StemsEvent::StemsStart {
            job_id: req.job_id.clone(),
            path: req.path.clone(),
            model_id: req.model_id.clone(),
            context: req.context.clone(),
            clip_id: req.clip_id.clone(),
        }
        .into(),
    );
    // A bug during the separation still ends the job in the UI (5.5)
    let done = StemsEvent::StemsError {
        job_id: req.job_id.clone(),
        context: req.context.clone(),
        clip_id: req.clip_id.clone(),
        cancelled: false,
        error: "internal error (see the log)".to_string(),
    };
    crate::jobs::spawn_guarded(ctx.events.clone(), "Stem separation", Some(done.into()), async move {
        let keep_awake = crate::power::KeepAwake::start();
        let work_events = events.clone();
        let work_req = req.clone();
        let work_cancel = cancel.clone();
        let result = tokio::task::spawn_blocking(move || {
            let r = work_req;
            let mut last_sent = std::time::Instant::now() - std::time::Duration::from_secs(1);
            let mut last_stage = String::new();
            let mut on_progress = |p: StemProgress| {
                // Throttled, but always on a stage change / completion
                if p.stage != last_stage
                    || p.progress >= 1.0
                    || last_sent.elapsed() >= std::time::Duration::from_millis(250)
                {
                    last_sent = std::time::Instant::now();
                    last_stage = p.stage.clone();
                    work_events.emit(
                        StemsEvent::StemsProgress {
                            job_id: r.job_id.clone(),
                            context: r.context.clone(),
                            clip_id: r.clip_id.clone(),
                            stage: p.stage,
                            progress: p.progress,
                            downloaded_bytes: p.downloaded_bytes,
                            total_bytes: p.total_bytes,
                        }
                        .into(),
                    );
                }
            };
            separate(
                &r.path,
                &r.model_id,
                r.force.unwrap_or(false),
                &work_cancel,
                &mut on_progress,
            )
        })
        .await;
        drop(keep_awake);
        finish_job_cancel(&job_ctx, &req.job_id);
        release_cached_session();
        let cancelled = cancel.load(Ordering::SeqCst);
        let error = |cancelled: bool, error: String| {
            serde_json::Value::from(StemsEvent::StemsError {
                job_id: req.job_id.clone(),
                context: req.context.clone(),
                clip_id: req.clip_id.clone(),
                cancelled,
                error,
            })
        };
        events.emit(match result {
            Ok(Ok(stems)) => StemsEvent::StemsDone {
                job_id: req.job_id.clone(),
                path: req.path.clone(),
                model_id: req.model_id.clone(),
                context: req.context.clone(),
                clip_id: req.clip_id.clone(),
                stems,
            }
            .into(),
            Ok(Err(e)) => {
                if !cancelled {
                    error!("Stems separation failed ({}): {e}", req.model_id);
                }
                error(cancelled, e.to_string())
            }
            Err(e) => error(false, format!("Stems worker crashed: {e}")),
        });
    })
}
