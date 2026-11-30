use std::f32::consts::PI;
use std::sync::{Mutex, OnceLock};
use anyhow::{anyhow, Error};
use ort::session::Session;
use ort::value::Tensor;

use super::embedding::l2_normalize;
use super::EFFNET_DIM;

const EFFNET_MODEL_BYTES: &[u8] = include_bytes!("../../assets/discogs-effnet-bsdynamic-1.onnx");
const EFFNET_SR: usize = 16000;
const N_FFT: usize = 512;
const HOP_SIZE: usize = 256;
const N_MELS: usize = 96;
const PATCH_FRAMES: usize = 128;
const MAX_PATCHES: usize = 24;

static EFFNET_SESSION: OnceLock<Mutex<Session>> = OnceLock::new();
static MEL_BANK: OnceLock<Vec<Vec<(usize, f32)>>> = OnceLock::new();

fn get_effnet_session() -> Result<&'static Mutex<Session>, Error> {
    if let Some(s) = EFFNET_SESSION.get() {
        return Ok(s);
    }
    let env = crate::analyzer::get_ort_env()?;
    let session = Session::builder(env)
        .map_err(|e| anyhow!("ORT builder failed: {e}"))?
        .commit_from_memory(EFFNET_MODEL_BYTES)
        .map_err(|e| anyhow!("Failed loading discogs-effnet ONNX: {e}"))?;
    let _ = EFFNET_SESSION.set(Mutex::new(session));
    Ok(EFFNET_SESSION.get().unwrap())
}

#[inline]
fn hz_to_mel(hz: f32) -> f32 {
    2595.0 * (1.0 + hz / 700.0).log10()
}

#[inline]
fn mel_to_hz(mel: f32) -> f32 {
    700.0 * (10.0f32.powf(mel / 2595.0) - 1.0)
}

/// Sparse 96-band triangular mel filterbank for 16 kHz, 512-pt FFT (257 bins).
fn get_mel_bank() -> &'static Vec<Vec<(usize, f32)>> {
    MEL_BANK.get_or_init(|| {
        let n_bins = N_FFT / 2 + 1; // 257
        let mel_min = hz_to_mel(0.0);
        let mel_max = hz_to_mel((EFFNET_SR as f32) * 0.5);
        let mut hz_points = Vec::with_capacity(N_MELS + 2);
        for i in 0..(N_MELS + 2) {
            let m = mel_min + (mel_max - mel_min) * (i as f32 / (N_MELS + 1) as f32);
            hz_points.push(mel_to_hz(m));
        }
        let bin_freqs: Vec<f32> = (0..n_bins)
            .map(|k| k as f32 * (EFFNET_SR as f32) / (N_FFT as f32))
            .collect();

        let mut bank = Vec::with_capacity(N_MELS);
        for m in 0..N_MELS {
            let f_left = hz_points[m];
            let f_center = hz_points[m + 1];
            let f_right = hz_points[m + 2];
            let mut weights = Vec::new();
            let norm = 2.0 / (f_right - f_left).max(1e-6);
            for (k, &f) in bin_freqs.iter().enumerate() {
                let w = if f >= f_left && f <= f_center {
                    (f - f_left) / (f_center - f_left).max(1e-6)
                } else if f > f_center && f <= f_right {
                    (f_right - f) / (f_right - f_center).max(1e-6)
                } else {
                    0.0
                };
                if w > 0.0 {
                    weights.push((k, w * norm));
                }
            }
            bank.push(weights);
        }
        bank
    })
}

/// Resample mono audio to 16000 Hz via linear interpolation.
fn resample_to_16k(samples: &[f32], src_sr: usize) -> Vec<f32> {
    if src_sr == EFFNET_SR {
        return samples.to_vec();
    }
    if samples.is_empty() || src_sr == 0 {
        return Vec::new();
    }
    let ratio = src_sr as f64 / EFFNET_SR as f64;
    let out_len = ((samples.len() as f64) / ratio).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        let s0 = samples[idx.min(samples.len() - 1)];
        let s1 = samples[(idx + 1).min(samples.len() - 1)];
        out.push(s0 + (s1 - s0) * frac);
    }
    out
}

/// In-place radix-2 Cooley-Tukey FFT for N = 512.
fn fft_512(re: &mut [f32; N_FFT], im: &mut [f32; N_FFT]) {
    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..N_FFT {
        let mut bit = N_FFT >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= N_FFT {
        let half = len >> 1;
        let ang = -2.0 * PI / (len as f32);
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        let mut i = 0usize;
        while i < N_FFT {
            let mut w_re = 1.0f32;
            let mut w_im = 0.0f32;
            for k in 0..half {
                let u_re = re[i + k];
                let u_im = im[i + k];
                let v_re = re[i + k + half] * w_re - im[i + k + half] * w_im;
                let v_im = re[i + k + half] * w_im + im[i + k + half] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + half] = u_re - v_re;
                im[i + k + half] = u_im - v_im;
                let next_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_re;
            }
            i += len;
        }
        len <<= 1;
    }
}

/// Compute 1280-dim L2-normalized Discogs-EffNet embedding via ONNX Runtime.
pub fn extract_effnet_embedding(samples: &[f32], sample_rate: usize) -> Result<Vec<f32>, Error> {
    let audio_16k = resample_to_16k(samples, sample_rate);
    if audio_16k.len() < N_FFT {
        return Err(anyhow!("Audio too short for Discogs-EffNet"));
    }

    let hann: Vec<f32> = (0..N_FFT)
        .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (N_FFT - 1) as f32).cos()))
        .collect();
    let mel_bank = get_mel_bank();

    let total_frames = (audio_16k.len() - N_FFT) / HOP_SIZE + 1;
    let total_patches = (total_frames / PATCH_FRAMES).max(1);
    let patch_stride = (total_patches / MAX_PATCHES).max(1);

    let mut patch_indices: Vec<usize> = (0..total_patches).step_by(patch_stride).collect();
    patch_indices.truncate(MAX_PATCHES);
    let batch_size = patch_indices.len();

    let mut batch_data = Vec::with_capacity(batch_size * PATCH_FRAMES * N_MELS);
    let mut re = [0.0f32; N_FFT];
    let mut im = [0.0f32; N_FFT];
    let mut mag_sq = [0.0f32; N_FFT / 2 + 1];

    for &p_idx in &patch_indices {
        let start_frame = p_idx * PATCH_FRAMES;
        for f in 0..PATCH_FRAMES {
            let frame_idx = start_frame + f;
            let sample_offset = frame_idx * HOP_SIZE;
            if sample_offset + N_FFT <= audio_16k.len() {
                for i in 0..N_FFT {
                    re[i] = audio_16k[sample_offset + i] * hann[i];
                    im[i] = 0.0;
                }
                fft_512(&mut re, &mut im);
                for k in 0..=(N_FFT / 2) {
                    mag_sq[k] = re[k] * re[k] + im[k] * im[k];
                }
                for mel_weights in mel_bank {
                    let mut mel_e = 0.0f32;
                    for &(k, w) in mel_weights {
                        mel_e += mag_sq[k] * w;
                    }
                    // Essentia MusiCNN/EffNet log compression
                    batch_data.push((10000.0 * mel_e + 1.0).log10());
                }
            } else {
                for _ in 0..N_MELS {
                    batch_data.push(0.0);
                }
            }
        }
    }

    let tensor = Tensor::from_array(([batch_size, PATCH_FRAMES, N_MELS], batch_data))
        .map_err(|e| anyhow!("EffNet tensor error: {e}"))?;

    let session_mutex = get_effnet_session()?;
    let mut session = session_mutex
        .lock()
        .map_err(|_| anyhow!("EffNet session lock poisoned"))?;

    let input_name = session
        .inputs()
        .first()
        .ok_or_else(|| anyhow!("EffNet ONNX has no inputs"))?
        .name()
        .to_string();

    // Find the 1280-dim embedding output (usually index 1, or fallback to checking shape/name)
    let output_name = session
        .outputs()
        .iter()
        .find(|o| o.name().contains(":1") || o.name().to_lowercase().contains("embed"))
        .or_else(|| session.outputs().get(1))
        .or_else(|| session.outputs().first())
        .ok_or_else(|| anyhow!("EffNet ONNX has no outputs"))?
        .name()
        .to_string();

    let outputs = session
        .run(ort::inputs![input_name => tensor])
        .map_err(|e| anyhow!("EffNet ONNX inference failed: {e}"))?;

    let (_, emb_data) = outputs[output_name.as_str()]
        .try_extract_tensor::<f32>()
        .map_err(|e| anyhow!("Failed extracting EffNet embeddings from '{output_name}': {e}"))?;

    if emb_data.len() < batch_size * EFFNET_DIM {
        return Err(anyhow!(
            "Unexpected EffNet embedding length: {} (expected {})",
            emb_data.len(),
            batch_size * EFFNET_DIM
        ));
    }

    // Mean-pool across patches and L2-normalize
    let mut pooled = vec![0.0f32; EFFNET_DIM];
    for b in 0..batch_size {
        let slice = &emb_data[b * EFFNET_DIM..(b + 1) * EFFNET_DIM];
        for i in 0..EFFNET_DIM {
            pooled[i] += slice[i];
        }
    }
    let inv_b = 1.0 / (batch_size as f32);
    for v in &mut pooled {
        *v *= inv_b;
    }
    l2_normalize(&mut pooled);
    Ok(pooled)
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_effnet_inference_synthetic() {
        let sr = 22050usize;
        let samples: Vec<f32> = (0..(sr * 3))
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * (i as f32) / (sr as f32)).sin() * 0.5)
            .collect();
        let emb = super::extract_effnet_embedding(&samples, sr).expect("effnet inference failed");
        assert_eq!(emb.len(), super::EFFNET_DIM);
        let norm: f32 = emb.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-3, "expected L2-normalized embedding, got {norm}");
    }

    #[test]
    fn test_effnet_inference_smoke() {
        let real_path = std::path::Path::new("/Users/jorge/Documents/teste_downlaods_onetagger/50 Cent - Candy Shop [TIDAL] (converted).mp3");
        if real_path.exists() {
            let cfg = crate::analyzer::AnalyzerConfig {
                path: None,
                subfolders: false,
                analyze_bpm: true,
                analyze_key: true,
                key_format: "camelot".to_string(),
                overwrite_bpm: false,
                overwrite_key: false,
                dry_run: true,
                round_bpm: true,
                analyze_similarity: true,
                force_reanalyze_similarity: true,
                use_discogs_effnet: true,
            };
            let res = crate::analyzer::analyze_file(real_path, &cfg);
            assert!(res.error.is_none(), "error: {:?}", res.error);
            assert_eq!(res.similarity_status.as_deref(), Some("computed"));
        }
    }
}
