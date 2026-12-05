//! Discovery scoring rules: pure functions over tempo, key, energy, style and sound vectors, no IO.
//! Every score is 0..100 (or 0..1 where noted); a metric that can't be measured scores
//! `NEUTRAL_SCORE`, the same in every mode.

use super::*;

/// One decimal, as the scores are shown
pub(super) fn r1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

pub(super) fn matches_bpm_range(bpm: Option<f32>, min: Option<f32>, max: Option<f32>, allow_half_double: bool) -> bool {
    if min.is_none() && max.is_none() {
        return true;
    }
    let Some(b) = bpm.filter(|v| *v > 0.0) else {
        return false;
    };
    let in_range =
        |val: f32| -> bool { min.map_or(true, |lo| val >= lo - 0.5) && max.map_or(true, |hi| val <= hi + 0.5) };
    if in_range(b) {
        return true;
    }
    if allow_half_double {
        return in_range(b * 2.0) || in_range(b * 0.5);
    }
    false
}

/// Average seed tempo with half/double time folded onto the median (85 + 170 -> 85, not 127.5)
pub(super) fn seed_tempo_center(bpms: &[f32]) -> Option<f32> {
    if bpms.is_empty() {
        return None;
    }
    let mut sorted = bpms.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = sorted[sorted.len() / 2];
    let folded: Vec<f32> = bpms.iter().map(|&b| fold_bpm(b, median)).collect();
    Some(folded.iter().sum::<f32>() / folded.len() as f32)
}

/// Pick b, b*2 or b/2, whichever is closest to `target`
pub(super) fn fold_bpm(b: f32, target: f32) -> f32 {
    [b, b * 2.0, b * 0.5]
        .into_iter()
        .min_by(|x, y| {
            (x - target)
                .abs()
                .partial_cmp(&(y - target).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(b)
}

pub(super) fn matches_allowed_keys(cand_key: Option<&str>, allowed: &[String]) -> bool {
    if allowed.is_empty() {
        return true;
    }
    let Some((cn, cl)) = cand_key.and_then(parse_camelot) else {
        return false;
    };
    allowed
        .iter()
        .any(|ak| parse_camelot(ak).map_or(false, |(an, al)| an == cn && al == cl))
}

pub(super) fn parse_top_style_names(raw_json: Option<&String>) -> Vec<String> {
    let Some(s) = raw_json else {
        return Vec::new();
    };
    let Ok(items) = serde_json::from_str::<Vec<crate::similarity::effnet::EffnetStyleScore>>(s) else {
        return Vec::new();
    };
    items
        .into_iter()
        .take(3)
        .map(|it| it.style.split("---").last().unwrap_or(&it.style).trim().to_string())
        .collect()
}

/// Genre filter: the tag genre or one of the styles the sound model detected (the same rule in
/// every Discovery mode)
pub(super) fn matches_genre(genre: &str, styles: &[String], needle: &str) -> bool {
    needle.is_empty()
        || genre.to_lowercase().contains(needle)
        || styles.iter().any(|st| st.to_lowercase().contains(needle))
}

/// BPM change from `from` to `to`, with half/double time folded (87 -> 174 is 0, not +87)
pub(super) fn folded_bpm_delta(from: Option<f32>, to: Option<f32>) -> Option<f32> {
    let a = from.filter(|b| *b > 0.0)?;
    let b = to.filter(|b| *b > 0.0)?;
    Some(r1(fold_bpm(b, a) - a))
}

/// How mixable a tempo change is (0..1) for a DJ who allows `max_step` BPM per transition.
/// Half/double time folded.
pub(super) fn bpm_step_score(from: Option<f32>, to: Option<f32>, max_step: f32) -> Option<f32> {
    let diff = folded_bpm_delta(from, to)?.abs();
    Some(if diff > max_step * 2.0 {
        0.05
    } else if diff > max_step {
        0.45
    } else {
        1.0 - (diff / max_step.max(1.0)) * 0.35
    })
}

/// How a transition is judged: the journey and its alternatives use the same settings
#[derive(Debug, Clone, Copy)]
pub(super) struct TransitionParams {
    pub max_bpm_step: f32,
    pub prefer_compatible_key: bool,
    pub sonic_mode: bool,
}

/// One transition a -> b, every score 0..100
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Transition {
    pub bpm_delta: Option<f32>,
    pub key_relation: String,
    pub sonic: f32,
    pub bpm: f32,
    pub key: f32,
    pub energy: f32,
    pub total: f32,
}

/// Score the transition from `a` to `b`. `sonic` is the sound similarity (0..100) when both have
/// a vector.
pub(super) fn score_transition(
    a: &TrackRecord,
    b: &TrackRecord,
    sonic: Option<f32>,
    p: TransitionParams,
) -> Transition {
    let key_relation = match (&a.key, &b.key) {
        (Some(ka), Some(kb)) => format!("{ka} → {kb}"),
        _ => "—".to_string(),
    };
    let neutral = NEUTRAL_SCORE * 100.0;
    let sonic = sonic.unwrap_or(neutral);
    let bpm = bpm_step_score(a.bpm, b.bpm, p.max_bpm_step).map_or(neutral, |s| s * 100.0);
    let key = camelot_compatibility(a.key.as_deref(), b.key.as_deref()).map_or(neutral, |k| k * 100.0);
    let energy = energy_match(a.energy, b.energy, 1.4).map_or(neutral, |e| e * 100.0);
    let total = if p.sonic_mode {
        sonic * 0.76 + bpm * 0.10 + key * 0.10 + energy * 0.04
    } else {
        let kw = if p.prefer_compatible_key { 0.25 } else { 0.12 };
        let (sw, ew) = (0.45, 0.08);
        sonic * sw + bpm * (1.0 - sw - ew - kw) + key * kw + energy * ew
    };
    Transition {
        bpm_delta: folded_bpm_delta(a.bpm, b.bpm),
        key_relation,
        sonic: r1(sonic),
        bpm: r1(bpm),
        key: r1(key),
        energy: r1(energy),
        total: r1(total.clamp(0.0, 100.0)),
    }
}

/// Seed-search weights normalized to sum 1, without the metrics the seeds can't measure (no
/// sound vector, no BPM, no key, no energy): their weight goes to the others instead of scoring 0
pub(super) fn effective_weights(w: &DiscoveryWeights, sound: bool, bpm: bool, key: bool, energy: bool) -> [f32; 4] {
    let pick = |on: bool, v: f32| if on { v.max(0.0) } else { 0.0 };
    let raw = [
        pick(sound, w.sonic),
        pick(bpm, w.bpm),
        pick(key, w.key),
        pick(energy, w.energy),
    ];
    let sum: f32 = raw.iter().sum();
    if sum <= 1e-6 {
        return [0.0; 4];
    }
    raw.map(|v| v / sum)
}

/// Unit vector the seeds point to: mean of the positives minus half the mean of the negatives
pub(super) fn seed_centroid(positive: &[&[f32]], negative: &[&[f32]], dim: usize) -> Option<Vec<f32>> {
    if positive.is_empty() {
        return None;
    }
    let mean = |vs: &[&[f32]]| {
        let mut m = vec![0.0f32; dim];
        for v in vs {
            for (acc, &x) in m.iter_mut().zip(v.iter()) {
                *acc += x / vs.len() as f32;
            }
        }
        m
    };
    let mut c = mean(positive);
    if !negative.is_empty() {
        for (p, n) in c.iter_mut().zip(mean(negative)) {
            *p -= 0.5 * n;
        }
    }
    l2_normalize(&mut c).then_some(c)
}

/// What the positive seeds have in common
#[derive(Debug, Clone, Default)]
pub(super) struct SeedProfile {
    pub centroid: Option<Vec<f32>>,
    /// Tempo center, half/double time folded
    pub bpm: Option<f32>,
    pub energy: Option<f32>,
    /// Up to 4 keys, normalized, with a weight (the most common one 1.0)
    pub keys: Vec<(String, f32)>,
    /// Seeds without a sound vector for the active model (they still give BPM, key and energy)
    pub without_sound: usize,
}

/// Profile of the positive seeds. A seed without a sound vector still counts for BPM, key and
/// energy (it used to be dropped whole).
pub(super) fn seed_profile(seeds: &[(&TrackRecord, Option<&[f32]>)], negative: &[&[f32]], dim: usize) -> SeedProfile {
    let vectors: Vec<&[f32]> = seeds.iter().filter_map(|(_, v)| *v).collect();
    let bpms: Vec<f32> = seeds.iter().filter_map(|(t, _)| t.bpm.filter(|b| *b > 0.0)).collect();
    let energies: Vec<f32> = seeds.iter().filter_map(|(t, _)| t.energy).collect();
    let mut key_counts: HashMap<String, usize> = HashMap::new();
    for (t, _) in seeds {
        // Normalized so "Am", "1m" and "8A" count as the same key
        if let Some(k) = t.key.as_deref().and_then(normalize_key) {
            *key_counts.entry(k).or_insert(0) += 1;
        }
    }
    // Deterministic order (count desc, then key) so equal queries give equal results
    let mut key_vec: Vec<(String, usize)> = key_counts.into_iter().collect();
    key_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let max_count = key_vec.first().map_or(1, |k| k.1.max(1));
    SeedProfile {
        centroid: seed_centroid(&vectors, negative, dim),
        bpm: seed_tempo_center(&bpms),
        energy: (!energies.is_empty()).then(|| energies.iter().sum::<f32>() / energies.len() as f32),
        keys: key_vec
            .into_iter()
            .take(4)
            .map(|(k, c)| (k, 0.85 + 0.15 * (c as f32 / max_count as f32)))
            .collect(),
        without_sound: seeds.len() - vectors.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(bpm: Option<f32>, key: Option<&str>, energy: Option<f32>) -> TrackRecord {
        TrackRecord {
            track_id: "t".into(),
            artist: String::new(),
            title: String::new(),
            album: String::new(),
            genre: String::new(),
            year: None,
            duration_sec: 0.0,
            bpm,
            key: key.map(String::from),
            energy,
            created_at: 0,
            updated_at: 0,
        }
    }

    const BALANCED: TransitionParams = TransitionParams {
        max_bpm_step: 6.0,
        prefer_compatible_key: true,
        sonic_mode: false,
    };

    // The shown BPM change wasn't folded: 87 -> 174 read "+87" for a mix that's in time
    #[test]
    fn bpm_delta_folds_half_and_double_time() {
        assert_eq!(folded_bpm_delta(Some(87.0), Some(174.0)), Some(0.0));
        assert_eq!(folded_bpm_delta(Some(174.0), Some(88.0)), Some(2.0));
        assert_eq!(folded_bpm_delta(Some(120.0), Some(124.0)), Some(4.0));
        assert_eq!(folded_bpm_delta(Some(120.0), None), None);
        assert_eq!(folded_bpm_delta(Some(0.0), Some(120.0)), None);
    }

    // The transition score used the raw BPM difference: 87 -> 174 scored ~0 while the journey
    // chose it as a perfect tempo match
    #[test]
    fn transition_bpm_score_folds_half_and_double_time() {
        assert_eq!(bpm_step_score(Some(87.0), Some(174.0), 6.0), Some(1.0));
        let t = score_transition(
            &track(Some(87.0), None, None),
            &track(Some(174.0), None, None),
            Some(80.0),
            BALANCED,
        );
        assert_eq!(t.bpm, 100.0);
        assert_eq!(t.bpm_delta, Some(0.0));
        assert!(bpm_step_score(Some(120.0), Some(140.0), 6.0).unwrap() < 0.1);
    }

    // Alternatives showed BPM, key and energy fixed at 100 and ignored energy
    #[test]
    fn transition_scores_every_metric_and_energy_counts() {
        let a = track(Some(124.0), Some("8A"), Some(0.5));
        let calm = score_transition(&a, &track(Some(124.0), Some("8A"), Some(0.5)), Some(70.0), BALANCED);
        let jump = score_transition(&a, &track(Some(124.0), Some("8A"), Some(1.0)), Some(70.0), BALANCED);
        assert_eq!((calm.bpm, calm.key, calm.energy), (100.0, 100.0, 100.0));
        assert_eq!(jump.energy, 30.0);
        assert!(jump.total < calm.total);
        let clash = score_transition(&a, &track(Some(124.0), Some("3B"), Some(0.5)), Some(70.0), BALANCED);
        assert_eq!(clash.key, 25.0);
    }

    // Unknown values scored differently in each mode (40, 45, 60, 65, 70): now one neutral value
    #[test]
    fn unknown_values_are_neutral_in_transitions() {
        let t = score_transition(
            &track(None, None, None),
            &track(Some(120.0), Some("8A"), Some(0.4)),
            None,
            BALANCED,
        );
        assert_eq!((t.sonic, t.bpm, t.key, t.energy), (50.0, 50.0, 50.0, 50.0));
        assert_eq!(t.total, 50.0);
        assert_eq!(t.key_relation, "—");
    }

    // Seeds without BPM/key/energy scored 0 on those metrics but kept their weight
    #[test]
    fn weights_skip_what_the_seeds_cannot_measure() {
        let w = DiscoveryWeights {
            sonic: 55.0,
            bpm: 20.0,
            key: 17.0,
            energy: 8.0,
        };
        let all = effective_weights(&w, true, true, true, true);
        assert!((all.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        let no_bpm = effective_weights(&w, true, false, true, true);
        assert_eq!(no_bpm[1], 0.0);
        assert!((no_bpm[0] - 55.0 / 80.0).abs() < 1e-6);
        assert_eq!(effective_weights(&w, false, false, false, false), [0.0; 4]);
        let zero = DiscoveryWeights {
            sonic: 0.0,
            bpm: 0.0,
            key: 0.0,
            energy: 0.0,
        };
        assert_eq!(effective_weights(&zero, true, true, true, true), [0.0; 4]);
    }

    // A seed without a sound analysis was ignored whole, even its BPM, key and energy
    #[test]
    fn seed_without_sound_vector_still_shapes_the_profile() {
        let analyzed = track(Some(124.0), Some("8A"), Some(0.6));
        let tags_only = track(Some(62.0), Some("Am"), Some(0.8));
        let v = [1.0f32, 0.0, 0.0];
        let p = seed_profile(&[(&analyzed, Some(&v[..])), (&tags_only, None)], &[], 3);
        assert_eq!(p.without_sound, 1);
        assert_eq!(p.centroid, Some(vec![1.0, 0.0, 0.0]));
        assert_eq!(p.bpm, Some(124.0), "62 BPM folds to 124");
        assert!((p.energy.unwrap() - 0.7).abs() < 1e-6);
        assert_eq!(p.keys, vec![("8A".to_string(), 1.0)]);

        let only_tags = seed_profile(&[(&tags_only, None)], &[], 3);
        assert_eq!(only_tags.centroid, None);
        assert_eq!(only_tags.bpm, Some(62.0));
    }

    // The galaxy used the plain mean of the positives, so its "% similar" didn't match the list
    #[test]
    fn negative_seeds_pull_the_centroid_away() {
        let pos = [1.0f32, 0.0];
        let neg = [0.0f32, 1.0];
        let c = seed_centroid(&[&pos[..]], &[&neg[..]], 2).unwrap();
        let n = (1.0f32 + 0.25).sqrt();
        assert!((c[0] - 1.0 / n).abs() < 1e-6 && (c[1] + 0.5 / n).abs() < 1e-6, "{c:?}");
        assert_eq!(seed_centroid(&[], &[&neg[..]], 2), None);
    }

    // Galaxy and clusters filtered on the tag genre only; seed search also on the detected styles
    #[test]
    fn genre_filter_also_matches_detected_styles() {
        let styles = vec!["Deep House".to_string()];
        assert!(matches_genre("", &styles, "house"));
        assert!(matches_genre("Techno", &[], "techno"));
        assert!(!matches_genre("Techno", &styles, "jazz"));
        assert!(matches_genre("", &[], ""));
    }
}
