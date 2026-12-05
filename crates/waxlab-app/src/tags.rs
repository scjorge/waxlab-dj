//! Tags (task 3.8): Quick Tag (folder / playlist loading with the library cache, pause and
//! cancel, saving), Tag Editor, manual tagging and Serato cues. Tag reading and writing live in
//! `waxlab-tag` / `waxlab-autotag`; every write is followed by `LibraryRepo::tags_updated`.
//!
//! The loading flows were moved from the websocket handler as they were (events unchanged).

// Moved from waxlab-ui: legacy code, unwrap/expect cleanup is phase 5
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::browser::FileBrowser;
use crate::context::AppContext;
use crate::jobs::{JobKind, Policy};
use crate::quicktag::{QuickTag, QuickTagFile};
use crate::tageditor::TagEditor;
use anyhow::Error;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use waxlab_playlist::{get_files_from_playlist_file, UIPlaylist, PLAYLIST_EXTENSIONS};
use waxlab_tag::{TagChanges, TagSeparators};
use waxlab_tagger::{TaggerConfig, TrackMatch};

/// A running Quick Tag load: pause / cancel flags, and what it covers
struct QtLoadJobHandle {
    path: String,
    is_limited: bool,
    recursive: bool,
    paused: std::sync::Arc<std::sync::atomic::AtomicBool>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

fn qt_load_jobs() -> &'static std::sync::Mutex<HashMap<String, QtLoadJobHandle>> {
    static QT_LOAD_JOBS: std::sync::OnceLock<std::sync::Mutex<HashMap<String, QtLoadJobHandle>>> =
        std::sync::OnceLock::new();
    QT_LOAD_JOBS.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

/// Load a folder or playlist into Quick Tag. Small sets answer with one `quickTagLoad`; large ones
/// stream `quickTagLoadStart` / `quickTagLoadChunk`... / `quickTagLoadDone` (cached rows first,
/// then the disk), and can be paused or cancelled by job id. Must run inside a tokio runtime.
pub fn quicktag_load(
    ctx: &AppContext,
    path: Option<String>,
    playlist: Option<UIPlaylist>,
    recursive: Option<bool>,
    separators: TagSeparators,
    limit: Option<bool>,
) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let job_id = uuid::Uuid::new_v4().to_string();
    let job_path = path.clone().unwrap_or_else(|| "Playlist".to_string());
    let is_recursive = recursive.unwrap_or(false);
    let is_limited = limit == Some(true);
    let paused_flag = Arc::new(AtomicBool::new(false));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let mut covered_by_parent: Option<String> = None;
    if let Ok(mut map) = qt_load_jobs().lock() {
        // Cancel duplicate job on the same path (unless an active full job is already running
        // and the user just returned to browse the initial 300), or cancel covered child jobs.
        let new_p = Path::new(&job_path);
        for existing in map.values() {
            let same_path = existing.path == job_path;
            let keep_existing_full = same_path && is_limited && !existing.is_limited;
            let covered_child = !is_limited && is_recursive && Path::new(&existing.path).starts_with(new_p);
            if !same_path && !existing.is_limited && existing.recursive && new_p.starts_with(Path::new(&existing.path))
            {
                covered_by_parent = Some(existing.path.clone());
            }
            if (same_path && !keep_existing_full) || covered_child {
                existing.cancel.store(true, Ordering::SeqCst);
                existing.paused.store(false, Ordering::SeqCst);
            }
        }
        map.insert(
            job_id.clone(),
            QtLoadJobHandle {
                path: job_path.clone(),
                is_limited,
                recursive: is_recursive,
                paused: paused_flag.clone(),
                cancel: cancel_flag.clone(),
            },
        );
    }

    let tx = ctx.events.clone();
    if let Some(parent_path) = covered_by_parent {
        tx.emit(json!({
            "action": "quickTagCoveredByParent",
            "parentPath": parent_path,
            "childPath": job_path,
        }));
        if !is_limited {
            if let Ok(mut map) = qt_load_jobs().lock() {
                map.remove(&job_id);
            }
            return;
        }
    }
    tokio::spawn(async move {
        let is_folder = playlist.is_none()
            && path
                .as_ref()
                .map(|p| !PLAYLIST_EXTENSIONS.iter().any(|e| p.to_lowercase().ends_with(e)))
                .unwrap_or(false);

        // Phase 1: Serve already-cached tracks from SQLite qt_cache immediately (< 50ms)
        let mut already_sent_paths = std::collections::HashSet::<String>::new();
        if is_folder {
            if let Some(ref p_str) = path {
                let p_clone = p_str.clone();
                let max_cached = if is_limited { Some(300) } else { None };
                let cached_rows = tokio::task::spawn_blocking(move || {
                    crate::similarity::db::with_db(|db| {
                        Ok(db.qt_cache_list_by_folder(&p_clone, is_recursive, max_cached))
                    })
                    .unwrap_or_default()
                })
                .await
                .unwrap_or_default();

                if is_limited && cached_rows.len() >= 300 {
                    let seps = separators.clone();
                    let files_out = tokio::task::spawn_blocking(move || {
                        let mut out: Vec<QuickTagFile> = Vec::with_capacity(cached_rows.len());
                        let mut refreshed: Vec<(String, i64, u64, String)> = Vec::new();
                        for (_, j) in cached_rows {
                            let Ok(qt) = serde_json::from_str::<QuickTagFile>(&j) else {
                                continue;
                            };
                            let p = qt.path.as_path();
                            let (disk_size, disk_mtime) = crate::similarity::identity::get_file_stat(p);
                            let stale = qt.file_size != Some(disk_size) || qt.modified_at != Some(disk_mtime as u64);
                            if stale && disk_size > 0 {
                                if let Ok(fresh) = QuickTagFile::from_path(p, &seps) {
                                    if let Ok(fj) = serde_json::to_string(&fresh) {
                                        refreshed.push((
                                            qt.path.to_string_lossy().to_string(),
                                            disk_mtime,
                                            disk_size,
                                            fj,
                                        ));
                                    }
                                    out.push(fresh);
                                    continue;
                                }
                            }
                            out.push(qt);
                        }
                        if !refreshed.is_empty() {
                            let _ = crate::similarity::db::with_db(|db| {
                                db.qt_cache_put_many(&refreshed);
                                Ok(())
                            });
                        }
                        out
                    })
                    .await
                    .unwrap_or_default();
                    if let Ok(mut map) = qt_load_jobs().lock() {
                        map.remove(&job_id);
                    }
                    tx.emit(json!({
                        "action": "quickTagLoad",
                        "path": job_path,
                        "data": { "files": files_out, "failed": [] }
                    }));
                    return;
                }

                if !is_limited && !cached_rows.is_empty() {
                    let cached_total = cached_rows.len();
                    tx.emit(json!({
                        "action": "quickTagLoadStart",
                        "jobId": job_id,
                        "path": job_path,
                        "total": cached_total
                    }));
                    let mut sent = 0usize;
                    for chunk in cached_rows.chunks(500) {
                        while paused_flag.load(Ordering::SeqCst) && !cancel_flag.load(Ordering::SeqCst) {
                            tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                        }
                        if cancel_flag.load(Ordering::SeqCst) {
                            if let Ok(mut map) = qt_load_jobs().lock() {
                                map.remove(&job_id);
                            }
                            tx.emit(json!({
                                "action": "quickTagLoadDone",
                                "jobId": job_id,
                                "path": job_path,
                                "total": sent,
                                "cancelled": true,
                            }));
                            return;
                        }
                        let mut files_out = Vec::with_capacity(chunk.len());
                        for (cp, cj) in chunk {
                            already_sent_paths.insert(cp.clone());
                            if let Ok(qt) = serde_json::from_str::<QuickTagFile>(cj) {
                                files_out.push(qt);
                            }
                        }
                        sent += files_out.len();
                        tx.emit(json!({
                            "action": "quickTagLoadChunk",
                            "jobId": job_id,
                            "path": job_path,
                            "data": { "files": files_out, "failed": [] },
                            "loaded": sent,
                            "total": cached_total,
                        }));
                    }
                }
            }
        }

        // Phase 2: Walk disk for uncached / newly added files
        if !already_sent_paths.is_empty() {
            tx.emit(json!({
                "action": "quickTagLoadScanning",
                "jobId": job_id,
                "path": job_path,
            }));
        }
        let path_for_collect = path.clone();
        let collected = tokio::task::spawn_blocking(move || -> Result<Vec<PathBuf>, Error> {
            if let Some(playlist) = playlist {
                return playlist.get_files();
            }
            if let Some(path) = path_for_collect {
                if PLAYLIST_EXTENSIONS.iter().any(|e| path.to_lowercase().ends_with(e)) {
                    return get_files_from_playlist_file(&path);
                }
                let max_files = if limit == Some(true) { Some(300) } else { None };
                let files = QuickTag::collect_folder_files(&path, recursive.unwrap_or(false), max_files)?;
                return Ok(files);
            }
            Ok(Vec::new())
        })
        .await;

        let mut files = match collected {
            Ok(Ok(f)) => f,
            Ok(Err(e)) => {
                if let Ok(mut map) = qt_load_jobs().lock() {
                    map.remove(&job_id);
                }
                tx.emit(json!({ "action": "error", "message": e.to_string() }));
                return;
            }
            Err(e) => {
                if let Ok(mut map) = qt_load_jobs().lock() {
                    map.remove(&job_id);
                }
                tx.emit(json!({ "action": "error", "message": e.to_string() }));
                return;
            }
        };

        let had_cached_stream = !already_sent_paths.is_empty();
        if had_cached_stream {
            files.retain(|p| !already_sent_paths.contains(&p.to_string_lossy().to_string()));
            if files.is_empty() {
                if let Ok(mut map) = qt_load_jobs().lock() {
                    map.remove(&job_id);
                }
                tx.emit(json!({
                    "action": "quickTagLoadDone",
                    "jobId": job_id,
                    "path": job_path,
                    "total": already_sent_paths.len(),
                    "cancelled": false
                }));
                return;
            }
        }

        let total = already_sent_paths.len() + files.len();
        if !had_cached_stream && total <= 300 {
            let res = tokio::task::spawn_blocking(move || QuickTag::load_files(files, &separators)).await;
            if let Ok(mut map) = qt_load_jobs().lock() {
                map.remove(&job_id);
            }
            match res {
                Ok(Ok(data)) => {
                    tx.emit(json!({
                        "action": "quickTagLoad",
                        "path": job_path,
                        "data": data
                    }));
                }
                Ok(Err(e)) => {
                    tx.emit(json!({ "action": "error", "message": e.to_string() }));
                }
                Err(e) => {
                    tx.emit(json!({ "action": "error", "message": e.to_string() }));
                }
            }
            return;
        }

        if !had_cached_stream {
            tx.emit(json!({
                "action": "quickTagLoadStart",
                "jobId": job_id,
                "path": job_path,
                "total": total
            }));
        }
        let mut loaded = already_sent_paths.len();
        let mut chunk_iter: Vec<&[PathBuf]> = Vec::new();
        if had_cached_stream {
            chunk_iter.extend(files.chunks(500));
        } else {
            let (first_chunk, rest) = files.split_at(300.min(files.len()));
            chunk_iter.push(first_chunk);
            chunk_iter.extend(rest.chunks(500));
        }

        for chunk in chunk_iter {
            while paused_flag.load(Ordering::SeqCst) && !cancel_flag.load(Ordering::SeqCst) {
                tokio::time::sleep(std::time::Duration::from_millis(80)).await;
            }
            if job_path != "Playlist" && !Path::new(&job_path).exists() {
                if let Ok(mut map) = qt_load_jobs().lock() {
                    map.remove(&job_id);
                }
                tx.emit(json!({
                    "action": "quickTagLoadDone",
                    "jobId": job_id,
                    "path": job_path,
                    "total": loaded,
                    "cancelled": true,
                    "disconnected": true,
                }));
                return;
            }
            if cancel_flag.load(Ordering::SeqCst) {
                if let Ok(mut map) = qt_load_jobs().lock() {
                    map.remove(&job_id);
                }
                tx.emit(json!({
                    "action": "quickTagLoadDone",
                    "jobId": job_id,
                    "path": job_path,
                    "total": loaded,
                    "cancelled": true,
                }));
                return;
            }

            let chunk_vec = chunk.to_vec();
            let sep = separators.clone();
            let chunk_len = chunk_vec.len();
            if let Ok(Ok(data)) = tokio::task::spawn_blocking(move || QuickTag::load_files(chunk_vec, &sep)).await {
                loaded += chunk_len;
                tx.emit(json!({
                    "action": "quickTagLoadChunk",
                    "jobId": job_id,
                    "path": job_path,
                    "data": data,
                    "loaded": loaded,
                    "total": total,
                }));
            }
        }
        if let Ok(mut map) = qt_load_jobs().lock() {
            map.remove(&job_id);
        }
        tx.emit(json!({
            "action": "quickTagLoadDone",
            "jobId": job_id,
            "path": job_path,
            "total": total,
            "cancelled": false
        }));
    });
}

/// Load an explicit list of files (saved selections) into Quick Tag
pub fn quicktag_load_files(ctx: &AppContext, paths: Vec<PathBuf>, separators: TagSeparators, path: Option<String>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let job_path = path.unwrap_or_else(|| "__saved__".to_string());
    let job_id = uuid::Uuid::new_v4().to_string();
    let paused_flag = Arc::new(AtomicBool::new(false));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = qt_load_jobs().lock() {
        for existing in map.values() {
            if existing.path == job_path {
                existing.cancel.store(true, Ordering::SeqCst);
                existing.paused.store(false, Ordering::SeqCst);
            }
        }
        map.insert(
            job_id.clone(),
            QtLoadJobHandle {
                path: job_path.clone(),
                is_limited: false,
                recursive: false,
                paused: paused_flag.clone(),
                cancel: cancel_flag.clone(),
            },
        );
    }

    let tx = ctx.events.clone();
    tokio::spawn(async move {
        if paths.is_empty() {
            if let Ok(mut map) = qt_load_jobs().lock() {
                map.remove(&job_id);
            }
            tx.emit(json!({
                "action": "quickTagLoad",
                "path": job_path,
                "data": { "files": [], "failed": [] }
            }));
            return;
        }
        let total = paths.len();
        if total <= 300 {
            if let Ok(mut map) = qt_load_jobs().lock() {
                map.remove(&job_id);
            }
            match tokio::task::spawn_blocking(move || {
                let existing: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists()).collect();
                QuickTag::load_files_no_relink(existing, &separators)
            })
            .await
            {
                Ok(Ok(data)) => {
                    tx.emit(json!({
                        "action": "quickTagLoad",
                        "path": job_path,
                        "data": data
                    }));
                }
                Ok(Err(e)) => {
                    tx.emit(json!({ "action": "error", "message": e.to_string() }));
                }
                Err(e) => {
                    tx.emit(json!({ "action": "error", "message": e.to_string() }));
                }
            }
            return;
        }

        tx.emit(json!({
            "action": "quickTagLoadStart",
            "jobId": job_id,
            "path": job_path,
            "total": total
        }));

        // Phase 1: Serve already-cached tracks from SQLite qt_cache immediately (< 50ms)
        let paths_for_cache = paths.clone();
        let (cached_files, remaining_paths) = tokio::task::spawn_blocking(move || {
            let wanted: std::collections::HashSet<String> = paths_for_cache
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            let rows = crate::similarity::db::with_db(|db| Ok(db.qt_cache_list_by_paths(&wanted))).unwrap_or_default();
            let mut cached_map: std::collections::HashMap<String, QuickTagFile> =
                std::collections::HashMap::with_capacity(rows.len());
            for (cp, cj) in rows {
                if let Ok(qt) = serde_json::from_str::<QuickTagFile>(&cj) {
                    cached_map.insert(cp, qt);
                }
            }
            let mut hit_files = Vec::with_capacity(cached_map.len());
            let mut misses = Vec::new();
            for p in paths_for_cache {
                let p_str = p.to_string_lossy().to_string();
                if let Some(qt) = cached_map.remove(&p_str) {
                    hit_files.push(qt);
                } else {
                    misses.push(p);
                }
            }
            (hit_files, misses)
        })
        .await
        .unwrap_or_else(|_| (Vec::new(), paths));

        let mut loaded = 0usize;
        let mut sent_initial = false;

        if !cached_files.is_empty() {
            let first_len = 300.min(cached_files.len());
            let (first_cached, rest_cached) = cached_files.split_at(first_len);
            loaded += first_cached.len();
            sent_initial = true;
            tx.emit(json!({
                "action": "quickTagLoad",
                "jobId": job_id,
                "path": job_path,
                "loaded": loaded,
                "total": total,
                "data": { "files": first_cached, "failed": [] }
            }));
            for chunk in rest_cached.chunks(500) {
                if cancel_flag.load(Ordering::SeqCst) {
                    if let Ok(mut map) = qt_load_jobs().lock() {
                        map.remove(&job_id);
                    }
                    tx.emit(json!({
                        "action": "quickTagLoadDone",
                        "jobId": job_id,
                        "path": job_path,
                        "total": loaded,
                        "cancelled": true
                    }));
                    return;
                }
                loaded += chunk.len();
                tx.emit(json!({
                    "action": "quickTagLoadChunk",
                    "jobId": job_id,
                    "path": job_path,
                    "loaded": loaded,
                    "total": total,
                    "data": { "files": chunk, "failed": [] }
                }));
            }
        }

        // Phase 2: Parse only uncached files in chunks (skipping expensive relink table scans)
        if !remaining_paths.is_empty() {
            let first_size = if sent_initial {
                500.min(remaining_paths.len())
            } else {
                300.min(remaining_paths.len())
            };
            let (first_rem, rest_rem) = remaining_paths.split_at(first_size);
            let mut chunks: Vec<Vec<PathBuf>> = vec![first_rem.to_vec()];
            for c in rest_rem.chunks(500) {
                chunks.push(c.to_vec());
            }
            for chunk_vec in chunks {
                while paused_flag.load(Ordering::SeqCst) && !cancel_flag.load(Ordering::SeqCst) {
                    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                }
                if cancel_flag.load(Ordering::SeqCst) {
                    if let Ok(mut map) = qt_load_jobs().lock() {
                        map.remove(&job_id);
                    }
                    tx.emit(json!({
                        "action": "quickTagLoadDone",
                        "jobId": job_id,
                        "path": job_path,
                        "total": loaded,
                        "cancelled": true
                    }));
                    return;
                }
                let sep = separators.clone();
                let chunk_len = chunk_vec.len();
                if let Ok(Ok(data)) = tokio::task::spawn_blocking(move || {
                    let existing: Vec<PathBuf> = chunk_vec.into_iter().filter(|p| p.exists()).collect();
                    QuickTag::load_files_no_relink(existing, &sep)
                })
                .await
                {
                    loaded += chunk_len;
                    let action_name = if !sent_initial {
                        sent_initial = true;
                        "quickTagLoad"
                    } else {
                        "quickTagLoadChunk"
                    };
                    tx.emit(json!({
                        "action": action_name,
                        "jobId": job_id,
                        "path": job_path,
                        "loaded": loaded,
                        "total": total,
                        "data": data
                    }));
                }
            }
        }

        if let Ok(mut map) = qt_load_jobs().lock() {
            map.remove(&job_id);
        }
        tx.emit(json!({
            "action": "quickTagLoadDone",
            "jobId": job_id,
            "path": job_path,
            "total": total,
            "cancelled": false
        }));
    });
}

/// Reload one track (after it changed on disk): `quickTagTrackLoaded`
pub fn quicktag_load_track(ctx: &AppContext, path: PathBuf, separators: TagSeparators) {
    let tx = ctx.events.clone();
    tokio::spawn(async move {
        if let Ok(Ok(data)) =
            tokio::task::spawn_blocking(move || QuickTag::load_files_no_relink(vec![path], &separators)).await
        {
            if let Some(file) = data.files.into_iter().next() {
                tx.emit(json!({ "action": "quickTagTrackLoaded", "file": file }));
            }
        }
    });
}

pub fn quicktag_load_pause(job_id: &str, paused: bool) {
    if let Ok(map) = qt_load_jobs().lock() {
        if let Some(handle) = map.get(job_id) {
            handle.paused.store(paused, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

pub fn quicktag_load_cancel(job_id: &str) {
    if let Ok(map) = qt_load_jobs().lock() {
        if let Some(handle) = map.get(job_id) {
            handle.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
            handle.paused.store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

/// Write Quick Tag changes: `quickTagSaved {path, file}` or `quickTagSaveError {path, message}`
pub fn quicktag_save(ctx: &AppContext, changes: TagChanges) -> Value {
    let path = changes.path.clone();
    let saved = changes.commit().and_then(|tag| QuickTagFile::from_tag(&path, &tag));
    match saved {
        Ok(file) => {
            ctx.library.tags_updated(&path);
            json!({ "action": "quickTagSaved", "path": &path, "file": file })
        }
        Err(e) => json!({ "action": "quickTagSaveError", "path": &path, "message": e.to_string() }),
    }
}

/// Folder listing for Quick Tag: `quickTagFolder {files, path}`
pub fn quicktag_folder(path: Option<String>, subdir: Option<String>) -> Result<Value, Error> {
    let (new_path, files) = FileBrowser::list_dir_or_default(path.map(PathBuf::from), subdir, true, false, false)?;
    Ok(json!({ "action": "quickTagFolder", "files": files, "path": new_path }))
}

/// Folder listing for the Tag Editor: `tagEditorFolder {files, path, recursive}`
pub fn tag_editor_folder(
    path: Option<String>,
    subdir: Option<String>,
    recursive: Option<bool>,
) -> Result<Value, Error> {
    let recursive = recursive.unwrap_or(false);
    let (new_path, files) = FileBrowser::list_dir_or_default(path.map(PathBuf::from), subdir, true, true, recursive)?;
    Ok(json!({ "action": "tagEditorFolder", "files": files, "path": new_path, "recursive": recursive }))
}

/// Every tag of one file: `tagEditorLoad {data}`
pub fn tag_editor_load(path: &Path) -> Result<Value, Error> {
    Ok(json!({ "action": "tagEditorLoad", "data": TagEditor::load_file(path)? }))
}

/// Write Tag Editor changes. Replies: `trackMetadataUpdated {path, file}` (when the file can be
/// re-read) then `tagEditorSave`.
pub fn tag_editor_save(ctx: &AppContext, changes: TagChanges) -> Result<Vec<Value>, Error> {
    let path = changes.path.clone();
    let tag = changes.commit()?;
    let file = QuickTagFile::from_tag(&path, &tag).ok();
    ctx.library.tags_updated(&path);
    let mut out = vec![];
    if let Some(file) = file {
        out.push(json!({ "action": "trackMetadataUpdated", "path": &path, "file": file }));
    }
    out.push(json!({ "action": "tagEditorSave" }));
    Ok(out)
}

/// The config in the log, for later debugging, without secrets
pub fn log_config(config: &TaggerConfig) {
    let mut c = config.clone();
    c.custom = HashMap::new().into();
    c.spotify = None;
    info!("AutoTagger config: {c:?}");
}

/// Look a file up on the tagging platforms. A newer request supersedes an older one: results of
/// the old generation never reach the UI. Events: `manualTagInfo`, `manualTag` per platform,
/// `manualTagDone`.
pub fn manual_tag(ctx: &AppContext, config: TaggerConfig, path: PathBuf) {
    info!("Manual tag starting for path: {path:?}");
    log_config(&config);
    let Ok(ticket) = ctx.jobs.begin(JobKind::ManualTag, Policy::Restart) else {
        return;
    };
    // Network lookups can take long and aren't cancelled: older lookups just stop reporting
    let token = ticket.token().clone();
    drop(ticket);
    let tx = ctx.events.clone();
    tokio::task::spawn_blocking(move || {
        let current = || token.is_current();
        let send = |v: Value| {
            if current() {
                tx.emit(v);
            }
        };
        let shazam_enabled = config.enable_shazam;
        let force_shazam = config.force_shazam;
        match waxlab_autotag::manual_tagger(path, &config) {
            Ok(res) => {
                send(json!({
                    "action": "manualTagInfo",
                    "usedShazam": res.used_shazam,
                    "shazamEnabled": shazam_enabled,
                    "forceShazam": force_shazam,
                    "shazamError": res.shazam_error,
                    "title": res.info.title,
                    "artists": res.info.artists
                }));
                if let Some(shazam_match) = res.shazam_match {
                    send(
                        json!({ "action": "manualTag", "platform": "shazam", "status": "ok", "matches": [shazam_match] }),
                    );
                }
                for (platform, r) in res.receiver {
                    if !current() {
                        break;
                    }
                    send(match r {
                        Ok(matches) => {
                            json!({ "action": "manualTag", "platform": platform, "status": "ok", "matches": matches })
                        }
                        Err(e) => {
                            json!({ "action": "manualTag", "platform": platform, "status": "error", "error": e.to_string() })
                        }
                    });
                }
            }
            Err(e) => send(json!({
                "action": "manualTag",
                "platform": if shazam_enabled { "shazam" } else { "file" },
                "status": "error",
                "error": e.to_string()
            })),
        }
        send(json!({ "action": "manualTagDone" }));
    });
}

/// Apply manual-tagger matches (writes the file): `manualTagApplied {status}`
pub fn manual_tag_apply(ctx: &AppContext, matches: Vec<TrackMatch>, path: PathBuf, config: TaggerConfig) {
    let ctx = ctx.clone();
    tokio::task::spawn_blocking(move || {
        let msg = match waxlab_autotag::manual_tagger_apply(matches, path.clone(), &config) {
            Ok(_) => {
                ctx.library.tags_updated(&path);
                json!({ "action": "manualTagApplied", "status": "ok" })
            }
            Err(e) => {
                error!("Failed applying manual tag: {e}");
                json!({ "action": "manualTagApplied", "status": "error", "error": e.to_string() })
            }
        };
        ctx.events.emit(msg);
    });
}

/// Embedded Serato cues of a file: `trackCuesLoaded {path, ok, data | error}`
pub fn track_cues_load(ctx: &AppContext, path: PathBuf) {
    let tx = ctx.events.clone();
    tokio::spawn(async move {
        let p = path.clone();
        let res = tokio::task::spawn_blocking(move || waxlab_tag::serato::read_track_cues(&p)).await;
        tx.emit(match res {
            Ok(Ok(data)) => json!({ "action": "trackCuesLoaded", "path": path, "ok": true, "data": data }),
            Ok(Err(e)) => json!({ "action": "trackCuesLoaded", "path": path, "ok": false, "error": e.to_string() }),
            Err(e) => json!({ "action": "trackCuesLoaded", "path": path, "ok": false, "error": e.to_string() }),
        });
    });
}

/// Write Serato cues (one write at a time): `trackCuesSaved {path, ok[, error]}`
pub fn track_cues_save(ctx: &AppContext, path: PathBuf, data: waxlab_tag::serato::TrackCueData) {
    static WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let tx = ctx.events.clone();
    tokio::spawn(async move {
        let p = path.clone();
        let res = tokio::task::spawn_blocking(move || {
            let _guard = WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            waxlab_tag::serato::write_track_cues(&p, &data)
        })
        .await;
        tx.emit(match res {
            Ok(Ok(())) => json!({ "action": "trackCuesSaved", "path": path, "ok": true }),
            Ok(Err(e)) => json!({ "action": "trackCuesSaved", "path": path, "ok": false, "error": e.to_string() }),
            Err(e) => json!({ "action": "trackCuesSaved", "path": path, "ok": false, "error": e.to_string() }),
        });
    });
}
