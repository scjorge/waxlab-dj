//! Stem separation inference (ONNX Runtime): the model sessions (GPU when available, CPU
//! fallback), and the HTDemucs / MDX-Net separation math over a decoded mix. Computation only
//! (besides CoreML's compiled-model cache folder): reading, writing and caching the audio and the
//! models is in the parent module.

// Moved from waxlab-ui (refactor 3.8-3.12): legacy code, unwrap/expect cleanup is phase 5
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{find_model, models_dir, StemArch, StemModelSpec, StemProgress, Stems};
use anyhow::{anyhow, Error};
use ort::session::Session;
use ort::value::Tensor;
use rustfft::num_complex::Complex;
use rustfft::FftPlanner;
use std::collections::HashSet;
use std::f32::consts::PI;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

const HTDEMUCS_SEGMENT_SAMPLES: usize = 343_980; // 7.8s @ 44.1 kHz
const HTDEMUCS_SOURCES: [&str; 4] = ["drums", "bass", "other", "vocals"];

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

/// Separate a decoded mix with the model (its session is loaded and kept for the next call)
pub(super) fn infer(
    spec: &StemModelSpec,
    model_path: &Path,
    mix: &[Vec<f32>; 2],
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(StemProgress),
) -> Result<Stems, Error> {
    with_model_session(spec.id, model_path, cancel, |session| match spec.arch {
        StemArch::HTDemucs => separate_htdemucs(mix, session, cancel, on_progress),
        StemArch::MdxNet {
            n_fft,
            hop,
            dim_f,
            dim_t,
            compensate,
            primary_stem,
            secondary_stem,
        } => separate_mdx_net(
            mix,
            session,
            n_fft,
            hop,
            dim_f,
            dim_t,
            compensate,
            primary_stem,
            secondary_stem,
            cancel,
            on_progress,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::super::{STEM_MODELS, STEM_SAMPLE_RATE};
    use super::*;
    use std::time::Instant;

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

    /// Real inference with every model found in `WAXLAB_TEST_STEM_MODELS` (a folder with the
    /// model files; hundreds of MB, so opt-in). Never reads the app's own model folder (R-031).
    #[test]
    fn test_all_real_models_if_present() {
        let Some(models) = std::env::var_os("WAXLAB_TEST_STEM_MODELS").map(std::path::PathBuf::from) else {
            eprintln!("[stems test] WAXLAB_TEST_STEM_MODELS not set: real model inference skipped");
            return;
        };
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
            let model_path = models.join(spec.filename);
            if !model_path.is_file() {
                continue;
            }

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
