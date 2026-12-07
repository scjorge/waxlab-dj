//! The mini waveform of a track (spec mini-waveform.md): a short summary of its loudness from
//! start to end, drawn on each row of the track table. Pure: samples in, points out.

/// How many points a summary has
pub const WAVE_POINTS: usize = 120;

/// The peak of each of `points` equal slices of `samples`, scaled to 0–255 against the loudest
/// slice. Fewer points when there are fewer samples than `points`; none for no samples; all zeros
/// for silence.
pub fn wave_summary(samples: &[f32], points: usize) -> Vec<u8> {
    let n = points.min(samples.len());
    if n == 0 {
        return Vec::new();
    }
    let peaks: Vec<f32> = (0..n)
        .map(|i| {
            let (start, end) = (i * samples.len() / n, (i + 1) * samples.len() / n);
            samples[start..end].iter().fold(0f32, |m, s| m.max(s.abs()))
        })
        .collect();
    let top = peaks.iter().cloned().fold(0f32, f32::max);
    if top <= f32::EPSILON || !top.is_finite() {
        return vec![0; n];
    }
    peaks
        .iter()
        .map(|p| ((p / top).clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_summary_has_the_asked_points_scaled_to_the_loudest_slice() {
        let mut samples = vec![0.25f32; 1200];
        samples[1199] = -0.5;
        let w = wave_summary(&samples, WAVE_POINTS);
        assert_eq!(w.len(), WAVE_POINTS);
        assert_eq!(w[119], 255);
        assert_eq!(w[0], 128);
    }

    #[test]
    fn silence_gives_zeros_without_dividing_by_zero() {
        assert_eq!(wave_summary(&[0.0; 500], 120), vec![0; 120]);
    }

    #[test]
    fn short_and_empty_inputs_give_one_point_per_sample_or_none() {
        assert_eq!(wave_summary(&[0.5, -1.0, 0.25], 120), vec![128, 255, 64]);
        assert!(wave_summary(&[], 120).is_empty());
    }
}
