use anyhow::{anyhow, Error};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use super::db::{with_db, AudioAnalysisRecord, SimilarityDb, TrackRecord};
use super::embedding::load_embedding;
use super::{
    EFFNET_DIM, EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EMBEDDING_DIM, SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION,
};

pub(crate) type VectorMap = HashMap<String, Vec<f32>>;
static VECTOR_CACHE: OnceLock<Mutex<HashMap<(String, String), VectorMap>>> = OnceLock::new();

pub(crate) fn vector_cache() -> &'static Mutex<HashMap<(String, String), VectorMap>> {
    VECTOR_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn invalidate_vector_cache() {
    if let Ok(mut guard) = vector_cache().lock() {
        guard.clear();
    }
    // A rebuilt map can reuse the old one's address and size: its baseline must not be reused
    clear_baseline_cache();
}

/// Library baselines per vector map, keyed by (map address, size)
static BASELINE_CACHE: Mutex<Option<HashMap<(usize, usize), f32>>> = Mutex::new(None);

fn clear_baseline_cache() {
    if let Ok(mut c) = BASELINE_CACHE.lock() {
        *c = None;
    }
}

/// Score (0..1) of a metric that can't be measured because a value is missing on either side:
/// neither a match nor a clash. The one neutral value of similarity and discovery.
pub(crate) const NEUTRAL_SCORE: f32 = 0.5;

/// Energy closeness (0..1) of two energies on the 0..1 scale; `slope` sets how fast it falls
pub(crate) fn energy_match(a: Option<f32>, b: Option<f32>, slope: f32) -> Option<f32> {
    Some((1.0 - (a? - b?).abs() * slope).clamp(0.0, 1.0))
}

/// Load compact `.idx` snapshot into RAM in one sequential read when available.
/// The vectors of one model in the RAM cache, loaded from its index file the first time
fn model_vectors(
    cache: &mut HashMap<(String, String), VectorMap>,
    model_key: (String, String),
    dim: usize,
) -> &mut VectorMap {
    cache.entry(model_key).or_insert_with_key(|(model, version)| {
        let mut m = HashMap::new();
        try_load_idx_into(model, version, dim, &mut m);
        m
    })
}

pub(crate) fn try_load_idx_into(model_name: &str, model_version: &str, expected_dim: usize, map: &mut VectorMap) {
    let Ok(base_dir) = SimilarityDb::base_dir() else {
        return;
    };
    let idx_path = base_dir.join("index").join(format!("{model_name}_{model_version}.idx"));
    let Ok(bytes) = fs::read(&idx_path) else {
        return;
    };
    if bytes.len() < 8 {
        return;
    }
    let count = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    let dim = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    if dim != expected_dim {
        return;
    }
    let mut pos = 8usize;
    map.reserve(count);
    for _ in 0..count {
        if pos + 4 > bytes.len() {
            break;
        }
        let tid_len = u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as usize;
        pos += 4;
        if pos + tid_len + dim * 4 > bytes.len() {
            break;
        }
        let tid = String::from_utf8_lossy(&bytes[pos..pos + tid_len]).to_string();
        pos += tid_len;
        let mut vec = Vec::with_capacity(dim);
        for chunk in bytes[pos..pos + dim * 4].chunks_exact(4) {
            vec.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        pos += dim * 4;
        map.insert(tid, vec);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct SimilarityQuery {
    pub path: String,
    #[serde(default = "default_mode")]
    pub mode: String, // "sonic" | "dj"
    #[serde(default = "default_limit")]
    #[ts(as = "Option<usize>", optional)]
    pub limit: usize,
    pub bpm_tolerance: Option<f32>,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub only_compatible_key: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub same_genre_only: bool,
    pub min_similarity: Option<f32>,
}

fn default_mode() -> String {
    "sonic".to_string()
}

fn default_limit() -> usize {
    25
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackSummary {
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
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SimilarTrackResult {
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
    pub dj_compatibility: f32,
    pub score: f32,
    pub match_reasons: Vec<String>,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SimilarityResponse {
    pub source: TrackSummary,
    pub results: Vec<SimilarTrackResult>,
    pub total_indexed: usize,
    pub model_name: String,
    pub model_version: String,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SimilarityStats {
    pub total_tracks: usize,
    pub total_files: usize,
    pub analyzed_embeddings: usize,
    pub missing_files: usize,
    pub model_name: String,
    pub model_version: String,
    pub embedding_dim: usize,
    pub db_path: String,
}

#[inline]
/// Low anchor of the cosine distribution between random pairs of the library's vectors. Audio embeddings are never centered:
/// unrelated tracks commonly sit at 0.6..0.8, so raw cosine shown as "Sound %" reads far too high.
/// Cached per vector map (address + size, cleared when the maps are rebuilt); deterministic pair sampling.
pub(crate) fn sonic_baseline(map: &VectorMap) -> f32 {
    let key = (map as *const VectorMap as usize, map.len());
    if let Some(b) = BASELINE_CACHE
        .lock()
        .ok()
        .and_then(|c| c.as_ref().and_then(|m| m.get(&key).copied()))
    {
        return b;
    }
    // Too few tracks to estimate: fall back to raw cosine
    if map.len() < 20 {
        return 0.0;
    }
    let mut ids: Vec<&String> = map.keys().collect();
    ids.sort();
    let n = ids.len();
    let mut sample: Vec<f32> = Vec::with_capacity(4000);
    for i in 0..4000usize {
        let a = (i.wrapping_mul(7919)) % n;
        let b = (a + 1 + (i.wrapping_mul(104_729)) % (n - 1)) % n;
        if let (Some(va), Some(vb)) = (map.get(ids[a]), map.get(ids[b])) {
            sample.push(cosine_dot(va, vb));
        }
    }
    // 0% anchor = 5th percentile of random pairs: only the least related ~5% clamp to 0, so the
    // ranking stays readable across the whole range while unrelated tracks no longer read as ~75%
    sample.sort_by(|x, y| x.total_cmp(y));
    let base = sample.get(sample.len() / 20).copied().unwrap_or(0.0);
    let base = base.clamp(0.0, 0.9);
    if let Ok(mut c) = BASELINE_CACHE.lock() {
        let m = c.get_or_insert_with(HashMap::new);
        if m.len() > 16 {
            m.clear();
        }
        m.insert(key, base);
    }
    base
}

/// Cosine rescaled against the library baseline: least related random pairs = 0, identical = 1
pub(crate) fn calibrated_sim(raw_cos: f32, baseline: f32) -> f32 {
    ((raw_cos - baseline) / (1.0 - baseline).max(1e-3)).clamp(0.0, 1.0)
}

/// "Sound %" (0..100) between two vectors of `map`'s library
pub(crate) fn sonic_pct(raw_cos: f32, baseline: f32) -> f32 {
    calibrated_sim(raw_cos, baseline) * 100.0
}

pub(crate) fn cosine_dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = 0.0f32;
    for (x, y) in a.iter().zip(b.iter()) {
        sum += x * y;
    }
    sum.clamp(-1.0, 1.0)
}

/// Parse a musical key in any common notation into Camelot `(number 1..12, 'A' minor | 'B' major)`.
/// Accepts Camelot ("8A", "08a"), Open Key ("1m", "12d") and standard notation
/// ("Am", "A minor", "Amin", "G#m", "Bbm", "C", "Cmaj", "F# major", "E♭m").
pub(crate) fn parse_camelot(key: &str) -> Option<(i32, char)> {
    let k: String = key.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if k.is_empty() {
        return None;
    }
    let first = k.chars().next()?;

    // Camelot / Open Key: number + letter
    if first.is_ascii_digit() {
        let digits: String = k.chars().take_while(|c| c.is_ascii_digit()).collect();
        let rest = k[digits.len()..].to_lowercase();
        let num: i32 = digits.parse().ok()?;
        if !(1..=12).contains(&num) {
            return None;
        }
        return match rest.as_str() {
            "a" => Some((num, 'A')),
            "b" => Some((num, 'B')),
            // Open Key 1m = Am = 8A, 1d = C = 8B
            "m" => Some(((num + 6) % 12 + 1, 'A')),
            "d" => Some(((num + 6) % 12 + 1, 'B')),
            _ => None,
        };
    }

    // Standard notation: note letter, optional accidental, optional mode
    let mut chars = k.chars().peekable();
    let note = chars.next()?.to_ascii_uppercase();
    let mut pc: i32 = match note {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    match chars.peek() {
        Some('#') | Some('♯') => {
            pc += 1;
            chars.next();
        }
        Some('b') | Some('♭') => {
            pc -= 1;
            chars.next();
        }
        _ => {}
    }
    let pc = pc.rem_euclid(12) as usize;
    let mode: String = chars.collect::<String>().to_lowercase();
    let minor = match mode.as_str() {
        "" | "maj" | "major" | "ma" | "dur" => false,
        "m" | "min" | "minor" | "mi" | "moll" => true,
        _ => return None,
    };
    // Camelot number by pitch class (C, C#, D, ... B)
    const MINOR: [i32; 12] = [5, 12, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10];
    const MAJOR: [i32; 12] = [8, 3, 10, 5, 12, 7, 2, 9, 4, 11, 6, 1];
    Some(if minor { (MINOR[pc], 'A') } else { (MAJOR[pc], 'B') })
}

/// Normalize any supported key notation to Camelot text ("8A")
pub(crate) fn normalize_key(key: &str) -> Option<String> {
    parse_camelot(key).map(|(n, l)| format!("{n}{l}"))
}

#[cfg(test)]
mod key_tests {
    use super::parse_camelot;

    #[test]
    fn notations() {
        for (k, exp) in [
            ("8A", (8, 'A')),
            ("08a", (8, 'A')),
            ("12B", (12, 'B')),
            ("1m", (8, 'A')),
            ("1d", (8, 'B')),
            ("6m", (1, 'A')),
            ("12m", (7, 'A')),
            ("2d", (9, 'B')),
            ("Am", (8, 'A')),
            ("A minor", (8, 'A')),
            ("Amin", (8, 'A')),
            ("G#m", (1, 'A')),
            ("Abm", (1, 'A')),
            ("Bbm", (3, 'A')),
            ("E♭m", (2, 'A')),
            ("C", (8, 'B')),
            ("Cmaj", (8, 'B')),
            ("F# major", (2, 'B')),
            ("B", (1, 'B')),
            ("Em", (9, 'A')),
            ("Cm", (5, 'A')),
            ("Db", (3, 'B')),
        ] {
            assert_eq!(parse_camelot(k), Some(exp), "{k}");
        }
        for k in ["", "13A", "0B", "H", "Xm", "8C", "Am7"] {
            assert_eq!(parse_camelot(k), None, "{k}");
        }
    }
}

#[cfg(test)]
mod score_tests {
    use super::*;

    // An unknown energy used to score 0.6 (60%), above a known moderate difference
    #[test]
    fn missing_values_score_the_one_neutral_value() {
        let (_, dj_unknown) = compute_sonic_and_dj_pct(1.0, 0.0, None, None, Some(0.5), None);
        let neutral = 0.52 + (0.22 + 0.18 + 0.08) * NEUTRAL_SCORE;
        assert!((dj_unknown - neutral * 100.0).abs() < 0.01, "{dj_unknown}");
        assert_eq!(energy_match(Some(0.5), None, 1.4), None);
        assert_eq!(energy_match(None, Some(0.5), 1.4), None);
        let moderate = energy_match(Some(0.5), Some(0.8), 1.4).unwrap();
        assert!((moderate - 0.58).abs() < 1e-4, "{moderate}");
    }

    // The baseline cache was keyed by (address, size) only: a map rebuilt at the same address
    // with the same size kept the old library's baseline
    #[test]
    fn invalidating_the_vectors_forgets_the_baselines() {
        let mut map = VectorMap::new();
        for i in 0..30 {
            let v: Vec<f32> = (0..4).map(|j| if (i + j) % 4 == 0 { 1.0 } else { 0.1 }).collect();
            map.insert(format!("t{i:02}"), v);
        }
        sonic_baseline(&map);
        assert!(BASELINE_CACHE.lock().unwrap().as_ref().is_some_and(|m| !m.is_empty()));
        invalidate_vector_cache();
        assert!(BASELINE_CACHE.lock().unwrap().is_none());
    }
}

pub(crate) fn camelot_compatibility(a: Option<&str>, b: Option<&str>) -> Option<f32> {
    let (na, la) = parse_camelot(a?)?;
    let (nb, lb) = parse_camelot(b?)?;
    if na == nb && la == lb {
        return Some(1.0); // Exact match
    }
    let diff = ((na - nb).abs()).min(12 - (na - nb).abs());
    if la == lb && diff == 1 {
        return Some(0.92); // +/- 1 on wheel
    }
    if na == nb && la != lb {
        return Some(0.88); // Relative major/minor
    }
    if la == lb && diff == 2 {
        return Some(0.65); // Energy boost (+2)
    }
    Some(0.25)
}

pub(crate) fn bpm_proximity(a: Option<f32>, b: Option<f32>) -> Option<(f32, f32)> {
    let ba = a?;
    let bb = b?;
    if ba <= 0.0 || bb <= 0.0 {
        return None;
    }
    let direct_diff = (ba - bb).abs();
    let half_diff = (ba - bb * 0.5).abs();
    let double_diff = (ba - bb * 2.0).abs();
    let min_diff = direct_diff.min(half_diff).min(double_diff);
    let score = (1.0 - (min_diff / 14.0)).clamp(0.0, 1.0);
    Some((score, min_diff))
}

pub(crate) fn build_summary(tr: &TrackRecord, path: String, filename: String) -> TrackSummary {
    TrackSummary {
        track_id: tr.track_id.clone(),
        path,
        filename,
        artist: tr.artist.clone(),
        title: tr.title.clone(),
        genre: tr.genre.clone(),
        bpm: tr.bpm,
        key: tr.key.clone(),
        energy: tr.energy,
        duration_sec: tr.duration_sec,
    }
}

fn select_source_analysis(db: &SimilarityDb, source_tid: &str) -> Option<AudioAnalysisRecord> {
    let analyses = db.list_analyses_for_track(source_tid);
    analyses
        .iter()
        .find(|a| {
            a.model_name == EFFNET_MODEL_NAME
                && a.model_version == EFFNET_MODEL_VERSION
                && Path::new(&a.embedding_path).exists()
        })
        .or_else(|| {
            analyses.iter().find(|a| {
                a.model_name == SPECTRAL_MODEL_NAME
                    && a.model_version == SPECTRAL_MODEL_VERSION
                    && Path::new(&a.embedding_path).exists()
            })
        })
        .cloned()
}

fn compute_sonic_and_dj_pct(
    raw_cos: f32,
    baseline: f32,
    bpm_info: Option<(f32, f32)>,
    key_compat: Option<f32>,
    source_energy: Option<f32>,
    cand_energy: Option<f32>,
) -> (f32, f32) {
    let sim = calibrated_sim(raw_cos, baseline);
    let sonic_pct = sim * 100.0;
    let bpm_score = bpm_info.map(|(s, _)| s).unwrap_or(NEUTRAL_SCORE);
    let key_score = key_compat.unwrap_or(NEUTRAL_SCORE);
    let energy_score = energy_match(source_energy, cand_energy, 1.4).unwrap_or(NEUTRAL_SCORE);
    let dj_pct =
        ((sim * 0.52) + (bpm_score * 0.22) + (key_score * 0.18) + (energy_score * 0.08)).clamp(0.0, 1.0) * 100.0;
    (sonic_pct, dj_pct)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackScoreQuery {
    pub source_path: String,
    pub target_track_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackScoreEntry {
    pub sonic: f32,
    pub dj: f32,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackScoresResponse {
    pub source_path: String,
    pub source_track_id: Option<String>,
    pub source_analyzed: bool,
    pub model_name: String,
    pub model_version: String,
    pub scores: HashMap<String, TrackScoreEntry>,
}

pub fn find_similar(query: SimilarityQuery) -> Result<SimilarityResponse, Error> {
    let target_path = Path::new(&query.path);

    // Snapshot candidate metadata + embedding paths under lock, then do disk/math outside if needed
    let (source_summary, source_emb_path, active_model, active_version, active_dim, candidates, total_indexed) =
        with_db(|db| {
            let source_tid = db
                .find_track_id_by_path(target_path)
                .ok_or_else(|| anyhow!("Track not analyzed for similarity yet"))?;

            let source_track = db
                .get_track(&source_tid)
                .ok_or_else(|| anyhow!("Track record missing"))?;

            let (src_path, src_filename) = db
                .primary_file_for_track(&source_tid)
                .unwrap_or_else(|| (query.path.clone(), String::new()));

            let source_analysis = select_source_analysis(db, &source_tid)
                .ok_or_else(|| anyhow!("Embedding not found for this track. Analyze it first."))?;

            let cand_list = db.list_candidates(
                &source_tid,
                &source_analysis.model_name,
                &source_analysis.model_version,
                source_analysis.embedding_dim,
            );

            let total_indexed = cand_list.len() + 1;
            Ok((
                build_summary(&source_track, src_path, src_filename),
                source_analysis.embedding_path,
                source_analysis.model_name,
                source_analysis.model_version,
                source_analysis.embedding_dim,
                cand_list,
                total_indexed,
            ))
        })?;

    let source_vec = load_embedding(Path::new(&source_emb_path), active_dim)?;
    let is_dj_mode = query.mode == "dj";
    let min_sim = query.min_similarity.unwrap_or(0.0);

    // Ensure RAM cache is warm for (active_model, active_version); load only missing vectors from disk
    let mut cache_guard = vector_cache()
        .lock()
        .map_err(|_| anyhow!("Vector cache lock poisoned"))?;
    let model_key = (active_model.clone(), active_version.clone());
    let vec_map = model_vectors(&mut cache_guard, model_key, active_dim);
    for (tr, _, _, emb_path) in &candidates {
        if !vec_map.contains_key(&tr.track_id) {
            if let Ok(v) = load_embedding(Path::new(emb_path), active_dim) {
                vec_map.insert(tr.track_id.clone(), v);
            }
        }
    }

    let baseline = sonic_baseline(vec_map);
    let mut scored: Vec<SimilarTrackResult> = Vec::with_capacity(candidates.len());

    for (tr, path, filename, _) in candidates {
        // Optional metadata pre-filters
        if query.same_genre_only && !source_summary.genre.is_empty() {
            if !tr.genre.eq_ignore_ascii_case(&source_summary.genre) {
                continue;
            }
        }

        if let Some(tol) = query.bpm_tolerance {
            if let Some((_, diff)) = bpm_proximity(source_summary.bpm, tr.bpm) {
                if diff > tol {
                    continue;
                }
            }
        }

        let key_compat = camelot_compatibility(source_summary.key.as_deref(), tr.key.as_deref());
        if query.only_compatible_key {
            if key_compat.unwrap_or(0.0) < 0.85 {
                continue;
            }
        }

        let Some(cand_vec) = vec_map.get(&tr.track_id) else {
            continue;
        };

        let raw_cos = cosine_dot(&source_vec, cand_vec);
        let bpm_info = bpm_proximity(source_summary.bpm, tr.bpm);
        let (sonic_pct, dj_pct) = compute_sonic_and_dj_pct(
            raw_cos,
            baseline,
            bpm_info,
            key_compat,
            source_summary.energy,
            tr.energy,
        );

        if sonic_pct < min_sim {
            continue;
        }

        let final_score = if is_dj_mode { dj_pct } else { sonic_pct };

        let mut reasons = Vec::new();
        reasons.push(format!("Sound {:.0}%", sonic_pct));
        if let Some((_, diff)) = bpm_info {
            if diff <= 3.0 {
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

        scored.push(SimilarTrackResult {
            track_id: tr.track_id,
            path,
            filename,
            artist: tr.artist,
            title: tr.title,
            genre: tr.genre,
            bpm: tr.bpm,
            key: tr.key,
            energy: tr.energy,
            duration_sec: tr.duration_sec,
            sonic_similarity: (sonic_pct * 10.0).round() / 10.0,
            dj_compatibility: (dj_pct * 10.0).round() / 10.0,
            score: (final_score * 10.0).round() / 10.0,
            match_reasons: reasons,
            available: true,
        });
    }

    drop(cache_guard);

    scored.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(query.limit.max(1).min(200));

    // Only stat() files for the final Top-N results instead of 40,000+ candidates
    for item in &mut scored {
        item.available = Path::new(&item.path).exists();
    }

    Ok(SimilarityResponse {
        source: source_summary,
        results: scored,
        total_indexed,
        model_name: active_model,
        model_version: active_version,
    })
}

/// Score a specific list of track IDs (e.g. a playlist) against the currently playing source track.
pub fn score_tracks(query: TrackScoreQuery) -> Result<TrackScoresResponse, Error> {
    let target_path = Path::new(&query.source_path);

    enum LookupResult {
        Unanalyzed(Option<String>),
        Ready {
            source_track: TrackRecord,
            source_emb_path: String,
            model_name: String,
            model_version: String,
            embedding_dim: usize,
            candidates: Vec<(TrackRecord, String)>,
        },
    }

    let lookup = with_db(|db| {
        let Some(source_tid) = db.find_track_id_by_path(target_path) else {
            return Ok(LookupResult::Unanalyzed(None));
        };
        let Some(source_track) = db.get_track(&source_tid) else {
            return Ok(LookupResult::Unanalyzed(Some(source_tid)));
        };
        let Some(source_analysis) = select_source_analysis(db, &source_tid) else {
            return Ok(LookupResult::Unanalyzed(Some(source_tid)));
        };
        let candidates = db.list_candidates_by_ids(
            &query.target_track_ids,
            &source_tid,
            &source_analysis.model_name,
            &source_analysis.model_version,
            source_analysis.embedding_dim,
        );
        Ok(LookupResult::Ready {
            source_track,
            source_emb_path: source_analysis.embedding_path,
            model_name: source_analysis.model_name,
            model_version: source_analysis.model_version,
            embedding_dim: source_analysis.embedding_dim,
            candidates,
        })
    })?;

    let (source_track, source_emb_path, active_model, active_version, active_dim, candidates) = match lookup {
        LookupResult::Unanalyzed(source_track_id) => {
            return Ok(TrackScoresResponse {
                source_path: query.source_path,
                source_track_id,
                source_analyzed: false,
                model_name: String::new(),
                model_version: String::new(),
                scores: HashMap::new(),
            });
        }
        LookupResult::Ready {
            source_track,
            source_emb_path,
            model_name,
            model_version,
            embedding_dim,
            candidates,
        } => (
            source_track,
            source_emb_path,
            model_name,
            model_version,
            embedding_dim,
            candidates,
        ),
    };

    if candidates.is_empty() {
        return Ok(TrackScoresResponse {
            source_path: query.source_path,
            source_track_id: Some(source_track.track_id),
            source_analyzed: true,
            model_name: active_model,
            model_version: active_version,
            scores: HashMap::new(),
        });
    }

    let mut cache_guard = vector_cache()
        .lock()
        .map_err(|_| anyhow!("Vector cache lock poisoned"))?;
    let model_key = (active_model.clone(), active_version.clone());
    let vec_map = model_vectors(&mut cache_guard, model_key, active_dim);

    let source_vec = if let Some(v) = vec_map.get(&source_track.track_id) {
        v.clone()
    } else {
        let v = load_embedding(Path::new(&source_emb_path), active_dim)?;
        vec_map.insert(source_track.track_id.clone(), v.clone());
        v
    };

    for (tr, emb_path) in &candidates {
        if !vec_map.contains_key(&tr.track_id) {
            if let Ok(v) = load_embedding(Path::new(emb_path), active_dim) {
                vec_map.insert(tr.track_id.clone(), v);
            }
        }
    }

    let baseline = sonic_baseline(vec_map);
    let mut scores = HashMap::with_capacity(candidates.len());
    for (tr, _) in candidates {
        let Some(cand_vec) = vec_map.get(&tr.track_id) else {
            continue;
        };
        let raw_cos = cosine_dot(&source_vec, cand_vec);
        let bpm_info = bpm_proximity(source_track.bpm, tr.bpm);
        let key_compat = camelot_compatibility(source_track.key.as_deref(), tr.key.as_deref());
        let (sonic_pct, dj_pct) =
            compute_sonic_and_dj_pct(raw_cos, baseline, bpm_info, key_compat, source_track.energy, tr.energy);
        scores.insert(
            tr.track_id,
            TrackScoreEntry {
                sonic: (sonic_pct * 10.0).round() / 10.0,
                dj: (dj_pct * 10.0).round() / 10.0,
            },
        );
    }

    Ok(TrackScoresResponse {
        source_path: query.source_path,
        source_track_id: Some(source_track.track_id),
        source_analyzed: true,
        model_name: active_model,
        model_version: active_version,
        scores,
    })
}

pub fn get_stats() -> Result<SimilarityStats, Error> {
    with_db(|db| {
        let (total_tracks, total_files, effnet_count) = db.count_stats(EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION);
        let (_, _, spectral_count) = db.count_stats(SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION);

        let (model_name, model_version, embedding_dim, analyzed_embeddings) = if effnet_count > 0 {
            (EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM, effnet_count)
        } else {
            (
                SPECTRAL_MODEL_NAME,
                SPECTRAL_MODEL_VERSION,
                EMBEDDING_DIM,
                spectral_count,
            )
        };

        let missing_files = db.count_missing_files();

        Ok(SimilarityStats {
            total_tracks,
            total_files,
            analyzed_embeddings,
            missing_files,
            model_name: model_name.to_string(),
            model_version: model_version.to_string(),
            embedding_dim,
            db_path: db.db_path.to_string_lossy().to_string(),
        })
    })
}

pub fn purge_missing() -> Result<(usize, SimilarityStats), Error> {
    let purged = with_db(|db| db.purge_missing_files())?;
    let stats = rebuild_index()?;
    Ok((purged, stats))
}

/// Verify embedding files & physical audio availability, and write a compact binary index snapshot.
pub fn rebuild_index() -> Result<SimilarityStats, Error> {
    with_db(|db| {
        db.refresh_file_availability()?;

        let index_dir = db.base_dir.join("index");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &index_dir)?;

        for (m_name, m_ver, m_dim) in [
            (EFFNET_MODEL_NAME, EFFNET_MODEL_VERSION, EFFNET_DIM),
            (SPECTRAL_MODEL_NAME, SPECTRAL_MODEL_VERSION, EMBEDDING_DIM),
        ] {
            let mut valid_entries: Vec<(String, Vec<f32>)> = Vec::new();
            for (tid, emb_path) in db.list_model_embeddings(m_name, m_ver) {
                if let Ok(vec) = load_embedding(Path::new(&emb_path), m_dim) {
                    valid_entries.push((tid, vec));
                }
            }
            let idx_path = index_dir.join(format!("{m_name}_{m_ver}.idx"));
            let mut buf = Vec::with_capacity(8 + valid_entries.len() * (36 + m_dim * 4));
            buf.extend_from_slice(&(valid_entries.len() as u32).to_le_bytes());
            buf.extend_from_slice(&(m_dim as u32).to_le_bytes());
            for (tid, vec) in &valid_entries {
                let tid_bytes = tid.as_bytes();
                buf.extend_from_slice(&(tid_bytes.len() as u32).to_le_bytes());
                buf.extend_from_slice(tid_bytes);
                for &v in vec {
                    buf.extend_from_slice(&v.to_le_bytes());
                }
            }
            waxlab_fs::write_atomic(waxlab_fs::real(), &idx_path, &buf)?;
        }

        Ok(())
    })?;
    invalidate_vector_cache();
    get_stats()
}
