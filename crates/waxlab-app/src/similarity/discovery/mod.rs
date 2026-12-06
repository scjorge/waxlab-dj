use anyhow::{anyhow, Error};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::db::{with_db, SimilarityDb, TrackRecord};
use super::embedding::load_embedding;
use super::playlists::get_tracks_db;
use super::search::{
    bpm_proximity, build_summary, calibrated_sim, camelot_compatibility, cosine_dot, energy_match, normalize_key,
    parse_camelot, sonic_baseline, sonic_pct, try_load_idx_into, vector_cache, TrackSummary, VectorMap, NEUTRAL_SCORE,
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
    /// Positive seeds without a sound analysis for the active model: they count with BPM, key and energy only
    pub seeds_without_sound: usize,
    pub avg_bpm: Option<f32>,
    pub top_keys: Vec<String>,
    pub results: Vec<DiscoveryTrackResult>,
    pub total_indexed: usize,
    /// Tracks the active model can't see (analyzed only with the older model)
    pub needs_reanalysis: usize,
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
    pub needs_reanalysis: usize,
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
    /// Position in the journey (0 = start track)
    pub index: usize,
    pub path: String,
    /// Locked slots: "duplicate" | "noEmbedding" | "notFound" | "outOfRange".
    /// Chosen tracks: "belowMinSimilarity" (no track reached the minimum similarity)
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryJourneyResponse {
    pub steps: Vec<JourneyStep>,
    /// Locked slots that couldn't be honoured and steps below the minimum similarity (shown to the user)
    pub warnings: Vec<JourneyWarning>,
    pub needs_reanalysis: usize,
    /// Analyzed tracks without an energy value (cleared by a formula upgrade until they are
    /// analyzed again): the energy arc cannot steer by them
    pub tracks_without_energy: usize,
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
    /// Pull the similarity reference away from these, like the seed search does
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub negative_paths: Vec<String>,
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
    pub needs_reanalysis: usize,
    pub model_name: String,
    pub model_version: String,
}

/// A library row: the track, its file path, file name and embedding path for the active model
/// (empty when the track has no analysis for it)
type Candidate = (TrackRecord, String, String, String);

/// Choose active similarity model (prefers discogs-effnet if any embeddings exist).
fn pick_active_model(db: &SimilarityDb) -> (&'static str, &'static str, usize) {
    let (_, _, effnet_count) = db.count_stats(EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION);
    if effnet_count > 0 {
        (EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM)
    } else {
        (SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION, EMBEDDING_DIM)
    }
}

/// Tracks the active model can't see: analyzed only with the spectral model while EffNet is
/// active. Discovery shows the count so they aren't hidden silently.
fn tracks_needing_reanalysis(db: &SimilarityDb, active_model: &str) -> usize {
    if active_model != EFFNET_MODEL_NAME {
        return 0;
    }
    db.count_analyzed_without(
        (SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION),
        (EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION),
    )
}

/// `track_id` as a candidate row even when it is outside the library scope or not analyzed:
/// seeds and journey endpoints count with their tags (BPM, key, energy) in those cases
fn track_row(db: &SimilarityDb, track_id: &str, model: (&str, &str, usize)) -> Option<Candidate> {
    let track = db.get_track(track_id)?;
    let (path, filename) = db.primary_file_for_track(track_id).unwrap_or_default();
    let embedding = db
        .list_analyses_for_track(track_id)
        .into_iter()
        .find(|a| a.model_name == model.0 && a.model_version == model.1 && a.embedding_dim == model.2)
        .map(|a| a.embedding_path)
        .unwrap_or_default();
    Some((track, path, filename, embedding))
}

/// Track ids of the seed `paths` plus the tracks of `playlist_node_id`, in order, without repeats
fn seed_track_ids(db: &SimilarityDb, paths: &[String], playlist_node_id: Option<&str>) -> Vec<String> {
    let mut ids: Vec<String> = paths
        .iter()
        .filter_map(|p| db.find_track_id_by_path(Path::new(p)))
        .collect();
    if let Some(pid) = playlist_node_id.filter(|p| !p.trim().is_empty()) {
        for item in get_tracks_db(db, pid).unwrap_or_default() {
            let tid = if item.track_id.is_empty() {
                db.find_track_id_by_path(Path::new(&item.path))
            } else {
                Some(item.track_id)
            };
            ids.extend(tid);
        }
    }
    let mut seen = HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    ids
}

/// A library row as a result. `scores` are sound, BPM, key, energy and total (0..100, shown with
/// one decimal). `available` is left true: callers check the disk only for what they return.
fn result_of(row: &Candidate, scores: [f32; 5], in_playlists_count: usize) -> DiscoveryTrackResult {
    let (tr, path, filename, _) = row;
    let [sonic, bpm, key, energy, total] = scores.map(scoring::r1);
    DiscoveryTrackResult {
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
        sonic_similarity: sonic,
        bpm_score: bpm,
        key_score: key,
        energy_score: energy,
        score: total,
        match_reasons: Vec::new(),
        detected_styles: Vec::new(),
        in_playlists_count,
        available: true,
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

fn ensure_vectors_loaded<'a, 'b>(
    cache_guard: &'a mut HashMap<(String, String), VectorMap>,
    model_name: &str,
    model_version: &str,
    dim: usize,
    candidates: impl IntoIterator<Item = &'b Candidate>,
) -> &'a VectorMap {
    let key = (model_name.to_string(), model_version.to_string());
    let vec_map = cache_guard.entry(key).or_insert_with(|| {
        let mut m = HashMap::new();
        try_load_idx_into(model_name, model_version, dim, &mut m);
        m
    });
    for (tr, _, _, emb_path) in candidates {
        if !emb_path.is_empty() && !vec_map.contains_key(&tr.track_id) {
            if let Ok(v) = load_embedding(Path::new(emb_path), dim) {
                vec_map.insert(tr.track_id.clone(), v);
            }
        }
    }
    vec_map
}

mod clusters;
mod galaxy;
mod journey;
mod scoring;
mod seeds;

pub use clusters::*;
pub use galaxy::*;
pub use journey::*;
use scoring::*;
pub use seeds::*;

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

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{params, Connection};

    fn db_with(tracks: &[(&str, Option<f32>, Option<&str>)], analyses: &[(&str, &str, &str, usize)]) -> SimilarityDb {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE tracks (track_id TEXT PRIMARY KEY, artist TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL DEFAULT '', album TEXT NOT NULL DEFAULT '', genre TEXT NOT NULL DEFAULT '',
                year INTEGER, duration_sec REAL NOT NULL DEFAULT 0, bpm REAL, key_str TEXT, energy REAL,
                created_at INTEGER NOT NULL DEFAULT 0, updated_at INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE audio_files (track_id TEXT NOT NULL, root_id TEXT NOT NULL, rel_path TEXT NOT NULL,
                filename TEXT NOT NULL DEFAULT '');
             CREATE TABLE audio_analyses (analysis_id TEXT PRIMARY KEY, track_id TEXT NOT NULL,
                model_name TEXT NOT NULL, model_version TEXT NOT NULL, embedding_dim INTEGER NOT NULL,
                embedding_path TEXT NOT NULL, decoded_audio_hash TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL, created_at INTEGER NOT NULL DEFAULT 0);",
        )
        .unwrap();
        for (id, bpm, key) in tracks {
            conn.execute(
                "INSERT INTO tracks (track_id, bpm, key_str) VALUES (?1, ?2, ?3)",
                params![id, bpm, key],
            )
            .unwrap();
        }
        for (i, (id, model, version, dim)) in analyses.iter().enumerate() {
            conn.execute(
                "INSERT INTO audio_analyses (analysis_id, track_id, model_name, model_version, embedding_dim,
                    embedding_path, status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'completed')",
                params![
                    format!("a{i}"),
                    id,
                    model,
                    version,
                    *dim as i64,
                    format!("emb/{id}_{model}.f32")
                ],
            )
            .unwrap();
        }
        SimilarityDb {
            base_dir: std::env::temp_dir().join("waxlab-discovery-test-unused"),
            db_path: std::path::PathBuf::new(),
            conn,
            detected_roots: Vec::new(),
            root_mounts: HashMap::new(),
        }
    }

    const EFFNET: (&str, &str, usize) = (EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM);

    // Seeds were read from the analyzed library rows only: a seed without an analysis for the
    // active model vanished, its BPM and key with it
    #[test]
    fn a_seed_without_analysis_is_still_a_row_with_its_tags() {
        let db = db_with(
            &[("tagged", Some(124.0), Some("8A")), ("analyzed", Some(120.0), None)],
            &[
                ("tagged", SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION, EMBEDDING_DIM),
                ("analyzed", EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM),
            ],
        );
        let (track, _, _, emb) = track_row(&db, "tagged", EFFNET).unwrap();
        assert_eq!((track.bpm, track.key.as_deref()), (Some(124.0), Some("8A")));
        assert_eq!(emb, "", "only a spectral analysis: no vector for EffNet");
        let (_, _, _, emb) = track_row(&db, "analyzed", EFFNET).unwrap();
        assert!(emb.ends_with(&format!("analyzed_{EFFNET_MODEL_NAME}.f32")), "{emb}");
        assert!(track_row(&db, "missing", EFFNET).is_none());
    }

    // With any EffNet analysis, tracks analyzed only with the spectral model were hidden silently
    #[test]
    fn counts_the_tracks_the_active_model_cannot_see() {
        let db = db_with(
            &[("a", None, None), ("b", None, None), ("c", None, None)],
            &[
                ("a", SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION, EMBEDDING_DIM),
                ("b", SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION, EMBEDDING_DIM),
                ("b", EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM),
                ("c", EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM),
            ],
        );
        assert_eq!(tracks_needing_reanalysis(&db, EFFNET_MODEL_NAME), 1);
        assert_eq!(tracks_needing_reanalysis(&db, SPECTRAL_MODEL_NAME), 0);
    }
}
