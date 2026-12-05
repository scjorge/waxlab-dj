// Moved from waxlab-ui (refactor 3.8-3.12): legacy code, unwrap/expect cleanup is phase 5
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{HashMap, HashSet};
use std::f32::consts::PI;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, UNIX_EPOCH};

use anyhow::{anyhow, Error};
use ort::session::Session;
use ort::value::Tensor;
use rustfft::num_complex::Complex;
use rustfft::FftPlanner;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use waxlab_shared::Settings;

const STEM_SAMPLE_RATE: usize = 44100;
const HTDEMUCS_SEGMENT_SAMPLES: usize = 343_980; // 7.8s @ 44.1 kHz
const HTDEMUCS_SOURCES: [&str; 4] = ["drums", "bass", "other", "vocals"];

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

#[derive(Debug, Clone, Serialize)]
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

#[derive(Debug, Clone, Serialize)]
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

struct CachedSession {
    model_id: String,
    provider: &'static str,
    using_gpu: bool,
    session: Session,
}

static CACHED_SESSION: OnceLock<Mutex<Option<CachedSession>>> = OnceLock::new();
static FORCED_CPU_MODELS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn forced_cpu_models() -> &'static Mutex<HashSet<String>> {
    FORCED_CPU_MODELS.get_or_init(|| Mutex::new(HashSet::new()))
}

fn is_forced_cpu(model_id: &str) -> bool {
    forced_cpu_models()
        .lock()
        .map(|set| set.contains(model_id))
        .unwrap_or(false)
}

fn mark_forced_cpu(model_id: &str) {
    if let Ok(mut set) = forced_cpu_models().lock() {
        set.insert(model_id.to_string());
    }
}

pub fn active_provider_for_model(model_id: &str) -> Option<&'static str> {
    let lock = CACHED_SESSION.get()?;
    let guard = lock.lock().ok()?;
    guard
        .as_ref()
        .filter(|cached| cached.model_id == model_id)
        .map(|cached| cached.provider)
}

/// Cancel flags of the running separations, by job id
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

pub fn check_cache(audio_path: &Path, model_id: &str) -> Result<Option<Vec<StemFileOutput>>, Error> {
    let spec = find_model(model_id)?;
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

fn build_cpu_session(env: &ort::environment::Environment, model_path: &Path, threads: usize) -> Result<Session, Error> {
    Session::builder(env)
        .map_err(|e| anyhow!("ORT session builder failed: {e}"))?
        .with_intra_threads(threads)
        .map_err(|e| anyhow!("ORT intra threads failed: {e}"))?
        .with_auto_device(ort::session::builder::AutoDevicePolicy::PreferCPU)
        .map_err(|e| anyhow!("ORT PreferCPU policy failed: {e}"))?
        .with_execution_providers([ort::ep::CPU::default().build()])
        .map_err(|e| anyhow!("ORT CPU provider failed: {e}"))?
        .commit_from_file(model_path)
        .map_err(|e| anyhow!("Failed loading stem model {}: {e}", model_path.display()))
}

fn build_gpu_session(
    env: &ort::environment::Environment,
    model_id: &str,
    model_path: &Path,
    threads: usize,
) -> Result<(&'static str, Session), Error> {
    #[cfg(target_os = "macos")]
    {
        // Measured benchmark on Apple Silicon: CoreML (MLProgram) fragments HTDemucs into 112+
        // subgraphs (~789 MB cache, ~101s inference vs ~2.5s on CPU), so run HTDemucs on CPU on macOS
        // while still using DirectML (Windows) and CUDA (Linux) on desktop GPUs.
        if model_id == "htdemucs-4s-fp16" {
            return Err(anyhow!(
                "Skipping CoreML for HTDemucs on macOS (112+ subgraph fragmentation is ~40x slower than Apple Silicon CPU)"
            ));
        }
    }

    let mut builder = Session::builder(env)
        .map_err(|e| anyhow!("ORT session builder failed: {e}"))?
        .with_intra_threads(threads)
        .map_err(|e| anyhow!("ORT intra threads failed: {e}"))?
        .with_auto_device(ort::session::builder::AutoDevicePolicy::PreferCPU)
        .map_err(|e| anyhow!("ORT PreferCPU policy failed: {e}"))?;

    if matches!(find_model(model_id).map(|m| m.arch), Ok(StemArch::MdxNet { .. })) {
        builder = builder
            .with_dimension_override("batch_size", 1)
            .map_err(|e| anyhow!("ORT batch_size override failed: {e}"))?;
    }

    #[cfg(target_os = "macos")]
    {
        let mut coreml = ort::ep::CoreML::default()
            .with_model_format(ort::ep::coreml::ModelFormat::MLProgram)
            .with_compute_units(ort::ep::coreml::ComputeUnits::All);
        if let Ok(base) = models_dir() {
            let cache_dir = base.join("coreml_cache").join(model_id);
            if waxlab_fs::create_dir_all(waxlab_fs::real(), &cache_dir).is_ok() {
                coreml = coreml.with_model_cache_dir(cache_dir.to_string_lossy());
            }
        }
        let session = builder
            .with_execution_providers([coreml.build().error_on_failure(), ort::ep::CPU::default().build()])
            .map_err(|e| anyhow!("ORT CoreML provider failed: {e}"))?
            .commit_from_file(model_path)
            .map_err(|e| anyhow!("Failed loading stem model {} on CoreML: {e}", model_path.display()))?;
        return Ok(("CoreML (MLProgram)", session));
    }

    #[cfg(target_os = "windows")]
    {
        let _ = model_id;
        let dml = ort::ep::DirectML::default()
            .with_performance_preference(ort::ep::directml::PerformancePreference::HighPerformance)
            .with_device_filter(ort::ep::directml::DeviceFilter::Gpu)
            .build()
            .error_on_failure();
        let session = builder
            .with_parallel_execution(false)
            .map_err(|e| anyhow!("ORT DirectML parallel_execution failed: {e}"))?
            .with_memory_pattern(false)
            .map_err(|e| anyhow!("ORT DirectML memory_pattern failed: {e}"))?
            .with_execution_providers([dml, ort::ep::CPU::default().build()])
            .map_err(|e| anyhow!("ORT DirectML provider failed: {e}"))?
            .commit_from_file(model_path)
            .map_err(|e| anyhow!("Failed loading stem model {} on DirectML: {e}", model_path.display()))?;
        return Ok(("DirectML", session));
    }

    #[cfg(target_os = "linux")]
    {
        let _ = model_id;
        let cuda = ort::ep::CUDA::default()
            .with_conv_algorithm_search(ort::ep::cuda::ConvAlgorithmSearch::Heuristic)
            .build()
            .error_on_failure();
        let session = builder
            .with_execution_providers([cuda, ort::ep::CPU::default().build()])
            .map_err(|e| anyhow!("ORT CUDA provider failed: {e}"))?
            .commit_from_file(model_path)
            .map_err(|e| anyhow!("Failed loading stem model {} on CUDA: {e}", model_path.display()))?;
        return Ok(("CUDA", session));
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (builder, model_id, model_path);
        Err(anyhow!("No GPU execution provider configured for this platform"))
    }
}

fn load_session(model_id: &str, model_path: &Path) -> Result<CachedSession, Error> {
    let env = crate::analyzer::get_ort_env()?;
    let threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 8))
        .unwrap_or(4);

    if !is_forced_cpu(model_id) {
        match build_gpu_session(env, model_id, model_path, threads) {
            Ok((provider, session)) => {
                info!("Loaded stem model {model_id} using {provider}");
                return Ok(CachedSession {
                    model_id: model_id.to_string(),
                    provider,
                    using_gpu: true,
                    session,
                });
            }
            Err(gpu_err) => {
                warn!("GPU execution provider failed for stem model {model_id}: {gpu_err}. Falling back to CPU.");
                mark_forced_cpu(model_id);
            }
        }
    }

    let session = build_cpu_session(env, model_path, threads)?;
    info!("Loaded stem model {model_id} using CPU");
    Ok(CachedSession {
        model_id: model_id.to_string(),
        provider: "CPU",
        using_gpu: false,
        session,
    })
}

fn release_cached_session_inner() {
    if let Some(lock) = CACHED_SESSION.get() {
        if let Ok(mut guard) = lock.lock() {
            *guard = None;
        }
    }
}

pub fn release_cached_session() {
    release_cached_session_inner();
}

fn with_model_session<T>(
    model_id: &str,
    model_path: &Path,
    cancel: &AtomicBool,
    mut f: impl FnMut(&mut Session) -> Result<T, Error>,
) -> Result<T, Error> {
    let lock = CACHED_SESSION.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().map_err(|_| anyhow!("Stem ONNX session lock poisoned"))?;
    let need_load = match guard.as_ref() {
        Some(cached) => cached.model_id != model_id,
        None => true,
    };
    if need_load {
        *guard = None; // free previous model before loading the new one
        *guard = Some(load_session(model_id, model_path)?);
    }

    let first_attempt = {
        let cached = guard.as_mut().unwrap();
        let res = f(&mut cached.session);
        (res, cached.using_gpu)
    };

    match first_attempt {
        (Ok(val), _) => Ok(val),
        (Err(run_err), true) if !cancel.load(Ordering::SeqCst) => {
            warn!("GPU inference failed for stem model {model_id}: {run_err}. Falling back to CPU and retrying...");
            mark_forced_cpu(model_id);
            *guard = None;
            let env = crate::analyzer::get_ort_env()?;
            let threads = std::thread::available_parallelism()
                .map(|n| n.get().clamp(2, 8))
                .unwrap_or(4);
            let session = build_cpu_session(env, model_path, threads)?;
            info!("Loaded stem model {model_id} using CPU (fallback)");
            *guard = Some(CachedSession {
                model_id: model_id.to_string(),
                provider: "CPU",
                using_gpu: false,
                session,
            });
            let cached = guard.as_mut().unwrap();
            f(&mut cached.session)
        }
        (Err(err), _) => Err(err),
    }
}

fn make_htdemucs_window(n: usize, overlap: usize) -> Vec<f32> {
    let mut w = vec![1.0f32; n];
    if overlap > 1 && overlap * 2 <= n {
        let denom = (overlap - 1) as f32;
        for i in 0..overlap {
            let fade = i as f32 / denom;
            w[i] = fade;
            w[n - 1 - i] = fade;
        }
    }
    w
}

fn separate_htdemucs(
    mix: &[Vec<f32>; 2],
    session: &mut Session,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(StemProgress),
) -> Result<Vec<(&'static str, [Vec<f32>; 2])>, Error> {
    let total = mix[0].len();
    let n_samples = HTDEMUCS_SEGMENT_SAMPLES;
    let overlap = n_samples / 4;
    let stride = n_samples - overlap;
    let n_chunks = ((total + stride - 1) / stride).max(1);
    let base_window = make_htdemucs_window(n_samples, overlap);

    let mut stems_out: Vec<[Vec<f32>; 2]> = (0..4).map(|_| [vec![0.0f32; total], vec![0.0f32; total]]).collect();
    let mut weight = vec![0.0f32; total];

    let input_name = session
        .inputs()
        .first()
        .ok_or_else(|| anyhow!("HTDemucs model has no inputs"))?
        .name()
        .to_string();
    let output_name = session
        .outputs()
        .iter()
        .find(|o| o.name() == "stems")
        .or_else(|| session.outputs().first())
        .ok_or_else(|| anyhow!("HTDemucs model has no outputs"))?
        .name()
        .to_string();

    for i in 0..n_chunks {
        if cancel.load(Ordering::SeqCst) {
            return Err(anyhow!("Cancelled"));
        }
        let start = i * stride;
        let end = (start + n_samples).min(total);
        let clen = end - start;

        let mut input_data = vec![0.0f32; 2 * n_samples];
        input_data[..clen].copy_from_slice(&mix[0][start..end]);
        input_data[n_samples..n_samples + clen].copy_from_slice(&mix[1][start..end]);

        let tensor = Tensor::from_array(([1usize, 2, n_samples], input_data))
            .map_err(|e| anyhow!("HTDemucs tensor error: {e}"))?;
        let outputs = session
            .run(ort::inputs![input_name.as_str() => tensor])
            .map_err(|e| anyhow!("HTDemucs inference error: {e}"))?;
        let (_, stem_data) = outputs[output_name.as_str()]
            .try_extract_tensor::<f32>()
            .map_err(|e| anyhow!("HTDemucs output error: {e}"))?;

        if stem_data.len() < 4 * 2 * n_samples {
            return Err(anyhow!("Unexpected HTDemucs output len: {}", stem_data.len()));
        }

        let is_first = i == 0;
        let is_last = end == total;
        for k in 0..clen {
            let mut w = base_window[k];
            if is_first && k < overlap {
                w = 1.0;
            }
            if is_last && clen >= overlap && k >= clen - overlap {
                w = 1.0;
            }
            let pos = start + k;
            weight[pos] += w;
            for s in 0..4 {
                let l_idx = (s * 2) * n_samples + k;
                let r_idx = (s * 2 + 1) * n_samples + k;
                stems_out[s][0][pos] += stem_data[l_idx] * w;
                stems_out[s][1][pos] += stem_data[r_idx] * w;
            }
        }

        on_progress(StemProgress {
            stage: "separating".to_string(),
            progress: (i + 1) as f32 / n_chunks as f32,
            downloaded_bytes: 0,
            total_bytes: 0,
        });
    }

    for pos in 0..total {
        let inv_w = 1.0 / weight[pos].max(1e-8);
        for s in 0..4 {
            stems_out[s][0][pos] *= inv_w;
            stems_out[s][1][pos] *= inv_w;
        }
    }

    Ok(HTDEMUCS_SOURCES.into_iter().zip(stems_out).collect())
}

fn reflect_index(idx: isize, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let mut i = idx;
    let max_i = (len - 1) as isize;
    while i < 0 || i > max_i {
        if i < 0 {
            i = -i;
        }
        if i > max_i {
            i = 2 * max_i - i;
        }
    }
    i as usize
}

fn reflect_pad_1d(src: &[f32], pad: usize) -> Vec<f32> {
    let len = src.len();
    let mut out = Vec::with_capacity(len + 2 * pad);
    for i in 0..(len + 2 * pad) {
        let src_i = reflect_index(i as isize - pad as isize, len);
        out.push(src[src_i]);
    }
    out
}

fn mdx_stft_chunk(
    padded_l: &[f32],
    padded_r: &[f32],
    n_fft: usize,
    hop: usize,
    dim_f: usize,
    dim_t: usize,
    window: &[f32],
    fft_fwd: &dyn rustfft::Fft<f32>,
) -> Vec<f32> {
    let plane_size = dim_f * dim_t;
    let mut out = vec![0.0f32; 4 * plane_size];
    let mut buf_l = vec![Complex::new(0.0f32, 0.0f32); n_fft];
    let mut buf_r = vec![Complex::new(0.0f32, 0.0f32); n_fft];

    for t in 0..dim_t {
        let off = t * hop;
        for i in 0..n_fft {
            let w = window[i];
            buf_l[i] = Complex::new(padded_l[off + i] * w, 0.0);
            buf_r[i] = Complex::new(padded_r[off + i] * w, 0.0);
        }
        fft_fwd.process(&mut buf_l);
        fft_fwd.process(&mut buf_r);

        for f in 0..dim_f {
            let idx = f * dim_t + t;
            out[idx] = buf_l[f].re;
            out[plane_size + idx] = buf_l[f].im;
            out[2 * plane_size + idx] = buf_r[f].re;
            out[3 * plane_size + idx] = buf_r[f].im;
        }
    }
    out
}

fn mdx_istft_chunk(
    spec: &[f32],
    padded_len: usize,
    pad: usize,
    n_fft: usize,
    hop: usize,
    dim_f: usize,
    dim_t: usize,
    window: &[f32],
    fft_inv: &dyn rustfft::Fft<f32>,
) -> [Vec<f32>; 2] {
    let plane_size = dim_f * dim_t;
    let mut acc_l = vec![0.0f32; padded_len];
    let mut acc_r = vec![0.0f32; padded_len];
    let mut win_sq = vec![0.0f32; padded_len];
    let mut buf_l = vec![Complex::new(0.0f32, 0.0f32); n_fft];
    let mut buf_r = vec![Complex::new(0.0f32, 0.0f32); n_fft];
    let inv_n = 1.0 / (n_fft as f32);

    for t in 0..dim_t {
        buf_l.fill(Complex::new(0.0, 0.0));
        buf_r.fill(Complex::new(0.0, 0.0));

        for f in 0..dim_f {
            let idx = f * dim_t + t;
            let cl = Complex::new(spec[idx], spec[plane_size + idx]);
            let cr = Complex::new(spec[2 * plane_size + idx], spec[3 * plane_size + idx]);
            buf_l[f] = cl;
            buf_r[f] = cr;
            if f > 0 && f < n_fft / 2 {
                buf_l[n_fft - f] = cl.conj();
                buf_r[n_fft - f] = cr.conj();
            }
        }

        fft_inv.process(&mut buf_l);
        fft_inv.process(&mut buf_r);

        let off = t * hop;
        for i in 0..n_fft {
            let w = window[i];
            let pos = off + i;
            acc_l[pos] += buf_l[i].re * inv_n * w;
            acc_r[pos] += buf_r[i].re * inv_n * w;
            win_sq[pos] += w * w;
        }
    }

    let valid_end = padded_len - pad;
    let out_len = valid_end - pad;
    let mut out_l = Vec::with_capacity(out_len);
    let mut out_r = Vec::with_capacity(out_len);
    for pos in pad..valid_end {
        let norm = 1.0 / win_sq[pos].max(1e-8);
        out_l.push(acc_l[pos] * norm);
        out_r.push(acc_r[pos] * norm);
    }
    [out_l, out_r]
}

fn make_hann_periodic(n_fft: usize) -> Vec<f32> {
    (0..n_fft)
        .map(|n| 0.5 * (1.0 - (2.0 * PI * (n as f32) / (n_fft as f32)).cos()))
        .collect()
}

fn separate_mdx_net(
    mix: &[Vec<f32>; 2],
    session: &mut Session,
    n_fft: usize,
    hop: usize,
    dim_f: usize,
    dim_t: usize,
    compensate: f32,
    primary_stem: &'static str,
    secondary_stem: &'static str,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(StemProgress),
) -> Result<Vec<(&'static str, [Vec<f32>; 2])>, Error> {
    let total = mix[0].len();
    let chunk_size = hop * (dim_t - 1);
    let pad = n_fft / 2;
    let padded_len = chunk_size + n_fft;
    let overlap = chunk_size / 2;
    let stride = chunk_size - overlap;
    let n_chunks = ((total + stride - 1) / stride).max(1);

    let hann = make_hann_periodic(n_fft);
    let mut planner = FftPlanner::<f32>::new();
    let fft_fwd = planner.plan_fft_forward(n_fft);
    let fft_inv = planner.plan_fft_inverse(n_fft);
    let chunk_window = make_htdemucs_window(chunk_size, overlap);

    let input_name = session
        .inputs()
        .first()
        .ok_or_else(|| anyhow!("MDX-Net model has no inputs"))?
        .name()
        .to_string();
    let output_name = session
        .outputs()
        .first()
        .ok_or_else(|| anyhow!("MDX-Net model has no outputs"))?
        .name()
        .to_string();

    let mut primary_out = [vec![0.0f32; total], vec![0.0f32; total]];
    let mut weight = vec![0.0f32; total];

    for i in 0..n_chunks {
        if cancel.load(Ordering::SeqCst) {
            return Err(anyhow!("Cancelled"));
        }
        let start = i * stride;
        let end = (start + chunk_size).min(total);
        let clen = end - start;

        let mut chunk_l = vec![0.0f32; chunk_size];
        let mut chunk_r = vec![0.0f32; chunk_size];
        chunk_l[..clen].copy_from_slice(&mix[0][start..end]);
        chunk_r[..clen].copy_from_slice(&mix[1][start..end]);

        let padded_l = reflect_pad_1d(&chunk_l, pad);
        let padded_r = reflect_pad_1d(&chunk_r, pad);
        let stft_in = mdx_stft_chunk(&padded_l, &padded_r, n_fft, hop, dim_f, dim_t, &hann, fft_fwd.as_ref());

        let tensor =
            Tensor::from_array(([1usize, 4, dim_f, dim_t], stft_in)).map_err(|e| anyhow!("MDX tensor error: {e}"))?;
        let outputs = session
            .run(ort::inputs![input_name.as_str() => tensor])
            .map_err(|e| anyhow!("MDX inference error: {e}"))?;
        let (_, spec_out) = outputs[output_name.as_str()]
            .try_extract_tensor::<f32>()
            .map_err(|e| anyhow!("MDX output error: {e}"))?;

        if spec_out.len() < 4 * dim_f * dim_t {
            return Err(anyhow!("Unexpected MDX output len: {}", spec_out.len()));
        }

        let [pred_l, pred_r] = mdx_istft_chunk(
            spec_out,
            padded_len,
            pad,
            n_fft,
            hop,
            dim_f,
            dim_t,
            &hann,
            fft_inv.as_ref(),
        );

        let is_first = i == 0;
        let is_last = end == total;
        for k in 0..clen {
            let mut w = chunk_window[k];
            if is_first && k < overlap {
                w = 1.0;
            }
            if is_last && clen >= overlap && k >= clen - overlap {
                w = 1.0;
            }
            let pos = start + k;
            weight[pos] += w;
            primary_out[0][pos] += pred_l[k] * w;
            primary_out[1][pos] += pred_r[k] * w;
        }

        on_progress(StemProgress {
            stage: "separating".to_string(),
            progress: (i + 1) as f32 / n_chunks as f32,
            downloaded_bytes: 0,
            total_bytes: 0,
        });
    }

    let mut secondary_out = [vec![0.0f32; total], vec![0.0f32; total]];
    for pos in 0..total {
        let inv_w = 1.0 / weight[pos].max(1e-8);
        primary_out[0][pos] *= inv_w * compensate;
        primary_out[1][pos] *= inv_w * compensate;
        secondary_out[0][pos] = mix[0][pos] - primary_out[0][pos];
        secondary_out[1][pos] = mix[1][pos] - primary_out[1][pos];
    }

    Ok(vec![(primary_stem, primary_out), (secondary_stem, secondary_out)])
}

pub fn separate_track(
    audio_path: &Path,
    model_id: &str,
    force: bool,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(StemProgress),
) -> Result<Vec<StemFileOutput>, Error> {
    let spec = find_model(model_id)?;
    if !audio_path.is_file() {
        return Err(anyhow!("Audio file not found: {}", audio_path.display()));
    }

    if !force {
        if let Some(cached) = check_cache(audio_path, model_id)? {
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
    let stems = with_model_session(spec.id, &model_path, cancel, |session| match spec.arch {
        StemArch::HTDemucs => separate_htdemucs(&mix, session, cancel, &mut on_progress),
        StemArch::MdxNet {
            n_fft,
            hop,
            dim_f,
            dim_t,
            compensate,
            primary_stem,
            secondary_stem,
        } => separate_mdx_net(
            &mix,
            session,
            n_fft,
            hop,
            dim_f,
            dim_t,
            compensate,
            primary_stem,
            secondary_stem,
            cancel,
            &mut on_progress,
        ),
    })?;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mdx_stft_istft_roundtrip() {
        let n_fft = 5120usize;
        let hop = 1024usize;
        let dim_f = 2560usize;
        let dim_t = 256usize;
        let chunk_size = hop * (dim_t - 1);
        let pad = n_fft / 2;
        let padded_len = chunk_size + n_fft;

        let hann = make_hann_periodic(n_fft);
        let mut planner = FftPlanner::<f32>::new();
        let fft_fwd = planner.plan_fft_forward(n_fft);
        let fft_inv = planner.plan_fft_inverse(n_fft);

        // Low-frequency stereo sine well below Nyquist/dim_f cutoff
        let chunk_l: Vec<f32> = (0..chunk_size)
            .map(|i| 0.6 * (2.0 * PI * 440.0 * (i as f32) / 44100.0).sin())
            .collect();
        let chunk_r: Vec<f32> = (0..chunk_size)
            .map(|i| 0.4 * (2.0 * PI * 880.0 * (i as f32) / 44100.0).cos())
            .collect();

        let padded_l = reflect_pad_1d(&chunk_l, pad);
        let padded_r = reflect_pad_1d(&chunk_r, pad);
        let spec = mdx_stft_chunk(&padded_l, &padded_r, n_fft, hop, dim_f, dim_t, &hann, fft_fwd.as_ref());
        let [rec_l, rec_r] = mdx_istft_chunk(
            &spec,
            padded_len,
            pad,
            n_fft,
            hop,
            dim_f,
            dim_t,
            &hann,
            fft_inv.as_ref(),
        );

        assert_eq!(rec_l.len(), chunk_size);
        let max_err_l = chunk_l
            .iter()
            .zip(rec_l.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        let max_err_r = chunk_r
            .iter()
            .zip(rec_r.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(max_err_l < 1e-3, "Left roundtrip error too high: {max_err_l}");
        assert!(max_err_r < 1e-3, "Right roundtrip error too high: {max_err_r}");
    }

    #[test]
    fn test_htdemucs_overlap_add_unity() {
        let n_samples = HTDEMUCS_SEGMENT_SAMPLES;
        let overlap = n_samples / 4;
        let stride = n_samples - overlap;
        let total = n_samples * 2 + 12_345;
        let n_chunks = ((total + stride - 1) / stride).max(1);
        let base_window = make_htdemucs_window(n_samples, overlap);
        let mut weight = vec![0.0f32; total];

        for i in 0..n_chunks {
            let start = i * stride;
            let end = (start + n_samples).min(total);
            let clen = end - start;
            let is_first = i == 0;
            let is_last = end == total;
            for k in 0..clen {
                let mut w = base_window[k];
                if is_first && k < overlap {
                    w = 1.0;
                }
                if is_last && clen >= overlap && k >= clen - overlap {
                    w = 1.0;
                }
                weight[start + k] += w;
            }
        }

        let min_w = weight.iter().copied().fold(f32::INFINITY, f32::min);
        assert!(min_w >= 0.99, "Overlap-add weight dropped below 1.0: {min_w}");
    }

    #[test]
    fn test_all_real_models_if_present() {
        let base_dir = Path::new("/Users/jorge/Library/Preferences/com.WaxLabDJ.WaxLab-DJ/models");
        let fallback_dir = models_dir().ok();
        let sr = STEM_SAMPLE_RATE;
        let left: Vec<f32> = (0..sr)
            .map(|i| 0.3 * (2.0 * PI * 440.0 * (i as f32) / (sr as f32)).sin())
            .collect();
        let right: Vec<f32> = (0..sr)
            .map(|i| 0.3 * (2.0 * PI * 660.0 * (i as f32) / (sr as f32)).sin())
            .collect();
        let mix = [left, right];
        let cancel = AtomicBool::new(false);

        for spec in STEM_MODELS {
            let candidate = base_dir.join(spec.filename);
            let model_path = if candidate.is_file() {
                candidate
            } else if let Some(ref dir) = fallback_dir {
                let alt = dir.join(spec.filename);
                if !alt.is_file() {
                    continue;
                }
                alt
            } else {
                continue;
            };

            let t0 = Instant::now();
            let stems = with_model_session(spec.id, &model_path, &cancel, |session| match spec.arch {
                StemArch::HTDemucs => separate_htdemucs(&mix, session, &cancel, &mut |_| {}),
                StemArch::MdxNet {
                    n_fft,
                    hop,
                    dim_f,
                    dim_t,
                    compensate,
                    primary_stem,
                    secondary_stem,
                } => separate_mdx_net(
                    &mix,
                    session,
                    n_fft,
                    hop,
                    dim_f,
                    dim_t,
                    compensate,
                    primary_stem,
                    secondary_stem,
                    &cancel,
                    &mut |_| {},
                ),
            })
            .unwrap_or_else(|e| panic!("Inference failed for {}: {e}", spec.id));
            let elapsed = t0.elapsed().as_secs_f32();
            let provider = active_provider_for_model(spec.id);

            assert_eq!(stems.len(), spec.stems.len(), "stem count mismatch for {}", spec.id);
            let mut global_peak = 0.0f32;
            for (name, [l, r]) in &stems {
                assert_eq!(l.len(), sr, "stem {name} L len mismatch for {}", spec.id);
                assert_eq!(r.len(), sr, "stem {name} R len mismatch for {}", spec.id);
                assert!(
                    l.iter().all(|v| v.is_finite()),
                    "stem {name} L non-finite for {}",
                    spec.id
                );
                assert!(
                    r.iter().all(|v| v.is_finite()),
                    "stem {name} R non-finite for {}",
                    spec.id
                );
                let peak_l = l.iter().map(|v| v.abs()).fold(0.0f32, f32::max);
                let peak_r = r.iter().map(|v| v.abs()).fold(0.0f32, f32::max);
                global_peak = global_peak.max(peak_l).max(peak_r);
            }
            assert!(
                global_peak > 1e-4,
                "All stems silent for {} (peak={global_peak})",
                spec.id
            );
            eprintln!(
                "[stems test] {} -> provider={:?}, elapsed={:.2}s, peak={:.4}",
                spec.id, provider, elapsed, global_peak
            );
        }
    }
}

// ---- Use case (task 3.11): stem separation jobs ----
//
// Several separations can run at once (one per clip); each has its own `jobId` for progress and
// cancel. Events: `stemsStart`, `stemsProgress {stage, progress, downloadedBytes, totalBytes}`
// (on every stage change and at most every 250 ms), then `stemsDone {stems}` or
// `stemsError {cancelled, error}`.

/// `stemsModels {models}`
pub fn models_reply() -> serde_json::Value {
    serde_json::json!({ "action": "stemsModels", "models": list_models() })
}

/// Stems already separated for this file and model: `stemsCacheResult {ready, stems}`
pub fn cache_reply(path: &Path, model_id: &str) -> serde_json::Value {
    let stems = check_cache(path, model_id).ok().flatten();
    serde_json::json!({
        "action": "stemsCacheResult",
        "path": path,
        "modelId": model_id,
        "ready": stems.is_some(),
        "stems": stems.unwrap_or_default()
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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
    use serde_json::json;
    let events = ctx.events.clone();
    let cancel = register_cancel(ctx, &req.job_id);
    let job_ctx = ctx.clone();
    events.emit(json!({
        "action": "stemsStart",
        "jobId": req.job_id,
        "path": req.path,
        "modelId": req.model_id,
        "context": req.context,
        "clipId": req.clip_id
    }));
    tokio::spawn(async move {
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
                    work_events.emit(json!({
                        "action": "stemsProgress",
                        "jobId": r.job_id,
                        "context": r.context,
                        "clipId": r.clip_id,
                        "stage": p.stage,
                        "progress": p.progress,
                        "downloadedBytes": p.downloaded_bytes,
                        "totalBytes": p.total_bytes
                    }));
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
            json!({
                "action": "stemsError",
                "jobId": req.job_id,
                "context": req.context,
                "clipId": req.clip_id,
                "cancelled": cancelled,
                "error": error
            })
        };
        events.emit(match result {
            Ok(Ok(stems)) => json!({
                "action": "stemsDone",
                "jobId": req.job_id,
                "path": req.path,
                "modelId": req.model_id,
                "context": req.context,
                "clipId": req.clip_id,
                "stems": stems
            }),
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
