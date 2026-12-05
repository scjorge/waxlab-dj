//! Tempo detection on 22050 Hz mono PCM: multi-band onsets scored with a comb and a beat grid.

use super::SAMPLE_RATE;

/// Multi-band onset + comb/grid + 2x/0.5x/3:2 refinement BPM detector on 22050 Hz mono PCM.
pub(super) fn detect_bpm(samples: &[f32], round_int: bool) -> Option<f32> {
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

    let best_bpm = octave_up(&onsets, frame_rate, best_bpm);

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

/// Off-beat onsets as strong as the beats mean the beats were read at half tempo: a snare on
/// every other beat makes the slow comb win (124 read as 62). 8th-note hi-hats stay well under
/// the threshold (about 0.4 of the beat), so they don't double a slow tempo.
const OFFBEAT_DOUBLE_RATIO: f32 = 0.55;

fn octave_up(onsets: &[Vec<f32>], frame_rate: f32, bpm: f32) -> f32 {
    if bpm * 2.0 > 185.0 {
        return bpm;
    }
    let (on, off) = onsets
        .iter()
        .map(|o| beat_and_offbeat(o, frame_rate, bpm))
        .fold((0.0, 0.0), |(a, b), (on, off)| (a + on, b + off));
    if on > 0.0 && off / on >= OFFBEAT_DOUBLE_RATIO {
        bpm * 2.0
    } else {
        bpm
    }
}

/// Onset strength on the beats (at the phase that fits them best) and halfway between them.
fn beat_and_offbeat(onset: &[f32], frame_rate: f32, bpm: f32) -> (f32, f32) {
    let beat = (60.0 / bpm) * frame_rate;
    let mut best = (0.0f32, 0.0f32);
    for p in 0..beat.ceil() as usize {
        let (mut on, mut off, mut k) = (0.0f32, 0.0f32, 0.0f32);
        while let (Some(&a), Some(&b)) = (
            onset.get((p as f32 + k * beat).round() as usize),
            onset.get((p as f32 + (k + 0.5) * beat).round() as usize),
        ) {
            on += a;
            off += b;
            k += 1.0;
        }
        if on > best.0 {
            best = (on, off);
        }
    }
    best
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

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// `seconds` of a drum loop at `bpm`: kick on every beat, snare on 2 and 4, hi-hat on the
    /// off-beats (`hats`), at 22050 Hz. Deterministic noise.
    pub(crate) fn drum_loop(bpm: f32, seconds: f32, hats: bool) -> Vec<f32> {
        let sr = SAMPLE_RATE as f32;
        let n = (seconds * sr) as usize;
        let mut out = vec![0.0f32; n];
        let mut seed = 12345u32;
        let mut noise = move || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            ((seed >> 9) as f32 / (1u32 << 23) as f32) * 2.0 - 1.0
        };
        let beat = 60.0 / bpm;
        let mut add = |start: f32, len: f32, f: &mut dyn FnMut(f32) -> f32| {
            let s0 = (start * sr) as usize;
            for i in 0..(len * sr) as usize {
                if let Some(o) = out.get_mut(s0 + i) {
                    *o += f(i as f32 / sr);
                }
            }
        };
        let mut b = 0usize;
        while (b as f32) * beat < seconds {
            let t = b as f32 * beat;
            add(t, 0.12, &mut |x| {
                0.9 * (-x * 30.0).exp() * (2.0 * std::f32::consts::PI * 55.0 * x).sin()
            });
            if b % 2 == 1 {
                add(t, 0.08, &mut |x| 0.5 * (-x * 40.0).exp() * noise());
            }
            if hats {
                add(t + beat / 2.0, 0.03, &mut |x| 0.25 * (-x * 120.0).exp() * noise());
            }
            b += 1;
        }
        out
    }

    /// A1: a drum loop whose snare falls on every other beat was read at half tempo (124 -> 62,
    /// 174 -> 87), and 8th-note hi-hats must not double a slow tempo (85 -> 170).
    #[test]
    fn drum_loops_are_read_at_their_real_tempo() {
        for bpm in [85.0, 90.0, 100.0, 124.0, 128.0, 140.0, 150.0, 160.0, 174.0] {
            for hats in [false, true] {
                assert_eq!(
                    detect_bpm(&drum_loop(bpm, 60.0, hats), true),
                    Some(bpm),
                    "{bpm} BPM, hats {hats}"
                );
            }
        }
        // No hats: nothing between the kicks, so a slow tempo stays slow
        assert_eq!(detect_bpm(&drum_loop(70.0, 60.0, false), true), Some(70.0));
    }
}
