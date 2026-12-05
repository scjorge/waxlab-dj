//! Vibe clusters: spherical k-means over the sound embeddings.

use super::*;

/// Spherical K-means clustering on L2-normalized embeddings to discover automatic "vibe islands".
pub fn discover_clusters(query: DiscoveryClustersQuery) -> Result<DiscoveryClustersResponse, Error> {
    let (active_model, active_version, active_dim, candidates, playlist_counts, needs_reanalysis) = with_db(|db| {
        let (m_name, m_ver, m_dim) = pick_active_model(db);
        // (genre filter used to be passed as the source track id, so it was ignored)
        let mut all = list_library_candidates(db, "", m_name, m_ver, m_dim);
        let genre_needle = query.genre_filter.trim().to_lowercase();
        if !genre_needle.is_empty() {
            let styles_map = db.list_effnet_styles_map();
            all.retain(|c| {
                let styles = parse_top_style_names(styles_map.get(&c.0.track_id));
                matches_genre(&c.0.genre, &styles, &genre_needle)
            });
        }
        let counts = db.count_playlist_memberships();
        let hidden = tracks_needing_reanalysis(db, m_name);
        Ok((m_name.to_string(), m_ver.to_string(), m_dim, all, counts, hidden))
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

    let items: Vec<(&(TrackRecord, String, String, String), &Vec<f32>)> = candidates
        .iter()
        .filter_map(|c| vec_map.get(&c.0.track_id).map(|v| (c, v)))
        .collect();

    let total_indexed = items.len();
    if total_indexed == 0 {
        return Ok(DiscoveryClustersResponse {
            clusters: Vec::new(),
            total_indexed: 0,
            needs_reanalysis,
            model_name: active_model,
            model_version: active_version,
        });
    }

    let k = match query.num_clusters {
        Some(n) => n.clamp(2, 16).min(total_indexed),
        None => ((total_indexed as f32 / 18.0).sqrt().round() as usize)
            .clamp(4, 10)
            .min(total_indexed),
    };

    // Deterministic K-means++ initialization using cosine distance (1 - dot)
    let mut centroids: Vec<Vec<f32>> = Vec::with_capacity(k);
    centroids.push(items[0].1.clone());
    let mut min_dists = vec![f32::MAX; total_indexed];
    while centroids.len() < k {
        let Some(last_c) = centroids.last() else { break };
        let mut best_idx = 0usize;
        let mut best_dist = -1.0f32;
        for (i, (_, v)) in items.iter().enumerate() {
            let d = (1.0 - cosine_dot(v, last_c)).max(0.0);
            if d < min_dists[i] {
                min_dists[i] = d;
            }
            if min_dists[i] > best_dist {
                best_dist = min_dists[i];
                best_idx = i;
            }
        }
        centroids.push(items[best_idx].1.clone());
    }

    // 14 iterations of Spherical K-means
    let mut assignments = vec![0usize; total_indexed];
    for _ in 0..14 {
        let mut changed = false;
        for (i, (_, v)) in items.iter().enumerate() {
            let mut best_c = 0usize;
            let mut best_sim = f32::NEG_INFINITY;
            for (ci, c) in centroids.iter().enumerate() {
                let sim = cosine_dot(v, c);
                if sim > best_sim {
                    best_sim = sim;
                    best_c = ci;
                }
            }
            if assignments[i] != best_c {
                assignments[i] = best_c;
                changed = true;
            }
        }

        let mut sums = vec![vec![0.0f32; active_dim]; k];
        let mut counts = vec![0usize; k];
        for (i, (_, v)) in items.iter().enumerate() {
            let ci = assignments[i];
            counts[ci] += 1;
            for (acc, &val) in sums[ci].iter_mut().zip(v.iter()) {
                *acc += val;
            }
        }
        for ci in 0..k {
            if counts[ci] > 0 && l2_normalize(&mut sums[ci]) {
                centroids[ci] = sums[ci].clone();
            }
        }
        if !changed {
            break;
        }
    }

    // Group items by cluster
    let mut buckets: Vec<Vec<(usize, f32)>> = vec![Vec::new(); k];
    for (i, (_, v)) in items.iter().enumerate() {
        let ci = assignments[i];
        let sim = sonic_pct(cosine_dot(v, &centroids[ci]), baseline);
        buckets[ci].push((i, sim));
    }

    let mut clusters: Vec<VibeCluster> = Vec::new();
    for mut bucket in buckets {
        if bucket.is_empty() {
            continue;
        }
        bucket.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // The cluster's own tempo, energy and keys: each track is scored against them
        let members: Vec<(&TrackRecord, Option<&[f32]>)> =
            bucket.iter().map(|(idx, _)| (&items[*idx].0 .0, None)).collect();
        let profile = seed_profile(&members, &[], active_dim);
        let neutral = NEUTRAL_SCORE * 100.0;
        let mut genre_freq: HashMap<String, usize> = HashMap::new();
        let mut key_freq: HashMap<String, usize> = HashMap::new();
        let mut tracks_out: Vec<DiscoveryTrackResult> = Vec::with_capacity(bucket.len());

        for (idx, sim) in bucket {
            let (tr, path, _, _) = items[idx].0;
            if !tr.genre.trim().is_empty() {
                for g in tr.genre.split(&[',', ';', '/'][..]) {
                    let gs = g.trim();
                    if !gs.is_empty() {
                        *genre_freq.entry(gs.to_string()).or_insert(0) += 1;
                    }
                }
            }
            if let Some(ref ky) = tr.key {
                if !ky.trim().is_empty() {
                    // "Am", "1m" and "8A" are the same key
                    let k = normalize_key(ky).unwrap_or_else(|| ky.trim().to_string());
                    *key_freq.entry(k).or_insert(0) += 1;
                }
            }

            let pl_count = playlist_counts.get(&tr.track_id).copied().unwrap_or(0);
            let key_score = profile
                .keys
                .first()
                .and_then(|(k, _)| camelot_compatibility(Some(k), tr.key.as_deref()))
                .map_or(neutral, |c| c * 100.0);
            let bpm_score = bpm_proximity(profile.bpm, tr.bpm).map_or(neutral, |(s, _)| s * 100.0);
            let energy_score = energy_match(profile.energy, tr.energy, 1.4).map_or(neutral, |e| e * 100.0);
            tracks_out.push(DiscoveryTrackResult {
                available: Path::new(path).exists(),
                ..result_of(items[idx].0, [sim, bpm_score, key_score, energy_score, sim], pl_count)
            });
        }

        // Half/double time folded, like the seed tempo in discovery
        let avg_bpm = profile.bpm.map(r1);
        let avg_energy = profile.energy.map(|e| (e * 100.0).round() / 100.0);

        let mut genres_vec: Vec<(String, usize)> = genre_freq.into_iter().collect();
        genres_vec.sort_by(|a, b| b.1.cmp(&a.1));
        let top_genres: Vec<String> = genres_vec.into_iter().take(2).map(|(g, _)| g).collect();

        let mut keys_vec: Vec<(String, usize)> = key_freq.into_iter().collect();
        keys_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let top_keys: Vec<String> = keys_vec.into_iter().take(2).map(|(ky, _)| ky).collect();

        let mut label_parts: Vec<String> = Vec::new();
        if let Some(ab) = avg_bpm {
            label_parts.push(format!("{} BPM", ab.round() as i32));
        }
        if !top_genres.is_empty() {
            label_parts.push(top_genres.join(" / "));
        } else if !top_keys.is_empty() {
            label_parts.push(top_keys.join(" · "));
        }
        // Empty when there's nothing to say: the client shows the track count in the user's language
        let label = label_parts.join(" · ");

        clusters.push(VibeCluster {
            cluster_id: 0,
            label,
            track_count: tracks_out.len(),
            avg_bpm,
            avg_energy,
            top_genres,
            top_keys,
            tracks: tracks_out,
        });
    }

    clusters.sort_by(|a, b| b.track_count.cmp(&a.track_count));
    for (i, c) in clusters.iter_mut().enumerate() {
        c.cluster_id = i + 1;
    }

    Ok(DiscoveryClustersResponse {
        clusters,
        total_indexed,
        needs_reanalysis,
        model_name: active_model,
        model_version: active_version,
    })
}
