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
use serde_json::{json, Value};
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

/// `{action, ok: true, <key>: data}` / `{action, ok: false, error}`
pub fn reply<T: Serialize>(action: &str, key: &str, result: Result<T, Error>) -> Value {
    match result {
        Ok(data) => {
            let mut v = json!({ "action": action, "ok": true });
            v[key] = json!(data);
            v
        }
        Err(e) => json!({ "action": action, "ok": false, "error": e.to_string() }),
    }
}

// ---- Similarity and discovery queries ----

pub fn find_similar(query: search::SimilarityQuery) -> Value {
    reply("similarityResults", "data", search::find_similar(query))
}

pub fn score_tracks(source_path: String, target_track_ids: Vec<String>) -> Value {
    let q = search::TrackScoreQuery {
        source_path,
        target_track_ids,
    };
    reply("similarityTrackScores", "data", search::score_tracks(q))
}

pub fn discover_by_seeds(query: discovery::DiscoverySeedQuery) -> Value {
    reply("discoveryResults", "data", discovery::discover_by_seeds(query))
}

pub fn discover_journey(query: discovery::DiscoveryJourneyQuery) -> Value {
    reply("discoveryJourneyResults", "data", discovery::discover_journey(query))
}

pub fn discover_galaxy_map(query: discovery::DiscoveryMapQuery) -> Value {
    reply("discoveryMapResults", "data", discovery::discover_galaxy_map(query))
}

pub fn discover_journey_alternatives(query: discovery::DiscoveryJourneyAlternativesQuery) -> Value {
    reply(
        "discoveryJourneyAlternativesResults",
        "data",
        discovery::discover_journey_alternatives(query),
    )
}

pub fn discover_clusters(query: discovery::DiscoveryClustersQuery) -> Value {
    reply("discoveryClustersResults", "data", discovery::discover_clusters(query))
}

pub fn discovery_track_search(query: &str, limit: Option<usize>) -> Value {
    reply(
        "discoveryTrackSearchResults",
        "data",
        discovery::search_tracks_for_discovery(query, limit.unwrap_or(25)),
    )
}

/// `similarityStats {stats}`
pub fn stats() -> Value {
    reply("similarityStats", "stats", search::get_stats())
}

/// Rebuild the vector index: `similarityStats {stats}`
pub fn rebuild_index() -> Value {
    reply("similarityStats", "stats", search::rebuild_index())
}

/// Drop tracks whose files are gone: `similarityPurged {purged, stats}`
pub fn purge_missing() -> Value {
    match search::purge_missing() {
        Ok((purged, stats)) => json!({ "action": "similarityPurged", "ok": true, "purged": purged, "stats": stats }),
        Err(e) => json!({ "action": "similarityPurged", "ok": false, "error": e.to_string() }),
    }
}

// ---- Library roots (drives / folders the library lives on) ----

fn roots_reply(action: &str, count_key: &str, count: usize, db: &similarity::db::SimilarityDb) -> Value {
    json!({
        "action": action,
        count_key: count,
        "roots": db.list_library_roots(),
        "missingSamples": db.list_missing_files(20),
    })
}

/// Roots with their mount state, re-pointing roots whose drive came back at another letter /
/// mount point: `similarityRoots {autoUpdated, roots, missingSamples}`
pub fn roots(stream_download_dir: Option<&str>) -> Result<Value, Error> {
    let (updated, v) = with_db(|db| {
        let updated = db.sync_mounted_roots(stream_download_dir);
        Ok((updated, roots_reply("similarityRoots", "autoUpdated", updated, db)))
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
        Ok(roots_reply("similarityRootRelinked", "updated", updated, db))
    })?;
    search::invalidate_vector_cache();
    Ok(v)
}

/// Missing files under `old` found under `new`: `similarityMissingRelocated {updated, …}`
pub fn relocate_missing(old: &Path, new: &Path) -> Result<Value, Error> {
    let v = with_db(|db| {
        let updated = db.relocate_missing_prefix(old, new);
        Ok(roots_reply("similarityMissingRelocated", "updated", updated, db))
    })?;
    search::invalidate_vector_cache();
    Ok(v)
}

// ---- Library queries ----

/// Which folders are the library (and which are left out): `libraryConfigSynced`
pub fn sync_config(roots: Vec<String>, excluded: Vec<String>) -> Value {
    similarity::set_library_scope(roots, excluded);
    json!({ "action": "libraryConfigSynced", "ok": true })
}

/// `libraryAnalyzedPaths {paths}`
pub fn analyzed_paths() -> Value {
    reply(
        "libraryAnalyzedPaths",
        "paths",
        with_db(|db| Ok(db.list_analyzed_paths())),
    )
}

/// `libraryDashboard {data}`
pub fn dashboard() -> Value {
    reply(
        "libraryDashboard",
        "data",
        with_db(|db| Ok(db.library_dashboard_stats())),
    )
}

/// Files indexed twice (same track): `libraryDuplicatePaths {items: [{path, trackId}]}`
pub fn duplicate_paths() -> Value {
    let items: Vec<Value> = with_db(|db| Ok(db.library_duplicate_paths()))
        .unwrap_or_default()
        .into_iter()
        .map(|(path, track_id)| json!({ "path": path, "trackId": track_id }))
        .collect();
    json!({ "action": "libraryDuplicatePaths", "items": items })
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
    reply("libraryTracksResults", "data", res)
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
                events.emit(json!({ "action": "libraryDurationsUpdated", "updates": updates }));
            }
        }
    });
}

/// Read the durations of `(file id, track id, path)` rows (a few threads), store them and return
/// `{path, durationSec}` for the UI
fn read_durations(chunk: &[(String, String, PathBuf)]) -> Vec<Value> {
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
        .map(|(_, _, p, d)| json!({ "path": p, "durationSec": d }))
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
                on_progress(json!({
                    "action": "libraryScanProgress",
                    "stage": "scanning",
                    "folder": root_str,
                    "currentSubdir": dir_str,
                    "folderIndex": fi + 1,
                    "totalFolders": total_folders,
                    "dirsScanned": dirs_scanned,
                    "loaded": 0,
                    "total": files.len(),
                    "added": 0,
                }));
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
    tokio::spawn(async move {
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
            events.emit(json!({
                "action": "libraryScanProgress",
                "stage": "indexing",
                "folder": last_root,
                "currentSubdir": last_subdir,
                "folderIndex": last_fi + 1,
                "totalFolders": found.total_folders,
                "dirsScanned": found.dirs_scanned,
                "loaded": loaded,
                "total": total_files,
                "added": added,
            }));
        }
    }

    let list = tokio::task::spawn_blocking(|| with_db(|db| Ok(db.list_library_tracks("", false, 1_000_000))))
        .await
        .unwrap_or_else(|e| Err(anyhow!("{e}")));
    events.emit(match list {
        Ok(data) => json!({
            "action": "libraryScanDone",
            "ok": true,
            "cancelled": cancelled,
            "added": added,
            "updated": updated,
            "data": data
        }),
        Err(e) => json!({ "action": "libraryScanDone", "ok": false, "error": e.to_string() }),
    });
    drop(run);
}
