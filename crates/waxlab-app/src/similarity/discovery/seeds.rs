//! Seed & Grow: rank the library against positive (and negative) seed tracks.

use super::*;

/// What the database gives one seed search
struct SeedInputs {
    model: (String, String, usize),
    candidates: Vec<Candidate>,
    /// Positive seeds as rows, also those outside the library scope or without an analysis
    positives: Vec<Candidate>,
    negatives: Vec<Candidate>,
    playlist_counts: HashMap<String, usize>,
    styles: HashMap<String, String>,
    needs_reanalysis: usize,
}

fn load_inputs(query: &DiscoverySeedQuery) -> Result<SeedInputs, Error> {
    with_db(|db| {
        let model = pick_active_model(db);
        let pos_ids = seed_track_ids(db, &query.positive_paths, query.playlist_node_id.as_deref());
        let neg_ids: Vec<String> = seed_track_ids(db, &query.negative_paths, None)
            .into_iter()
            .filter(|id| !pos_ids.contains(id))
            .collect();
        let rows = |ids: &[String]| ids.iter().filter_map(|id| track_row(db, id, model)).collect();
        Ok(SeedInputs {
            model: (model.0.to_string(), model.1.to_string(), model.2),
            candidates: list_library_candidates(db, "", model.0, model.1, model.2),
            positives: rows(&pos_ids),
            negatives: rows(&neg_ids),
            playlist_counts: db.count_playlist_memberships(),
            styles: db.list_effnet_styles_map(),
            needs_reanalysis: tracks_needing_reanalysis(db, model.0),
        })
    })
}

pub fn discover_by_seeds(query: DiscoverySeedQuery) -> Result<DiscoveryResponse, Error> {
    let inputs = load_inputs(&query)?;
    let (active_model, active_version, active_dim) = inputs.model.clone();
    let candidates = &inputs.candidates;
    let total_indexed = candidates.len();
    let mut cache_guard = vector_cache()
        .lock()
        .map_err(|_| anyhow!("Vector cache lock poisoned"))?;
    let vec_map = ensure_vectors_loaded(
        &mut cache_guard,
        &active_model,
        &active_version,
        active_dim,
        candidates.iter().chain(&inputs.positives).chain(&inputs.negatives),
    );
    let baseline = sonic_baseline(vec_map);

    let vector_of = |row: &Candidate| vec_map.get(&row.0.track_id).map(|v| v.as_slice());
    let seeds: Vec<(&TrackRecord, Option<&[f32]>)> = inputs.positives.iter().map(|r| (&r.0, vector_of(r))).collect();
    let negatives: Vec<&[f32]> = inputs.negatives.iter().filter_map(vector_of).collect();
    let profile = seed_profile(&seeds, &negatives, active_dim);
    let pos_ids: HashSet<&str> = inputs.positives.iter().map(|r| r.0.track_id.as_str()).collect();
    let neg_ids: HashSet<&str> = inputs.negatives.iter().map(|r| r.0.track_id.as_str()).collect();

    let primary_key = profile.keys.first().map(|s| s.0.as_str());
    let top_keys: Vec<String> = profile.keys.iter().take(3).map(|k| k.0.clone()).collect();
    // A metric the seeds can't measure (no sound vector, BPM, key or energy) gives its weight to the others
    let [w_sonic, w_bpm, w_key, w_energy] = effective_weights(
        &query.weights,
        profile.centroid.is_some(),
        profile.bpm.is_some(),
        primary_key.is_some(),
        profile.energy.is_some(),
    );
    let neutral = NEUTRAL_SCORE * 100.0;

    let genre_needle = query.genre_filter.trim().to_lowercase();
    let mut scored: Vec<DiscoveryTrackResult> = Vec::new();

    for row in candidates {
        let tr = &row.0;
        if pos_ids.contains(tr.track_id.as_str()) || neg_ids.contains(tr.track_id.as_str()) {
            continue;
        }
        let pl_count = inputs.playlist_counts.get(&tr.track_id).copied().unwrap_or(0);
        if query.exclude_in_any_playlist && pl_count > 0 {
            continue;
        }
        let det_styles = parse_top_style_names(inputs.styles.get(&tr.track_id));
        if !matches_genre(&tr.genre, &det_styles, &genre_needle) {
            continue;
        }
        if !matches_bpm_range(tr.bpm, query.bpm_min, query.bpm_max, query.allow_half_double_bpm) {
            continue;
        }
        if !matches_allowed_keys(tr.key.as_deref(), &query.allowed_keys) {
            continue;
        }

        let sonic_pct = match &profile.centroid {
            Some(centroid) => {
                let Some(cand_vec) = vec_map.get(&tr.track_id) else {
                    continue;
                };
                let s = sonic_pct(cosine_dot(centroid, cand_vec), baseline);
                if query.min_similarity.is_some_and(|min| s < min) {
                    continue;
                }
                s
            }
            None => 0.0,
        };

        let bpm_info = bpm_proximity(profile.bpm, tr.bpm);
        let bpm_pct = match profile.bpm {
            None => 0.0,
            Some(_) => bpm_info.map_or(neutral, |(s, _)| s * 100.0),
        };
        // Best match against the seeds' keys (the most common one weighs fully)
        let key_compat = profile
            .keys
            .iter()
            .filter_map(|(k, w)| camelot_compatibility(Some(k), tr.key.as_deref()).map(|c| c * w))
            .fold(None, |acc: Option<f32>, c| Some(acc.map_or(c, |a| a.max(c))));
        let key_pct = match primary_key {
            None => 0.0,
            Some(_) => key_compat.map_or(neutral, |k| k * 100.0),
        };
        let energy_pct = match profile.energy {
            None => 0.0,
            Some(_) => energy_match(profile.energy, tr.energy, 1.4).map_or(neutral, |e| e * 100.0),
        };
        let total_score = sonic_pct * w_sonic + bpm_pct * w_bpm + key_pct * w_key + energy_pct * w_energy;

        let mut reasons = Vec::new();
        if profile.centroid.is_some() {
            reasons.push(format!("Sound {:.0}%", sonic_pct));
        }
        if let Some((_, diff)) = bpm_info {
            if diff <= 3.5 {
                reasons.push(format!("BPM ±{:.1}", diff));
            }
        }
        if let Some(kc) = key_compat {
            if kc >= 0.85 {
                if let Some(ref k) = tr.key {
                    reasons.push(format!("Key {}", k));
                }
            }
        }
        if pl_count == 0 {
            reasons.push("New in library".to_string());
        }

        scored.push(DiscoveryTrackResult {
            match_reasons: reasons,
            detected_styles: det_styles,
            ..result_of(row, [sonic_pct, bpm_pct, key_pct, energy_pct, total_score], pl_count)
        });
    }

    drop(cache_guard);

    scored.sort_by(|a, b| {
        match query.sort_by.as_str() {
            "sonic" => b
                .sonic_similarity
                .partial_cmp(&a.sonic_similarity)
                .unwrap_or(std::cmp::Ordering::Equal),
            "bpm" => a
                .bpm
                .unwrap_or(999.0)
                .partial_cmp(&b.bpm.unwrap_or(999.0))
                .unwrap_or(std::cmp::Ordering::Equal),
            _ => b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal),
        }
        .then_with(|| a.track_id.cmp(&b.track_id))
    });
    scored.truncate(query.limit.clamp(1, 200));
    for item in &mut scored {
        item.available = Path::new(&item.path).exists();
    }

    Ok(DiscoveryResponse {
        seed_count: inputs.positives.len(),
        negative_count: inputs.negatives.len(),
        seeds_without_sound: profile.without_sound,
        avg_bpm: profile.bpm,
        top_keys,
        results: scored,
        total_indexed,
        needs_reanalysis: inputs.needs_reanalysis,
        model_name: active_model,
        model_version: active_version,
    })
}
