use anyhow::{anyhow, Error};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::db::{with_db, SimilarityDb, TrackRecord};
use super::embedding::load_embedding;
use super::playlists::get_tracks_db;
use super::search::{
    bpm_proximity, build_summary, calibrated_sim, camelot_compatibility, cosine_dot, normalize_key, parse_camelot,
    sonic_baseline, sonic_pct, try_load_idx_into, vector_cache, TrackSummary, VectorMap,
};
use super::{
    EFFNET_DIM, EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EMBEDDING_DIM, SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION,
};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct DiscoveryWeights {
    #[serde(default = "default_w_sonic")]
    #[ts(as = "Option<f32>", optional)]
    pub sonic: f32,
    #[serde(default = "default_w_bpm")]
    #[ts(as = "Option<f32>", optional)]
    pub bpm: f32,
    #[serde(default = "default_w_key")]
    #[ts(as = "Option<f32>", optional)]
    pub key: f32,
    #[serde(default = "default_w_energy")]
    #[ts(as = "Option<f32>", optional)]
    pub energy: f32,
}

impl Default for DiscoveryWeights {
    fn default() -> Self {
        Self {
            sonic: 0.55,
            bpm: 0.20,
            key: 0.17,
            energy: 0.08,
        }
    }
}

fn default_w_sonic() -> f32 {
    0.55
}
fn default_w_bpm() -> f32 {
    0.20
}
fn default_w_key() -> f32 {
    0.17
}
fn default_w_energy() -> f32 {
    0.08
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct DiscoverySeedQuery {
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub positive_paths: Vec<String>,
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub negative_paths: Vec<String>,
    pub playlist_node_id: Option<String>,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub exclude_in_any_playlist: bool,
    #[serde(default)]
    #[ts(as = "Option<DiscoveryWeights>", optional)]
    pub weights: DiscoveryWeights,
    pub bpm_min: Option<f32>,
    pub bpm_max: Option<f32>,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub allow_half_double_bpm: bool,
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub allowed_keys: Vec<String>,
    #[serde(default)]
    #[ts(as = "Option<String>", optional)]
    pub genre_filter: String,
    pub min_similarity: Option<f32>,
    #[serde(default = "default_sort_by")]
    pub sort_by: String, // "score" | "sonic" | "bpm"
    #[serde(default = "default_limit")]
    #[ts(as = "Option<usize>", optional)]
    pub limit: usize,
}

fn default_sort_by() -> String {
    "score".to_string()
}

fn default_true() -> bool {
    true
}

fn default_limit() -> usize {
    60
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryTrackResult {
    pub track_id: String,
    pub path: String,
    pub filename: String,
    pub artist: String,
    pub title: String,
    pub genre: String,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub energy: Option<f32>,
    pub duration_sec: f32,
    pub sonic_similarity: f32,
    pub bpm_score: f32,
    pub key_score: f32,
    pub energy_score: f32,
    pub score: f32,
    pub match_reasons: Vec<String>,
    pub detected_styles: Vec<String>,
    pub in_playlists_count: usize,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryResponse {
    pub seed_count: usize,
    pub negative_count: usize,
    pub avg_bpm: Option<f32>,
    pub top_keys: Vec<String>,
    pub results: Vec<DiscoveryTrackResult>,
    pub total_indexed: usize,
    pub model_name: String,
    pub model_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct LockedJourneySlot {
    pub index: usize,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct DiscoveryJourneyQuery {
    pub start_path: String,
    pub end_path: Option<String>,
    #[serde(default = "default_steps")]
    #[ts(as = "Option<usize>", optional)]
    pub steps: usize,
    #[serde(default = "default_max_bpm_step")]
    #[ts(as = "Option<f32>", optional)]
    pub max_bpm_step: f32,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub prefer_compatible_key: bool,
    #[serde(default = "default_arc")]
    pub energy_arc: String, // "steady" | "build" | "cooldown" | "wave"
    #[serde(default = "default_journey_mode")]
    pub match_mode: String, // "balanced" | "sonic"
    pub min_similarity: Option<f32>,
    #[serde(default)]
    #[ts(as = "Option<Vec<LockedJourneySlot>>", optional)]
    pub locked_slots: Vec<LockedJourneySlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct DiscoveryJourneyAlternativesQuery {
    pub prev_path: Option<String>,
    pub next_path: Option<String>,
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub exclude_paths: Vec<String>,
    #[serde(default = "default_max_bpm_step")]
    #[ts(as = "Option<f32>", optional)]
    pub max_bpm_step: f32,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub prefer_compatible_key: bool,
    #[serde(default = "default_journey_mode")]
    #[ts(as = "Option<String>", optional)]
    pub match_mode: String,
    pub min_similarity: Option<f32>,
    #[serde(default = "default_alt_limit")]
    #[ts(as = "Option<usize>", optional)]
    pub limit: usize,
}

fn default_alt_limit() -> usize {
    5
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct JourneyAlternative {
    pub track: DiscoveryTrackResult,
    pub prev_bpm_delta: Option<f32>,
    pub prev_key_relation: String,
    pub prev_sonic: f32,
    pub next_bpm_delta: Option<f32>,
    pub next_key_relation: String,
    pub next_sonic: f32,
    pub transition_score: f32,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryJourneyAlternativesResponse {
    pub alternatives: Vec<JourneyAlternative>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct DiscoveryClustersQuery {
    pub num_clusters: Option<usize>,
    #[serde(default)]
    #[ts(as = "Option<String>", optional)]
    pub genre_filter: String,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct VibeCluster {
    pub cluster_id: usize,
    pub label: String,
    pub track_count: usize,
    pub avg_bpm: Option<f32>,
    pub avg_energy: Option<f32>,
    pub top_genres: Vec<String>,
    pub top_keys: Vec<String>,
    pub tracks: Vec<DiscoveryTrackResult>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryClustersResponse {
    pub clusters: Vec<VibeCluster>,
    pub total_indexed: usize,
    pub model_name: String,
    pub model_version: String,
}

fn default_journey_mode() -> String {
    "balanced".to_string()
}

fn default_steps() -> usize {
    10
}
fn default_max_bpm_step() -> f32 {
    6.0
}
fn default_arc() -> String {
    "build".to_string()
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct JourneyStep {
    pub step_index: usize,
    pub track: DiscoveryTrackResult,
    pub bpm_delta: Option<f32>,
    pub key_relation: String,
    pub transition_score: f32,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct JourneyWarning {
    /// Locked slot index (1-based position in the journey)
    pub index: usize,
    pub path: String,
    /// "duplicate" | "noEmbedding" | "notFound" | "outOfRange"
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryJourneyResponse {
    pub steps: Vec<JourneyStep>,
    /// Locked slots that couldn't be honoured (shown to the user)
    pub warnings: Vec<JourneyWarning>,
    pub model_name: String,
    pub model_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct DiscoveryMapQuery {
    #[serde(default = "default_map_max")]
    #[ts(as = "Option<usize>", optional)]
    pub max_points: usize,
    #[serde(default)]
    #[ts(as = "Option<String>", optional)]
    pub genre_filter: String,
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub seed_paths: Vec<String>,
    pub playlist_node_id: Option<String>,
    pub min_similarity: Option<f32>,
}

fn default_map_max() -> usize {
    2000
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct GalaxyPoint {
    pub track_id: String,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub genre: String,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub energy: Option<f32>,
    pub similarity: Option<f32>,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryMapResponse {
    pub points: Vec<GalaxyPoint>,
    pub total_indexed: usize,
    pub model_name: String,
    pub model_version: String,
}

/// Choose active similarity model (prefers discogs-effnet if any embeddings exist).
fn pick_active_model(db: &SimilarityDb) -> (&'static str, &'static str, usize) {
    let (_, _, effnet_count) = db.count_stats(EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION);
    if effnet_count > 0 {
        (EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM)
    } else {
        (SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION, EMBEDDING_DIM)
    }
}

fn l2_normalize(vec: &mut [f32]) -> bool {
    let norm: f32 = vec.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm <= 1e-8 {
        return false;
    }
    for v in vec.iter_mut() {
        *v /= norm;
    }
    true
}

fn ensure_vectors_loaded<'a>(
    cache_guard: &'a mut HashMap<(String, String), VectorMap>,
    model_name: &str,
    model_version: &str,
    dim: usize,
    candidates: &[(TrackRecord, String, String, String)],
) -> &'a VectorMap {
    let key = (model_name.to_string(), model_version.to_string());
    let vec_map = cache_guard.entry(key).or_insert_with(|| {
        let mut m = HashMap::new();
        try_load_idx_into(model_name, model_version, dim, &mut m);
        m
    });
    for (tr, _, _, emb_path) in candidates {
        if !vec_map.contains_key(&tr.track_id) {
            if let Ok(v) = load_embedding(Path::new(emb_path), dim) {
                vec_map.insert(tr.track_id.clone(), v);
            }
        }
    }
    vec_map
}

fn matches_bpm_range(bpm: Option<f32>, min: Option<f32>, max: Option<f32>, allow_half_double: bool) -> bool {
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
fn seed_tempo_center(bpms: &[f32]) -> Option<f32> {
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
fn fold_bpm(b: f32, target: f32) -> f32 {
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

fn matches_allowed_keys(cand_key: Option<&str>, allowed: &[String]) -> bool {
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

fn parse_top_style_names(raw_json: Option<&String>) -> Vec<String> {
    let Some(s) = raw_json else {
        return Vec::new();
    };
    let Ok(items) = serde_json::from_str::<Vec<super::effnet::EffnetStyleScore>>(s) else {
        return Vec::new();
    };
    items
        .into_iter()
        .take(3)
        .map(|it| it.style.split("---").last().unwrap_or(&it.style).trim().to_string())
        .collect()
}

fn list_library_candidates(
    db: &SimilarityDb,
    source_tid: &str,
    model_name: &str,
    model_version: &str,
    embedding_dim: usize,
) -> Vec<(TrackRecord, String, String, String)> {
    db.list_candidates(source_tid, model_name, model_version, embedding_dim)
        .into_iter()
        .filter(|c| crate::similarity::is_path_in_library(&c.1))
        .collect()
}

pub fn search_tracks_for_discovery(query: &str, limit: usize) -> Result<Vec<TrackSummary>, Error> {
    with_db(|db| {
        let rows = db.search_analyzed_tracks(query, limit.saturating_mul(4).max(40));
        Ok(rows
            .into_iter()
            .filter(|(_, path, _)| crate::similarity::is_path_in_library(path))
            .take(limit)
            .map(|(tr, path, filename)| build_summary(&tr, path, filename))
            .collect())
    })
}

pub fn discover_by_seeds(query: DiscoverySeedQuery) -> Result<DiscoveryResponse, Error> {
    let (active_model, active_version, active_dim, candidates, pos_ids, neg_ids, playlist_counts, styles_map) =
        with_db(|db| {
            let (m_name, m_ver, m_dim) = pick_active_model(db);
            let all = list_library_candidates(db, "", m_name, m_ver, m_dim);
            let counts = db.count_playlist_memberships();
            let styles = db.list_effnet_styles_map();

            let mut pos_set: HashSet<String> = HashSet::new();
            for p in &query.positive_paths {
                if let Some(tid) = db.find_track_id_by_path(Path::new(p)) {
                    pos_set.insert(tid);
                }
            }
            if let Some(ref pid) = query.playlist_node_id {
                if !pid.trim().is_empty() {
                    if let Ok(items) = get_tracks_db(db, pid) {
                        for item in items {
                            let tid_opt = if !item.track_id.is_empty() {
                                Some(item.track_id)
                            } else {
                                db.find_track_id_by_path(Path::new(&item.path))
                            };
                            if let Some(tid) = tid_opt {
                                pos_set.insert(tid);
                            }
                        }
                    }
                }
            }

            let mut neg_set: HashSet<String> = HashSet::new();
            for p in &query.negative_paths {
                if let Some(tid) = db.find_track_id_by_path(Path::new(p)) {
                    if !pos_set.contains(&tid) {
                        neg_set.insert(tid);
                    }
                }
            }

            Ok((
                m_name.to_string(),
                m_ver.to_string(),
                m_dim,
                all,
                pos_set,
                neg_set,
                counts,
                styles,
            ))
        })?;

    let total_indexed = candidates.len();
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

    // Build positive/negative centroids and metadata profile from seeds
    let mut pos_centroid = vec![0.0f32; active_dim];
    let mut pos_vec_count = 0usize;
    let mut seed_bpms: Vec<f32> = Vec::new();
    let mut seed_energies: Vec<f32> = Vec::new();
    let mut seed_key_counts: HashMap<String, usize> = HashMap::new();
    let mut seed_found = 0usize;

    for (tr, _, _, _) in &candidates {
        if pos_ids.contains(&tr.track_id) {
            seed_found += 1;
            if let Some(v) = vec_map.get(&tr.track_id) {
                for (acc, &val) in pos_centroid.iter_mut().zip(v.iter()) {
                    *acc += val;
                }
                pos_vec_count += 1;
            }
            if let Some(b) = tr.bpm.filter(|b| *b > 0.0) {
                seed_bpms.push(b);
            }
            if let Some(e) = tr.energy {
                seed_energies.push(e);
            }
            // Normalized so "Am", "1m" and "8A" count as the same key
            if let Some(k) = tr.key.as_deref().and_then(normalize_key) {
                *seed_key_counts.entry(k).or_insert(0) += 1;
            }
        }
    }

    let has_seeds = pos_vec_count > 0;
    // Seeds chosen but none has a sound embedding yet: still rank by BPM/key/energy
    let has_any_seed = has_seeds || seed_found > 0;
    if has_seeds {
        let mut neg_centroid = vec![0.0f32; active_dim];
        let mut neg_vec_count = 0usize;
        for tid in &neg_ids {
            if let Some(v) = vec_map.get(tid) {
                for (acc, &val) in neg_centroid.iter_mut().zip(v.iter()) {
                    *acc += val;
                }
                neg_vec_count += 1;
            }
        }
        if neg_vec_count > 0 {
            let pos_scale = 1.0 / (pos_vec_count as f32);
            let neg_scale = 0.5 / (neg_vec_count as f32);
            for (p, n) in pos_centroid.iter_mut().zip(neg_centroid.iter()) {
                *p = (*p * pos_scale) - (*n * neg_scale);
            }
        }
        l2_normalize(&mut pos_centroid);
    }

    let avg_bpm = seed_tempo_center(&seed_bpms);
    let avg_energy = if !seed_energies.is_empty() {
        Some(seed_energies.iter().sum::<f32>() / seed_energies.len() as f32)
    } else {
        None
    };

    // Deterministic order (count desc, then key) so equal queries give equal results
    let mut key_vec: Vec<(String, usize)> = seed_key_counts.into_iter().collect();
    key_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let max_key_count = key_vec.first().map(|k| k.1).unwrap_or(0);
    let seed_keys: Vec<(String, f32)> = key_vec
        .iter()
        .take(4)
        .map(|(k, c)| (k.clone(), 0.85 + 0.15 * (*c as f32 / max_key_count.max(1) as f32)))
        .collect();
    let primary_key = seed_keys.first().map(|s| s.0.as_str());
    let top_keys: Vec<String> = seed_keys.iter().take(3).map(|k| k.0.clone()).collect();

    // Without seed embeddings the sound weight has nothing to measure: spread it over the rest
    let sonic_weight = if has_seeds { query.weights.sonic } else { 0.0 };
    let w_sum = (sonic_weight + query.weights.bpm + query.weights.key + query.weights.energy).max(0.001);
    let w_sonic = sonic_weight / w_sum;
    let w_bpm = query.weights.bpm / w_sum;
    let w_key = query.weights.key / w_sum;
    let w_energy = query.weights.energy / w_sum;

    let genre_needle = query.genre_filter.trim().to_lowercase();
    let mut scored: Vec<DiscoveryTrackResult> = Vec::new();

    for (tr, path, filename, _) in &candidates {
        if pos_ids.contains(&tr.track_id) || neg_ids.contains(&tr.track_id) {
            continue;
        }
        let pl_count = playlist_counts.get(&tr.track_id).copied().unwrap_or(0);
        if query.exclude_in_any_playlist && pl_count > 0 {
            continue;
        }
        let det_styles = parse_top_style_names(styles_map.get(&tr.track_id));
        if !genre_needle.is_empty() {
            let tag_match = tr.genre.to_lowercase().contains(&genre_needle);
            let style_match = det_styles.iter().any(|st| st.to_lowercase().contains(&genre_needle));
            if !tag_match && !style_match {
                continue;
            }
        }
        if !matches_bpm_range(tr.bpm, query.bpm_min, query.bpm_max, query.allow_half_double_bpm) {
            continue;
        }
        if !matches_allowed_keys(tr.key.as_deref(), &query.allowed_keys) {
            continue;
        }

        let sonic_pct = if has_seeds {
            let Some(cand_vec) = vec_map.get(&tr.track_id) else {
                continue;
            };
            sonic_pct(cosine_dot(&pos_centroid, cand_vec), baseline)
        } else {
            0.0
        };
        if has_seeds {
            if let Some(min_sim) = query.min_similarity {
                if sonic_pct < min_sim {
                    continue;
                }
            }
        }

        let bpm_info = bpm_proximity(avg_bpm, tr.bpm);
        let bpm_pct = if avg_bpm.is_none() {
            0.0
        } else {
            bpm_info.map(|(s, _)| s * 100.0).unwrap_or(40.0)
        };
        // Best match against the seeds' keys (the most common one weighs fully)
        let key_compat = seed_keys
            .iter()
            .filter_map(|(k, w)| camelot_compatibility(Some(k), tr.key.as_deref()).map(|c| c * w))
            .fold(None, |acc: Option<f32>, c| Some(acc.map_or(c, |a| a.max(c))));
        let key_pct = if primary_key.is_none() {
            0.0
        } else {
            key_compat.map(|k| k * 100.0).unwrap_or(45.0)
        };
        let energy_pct = match (avg_energy, tr.energy) {
            (Some(ea), Some(eb)) => ((1.0 - (ea - eb).abs() * 1.4).clamp(0.0, 1.0)) * 100.0,
            (None, _) => 0.0,
            _ => 70.0,
        };

        let total_score = if has_any_seed {
            (sonic_pct * w_sonic) + (bpm_pct * w_bpm) + (key_pct * w_key) + (energy_pct * w_energy)
        } else {
            0.0
        };

        let mut reasons = Vec::new();
        if has_seeds {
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
            track_id: tr.track_id.clone(),
            path: path.clone(),
            filename: filename.clone(),
            artist: tr.artist.clone(),
            title: tr.title.clone(),
            genre: tr.genre.clone(),
            bpm: tr.bpm,
            key: tr.key.clone(),
            energy: tr.energy,
            duration_sec: tr.duration_sec,
            sonic_similarity: (sonic_pct * 10.0).round() / 10.0,
            bpm_score: (bpm_pct * 10.0).round() / 10.0,
            key_score: (key_pct * 10.0).round() / 10.0,
            energy_score: (energy_pct * 10.0).round() / 10.0,
            score: (total_score * 10.0).round() / 10.0,
            match_reasons: reasons,
            detected_styles: det_styles,
            in_playlists_count: pl_count,
            available: true,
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
        seed_count: pos_ids.len(),
        negative_count: neg_ids.len(),
        avg_bpm,
        top_keys,
        results: scored,
        total_indexed,
        model_name: active_model,
        model_version: active_version,
    })
}

pub fn discover_journey(query: DiscoveryJourneyQuery) -> Result<DiscoveryJourneyResponse, Error> {
    let steps_target = query.steps.clamp(3, 50);
    let (active_model, active_version, active_dim, start_tid, end_tid, candidates, playlist_counts) = with_db(|db| {
        let (m_name, m_ver, m_dim) = pick_active_model(db);
        let start_id = db
            .find_track_id_by_path(Path::new(&query.start_path))
            .ok_or_else(|| anyhow!("Start track not found in similarity index"))?;
        let end_id = query
            .end_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .and_then(|p| db.find_track_id_by_path(Path::new(p)));
        let all = list_library_candidates(db, "", m_name, m_ver, m_dim);
        let counts = db.count_playlist_memberships();
        Ok((
            m_name.to_string(),
            m_ver.to_string(),
            m_dim,
            start_id,
            end_id,
            all,
            counts,
        ))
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

    let mut by_tid: HashMap<&str, &(TrackRecord, String, String, String)> = HashMap::new();
    let mut by_path: HashMap<&str, &(TrackRecord, String, String, String)> = HashMap::new();
    for item in &candidates {
        by_tid.insert(item.0.track_id.as_str(), item);
        by_path.insert(item.1.as_str(), item);
    }

    let start_item = by_tid
        .get(start_tid.as_str())
        .ok_or_else(|| anyhow!("Start track has no embedding for active model"))?;
    let start_vec = vec_map
        .get(&start_tid)
        .ok_or_else(|| anyhow!("Start embedding missing"))?;
    let end_item = end_tid.as_deref().and_then(|id| by_tid.get(id).copied());
    let end_vec = end_tid.as_deref().and_then(|id| vec_map.get(id));
    // An end track that can't be used must not be dropped silently (the journey would end elsewhere)
    let end_requested = query.end_path.as_deref().map_or(false, |p| !p.trim().is_empty());
    if end_requested && end_tid.is_none() {
        return Err(anyhow!("End track not found in library"));
    }
    if end_tid.is_some() && (end_item.is_none() || end_vec.is_none()) {
        return Err(anyhow!("End track has no embedding for active model"));
    }

    // Planned arcs from the start (and end) track, not relative to whatever was picked last step
    let start_energy = start_item.0.energy;
    let end_energy = end_item.and_then(|e| e.0.energy);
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

    let mut locked_map: HashMap<usize, &(TrackRecord, String, String, String)> = HashMap::new();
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

    let mut path_items: Vec<&(TrackRecord, String, String, String)> = vec![start_item];
    let mut current = *start_item;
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

        let wave = (t_global * std::f32::consts::PI * 2.0).sin() * 0.12;
        let target_energy = match (start_energy, end_energy) {
            // With an end track the arc goes from start to end energy (wave rides on top)
            (Some(se), Some(ee)) => {
                let base = se + (ee - se) * t_global;
                Some(if query.energy_arc == "wave" {
                    (base + wave).clamp(0.0, 1.0)
                } else {
                    base
                })
            }
            (Some(se), None) => Some(match query.energy_arc.as_str() {
                "build" => (se + 0.30 * t_global).min(1.0),
                "cooldown" => (se - 0.30 * t_global).max(0.0),
                "wave" => (se + wave).clamp(0.0, 1.0),
                _ => se,
            }),
            _ => current.0.energy,
        };
        // BPM to aim for this step: glide towards the end track's tempo, else stay near the current one
        let remaining = (max_intermediate + 1 - step + 1).max(1) as f32;
        let ref_bpm = match (current.0.bpm.filter(|b| *b > 0.0), end_bpm) {
            (Some(cb), Some(eb)) => Some(cb + (fold_bpm(eb, cb) - cb) / remaining),
            (cb, _) => cb,
        };

        let is_sonic_mode = query.match_mode == "sonic";
        let min_sim_thresh = query.min_similarity.unwrap_or(0.0);
        let mut best: Option<(&(TrackRecord, String, String, String), f32)> = None;
        let mut best_fallback: Option<(&(TrackRecord, String, String, String), f32)> = None;
        for cand in &candidates {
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

            let bpm_score = match (ref_bpm, cand.0.bpm) {
                (Some(cb), Some(nb)) if cb > 0.0 && nb > 0.0 => {
                    // Half/double time mixes fine (same as the displayed transition score)
                    let diff = (cb - fold_bpm(nb, cb)).abs();
                    if diff > query.max_bpm_step * 2.0 {
                        0.05
                    } else if diff > query.max_bpm_step {
                        0.45
                    } else {
                        1.0 - (diff / query.max_bpm_step.max(1.0)) * 0.35
                    }
                }
                _ => 0.5,
            };

            let key_score = camelot_compatibility(current.0.key.as_deref(), cand.0.key.as_deref()).unwrap_or(0.5);
            let energy_score = match (target_energy, cand.0.energy) {
                (Some(te), Some(ce)) => (1.0 - (te - ce).abs() * 1.5).clamp(0.0, 1.0),
                _ => 0.65,
            };

            let total = if is_sonic_mode {
                cos_prev * 0.55 + cos_goal * 0.35 + bpm_score * 0.05 + key_score * 0.05
            } else {
                let key_weight = if query.prefer_compatible_key { 0.24 } else { 0.10 };
                cos_prev * 0.30 + cos_goal * 0.28 + bpm_score * 0.22 + key_score * key_weight + energy_score * 0.08
            };

            if best_fallback.map_or(true, |(_, bs)| total > bs) {
                best_fallback = Some((cand, total));
            }
            if cos_prev * 100.0 >= min_sim_thresh && best.map_or(true, |(_, bs)| total > bs) {
                best = Some((cand, total));
            }
        }

        let Some((chosen, _)) = best.or(best_fallback) else {
            break;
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

    let mut steps_out = Vec::with_capacity(path_items.len());
    for (idx, item) in path_items.iter().enumerate() {
        let (tr, path, filename, _) = item;
        let pl_count = playlist_counts.get(&tr.track_id).copied().unwrap_or(0);
        let (bpm_delta, key_relation, trans_score, sonic_pct) = if idx == 0 {
            (None, String::new(), 100.0, 100.0)
        } else {
            let prev = &path_items[idx - 1].0;
            let b_delta = match (prev.bpm, tr.bpm) {
                (Some(a), Some(b)) if a > 0.0 && b > 0.0 => Some(((b - a) * 10.0).round() / 10.0),
                _ => None,
            };
            let k_rel = match (&prev.key, &tr.key) {
                (Some(ka), Some(kb)) => format!("{} → {}", ka, kb),
                _ => "—".to_string(),
            };
            let sonic = match (vec_map.get(&prev.track_id), vec_map.get(&tr.track_id)) {
                (Some(va), Some(vb)) => sonic_pct(cosine_dot(va, vb), baseline),
                _ => 70.0,
            };
            let kc = camelot_compatibility(prev.key.as_deref(), tr.key.as_deref()).unwrap_or(0.5) * 100.0;
            let bp = bpm_proximity(prev.bpm, tr.bpm).map(|(s, _)| s * 100.0).unwrap_or(60.0);
            let ts = (sonic * 0.50 + bp * 0.25 + kc * 0.25).clamp(0.0, 100.0);
            (
                b_delta,
                k_rel,
                (ts * 10.0).round() / 10.0,
                (sonic * 10.0).round() / 10.0,
            )
        };
        // Real per-transition scores (were fixed at 100)
        let (bpm_sc, key_sc, energy_sc) = if idx == 0 {
            (100.0, 100.0, 100.0)
        } else {
            let prev = &path_items[idx - 1].0;
            let kc = camelot_compatibility(prev.key.as_deref(), tr.key.as_deref()).unwrap_or(0.5) * 100.0;
            let bp = bpm_proximity(prev.bpm, tr.bpm).map(|(s, _)| s * 100.0).unwrap_or(60.0);
            let en = match (prev.energy, tr.energy) {
                (Some(a), Some(b)) => (1.0 - (a - b).abs() * 1.4).clamp(0.0, 1.0) * 100.0,
                _ => 70.0,
            };
            let r = |v: f32| (v * 10.0).round() / 10.0;
            (r(bp), r(kc), r(en))
        };

        steps_out.push(JourneyStep {
            step_index: idx + 1,
            track: DiscoveryTrackResult {
                track_id: tr.track_id.clone(),
                path: path.clone(),
                filename: filename.clone(),
                artist: tr.artist.clone(),
                title: tr.title.clone(),
                genre: tr.genre.clone(),
                bpm: tr.bpm,
                key: tr.key.clone(),
                energy: tr.energy,
                duration_sec: tr.duration_sec,
                sonic_similarity: sonic_pct,
                bpm_score: bpm_sc,
                key_score: key_sc,
                energy_score: energy_sc,
                score: trans_score,
                match_reasons: vec![key_relation.clone()],
                detected_styles: Vec::new(),
                in_playlists_count: pl_count,
                available: Path::new(path).exists(),
            },
            bpm_delta,
            key_relation,
            transition_score: trans_score,
        });
    }

    Ok(DiscoveryJourneyResponse {
        steps: steps_out,
        warnings,
        model_name: active_model,
        model_version: active_version,
    })
}

/// Fast 2D PCA via power iteration on centered embeddings for the interactive Sound Galaxy map.
pub fn discover_galaxy_map(query: DiscoveryMapQuery) -> Result<DiscoveryMapResponse, Error> {
    let (active_model, active_version, active_dim, candidates, seed_ids) = with_db(|db| {
        let (m_name, m_ver, m_dim) = pick_active_model(db);
        let all = list_library_candidates(db, "", m_name, m_ver, m_dim);
        let mut sids = Vec::new();
        for p in &query.seed_paths {
            if let Some(tid) = db.find_track_id_by_path(Path::new(p)) {
                sids.push(tid);
            }
        }
        if let Some(ref pid) = query.playlist_node_id {
            if !pid.trim().is_empty() {
                if let Ok(items) = get_tracks_db(db, pid) {
                    for item in items {
                        let tid_opt = if !item.track_id.is_empty() {
                            Some(item.track_id)
                        } else {
                            db.find_track_id_by_path(Path::new(&item.path))
                        };
                        if let Some(tid) = tid_opt {
                            sids.push(tid);
                        }
                    }
                }
            }
        }
        Ok((m_name.to_string(), m_ver.to_string(), m_dim, all, sids))
    })?;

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
        &candidates,
    );
    let baseline = sonic_baseline(vec_map);

    let mut ref_centroid = vec![0.0f32; active_dim];
    let mut ref_count = 0usize;
    for tid in &seed_ids {
        if let Some(v) = vec_map.get(tid) {
            for (acc, &val) in ref_centroid.iter_mut().zip(v.iter()) {
                *acc += val;
            }
            ref_count += 1;
        }
    }
    let has_ref = ref_count > 0 && l2_normalize(&mut ref_centroid);

    let mut selected: Vec<(&(TrackRecord, String, String, String), Vec<f32>, Option<f32>)> = Vec::new();
    for item in &candidates {
        if !genre_needle.is_empty() && !item.0.genre.to_lowercase().contains(&genre_needle) {
            continue;
        }
        if let Some(v) = vec_map.get(&item.0.track_id) {
            let sim_pct = if has_ref {
                let s = sonic_pct(cosine_dot(&ref_centroid, v), baseline);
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
        if has_ref {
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
            model_name: active_model,
            model_version: active_version,
        });
    }

    // Center vectors
    let mut mean = vec![0.0f32; active_dim];
    for (_, v, _) in &selected {
        for (m, &val) in mean.iter_mut().zip(v.iter()) {
            *m += val;
        }
    }
    for m in &mut mean {
        *m /= n as f32;
    }
    let centered: Vec<Vec<f32>> = selected
        .iter()
        .map(|(_, v, _)| v.iter().zip(mean.iter()).map(|(a, b)| a - b).collect())
        .collect();

    // Plain dot product: rows/iterates here aren't unit vectors (cosine_dot clamps to [-1, 1])
    fn dot_raw(a: &[f32], b: &[f32]) -> f32 {
        a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
    }
    // Top-2 principal axes via power iteration: v_{k+1} = X^T (X v_k)
    let mut axis1 = vec![0.0f32; active_dim];
    for (i, v) in axis1.iter_mut().enumerate() {
        *v = ((i * 37 + 13) % 97) as f32 - 48.0;
    }
    l2_normalize(&mut axis1);

    for _ in 0..8 {
        let mut next = vec![0.0f32; active_dim];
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
    let mut axis2 = vec![0.0f32; active_dim];
    for (i, v) in axis2.iter_mut().enumerate() {
        *v = ((i * 53 + 29) % 89) as f32 - 44.0;
    }
    // Orthogonalize against axis1
    let d12 = dot_raw(&axis2, &axis1);
    for (a2, &a1) in axis2.iter_mut().zip(axis1.iter()) {
        *a2 -= d12 * a1;
    }
    l2_normalize(&mut axis2);

    for _ in 0..8 {
        let mut next = vec![0.0f32; active_dim];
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

    let max_abs_x = coords.iter().map(|(x, _)| x.abs()).fold(1e-6f32, f32::max);
    let max_abs_y = coords.iter().map(|(_, y)| y.abs()).fold(1e-6f32, f32::max);
    for (x, y) in &mut coords {
        *x = (*x / max_abs_x).clamp(-1.0, 1.0);
        *y = (*y / max_abs_y).clamp(-1.0, 1.0);
    }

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
        model_name: active_model,
        model_version: active_version,
    })
}

fn score_pair_transition(
    a: &(TrackRecord, String, String, String),
    b: &(TrackRecord, String, String, String),
    vec_map: &HashMap<String, Vec<f32>>,
    max_bpm_step: f32,
    prefer_compatible_key: bool,
    is_sonic_mode: bool,
) -> (Option<f32>, String, f32, f32) {
    let b_delta = match (a.0.bpm, b.0.bpm) {
        (Some(ab), Some(bb)) if ab > 0.0 && bb > 0.0 => Some(((bb - ab) * 10.0).round() / 10.0),
        _ => None,
    };
    let k_rel = match (&a.0.key, &b.0.key) {
        (Some(ka), Some(kb)) => format!("{} → {}", ka, kb),
        _ => "—".to_string(),
    };
    let sonic = match (vec_map.get(&a.0.track_id), vec_map.get(&b.0.track_id)) {
        (Some(va), Some(vb)) => sonic_pct(cosine_dot(va, vb), sonic_baseline(vec_map)),
        _ => 70.0,
    };
    let bpm_s = match (a.0.bpm, b.0.bpm) {
        (Some(ab), Some(bb)) if ab > 0.0 && bb > 0.0 => {
            let diff = (ab - bb).abs();
            if diff > max_bpm_step * 2.0 {
                10.0
            } else if diff > max_bpm_step {
                45.0
            } else {
                (1.0 - (diff / max_bpm_step.max(1.0)) * 0.35) * 100.0
            }
        }
        _ => 60.0,
    };
    let kc = camelot_compatibility(a.0.key.as_deref(), b.0.key.as_deref()).unwrap_or(0.5) * 100.0;
    let total = if is_sonic_mode {
        sonic * 0.78 + bpm_s * 0.11 + kc * 0.11
    } else {
        let kw = if prefer_compatible_key { 0.25 } else { 0.12 };
        let sw = 0.50;
        let bw = 1.0 - sw - kw;
        sonic * sw + bpm_s * bw + kc * kw
    };
    (
        b_delta,
        k_rel,
        (sonic * 10.0).round() / 10.0,
        (total * 10.0).round() / 10.0,
    )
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

    let mut by_path: HashMap<&str, &(TrackRecord, String, String, String)> = HashMap::new();
    for item in &candidates {
        by_path.insert(item.1.as_str(), item);
    }

    let prev_item = query.prev_path.as_deref().and_then(|p| by_path.get(p).copied());
    let next_item = query.next_path.as_deref().and_then(|p| by_path.get(p).copied());
    let excluded: HashSet<&str> = query.exclude_paths.iter().map(|s| s.as_str()).collect();
    let is_sonic_mode = query.match_mode == "sonic";
    let min_sim_thresh = query.min_similarity.unwrap_or(0.0);

    let mut scored: Vec<JourneyAlternative> = Vec::new();
    for cand in &candidates {
        if excluded.contains(cand.1.as_str()) {
            continue;
        }
        if !vec_map.contains_key(&cand.0.track_id) {
            continue;
        }

        let (p_delta, p_key, p_sonic, p_score) = if let Some(pi) = prev_item {
            score_pair_transition(
                pi,
                cand,
                &vec_map,
                query.max_bpm_step,
                query.prefer_compatible_key,
                is_sonic_mode,
            )
        } else {
            (None, String::new(), 100.0, 100.0)
        };

        let (n_delta, n_key, n_sonic, n_score) = if let Some(ni) = next_item {
            score_pair_transition(
                cand,
                ni,
                &vec_map,
                query.max_bpm_step,
                query.prefer_compatible_key,
                is_sonic_mode,
            )
        } else {
            (None, "Fim".to_string(), 100.0, 100.0)
        };

        if prev_item.is_some() && p_sonic < min_sim_thresh {
            continue;
        }
        if next_item.is_some() && n_sonic < min_sim_thresh {
            continue;
        }

        let combined = match (prev_item.is_some(), next_item.is_some()) {
            (true, true) => ((p_score + n_score) * 0.5 * 10.0).round() / 10.0,
            (true, false) => p_score,
            (false, true) => n_score,
            (false, false) => 50.0,
        };

        let (tr, path, filename, _) = cand;
        let pl_count = playlist_counts.get(&tr.track_id).copied().unwrap_or(0);
        scored.push(JourneyAlternative {
            track: DiscoveryTrackResult {
                track_id: tr.track_id.clone(),
                path: path.clone(),
                filename: filename.clone(),
                artist: tr.artist.clone(),
                title: tr.title.clone(),
                genre: tr.genre.clone(),
                bpm: tr.bpm,
                key: tr.key.clone(),
                energy: tr.energy,
                duration_sec: tr.duration_sec,
                sonic_similarity: p_sonic,
                bpm_score: 100.0,
                key_score: 100.0,
                energy_score: 100.0,
                score: combined,
                match_reasons: vec![p_key.clone()],
                detected_styles: Vec::new(),
                in_playlists_count: pl_count,
                available: Path::new(path).exists(),
            },
            prev_bpm_delta: p_delta,
            prev_key_relation: p_key,
            prev_sonic: p_sonic,
            next_bpm_delta: n_delta,
            next_key_relation: n_key,
            next_sonic: n_sonic,
            transition_score: p_score,
        });
    }

    scored.sort_by(|a, b| {
        b.track
            .score
            .partial_cmp(&a.track.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    scored.truncate(limit);

    Ok(DiscoveryJourneyAlternativesResponse { alternatives: scored })
}

/// Spherical K-means clustering on L2-normalized embeddings to discover automatic "vibe islands".
pub fn discover_clusters(query: DiscoveryClustersQuery) -> Result<DiscoveryClustersResponse, Error> {
    let (active_model, active_version, active_dim, candidates, playlist_counts) = with_db(|db| {
        let (m_name, m_ver, m_dim) = pick_active_model(db);
        // (genre filter used to be passed as the source track id, so it was ignored)
        let mut all = list_library_candidates(db, "", m_name, m_ver, m_dim);
        let genre_needle = query.genre_filter.trim().to_lowercase();
        if !genre_needle.is_empty() {
            all.retain(|c| c.0.genre.to_lowercase().contains(&genre_needle));
        }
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

    let items: Vec<(&(TrackRecord, String, String, String), &Vec<f32>)> = candidates
        .iter()
        .filter_map(|c| vec_map.get(&c.0.track_id).map(|v| (c, v)))
        .collect();

    let total_indexed = items.len();
    if total_indexed == 0 {
        return Ok(DiscoveryClustersResponse {
            clusters: Vec::new(),
            total_indexed: 0,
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

        let mut cluster_bpms: Vec<f32> = Vec::new();
        let mut energy_sum = 0.0f32;
        let mut energy_cnt = 0usize;
        let mut genre_freq: HashMap<String, usize> = HashMap::new();
        let mut key_freq: HashMap<String, usize> = HashMap::new();
        let mut tracks_out: Vec<DiscoveryTrackResult> = Vec::with_capacity(bucket.len());

        for (idx, sim) in bucket {
            let (tr, path, filename, _) = items[idx].0;
            if let Some(b) = tr.bpm.filter(|&x| x > 0.0) {
                cluster_bpms.push(b);
            }
            if let Some(e) = tr.energy {
                energy_sum += e;
                energy_cnt += 1;
            }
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
            let sim_rounded = (sim * 10.0).round() / 10.0;
            tracks_out.push(DiscoveryTrackResult {
                track_id: tr.track_id.clone(),
                path: path.clone(),
                filename: filename.clone(),
                artist: tr.artist.clone(),
                title: tr.title.clone(),
                genre: tr.genre.clone(),
                bpm: tr.bpm,
                key: tr.key.clone(),
                energy: tr.energy,
                duration_sec: tr.duration_sec,
                sonic_similarity: sim_rounded,
                bpm_score: 100.0,
                key_score: 100.0,
                energy_score: 100.0,
                score: sim_rounded,
                match_reasons: Vec::new(),
                detected_styles: Vec::new(),
                in_playlists_count: pl_count,
                available: Path::new(path).exists(),
            });
        }

        // Half/double time folded, like the seed tempo in discovery
        let avg_bpm = seed_tempo_center(&cluster_bpms).map(|b| (b * 10.0).round() / 10.0);
        let avg_energy = if energy_cnt > 0 {
            Some(((energy_sum / energy_cnt as f32) * 100.0).round() / 100.0)
        } else {
            None
        };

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
        let label = if label_parts.is_empty() {
            format!("{} faixas", tracks_out.len())
        } else {
            label_parts.join(" · ")
        };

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
        model_name: active_model,
        model_version: active_version,
    })
}
