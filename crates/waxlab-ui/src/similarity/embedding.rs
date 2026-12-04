use anyhow::{anyhow, Error};
use std::f32::consts::PI;
use std::fs;
use std::path::{Path, PathBuf};

use super::EMBEDDING_DIM;

const NUM_BANDS: usize = 20;
const NUM_CHROMA: usize = 12;

/// Deterministic 192-dim L2-normalized audio embedding capturing:
/// - 20 log-frequency spectral band means & stds (40 dims)
/// - 20 spectral band delta means & stds (40 dims)
/// - 12 pitch-class chroma means & stds (24 dims)
/// - Spectral centroid, rolloff, flux, flatness, ZCR, RMS (mean & std = 12 dims)
/// - 3-segment (intro / core / outro) spectral-energy & bass/mid/high balance (36 dims)
/// - 40-bin rhythmic onset autocorrelation / groove profile (40 dims)
/// Total = 40 + 40 + 24 + 12 + 36 + 40 = 192 dims.
pub fn extract_embedding(samples: &[f32], sample_rate: usize) -> Vec<f32> {
    if samples.is_empty() || sample_rate == 0 {
        return vec![0.0; EMBEDDING_DIM];
    }

    // Limit analysis window to up to 6 minutes to keep CPU predictable on huge mixes
    let max_samples = sample_rate * 360;
    let audio = if samples.len() > max_samples {
        let start = (samples.len() - max_samples) / 2;
        &samples[start..start + max_samples]
    } else {
        samples
    };

    let frame_size = 1024usize;
    let hop_size = 512usize;
    let num_frames = if audio.len() >= frame_size {
        (audio.len() - frame_size) / hop_size + 1
    } else {
        1
    };

    // Cap frame count by striding if track is long (target ~400 frames)
    let frame_stride = (num_frames / 400).max(1);
    let sampled_frames = (num_frames + frame_stride - 1) / frame_stride;

    // Precompute Hann window
    let hann: Vec<f32> = (0..frame_size)
        .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (frame_size - 1) as f32).cos()))
        .collect();

    // 20 log-spaced center frequencies from 45 Hz to 9500 Hz
    let f_min = 45.0f32;
    let f_max = (sample_rate as f32 * 0.45).min(9500.0);
    let band_freqs: Vec<f32> = (0..NUM_BANDS)
        .map(|b| f_min * (f_max / f_min).powf(b as f32 / (NUM_BANDS - 1) as f32))
        .collect();

    // Precompute Goertzel coefficients for 20 bands + 12 chroma (centered around octave 4: 261.63..493.88 Hz)
    let band_coeffs: Vec<f32> = band_freqs
        .iter()
        .map(|&f| {
            let omega = 2.0 * PI * f / sample_rate as f32;
            2.0 * omega.cos()
        })
        .collect();

    let chroma_coeffs: Vec<f32> = (0..NUM_CHROMA)
        .map(|c| {
            let f = 261.6256 * 2.0f32.powf(c as f32 / 12.0);
            let omega = 2.0 * PI * f / sample_rate as f32;
            2.0 * omega.cos()
        })
        .collect();

    let mut band_frames: Vec<[f32; NUM_BANDS]> = Vec::with_capacity(sampled_frames);
    let mut chroma_frames: Vec<[f32; NUM_CHROMA]> = Vec::with_capacity(sampled_frames);
    let mut stats_frames: Vec<[f32; 6]> = Vec::with_capacity(sampled_frames);
    let mut onset_curve: Vec<f32> = Vec::with_capacity(sampled_frames);

    let mut prev_bands = [0.0f32; NUM_BANDS];
    let mut frame_buf = vec![0.0f32; frame_size];

    for f_idx in (0..num_frames).step_by(frame_stride) {
        let offset = f_idx * hop_size;
        let avail = (audio.len() - offset).min(frame_size);
        frame_buf.fill(0.0);
        for i in 0..avail {
            frame_buf[i] = audio[offset + i] * hann[i];
        }

        // RMS & ZCR
        let mut sq_sum = 0.0f32;
        let mut zcr_count = 0.0f32;
        for i in 0..avail {
            let x = frame_buf[i];
            sq_sum += x * x;
            if i > 0 && ((frame_buf[i - 1] >= 0.0) != (x >= 0.0)) {
                zcr_count += 1.0;
            }
        }
        let rms = (sq_sum / avail.max(1) as f32).sqrt();
        let zcr = zcr_count / avail.max(1) as f32;

        // 20 log-band magnitudes via Goertzel
        let mut bands = [0.0f32; NUM_BANDS];
        let mut total_energy = 1e-9f32;
        let mut weighted_freq = 0.0f32;
        let mut log_sum = 0.0f32;
        for b in 0..NUM_BANDS {
            let mag = goertzel_mag(&frame_buf, band_coeffs[b]);
            let log_mag = (1.0 + mag * 10.0).ln();
            bands[b] = log_mag;
            total_energy += mag;
            weighted_freq += mag * band_freqs[b];
            log_sum += (mag + 1e-9).ln();
        }

        let centroid = (weighted_freq / total_energy) / f_max;
        let geo_mean = (log_sum / NUM_BANDS as f32).exp();
        let arith_mean = total_energy / NUM_BANDS as f32;
        let flatness = (geo_mean / (arith_mean + 1e-9)).clamp(0.0, 1.0);

        // Spectral rolloff (85% energy)
        let mut cum = 0.0f32;
        let target = 0.85 * total_energy;
        let mut rolloff = 1.0f32;
        for b in 0..NUM_BANDS {
            cum += (bands[b].exp() - 1.0) / 10.0;
            if cum >= target {
                rolloff = b as f32 / (NUM_BANDS - 1) as f32;
                break;
            }
        }

        // Spectral flux
        let mut flux = 0.0f32;
        for b in 0..NUM_BANDS {
            let d = (bands[b] - prev_bands[b]).max(0.0);
            flux += d * d;
        }
        flux = flux.sqrt();
        prev_bands = bands;

        // 12 chroma bins
        let mut chroma = [0.0f32; NUM_CHROMA];
        let mut chroma_norm = 1e-9f32;
        for c in 0..NUM_CHROMA {
            let m = goertzel_mag(&frame_buf, chroma_coeffs[c]);
            chroma[c] = m;
            chroma_norm += m * m;
        }
        let c_inv = 1.0 / chroma_norm.sqrt();
        for c in 0..NUM_CHROMA {
            chroma[c] *= c_inv;
        }

        band_frames.push(bands);
        chroma_frames.push(chroma);
        stats_frames.push([centroid, rolloff, flux, flatness, zcr, rms]);
        onset_curve.push(flux);
    }

    let mut vec = Vec::with_capacity(EMBEDDING_DIM);

    // 1. 20 band means & stds (40)
    push_mean_std(&band_frames, &mut vec);

    // 2. 20 band delta means & stds (40)
    let mut delta_frames: Vec<[f32; NUM_BANDS]> = Vec::with_capacity(band_frames.len());
    for i in 1..band_frames.len() {
        let mut d = [0.0f32; NUM_BANDS];
        for b in 0..NUM_BANDS {
            d[b] = band_frames[i][b] - band_frames[i - 1][b];
        }
        delta_frames.push(d);
    }
    if delta_frames.is_empty() {
        delta_frames.push([0.0f32; NUM_BANDS]);
    }
    push_mean_std(&delta_frames, &mut vec);

    // 3. 12 chroma means & stds (24)
    push_mean_std(&chroma_frames, &mut vec);

    // 4. 6 spectral stats means & stds (12)
    push_mean_std(&stats_frames, &mut vec);

    // 5. 3 temporal segments (intro, core, outro) x 12 summary dims (36)
    let total_f = band_frames.len().max(1);
    let seg_ranges = [
        (0, (total_f / 4).max(1)),
        (total_f / 4, ((total_f * 3) / 4).max(1)),
        ((total_f * 3) / 4, total_f),
    ];
    for (s, e) in seg_ranges {
        let slice_b = &band_frames[s.min(total_f - 1)..e.min(total_f).max(s.min(total_f - 1) + 1)];
        let slice_s = &stats_frames[s.min(total_f - 1)..e.min(total_f).max(s.min(total_f - 1) + 1)];
        // Downsample 20 bands into 6 macro-bands + 6 stats means = 12 dims per segment
        let n = slice_b.len().max(1) as f32;
        for mb in 0..6 {
            let b0 = (mb * NUM_BANDS) / 6;
            let b1 = ((mb + 1) * NUM_BANDS) / 6;
            let mut sum = 0.0f32;
            for fr in slice_b {
                for b in b0..b1 {
                    sum += fr[b];
                }
            }
            vec.push(sum / (n * (b1 - b0).max(1) as f32));
        }
        for st in 0..6 {
            let sum: f32 = slice_s.iter().map(|fr| fr[st]).sum();
            vec.push(sum / n);
        }
    }

    // 6. 40-bin rhythmic onset autocorrelation profile (40)
    let onset_mean = onset_curve.iter().sum::<f32>() / onset_curve.len().max(1) as f32;
    let centered: Vec<f32> = onset_curve.iter().map(|&x| x - onset_mean).collect();
    let var = centered.iter().map(|&x| x * x).sum::<f32>().max(1e-9);
    for lag in 1..=40 {
        let mut ac = 0.0f32;
        if lag < centered.len() {
            for i in 0..(centered.len() - lag) {
                ac += centered[i] * centered[i + lag];
            }
        }
        vec.push((ac / var).clamp(-1.0, 1.0));
    }

    debug_assert_eq!(vec.len(), EMBEDDING_DIM);
    l2_normalize(&mut vec);
    vec
}

#[inline]
fn goertzel_mag(samples: &[f32], coeff: f32) -> f32 {
    let mut s_prev = 0.0f32;
    let mut s_prev2 = 0.0f32;
    for &x in samples {
        let s = x + coeff * s_prev - s_prev2;
        s_prev2 = s_prev;
        s_prev = s;
    }
    let power = (s_prev2 * s_prev2 + s_prev * s_prev - coeff * s_prev * s_prev2).max(0.0);
    power.sqrt() / (samples.len().max(1) as f32)
}

fn push_mean_std<const N: usize>(frames: &[[f32; N]], out: &mut Vec<f32>) {
    let count = frames.len().max(1) as f32;
    let mut means = [0.0f32; N];
    for fr in frames {
        for i in 0..N {
            means[i] += fr[i];
        }
    }
    for i in 0..N {
        means[i] /= count;
    }
    let mut vars = [0.0f32; N];
    for fr in frames {
        for i in 0..N {
            let d = fr[i] - means[i];
            vars[i] += d * d;
        }
    }
    out.extend_from_slice(&means);
    for i in 0..N {
        out.push((vars[i] / count).sqrt());
    }
}

pub fn l2_normalize(vec: &mut [f32]) {
    let mut norm_sq = 0.0f32;
    for v in vec.iter_mut() {
        if !v.is_finite() {
            *v = 0.0;
        }
        norm_sq += *v * *v;
    }
    let norm = norm_sq.sqrt();
    if norm > 1e-12 {
        let inv = 1.0 / norm;
        for v in vec.iter_mut() {
            *v *= inv;
        }
    }
}

/// Perceptual energy score [0.0, 1.0] from decoded mono PCM (22.05 kHz).
///
/// v2: gated loudness in dB (silence and breakdown gaps ignored, like EBU R128 gating) mapped over
/// -21..-6 dBFS, blended with "punch" (mean rise between ~46 ms frames: drums give strong regular
/// rises, pads/ambient barely any). The old linear-RMS map saturated at 1.0 for most modern masters.
pub fn compute_energy_score(samples: &[f32]) -> f32 {
    energy_components(samples).2
}

/// (gated loudness dBFS, punch dB/frame, score) — split out for calibration checks
pub fn energy_components(samples: &[f32]) -> (f32, f32, f32) {
    const FRAME: usize = 1024;
    if samples.len() < FRAME * 4 {
        return (-100.0, 0.0, 0.0);
    }
    let frames: Vec<f32> = samples
        .chunks_exact(FRAME)
        .map(|c| {
            let ms = c.iter().map(|s| s * s).sum::<f32>() / FRAME as f32;
            10.0 * ms.max(1e-10).log10()
        })
        .collect();
    let mean_db = |v: &[f32]| -> f32 {
        let p = v.iter().map(|d| 10f32.powf(d / 10.0)).sum::<f32>() / v.len().max(1) as f32;
        10.0 * p.max(1e-10).log10()
    };
    let audible: Vec<f32> = frames.iter().copied().filter(|d| *d > -60.0).collect();
    if audible.is_empty() {
        return (-100.0, 0.0, 0.0);
    }
    let rel_gate = mean_db(&audible) - 20.0;
    let gated: Vec<f32> = audible.into_iter().filter(|d| *d > rel_gate).collect();
    let loud_db = mean_db(&gated);

    let (mut rise, mut n) = (0.0f32, 0usize);
    for w in frames.windows(2) {
        // Both frames audible (a jump out of digital silence isn't a hit), single rise capped
        if w[1] > rel_gate && w[0] > -60.0 {
            rise += (w[1] - w[0]).clamp(0.0, 24.0);
            n += 1;
        }
    }
    let punch = if n > 0 { rise / n as f32 } else { 0.0 };

    // Ranges fitted on a real library sample (184 tracks: gated loudness p5..p95 = -22..-6 dBFS,
    // punch p25..p95 = 1.1..3.0): median ~0.6, top ~0.9, nothing pinned at 1.0
    let loud_n = ((loud_db + 21.0) / 15.0).clamp(0.0, 1.0);
    let punch_n = ((punch - 0.5) / 2.5).clamp(0.0, 1.0);
    (loud_db, punch, (0.6 * loud_n + 0.4 * punch_n).clamp(0.0, 1.0))
}

#[cfg(test)]
mod energy_tests {
    use super::compute_energy_score;
    const SR: usize = 22050;

    fn pad(amp: f32, secs: usize) -> Vec<f32> {
        (0..SR * secs)
            .map(|i| amp * (i as f32 * 220.0 * std::f32::consts::TAU / SR as f32).sin())
            .collect()
    }
    /// 128 BPM kick (decaying 55 Hz burst) over a quieter bed
    fn kicks(amp: f32, bed: f32, secs: usize) -> Vec<f32> {
        let beat = SR * 60 / 128;
        (0..SR * secs)
            .map(|i| {
                let t = (i % beat) as f32 / SR as f32;
                let k = amp * (-t * 18.0).exp() * (t * 55.0 * std::f32::consts::TAU).sin();
                let b = bed * (i as f32 * 330.0 * std::f32::consts::TAU / SR as f32).sin();
                k + b
            })
            .collect()
    }

    #[test]
    fn ordering_and_no_saturation() {
        let quiet_pad = compute_energy_score(&pad(0.05, 20));
        // Same RMS as the kick track (~-14.5 dBFS): at equal loudness, drums must read as more energy
        let loud_pad = compute_energy_score(&pad(0.26, 20));
        let loud_kicks = compute_energy_score(&kicks(0.9, 0.15, 20));
        let silence = compute_energy_score(&vec![0.0; SR * 5]);
        assert_eq!(silence, 0.0);
        assert!(quiet_pad < loud_pad, "{quiet_pad} {loud_pad}");
        assert!(loud_pad < loud_kicks, "{loud_pad} {loud_kicks}");
        // A loud master must not pin at the ceiling any more
        assert!(loud_kicks < 0.98, "{loud_kicks}");
        // Silence gaps (intro / breakdown) don't drag the score down
        let mut with_gap = vec![0.0; SR * 10];
        with_gap.extend(kicks(0.9, 0.15, 20));
        let gap_score = compute_energy_score(&with_gap);
        assert!((gap_score - loud_kicks).abs() < 0.05, "{gap_score} {loud_kicks}");
    }
}

/// Atomically persist float32 embedding vector as raw little-endian binary.
pub fn save_embedding_atomic(
    base_dir: &Path,
    model_name: &str,
    model_version: &str,
    track_id: &str,
    embedding: &[f32],
) -> Result<PathBuf, Error> {
    let dir = base_dir
        .join("embeddings")
        .join(format!("{model_name}_{model_version}"));
    fs::create_dir_all(&dir)?;
    let final_path = dir.join(format!("{track_id}.bin"));
    let tmp_path = dir.join(format!("{track_id}.bin.tmp"));

    let mut bytes = Vec::with_capacity(embedding.len() * 4);
    for &v in embedding {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    fs::write(&tmp_path, &bytes)?;
    fs::rename(&tmp_path, &final_path)?;
    Ok(final_path)
}

pub fn load_embedding(path: &Path, expected_dim: usize) -> Result<Vec<f32>, Error> {
    let bytes = fs::read(path)?;
    if bytes.len() != expected_dim * 4 {
        return Err(anyhow!(
            "Invalid embedding size {} (expected {} bytes)",
            bytes.len(),
            expected_dim * 4
        ));
    }
    let mut vec = Vec::with_capacity(expected_dim);
    for chunk in bytes.chunks_exact(4) {
        vec.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Ok(vec)
}
