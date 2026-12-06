//! Library and similarity (task 3.12): the library index (folders scanned into the SQLite
//! database), its queries, similarity search and discovery. The database and the search engine are
//! `crate::similarity` (the SQLite adapter); [`SqliteLibrary`] is the `LibraryRepo` the other use
//! cases notify.
//!
//! Queries answer `{action, ok: true, <key>: …}` or `{action, ok: false, error}`.
//!
//! Scan events: `libraryScanProgress {stage: "scanning" | "indexing", folder, currentSubdir,
//! folderIndex, totalFolders, dirsScanned, loaded, total, added}`, then `libraryScanDone
//! {ok, cancelled, added, updated, data}`.

use crate::context::{AppContext, LibraryRepo};
use crate::jobs::{JobKind, JobToken, Policy, Ticket};
use crate::similarity::{self, db::with_db, discovery, search};
use anyhow::Error;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The library database of the app
pub struct SqliteLibrary;

impl LibraryRepo for SqliteLibrary {
    fn file_moved(&self, old: &Path, new: &Path, keep_old: bool) {
        let _ = with_db(|db| {
            db.on_file_moved_or_converted(old, new, keep_old);
            Ok(())
        });
    }

    fn paths_moved(&self, pairs: &[(String, String)]) {
        if pairs.is_empty() {
            return;
        }
        let _ = with_db(|db| {
            db.sync_paths_moved(pairs);
            Ok(())
        });
        search::invalidate_vector_cache();
    }

    fn files_deleted(&self, paths: &[String]) {
        if paths.is_empty() {
            return;
        }
        let _ = with_db(|db| {
            db.on_files_deleted(paths);
            Ok(())
        });
        search::invalidate_vector_cache();
    }

    fn tags_updated(&self, path: &Path) {
        let _ = with_db(|db| {
            db.on_track_tags_updated(path);
            Ok(())
        });
    }
}

/// `(ok, data, error)` of a query, for the `{ok: true, <key>: data}` / `{ok: false, error}`
/// replies
pub fn outcome<T>(result: Result<T, Error>) -> (bool, Option<T>, Option<String>) {
    match result {
        Ok(data) => (true, Some(data), None),
        Err(e) => (false, None, Some(e.to_string())),
    }
}

/// Build a `{ok, <key>, error}` reply variant of `LibraryEvent`
macro_rules! reply {
    ($variant:ident, $key:ident, $result:expr) => {{
        let (ok, $key, error) = outcome($result);
        Value::from(LibraryEvent::$variant { ok, $key, error })
    }};
}

// ---- Similarity and discovery queries ----

pub fn find_similar(query: search::SimilarityQuery) -> Value {
    reply!(SimilarityResults, data, search::find_similar(query))
}

pub fn score_tracks(source_path: String, target_track_ids: Vec<String>) -> Value {
    let q = search::TrackScoreQuery {
        source_path,
        target_track_ids,
    };
    reply!(SimilarityTrackScores, data, search::score_tracks(q))
}

pub fn discover_by_seeds(query: discovery::DiscoverySeedQuery) -> Value {
    reply!(DiscoveryResults, data, discovery::discover_by_seeds(query))
}

pub fn discover_journey(query: discovery::DiscoveryJourneyQuery) -> Value {
    reply!(DiscoveryJourneyResults, data, discovery::discover_journey(query))
}

pub fn discover_galaxy_map(query: discovery::DiscoveryMapQuery) -> Value {
    reply!(DiscoveryMapResults, data, discovery::discover_galaxy_map(query))
}

pub fn discover_journey_alternatives(query: discovery::DiscoveryJourneyAlternativesQuery) -> Value {
    reply!(
        DiscoveryJourneyAlternativesResults,
        data,
        discovery::discover_journey_alternatives(query)
    )
}

pub fn discover_clusters(query: discovery::DiscoveryClustersQuery) -> Value {
    reply!(DiscoveryClustersResults, data, discovery::discover_clusters(query))
}

pub fn discovery_track_search(query: &str, limit: Option<usize>) -> Value {
    reply!(
        DiscoveryTrackSearchResults,
        data,
        discovery::search_tracks_for_discovery(query, limit.unwrap_or(25))
    )
}

/// `similarityStats {stats}`
pub fn stats() -> Value {
    reply!(SimilarityStats, stats, search::get_stats())
}

/// Rebuild the vector index: `similarityStats {stats}`
pub fn rebuild_index() -> Value {
    reply!(SimilarityStats, stats, search::rebuild_index())
}

/// Drop tracks whose files are gone: `similarityPurged {purged, stats}`
pub fn purge_missing() -> Value {
    match search::purge_missing() {
        Ok((purged, stats)) => LibraryEvent::SimilarityPurged {
            ok: true,
            purged: Some(purged),
            stats: Some(stats),
            error: None,
        }
        .into(),
        Err(e) => LibraryEvent::SimilarityPurged {
            ok: false,
            purged: None,
            stats: None,
            error: Some(e.to_string()),
        }
        .into(),
    }
}

// ---- Library roots (drives / folders the library lives on) ----

fn roots_state(db: &similarity::db::SimilarityDb) -> RootsState {
    RootsState {
        roots: db.list_library_roots(),
        missing_samples: db.list_missing_files(20),
    }
}

/// Roots with their mount state, re-pointing roots whose drive came back at another letter /
/// mount point: `similarityRoots {autoUpdated, roots, missingSamples}`
pub fn roots(stream_download_dir: Option<&str>) -> Result<Value, Error> {
    let (updated, v) = with_db(|db| {
        let updated = db.sync_mounted_roots(stream_download_dir);
        Ok((
            updated,
            Value::from(LibraryEvent::SimilarityRoots {
                auto_updated: updated,
                state: roots_state(db),
            }),
        ))
    })?;
    if updated > 0 {
        search::invalidate_vector_cache();
    }
    Ok(v)
}

/// Point a root at its new location: `similarityRootRelinked {updated, roots, missingSamples}`
pub fn relink_root(root_id: &str, new_path: &Path) -> Result<Value, Error> {
    let v = with_db(|db| {
        let updated = db.relink_root(root_id, new_path);
        Ok(Value::from(LibraryEvent::SimilarityRootRelinked {
            updated,
            state: roots_state(db),
        }))
    })?;
    search::invalidate_vector_cache();
    Ok(v)
}

/// Missing files under `old` found under `new`: `similarityMissingRelocated {updated, …}`
pub fn relocate_missing(old: &Path, new: &Path) -> Result<Value, Error> {
    let v = with_db(|db| {
        let updated = db.relocate_missing_prefix(old, new);
        Ok(Value::from(LibraryEvent::SimilarityMissingRelocated {
            updated,
            state: roots_state(db),
        }))
    })?;
    search::invalidate_vector_cache();
    Ok(v)
}

// ---- Library queries ----

/// Which folders are the library (and which are left out): `libraryConfigSynced`
pub fn sync_config(roots: Vec<String>, excluded: Vec<String>) -> Value {
    similarity::set_library_scope(roots, excluded);
    LibraryEvent::LibraryConfigSynced { ok: true }.into()
}

/// `libraryAnalyzedPaths {paths}`
pub fn analyzed_paths() -> Value {
    reply!(LibraryAnalyzedPaths, paths, with_db(|db| Ok(db.list_analyzed_paths())))
}

/// `libraryDashboard {data}`
pub fn dashboard() -> Value {
    reply!(LibraryDashboard, data, with_db(|db| Ok(db.library_dashboard_stats())))
}

/// Files indexed twice (same track): `libraryDuplicatePaths {items: [{path, trackId}]}`
pub fn duplicate_paths() -> Value {
    let items: Vec<DuplicatePath> = with_db(|db| Ok(db.library_duplicate_paths()))
        .unwrap_or_default()
        .into_iter()
        .map(|(path, track_id)| DuplicatePath {
            format: similarity::db::tag_format(&path),
            path,
            track_id,
        })
        .collect();
    LibraryEvent::LibraryDuplicatePaths { items }.into()
}

/// The library tracks: `libraryTracksResults {data}`. Tracks indexed without a duration get it
/// in the background, once per app run (`libraryDurationsUpdated {updates}` as they come).
pub fn tracks(ctx: &AppContext, query: Option<&str>, only_unanalyzed: bool, limit: Option<usize>) -> Value {
    let res =
        with_db(|db| Ok(db.list_library_tracks(query.unwrap_or(""), only_unanalyzed, limit.unwrap_or(1_000_000))));
    if let Ok(data) = &res {
        if data.tracks.iter().any(|t| t.available && t.duration_sec <= 0.0) {
            start_duration_backfill(ctx);
        }
    }
    reply!(LibraryTracksResults, data, res)
}

/// Whether the duration backfill already ran in this process
#[derive(Default)]
struct DurationBackfill(std::sync::atomic::AtomicBool);

fn start_duration_backfill(ctx: &AppContext) {
    // Once per run: files whose duration can't be read would be retried on every listing
    if ctx
        .state::<DurationBackfill>()
        .0
        .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        return;
    }
    let events = ctx.events.clone();
    std::thread::spawn(move || {
        let missing = with_db(|db| Ok(db.list_tracks_missing_duration())).unwrap_or_default();
        for chunk in missing.chunks(200) {
            let updates = read_durations(chunk);
            if !updates.is_empty() {
                events.emit(LibraryEvent::LibraryDurationsUpdated { updates }.into());
            }
        }
    });
}

/// Read the durations of `(file id, track id, path)` rows (a few threads), store them and return
/// `{path, durationSec}` for the UI
fn read_durations(chunk: &[(String, String, PathBuf)]) -> Vec<DurationUpdate> {
    let workers = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 4))
        .unwrap_or(4)
        .min(chunk.len());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::<(String, String, String, f32)>::new());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((fid, tid, p)) = chunk.get(i) else {
                    break;
                };
                if let Some(ms) = waxlab_tag::read_audio_properties(p).duration_ms {
                    let dur = (ms as f32) / 1000.0;
                    if dur > 0.0 {
                        if let Ok(mut g) = out.lock() {
                            g.push((fid.clone(), tid.clone(), p.to_string_lossy().to_string(), dur));
                        }
                    }
                }
            });
        }
    });
    let rows = out.into_inner().unwrap_or_default();
    let db_rows: Vec<(String, String, f32)> = rows.iter().map(|(f, t, _, d)| (f.clone(), t.clone(), *d)).collect();
    if !db_rows.is_empty() {
        let _ = with_db(|db| {
            db.update_track_durations_batch(&db_rows);
            Ok(())
        });
    }
    rows.into_iter()
        .map(|(_, _, path, duration_sec)| DurationUpdate { path, duration_sec })
        .collect()
}

// ---- Library scan ----

/// A file to (re)index: `(root index, root, path)`
type Found = (usize, String, PathBuf);

/// What the folder walk found
pub struct Discovered {
    pub files: Vec<Found>,
    pub total_folders: usize,
    pub dirs_scanned: usize,
    pub cancelled: bool,
}

/// Walk the library roots for audio files that are new or changed since indexed (`existing`:
/// path → (size, mtime)). Folders outside the library scope and hidden entries are skipped;
/// leftovers of interrupted safe rewrites older than an hour are removed (the original is intact).
pub fn discover(
    ctx: &AppContext,
    roots: &[String],
    existing: &HashMap<String, (u64, i64)>,
    stop: &JobToken,
    mut on_progress: impl FnMut(Value),
) -> Discovered {
    let mut files: Vec<Found> = Vec::new();
    let mut dirs_scanned = 0usize;
    let mut last_emit = Instant::now() - Duration::from_millis(200);
    let valid_roots: Vec<&String> = roots.iter().filter(|r| Path::new(r).is_dir()).collect();
    let total_folders = valid_roots.len();
    for (fi, root_str) in valid_roots.into_iter().enumerate() {
        let mut stack: Vec<PathBuf> = vec![PathBuf::from(root_str)];
        while let Some(dir) = stack.pop() {
            if stop.is_stopped() {
                return Discovered {
                    files,
                    total_folders,
                    dirs_scanned,
                    cancelled: true,
                };
            }
            dirs_scanned += 1;
            let dir_str = dir.to_string_lossy().to_string();
            if last_emit.elapsed() >= Duration::from_millis(80) {
                last_emit = Instant::now();
                on_progress(
                    LibraryEvent::LibraryScanProgress(ScanProgress {
                        stage: ScanStage::Scanning,
                        folder: root_str.clone(),
                        current_subdir: dir_str.clone(),
                        folder_index: fi + 1,
                        total_folders,
                        dirs_scanned,
                        loaded: 0,
                        total: files.len(),
                        added: 0,
                    })
                    .into(),
                );
            }
            if !similarity::is_path_in_library(&dir_str) {
                continue;
            }
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let p = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') {
                    if waxlab_tag::is_safe_rewrite_temp(&name) {
                        let stale = entry
                            .metadata()
                            .and_then(|m| m.modified())
                            .ok()
                            .and_then(|t| t.elapsed().ok())
                            .is_some_and(|age| age.as_secs() > 3600);
                        if stale {
                            let _ = waxlab_fs::remove_temp_file(ctx.fs.as_ref(), &p);
                        }
                    }
                    continue;
                }
                if p.is_dir() {
                    if similarity::is_path_in_library(&p.to_string_lossy()) {
                        stack.push(p);
                    }
                    continue;
                }
                let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
                if similarity::db::is_library_audio_ext(ext) {
                    let changed = match existing.get(p.to_string_lossy().as_ref()) {
                        None => true,
                        // Already indexed: read again only if it changed on disk
                        Some(&stat) => similarity::identity::get_file_stat(&p) != stat,
                    };
                    if changed {
                        files.push((fi, root_str.clone(), p));
                    }
                }
            }
        }
    }
    Discovered {
        files,
        total_folders,
        dirs_scanned,
        cancelled: false,
    }
}

/// Scan the roots into the library. A new scan stops the running one and waits for it.
pub fn scan(ctx: &AppContext, roots: Vec<String>, excluded: Vec<String>) -> tokio::task::JoinHandle<()> {
    similarity::set_library_scope(roots.clone(), excluded);
    let ticket = ctx.jobs.begin(JobKind::LibraryScan, Policy::Restart);
    let ctx = ctx.clone();
    let done = LibraryEvent::LibraryScanDone(ScanDone::Failed {
        ok: False,
        error: "internal error (see the log)".to_string(),
    });
    crate::jobs::spawn_guarded(ctx.events.clone(), "The library scan", Some(done.into()), async move {
        match ticket {
            Ok(t) => run_scan(ctx, t, roots).await,
            Err(e) => log::error!("library scan: {e}"),
        }
    })
}

pub fn scan_cancel(ctx: &AppContext) {
    ctx.jobs.stop(JobKind::LibraryScan);
}

async fn run_scan(ctx: AppContext, ticket: Ticket, roots: Vec<String>) {
    let run = ticket.run().await;
    let token = run.token.clone();
    let events = ctx.events.clone();
    let existing = std::sync::Arc::new(
        tokio::task::spawn_blocking(|| with_db(|db| Ok(db.list_all_indexed_paths())).unwrap_or_default())
            .await
            .unwrap_or_default(),
    );

    // Stage 1: find the files, without holding the database
    let found = {
        let (ctx, existing, token, events) = (ctx.clone(), existing.clone(), token.clone(), events.clone());
        tokio::task::spawn_blocking(move || discover(&ctx, &roots, &existing, &token, |e| events.emit(e)))
            .await
            .unwrap_or(Discovered {
                files: Vec::new(),
                total_folders: 0,
                dirs_scanned: 0,
                cancelled: true,
            })
    };
    let total_files = found.files.len();
    let (mut added, mut updated, mut loaded) = (0usize, 0usize, 0usize);
    let mut cancelled = found.cancelled || token.is_stopped();

    // Stage 2: read tags 50 files at a time (without the database), then commit each batch
    if !cancelled {
        for chunk in found.files.chunks(50) {
            if token.is_stopped() {
                cancelled = true;
                break;
            }
            let (last_fi, last_root, last_subdir) = chunk
                .last()
                .map(|(fi, root, p)| {
                    let sub = p
                        .parent()
                        .map(|d| d.to_string_lossy().to_string())
                        .unwrap_or_else(|| root.clone());
                    (*fi, root.clone(), sub)
                })
                .unwrap_or_default();
            let paths: Vec<PathBuf> = chunk.iter().map(|(_, _, p)| p.clone()).collect();
            let t = token.clone();
            let parse = tokio::task::spawn_blocking(move || {
                paths
                    .iter()
                    .take_while(|_| !t.is_stopped())
                    .map(|p| similarity::db::read_scanned_track(p))
                    .collect::<Vec<_>>()
            });
            // A file that hangs the tag reader skips its chunk instead of the whole scan
            match tokio::time::timeout(Duration::from_secs(15), parse).await {
                Ok(Ok(parsed)) => {
                    if token.is_stopped() {
                        cancelled = true;
                        break;
                    }
                    loaded += parsed.len();
                    let (fresh, changed): (Vec<_>, Vec<_>) = parsed
                        .into_iter()
                        .partition(|t| !existing.contains_key(t.path.to_string_lossy().as_ref()));
                    let (a, u) = tokio::task::spawn_blocking(move || {
                        with_db(|db| Ok((db.insert_library_batch(&fresh), db.update_library_batch(&changed))))
                            .unwrap_or((0, 0))
                    })
                    .await
                    .unwrap_or((0, 0));
                    added += a;
                    updated += u;
                }
                _ => loaded += chunk.len(),
            }
            events.emit(
                LibraryEvent::LibraryScanProgress(ScanProgress {
                    stage: ScanStage::Indexing,
                    folder: last_root,
                    current_subdir: last_subdir,
                    folder_index: last_fi + 1,
                    total_folders: found.total_folders,
                    dirs_scanned: found.dirs_scanned,
                    loaded,
                    total: total_files,
                    added,
                })
                .into(),
            );
        }
    }

    let list = tokio::task::spawn_blocking(|| with_db(|db| Ok(db.list_library_tracks("", false, 1_000_000))))
        .await
        .unwrap_or_else(|e| Err(anyhow!("{e}")));
    events.emit(match list {
        Ok(data) => LibraryEvent::LibraryScanDone(ScanDone::Ok {
            ok: True,
            cancelled,
            added,
            updated,
            data,
        })
        .into(),
        Err(e) => LibraryEvent::LibraryScanDone(ScanDone::Failed {
            ok: False,
            error: e.to_string(),
        })
        .into(),
    });
    drop(run);
}

/// The library roots and a few of the files that are missing from them
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct RootsState {
    pub roots: Vec<similarity::db::LibraryRootInfo>,
    pub missing_samples: Vec<String>,
}

/// A file indexed twice (same track); `format` is how it is tagged (None: it cannot be tagged)
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DuplicatePath {
    pub path: String,
    pub track_id: String,
    pub format: Option<waxlab_tag::AudioFileFormat>,
}

/// A duration read in the background
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct DurationUpdate {
    pub path: String,
    pub duration_sec: f32,
}

#[derive(Debug, Clone, Copy, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ScanStage {
    Scanning,
    Indexing,
}

/// Where a library scan is
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub stage: ScanStage,
    pub folder: String,
    pub current_subdir: String,
    pub folder_index: usize,
    pub total_folders: usize,
    pub dirs_scanned: usize,
    pub loaded: usize,
    pub total: usize,
    pub added: usize,
}

/// `true` in JSON and TypeScript (the `ok` of a successful reply)
#[derive(Debug, Clone, Copy, ts_rs::TS)]
#[ts(type = "true")]
pub struct True;
impl Serialize for True {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bool(true)
    }
}

/// `false` in JSON and TypeScript (the `ok` of a failed reply)
#[derive(Debug, Clone, Copy, ts_rs::TS)]
#[ts(type = "false")]
pub struct False;
impl Serialize for False {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bool(false)
    }
}

/// How a library scan ended
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(untagged)]
pub enum ScanDone {
    Ok {
        ok: True,
        cancelled: bool,
        added: usize,
        updated: usize,
        data: similarity::db::LibraryTracksResponse,
    },
    Failed {
        ok: False,
        error: String,
    },
}

/// Events of the library and of the similarity / discovery views. A query answers
/// `{ok: true, <key>: data}` or `{ok: false, error}`.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum LibraryEvent {
    SimilarityResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<search::SimilarityResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    SimilarityTrackScores {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<search::TrackScoresResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    DiscoveryResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<discovery::DiscoveryResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    DiscoveryJourneyResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<discovery::DiscoveryJourneyResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    DiscoveryMapResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<discovery::DiscoveryMapResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    DiscoveryJourneyAlternativesResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<discovery::DiscoveryJourneyAlternativesResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    DiscoveryClustersResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<discovery::DiscoveryClustersResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    DiscoveryTrackSearchResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<Vec<search::TrackSummary>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    SimilarityStats {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        stats: Option<search::SimilarityStats>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    LibraryAnalyzedPaths {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        paths: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    LibraryDashboard {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<similarity::db::LibraryDashboardStats>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    LibraryTracksResults {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<similarity::db::LibraryTracksResponse>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    SimilarityPurged {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        purged: Option<usize>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        stats: Option<search::SimilarityStats>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    SimilarityRoots {
        auto_updated: usize,
        #[serde(flatten)]
        state: RootsState,
    },
    SimilarityRootRelinked {
        updated: usize,
        #[serde(flatten)]
        state: RootsState,
    },
    SimilarityMissingRelocated {
        updated: usize,
        #[serde(flatten)]
        state: RootsState,
    },
    LibraryConfigSynced {
        ok: bool,
    },
    LibraryDuplicatePaths {
        items: Vec<DuplicatePath>,
    },
    LibraryDurationsUpdated {
        updates: Vec<DurationUpdate>,
    },
    LibraryScanProgress(ScanProgress),
    LibraryScanDone(ScanDone),
}
crate::event_value!(LibraryEvent);
