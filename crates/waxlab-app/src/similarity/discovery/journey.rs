//! Set Journey: a path of tracks from a start (to an end), and alternatives for one slot.

use super::*;

/// What the database gives one journey
struct JourneyInputs {
    model: (String, String, usize),
    start: Candidate,
    end: Option<Candidate>,
    candidates: Vec<Candidate>,
    playlist_counts: HashMap<String, usize>,
    needs_reanalysis: usize,
}

fn load_inputs(query: &DiscoveryJourneyQuery) -> Result<JourneyInputs, Error> {
    with_db(|db| {
        let model = pick_active_model(db);
        // Endpoints are read on their own: outside the library scope they still work when analyzed
        let start = db
            .find_track_id_by_path(Path::new(&query.start_path))
            .and_then(|id| track_row(db, &id, model))
            .ok_or_else(|| anyhow!("Start track not found in library"))?;
        let end = match query.end_path.as_deref().filter(|s| !s.trim().is_empty()) {
            // An end track that can't be used must not be dropped silently (the journey would end elsewhere)
            Some(p) => Some(
                db.find_track_id_by_path(Path::new(p))
                    .and_then(|id| track_row(db, &id, model))
                    .ok_or_else(|| anyhow!("End track not found in library"))?,
            ),
            None => None,
        };
        Ok(JourneyInputs {
            model: (model.0.to_string(), model.1.to_string(), model.2),
            start,
            end,
            candidates: list_library_candidates(db, "", model.0, model.1, model.2),
            playlist_counts: db.count_playlist_memberships(),
            needs_reanalysis: tracks_needing_reanalysis(db, model.0),
        })
    })
}

fn transition_params(max_bpm_step: f32, prefer_compatible_key: bool, match_mode: &str) -> TransitionParams {
    TransitionParams {
        max_bpm_step,
        prefer_compatible_key,
        sonic_mode: match_mode == "sonic",
    }
}

/// Sound similarity (0..100) of two rows when both have a vector
fn pair_sonic(a: &Candidate, b: &Candidate, vec_map: &VectorMap, baseline: f32) -> Option<f32> {
    let (va, vb) = (vec_map.get(&a.0.track_id)?, vec_map.get(&b.0.track_id)?);
    Some(sonic_pct(cosine_dot(va, vb), baseline))
}

/// A row as a result, with the transition scores that lead to it
fn result_row(row: &Candidate, t: &Transition, playlist_counts: &HashMap<String, usize>) -> DiscoveryTrackResult {
    let pl_count = playlist_counts.get(&row.0.track_id).copied().unwrap_or(0);
    DiscoveryTrackResult {
        match_reasons: vec![t.key_relation.clone()],
        available: Path::new(&row.1).exists(),
        ..result_of(row, [t.sonic, t.bpm, t.key, t.energy, t.total], pl_count)
    }
}

/// The start of a journey: nothing leads to it
const START: Transition = Transition {
    bpm_delta: None,
    key_relation: String::new(),
    sonic: 100.0,
    bpm: 100.0,
    key: 100.0,
    energy: 100.0,
    total: 100.0,
};

/// The energy the journey aims for at `t` (0 = start, 1 = end) with the chosen arc. With an end
/// track the arc rides on the line from the start to the end energy: build lifts the middle,
/// cooldown lowers it, wave swings around it. Without one, build and cooldown move 60% of the way
/// to the loudest / quietest energy, so they show from any start.
fn planned_energy(arc: &str, start: f32, end: Option<f32>, t: f32) -> f32 {
    use std::f32::consts::PI;
    let bump = (t * PI).sin() * 0.25;
    let wave = (t * 2.0 * PI).sin() * 0.12;
    let planned = match end {
        Some(end) => {
            let line = start + (end - start) * t;
            match arc {
                "build" => line + bump,
                "cooldown" => line - bump,
                "wave" => line + wave,
                _ => line,
            }
        }
        None => match arc {
            "build" => start + (1.0 - start) * 0.6 * t,
            "cooldown" => start - start * 0.6 * t,
            "wave" => start + wave,
            _ => start,
        },
    };
    planned.clamp(0.0, 1.0)
}

/// How well a candidate fits the next step (all inputs 0..1). Energy weighs enough for the arc to
/// change which track comes next, in both modes.
fn step_score(
    sonic_mode: bool,
    prefer_key: bool,
    cos_prev: f32,
    cos_goal: f32,
    bpm: f32,
    key: f32,
    energy: f32,
) -> f32 {
    if sonic_mode {
        cos_prev * 0.50 + cos_goal * 0.30 + bpm * 0.05 + key * 0.05 + energy * 0.10
    } else {
        let key_weight = if prefer_key { 0.24 } else { 0.10 };
        cos_prev * 0.26 + cos_goal * 0.24 + bpm * 0.20 + key * key_weight + energy * 0.18
    }
}

/// The median energy of `rows` that have one
fn median_energy<'a>(rows: impl Iterator<Item = &'a Candidate>) -> Option<f32> {
    let mut energies: Vec<f32> = rows.filter_map(|r| r.0.energy).filter(|e| e.is_finite()).collect();
    if energies.is_empty() {
        return None;
    }
    energies.sort_by(f32::total_cmp);
    Some(energies[energies.len() / 2])
}

pub fn discover_journey(query: DiscoveryJourneyQuery) -> Result<DiscoveryJourneyResponse, Error> {
    let steps_target = query.steps.clamp(3, 50);
    let inputs = load_inputs(&query)?;
    let (active_model, active_version, active_dim) = inputs.model.clone();
    let candidates = &inputs.candidates;

    let mut cache_guard = vector_cache()
        .lock()
        .map_err(|_| anyhow!("Vector cache lock poisoned"))?;
    let vec_map = ensure_vectors_loaded(
        &mut cache_guard,
        &active_model,
        &active_version,
        active_dim,
        candidates.iter().chain(Some(&inputs.start)).chain(inputs.end.as_ref()),
    );
    let baseline = sonic_baseline(vec_map);

    let mut by_path: HashMap<&str, &Candidate> = HashMap::new();
    for item in candidates {
        by_path.insert(item.1.as_str(), item);
    }

    let start_item = &inputs.start;
    let start_tid = start_item.0.track_id.clone();
    let start_vec = vec_map
        .get(&start_tid)
        .ok_or_else(|| anyhow!("Start track has no sound analysis for the active model yet: analyze it first"))?;
    let end_item = inputs.end.as_ref();
    let end_tid = end_item.map(|e| e.0.track_id.clone());
    let end_vec =
        match end_item {
            Some(e) => Some(vec_map.get(&e.0.track_id).ok_or_else(|| {
                anyhow!("End track has no sound analysis for the active model yet: analyze it first")
            })?),
            None => None,
        };

    // Planned arcs from the start (and end) track, not relative to whatever was picked last step
    // A start without energy (cleared until re-analysis) starts from the library's typical one
    let start_energy = start_item.0.energy.or_else(|| median_energy(candidates.iter()));
    let end_energy = end_item.and_then(|e| e.0.energy);
    let tracks_without_energy = candidates.iter().filter(|c| c.0.energy.is_none()).count();
    let start_bpm = start_item.0.bpm.filter(|b| *b > 0.0);
    let end_bpm = end_item
        .and_then(|e| e.0.bpm)
        .filter(|b| *b > 0.0)
        .map(|b| start_bpm.map_or(b, |s| fold_bpm(b, s)));

    let mut used: HashSet<String> = HashSet::new();
    used.insert(start_tid.clone());
    if let Some(ref eid) = end_tid {
        used.insert(eid.clone());
    }

    let max_intermediate = if end_item.is_some() {
        steps_target.saturating_sub(2)
    } else {
        steps_target.saturating_sub(1)
    };

    let mut locked_map: HashMap<usize, &Candidate> = HashMap::new();
    let mut warnings: Vec<JourneyWarning> = Vec::new();
    for slot in &query.locked_slots {
        let reason = if slot.index < 1 || slot.index > max_intermediate {
            Some("outOfRange")
        } else if let Some(item) = by_path.get(slot.path.as_str()).copied() {
            if used.contains(&item.0.track_id) {
                Some("duplicate")
            } else if !vec_map.contains_key(&item.0.track_id) {
                Some("noEmbedding")
            } else {
                used.insert(item.0.track_id.clone());
                locked_map.insert(slot.index, item);
                None
            }
        } else {
            Some("notFound")
        };
        if let Some(reason) = reason {
            warn!("Journey: locked slot {} ignored ({reason}): {}", slot.index, slot.path);
            warnings.push(JourneyWarning {
                index: slot.index,
                path: slot.path.clone(),
                reason: reason.to_string(),
            });
        }
    }

    let mut path_items: Vec<&Candidate> = vec![start_item];
    let mut current = start_item;
    let mut current_vec = start_vec;

    for step in 1..=max_intermediate {
        if let Some(locked_item) = locked_map.get(&step).copied() {
            path_items.push(locked_item);
            current = locked_item;
            if let Some(v) = vec_map.get(&locked_item.0.track_id) {
                current_vec = v;
            }
            continue;
        }

        // Look ahead to next locked anchor or end_item
        let mut next_anchor: Option<(usize, &Vec<f32>)> = None;
        for ahead in (step + 1)..=max_intermediate {
            if let Some(li) = locked_map.get(&ahead) {
                if let Some(v) = vec_map.get(&li.0.track_id) {
                    next_anchor = Some((ahead, v));
                    break;
                }
            }
        }
        if next_anchor.is_none() {
            if let Some(ev) = end_vec {
                next_anchor = Some((max_intermediate + 1, ev));
            }
        }

        let t_global = step as f32 / (max_intermediate + 1) as f32;
        let mut target_vec = vec![0.0f32; active_dim];
        let has_goal = if let Some((anchor_idx, anchor_vec)) = next_anchor {
            let span = (anchor_idx - (step - 1)).max(1) as f32;
            let t_local = 1.0 / span;
            for (acc, (&cv, &av)) in target_vec.iter_mut().zip(current_vec.iter().zip(anchor_vec.iter())) {
                *acc = cv * (1.0 - t_local) + av * t_local;
            }
            l2_normalize(&mut target_vec);
            true
        } else {
            false
        };

        let target_energy = start_energy.map(|se| planned_energy(&query.energy_arc, se, end_energy, t_global));
        // BPM to aim for this step: glide towards the end track's tempo, else stay near the current one
        let remaining = (max_intermediate + 1 - step + 1).max(1) as f32;
        let ref_bpm = match (current.0.bpm.filter(|b| *b > 0.0), end_bpm) {
            (Some(cb), Some(eb)) => Some(cb + (fold_bpm(eb, cb) - cb) / remaining),
            (cb, _) => cb,
        };

        let is_sonic_mode = query.match_mode == "sonic";
        let min_sim_thresh = query.min_similarity.unwrap_or(0.0);
        let mut best: Option<(&Candidate, f32)> = None;
        let mut best_fallback: Option<(&Candidate, f32)> = None;
        for cand in candidates {
            if used.contains(&cand.0.track_id) {
                continue;
            }
            let Some(cand_vec) = vec_map.get(&cand.0.track_id) else {
                continue;
            };

            let cos_prev = calibrated_sim(cosine_dot(current_vec, cand_vec), baseline);
            let cos_goal = if has_goal {
                calibrated_sim(cosine_dot(&target_vec, cand_vec), baseline)
            } else {
                cos_prev
            };
            // Half/double time mixes fine (same rule as the shown transition score)
            let bpm_score = bpm_step_score(ref_bpm, cand.0.bpm, query.max_bpm_step).unwrap_or(NEUTRAL_SCORE);
            let key_score =
                camelot_compatibility(current.0.key.as_deref(), cand.0.key.as_deref()).unwrap_or(NEUTRAL_SCORE);
            let energy_score = energy_match(target_energy, cand.0.energy, 1.5).unwrap_or(NEUTRAL_SCORE);

            let total = step_score(
                is_sonic_mode,
                query.prefer_compatible_key,
                cos_prev,
                cos_goal,
                bpm_score,
                key_score,
                energy_score,
            );

            if best_fallback.map_or(true, |(_, bs)| total > bs) {
                best_fallback = Some((cand, total));
            }
            if cos_prev * 100.0 >= min_sim_thresh && best.map_or(true, |(_, bs)| total > bs) {
                best = Some((cand, total));
            }
        }

        let chosen = match (best, best_fallback) {
            (Some((c, _)), _) => c,
            // Nothing reached the minimum similarity: keep the journey going, but say so
            (None, Some((c, _))) => {
                warnings.push(JourneyWarning {
                    index: path_items.len(),
                    path: c.1.clone(),
                    reason: "belowMinSimilarity".to_string(),
                });
                c
            }
            (None, None) => break,
        };
        used.insert(chosen.0.track_id.clone());
        path_items.push(chosen);
        current = chosen;
        if let Some(v) = vec_map.get(&chosen.0.track_id) {
            current_vec = v;
        }
    }

    if let Some(ei) = end_item {
        if ei.0.track_id != start_tid {
            path_items.push(ei);
        }
    }

    let params = transition_params(query.max_bpm_step, query.prefer_compatible_key, &query.match_mode);
    let steps_out = path_items
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let t = match idx.checked_sub(1).map(|p| path_items[p]) {
                None => START,
                Some(prev) => score_transition(&prev.0, &item.0, pair_sonic(prev, item, vec_map, baseline), params),
            };
            JourneyStep {
                step_index: idx + 1,
                track: result_row(item, &t, &inputs.playlist_counts),
                bpm_delta: t.bpm_delta,
                key_relation: t.key_relation,
                transition_score: t.total,
            }
        })
        .collect();

    Ok(DiscoveryJourneyResponse {
        steps: steps_out,
        warnings,
        needs_reanalysis: inputs.needs_reanalysis,
        tracks_without_energy,
        model_name: active_model,
        model_version: active_version,
    })
}

/// Find the top 3-5 alternative tracks for a single slot in Set Journey that bridge prev -> cand -> next.
pub fn discover_journey_alternatives(
    query: DiscoveryJourneyAlternativesQuery,
) -> Result<DiscoveryJourneyAlternativesResponse, Error> {
    let limit = query.limit.clamp(1, 15);
    let (active_model, active_version, active_dim, candidates, playlist_counts) = with_db(|db| {
        let (m_name, m_ver, m_dim) = pick_active_model(db);
        let all = list_library_candidates(db, "", m_name, m_ver, m_dim);
        let counts = db.count_playlist_memberships();
        Ok((m_name.to_string(), m_ver.to_string(), m_dim, all, counts))
    })?;

    let mut cache_guard = vector_cache()
        .lock()
        .map_err(|_| anyhow!("Vector cache lock poisoned"))?;
    let vec_map = ensure_vectors_loaded(
        &mut cache_guard,
        &active_model,
        &active_version,
        active_dim,
        &candidates,
    );
    let baseline = sonic_baseline(vec_map);

    let mut by_path: HashMap<&str, &Candidate> = HashMap::new();
    for item in &candidates {
        by_path.insert(item.1.as_str(), item);
    }

    let prev_item = query.prev_path.as_deref().and_then(|p| by_path.get(p).copied());
    let next_item = query.next_path.as_deref().and_then(|p| by_path.get(p).copied());
    let excluded: HashSet<&str> = query.exclude_paths.iter().map(|s| s.as_str()).collect();
    let params = transition_params(query.max_bpm_step, query.prefer_compatible_key, &query.match_mode);
    let min_sim_thresh = query.min_similarity.unwrap_or(0.0);
    let score =
        |a: &Candidate, b: &Candidate| score_transition(&a.0, &b.0, pair_sonic(a, b, vec_map, baseline), params);

    let mut scored: Vec<JourneyAlternative> = Vec::new();
    for cand in &candidates {
        if excluded.contains(cand.1.as_str()) || !vec_map.contains_key(&cand.0.track_id) {
            continue;
        }
        let into = prev_item.map(|pi| score(pi, cand));
        let out_of = next_item.map(|ni| score(cand, ni));
        if into.as_ref().is_some_and(|t| t.sonic < min_sim_thresh)
            || out_of.as_ref().is_some_and(|t| t.sonic < min_sim_thresh)
        {
            continue;
        }

        // The slot is judged on both of its transitions
        let combined = match (&into, &out_of) {
            (Some(a), Some(b)) => r1((a.total + b.total) * 0.5),
            (Some(t), None) | (None, Some(t)) => t.total,
            (None, None) => NEUTRAL_SCORE * 100.0,
        };
        let shown = into.clone().or_else(|| out_of.clone()).unwrap_or(START);
        let mut track = result_row(cand, &shown, &playlist_counts);
        track.score = combined;
        // No previous / next track: nothing to judge on that side (no hardcoded label either)
        let (into, out_of) = (into.unwrap_or(START), out_of.unwrap_or(START));
        scored.push(JourneyAlternative {
            track,
            prev_bpm_delta: into.bpm_delta,
            prev_key_relation: into.key_relation,
            prev_sonic: into.sonic,
            next_bpm_delta: out_of.bpm_delta,
            next_key_relation: out_of.key_relation,
            next_sonic: out_of.sonic,
            transition_score: into.total,
        });
    }

    scored.sort_by(|a, b| {
        b.track
            .score
            .partial_cmp(&a.track.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.track.track_id.cmp(&b.track.track_id))
    });
    scored.truncate(limit);

    Ok(DiscoveryJourneyAlternativesResponse { alternatives: scored })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARCS: [&str; 4] = ["build", "steady", "cooldown", "wave"];

    /// With an end track every arc was the same straight line from start to end energy (only
    /// "wave" differed), so changing the arc changed nothing
    #[test]
    fn every_arc_plans_a_different_curve_with_an_end_track() {
        let mid = |arc| planned_energy(arc, 0.5, Some(0.6), 0.5);
        assert!(mid("build") > mid("steady") + 0.1, "build lifts the middle");
        assert!(mid("cooldown") < mid("steady") - 0.1, "cooldown lowers it");
        let quarter = |arc| planned_energy(arc, 0.5, Some(0.6), 0.25);
        assert!(
            (quarter("wave") - quarter("steady")).abs() > 0.05,
            "wave swings around the line"
        );
        for arc in ARCS {
            assert!(
                (planned_energy(arc, 0.5, Some(0.6), 0.0) - 0.5).abs() < 1e-6,
                "{arc} starts at the start"
            );
            assert!(
                (planned_energy(arc, 0.5, Some(0.6), 1.0) - 0.6).abs() < 1e-6,
                "{arc} ends at the end"
            );
        }
    }

    /// Without an end track, build and cooldown move even from a loud start (+0.30 was clamped
    /// away at 1.0)
    #[test]
    fn build_and_cooldown_move_from_any_start() {
        for start in [0.2f32, 0.6, 0.9] {
            let end = |arc| planned_energy(arc, start, None, 1.0);
            assert!(end("build") > start, "{start}");
            assert!(end("cooldown") < start, "{start}");
            assert!((end("steady") - start).abs() < 1e-6);
            for arc in ARCS {
                assert!((0.0..=1.0).contains(&end(arc)));
            }
        }
    }

    /// The step score barely looked at energy (8%, nothing in sonic mode): the arc hardly changed
    /// which track came next
    #[test]
    fn energy_decides_between_similar_candidates_in_both_modes() {
        // Smart mode: 0.12 more sound similarity outweighed a far energy before (8% weight)
        let near = step_score(false, false, 0.80, 0.78, 0.9, 0.7, 1.0);
        let far = step_score(false, false, 0.92, 0.90, 0.9, 0.7, 0.2);
        assert!(near > far, "smart: {near} vs {far}");
        // Sonic mode puts sound first, but energy now counts (it had no weight at all)
        let near = step_score(true, false, 0.80, 0.78, 0.9, 0.7, 1.0);
        let far = step_score(true, false, 0.84, 0.82, 0.9, 0.7, 0.2);
        assert!(near > far, "sonic: {near} vs {far}");
    }

    /// When the start track has no energy (cleared by a formula upgrade until re-analysis), the
    /// arc starts from the library's typical energy instead of doing nothing
    #[test]
    fn the_median_energy_anchors_a_start_without_one() {
        let row = |e: Option<f32>| -> Candidate {
            (
                TrackRecord {
                    energy: e,
                    ..Default::default()
                },
                String::new(),
                String::new(),
                String::new(),
            )
        };
        let rows = [row(Some(0.2)), row(None), row(Some(0.8)), row(Some(0.6))];
        assert_eq!(median_energy(rows.iter()), Some(0.6));
        assert_eq!(median_energy([row(None)].iter()), None);
    }
}
