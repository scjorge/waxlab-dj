//! Sound Galaxy: the library projected on its two main sound axes (2D PCA).

use super::*;

/// Fast 2D PCA via power iteration on centered embeddings for the interactive Sound Galaxy map.
pub fn discover_galaxy_map(query: DiscoveryMapQuery) -> Result<DiscoveryMapResponse, Error> {
    let (model, candidates, seeds, negatives, styles_map, needs_reanalysis) = with_db(|db| {
        let model = pick_active_model(db);
        let pos_ids = seed_track_ids(db, &query.seed_paths, query.playlist_node_id.as_deref());
        let neg_ids: Vec<String> = seed_track_ids(db, &query.negative_paths, None)
            .into_iter()
            .filter(|id| !pos_ids.contains(id))
            .collect();
        let rows =
            |ids: &[String]| -> Vec<Candidate> { ids.iter().filter_map(|id| track_row(db, id, model)).collect() };
        Ok((
            model,
            list_library_candidates(db, "", model.0, model.1, model.2),
            rows(&pos_ids),
            rows(&neg_ids),
            db.list_effnet_styles_map(),
            tracks_needing_reanalysis(db, model.0),
        ))
    })?;
    let (active_model, active_version, active_dim) = (model.0.to_string(), model.1.to_string(), model.2);

    let total_indexed = candidates.len();
    let genre_needle = query.genre_filter.trim().to_lowercase();
    let max_pts = query.max_points.clamp(50, 4000);

    let mut cache_guard = vector_cache()
        .lock()
        .map_err(|_| anyhow!("Vector cache lock poisoned"))?;
    let vec_map = ensure_vectors_loaded(
        &mut cache_guard,
        &active_model,
        &active_version,
        active_dim,
        candidates.iter().chain(&seeds).chain(&negatives),
    );
    let baseline = sonic_baseline(vec_map);

    // The same reference as the seed search, so "% similar" matches its list
    let vectors = |rows: &[Candidate]| -> Vec<&[f32]> {
        rows.iter()
            .filter_map(|r| vec_map.get(&r.0.track_id).map(|v| v.as_slice()))
            .collect()
    };
    let ref_centroid = seed_centroid(&vectors(&seeds), &vectors(&negatives), active_dim);

    let mut selected: Vec<(&(TrackRecord, String, String, String), Vec<f32>, Option<f32>)> = Vec::new();
    for item in &candidates {
        let styles = parse_top_style_names(styles_map.get(&item.0.track_id));
        if !matches_genre(&item.0.genre, &styles, &genre_needle) {
            continue;
        }
        if let Some(v) = vec_map.get(&item.0.track_id) {
            let sim_pct = if let Some(centroid) = &ref_centroid {
                let s = sonic_pct(cosine_dot(centroid, v), baseline);
                if let Some(min_s) = query.min_similarity {
                    if s < min_s {
                        continue;
                    }
                }
                Some((s * 10.0).round() / 10.0)
            } else {
                None
            };
            selected.push((item, v.clone(), sim_pct));
        }
    }
    // Pick which points to draw: with a reference the most similar ones, otherwise an even
    // sample over the whole (stably ordered) library instead of the first rows in DB order
    if selected.len() > max_pts {
        if ref_centroid.is_some() {
            selected.sort_by(|a, b| {
                b.2.partial_cmp(&a.2)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.0 .0.track_id.cmp(&b.0 .0.track_id))
            });
            selected.truncate(max_pts);
        } else {
            selected.sort_by(|a, b| a.0 .0.track_id.cmp(&b.0 .0.track_id));
            let n = selected.len();
            selected = selected
                .into_iter()
                .enumerate()
                .filter(|(i, _)| (i * max_pts) / n != ((i + 1) * max_pts) / n)
                .map(|(_, x)| x)
                .collect();
        }
    }

    drop(cache_guard);

    let n = selected.len();
    if n == 0 {
        return Ok(DiscoveryMapResponse {
            points: Vec::new(),
            total_indexed,
            needs_reanalysis,
            model_name: active_model,
            model_version: active_version,
        });
    }

    let rows: Vec<&[f32]> = selected.iter().map(|(_, v, _)| v.as_slice()).collect();
    let coords = project_2d(&rows, active_dim);

    let points = selected
        .into_iter()
        .zip(coords)
        .map(|(((tr, path, _, _), _, similarity), (x, y))| GalaxyPoint {
            track_id: tr.track_id.clone(),
            path: path.clone(),
            title: tr.title.clone(),
            artist: tr.artist.clone(),
            genre: tr.genre.clone(),
            bpm: tr.bpm,
            key: tr.key.clone(),
            energy: tr.energy,
            similarity,
            x,
            y,
        })
        .collect();

    Ok(DiscoveryMapResponse {
        points,
        total_indexed,
        needs_reanalysis,
        model_name: active_model,
        model_version: active_version,
    })
}

/// Power iterations per principal axis (8 left nearly tied axes unconverged)
const POWER_ITERATIONS: usize = 20;

/// The rows projected on their two principal axes, both scaled by the same factor into -1..1
fn project_2d(rows: &[&[f32]], dim: usize) -> Vec<(f32, f32)> {
    // Center vectors
    let n = rows.len().max(1);
    let mut mean = vec![0.0f32; dim];
    for v in rows {
        for (m, &val) in mean.iter_mut().zip(v.iter()) {
            *m += val;
        }
    }
    for m in &mut mean {
        *m /= n as f32;
    }
    let centered: Vec<Vec<f32>> = rows
        .iter()
        .map(|v| v.iter().zip(mean.iter()).map(|(a, b)| a - b).collect())
        .collect();

    // Plain dot product: rows/iterates here aren't unit vectors (cosine_dot clamps to [-1, 1])
    fn dot_raw(a: &[f32], b: &[f32]) -> f32 {
        a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
    }
    // Top-2 principal axes via power iteration: v_{k+1} = X^T (X v_k)
    let mut axis1 = vec![0.0f32; dim];
    for (i, v) in axis1.iter_mut().enumerate() {
        *v = ((i * 37 + 13) % 97) as f32 - 48.0;
    }
    l2_normalize(&mut axis1);

    for _ in 0..POWER_ITERATIONS {
        let mut next = vec![0.0f32; dim];
        for row in &centered {
            let dot = dot_raw(row, &axis1);
            for (acc, &r) in next.iter_mut().zip(row.iter()) {
                *acc += dot * r;
            }
        }
        if !l2_normalize(&mut next) {
            break;
        }
        axis1 = next;
    }

    // Deflate along axis1 and find axis2
    let mut axis2 = vec![0.0f32; dim];
    for (i, v) in axis2.iter_mut().enumerate() {
        *v = ((i * 53 + 29) % 89) as f32 - 44.0;
    }
    // Orthogonalize against axis1
    let d12 = dot_raw(&axis2, &axis1);
    for (a2, &a1) in axis2.iter_mut().zip(axis1.iter()) {
        *a2 -= d12 * a1;
    }
    l2_normalize(&mut axis2);

    for _ in 0..POWER_ITERATIONS {
        let mut next = vec![0.0f32; dim];
        for row in &centered {
            let d1 = dot_raw(row, &axis1);
            let d2 = dot_raw(row, &axis2);
            for (i, acc) in next.iter_mut().enumerate() {
                let deflated = row[i] - d1 * axis1[i];
                *acc += d2 * deflated;
            }
        }
        let d_orth = dot_raw(&next, &axis1);
        for (a2, &a1) in next.iter_mut().zip(axis1.iter()) {
            *a2 -= d_orth * a1;
        }
        if !l2_normalize(&mut next) {
            break;
        }
        axis2 = next;
    }

    let mut coords: Vec<(f32, f32)> = centered
        .iter()
        .map(|row| (dot_raw(row, &axis1), dot_raw(row, &axis2)))
        .collect();

    // One scale for both axes: the second axis spreads less, and stretching it to the first one's
    // width made tracks look more different vertically than they are
    let max_abs = coords.iter().map(|(x, y)| x.abs().max(y.abs())).fold(1e-6f32, f32::max);
    for (x, y) in &mut coords {
        *x = (*x / max_abs).clamp(-1.0, 1.0);
        *y = (*y / max_abs).clamp(-1.0, 1.0);
    }
    coords
}

#[cfg(test)]
mod tests {
    use super::*;

    // X and Y were each scaled to their own maximum, so a cloud twice as wide as tall was drawn square
    #[test]
    fn both_axes_share_one_scale() {
        let rows: Vec<Vec<f32>> = vec![
            vec![2.0, 0.0, 0.0],
            vec![-2.0, 0.0, 0.0],
            vec![0.0, 1.0, 0.0],
            vec![0.0, -1.0, 0.0],
        ];
        let refs: Vec<&[f32]> = rows.iter().map(|r| r.as_slice()).collect();
        let coords = project_2d(&refs, 3);
        let width = coords.iter().map(|c| c.0.abs()).fold(0.0f32, f32::max);
        let height = coords.iter().map(|c| c.1.abs()).fold(0.0f32, f32::max);
        assert!((width - 1.0).abs() < 1e-3, "{coords:?}");
        assert!((height - 0.5).abs() < 1e-3, "{coords:?}");
    }
}
