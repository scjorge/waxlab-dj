//! Tags (task 3.8): Quick Tag (folder / playlist loading with the library cache, pause and
//! cancel, saving), Tag Editor, manual tagging and Serato cues. Tag reading and writing live in
//! `waxlab-tag` / `waxlab-autotag`; every write is followed by `LibraryRepo::tags_updated`.
//!
//! The loading flows were moved from the websocket handler as they were (events unchanged).

// Moved from waxlab-ui: legacy code, unwrap/expect cleanup is phase 5

use crate::browser::{FileBrowser, FolderEntry};
use crate::context::AppContext;
use crate::events::{CommonEvent, Status};
use crate::jobs::{JobKind, Policy};
use crate::quicktag::{QuickTag, QuickTagData, QuickTagFile};
use crate::tageditor::{TagEditor, TagEditorFile};
use anyhow::Error;
use serde::Serialize;
use serde_json::Value;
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

/// The running Quick Tag loads, by job id
#[derive(Default)]
struct QtLoadJobs(std::sync::Mutex<HashMap<String, QtLoadJobHandle>>);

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

    let jobs = ctx.state::<QtLoadJobs>();
    let job_id = uuid::Uuid::new_v4().to_string();
    let job_path = path.clone().unwrap_or_else(|| "Playlist".to_string());
    let is_recursive = recursive.unwrap_or(false);
    let is_limited = limit == Some(true);
    let paused_flag = Arc::new(AtomicBool::new(false));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let mut covered_by_parent: Option<String> = None;
    if let Ok(mut map) = jobs.0.lock() {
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
        tx.emit(
            TagsEvent::QuickTagCoveredByParent {
                parent_path,
                child_path: job_path.clone(),
            }
            .into(),
        );
        if !is_limited {
            if let Ok(mut map) = jobs.0.lock() {
                map.remove(&job_id);
            }
            return;
        }
    }
    crate::jobs::spawn_guarded(ctx.events.clone(), "Loading tags", None, async move {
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
                    if let Ok(mut map) = jobs.0.lock() {
                        map.remove(&job_id);
                    }
                    tx.emit(load(&job_path, files_only(files_out), None));
                    return;
                }

                if !is_limited && !cached_rows.is_empty() {
                    let cached_total = cached_rows.len();
                    tx.emit(load_start(&job_id, &job_path, cached_total));
                    let mut sent = 0usize;
                    for chunk in cached_rows.chunks(500) {
                        while paused_flag.load(Ordering::SeqCst) && !cancel_flag.load(Ordering::SeqCst) {
                            tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                        }
                        if cancel_flag.load(Ordering::SeqCst) {
                            if let Ok(mut map) = jobs.0.lock() {
                                map.remove(&job_id);
                            }
                            tx.emit(load_done(&job_id, &job_path, sent, true, false));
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
                        tx.emit(load_chunk(
                            &job_id,
                            &job_path,
                            files_only(files_out),
                            sent,
                            cached_total,
                        ));
                    }
                }
            }
        }

        // Phase 2: Walk disk for uncached / newly added files
        if !already_sent_paths.is_empty() {
            tx.emit(
                TagsEvent::QuickTagLoadScanning {
                    job_id: job_id.clone(),
                    path: job_path.clone(),
                }
                .into(),
            );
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
                if let Ok(mut map) = jobs.0.lock() {
                    map.remove(&job_id);
                }
                tx.emit(CommonEvent::failure(&e));
                return;
            }
            Err(e) => {
                if let Ok(mut map) = jobs.0.lock() {
                    map.remove(&job_id);
                }
                tx.emit(CommonEvent::error(e));
                return;
            }
        };

        let had_cached_stream = !already_sent_paths.is_empty();
        if had_cached_stream {
            files.retain(|p| !already_sent_paths.contains(&p.to_string_lossy().to_string()));
            if files.is_empty() {
                if let Ok(mut map) = jobs.0.lock() {
                    map.remove(&job_id);
                }
                tx.emit(load_done(&job_id, &job_path, already_sent_paths.len(), false, false));
                return;
            }
        }

        let total = already_sent_paths.len() + files.len();
        if !had_cached_stream && total <= 300 {
            let res = tokio::task::spawn_blocking(move || QuickTag::load_files(files, &separators)).await;
            if let Ok(mut map) = jobs.0.lock() {
                map.remove(&job_id);
            }
            match res {
                Ok(Ok(data)) => {
                    tx.emit(load(&job_path, data, None));
                }
                Ok(Err(e)) => {
                    tx.emit(CommonEvent::failure(&e));
                }
                Err(e) => {
                    tx.emit(CommonEvent::error(e));
                }
            }
            return;
        }

        if !had_cached_stream {
            tx.emit(load_start(&job_id, &job_path, total));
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
                if let Ok(mut map) = jobs.0.lock() {
                    map.remove(&job_id);
                }
                tx.emit(load_done(&job_id, &job_path, loaded, true, true));
                return;
            }
            if cancel_flag.load(Ordering::SeqCst) {
                if let Ok(mut map) = jobs.0.lock() {
                    map.remove(&job_id);
                }
                tx.emit(load_done(&job_id, &job_path, loaded, true, false));
                return;
            }

            let chunk_vec = chunk.to_vec();
            let sep = separators.clone();
            let chunk_len = chunk_vec.len();
            if let Ok(Ok(data)) = tokio::task::spawn_blocking(move || QuickTag::load_files(chunk_vec, &sep)).await {
                loaded += chunk_len;
                tx.emit(load_chunk(&job_id, &job_path, data, loaded, total));
            }
        }
        if let Ok(mut map) = jobs.0.lock() {
            map.remove(&job_id);
        }
        tx.emit(load_done(&job_id, &job_path, total, false, false));
    });
}

/// Load an explicit list of files (saved selections) into Quick Tag
pub fn quicktag_load_files(ctx: &AppContext, paths: Vec<PathBuf>, separators: TagSeparators, path: Option<String>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let jobs = ctx.state::<QtLoadJobs>();
    let job_path = path.unwrap_or_else(|| "__saved__".to_string());
    let job_id = uuid::Uuid::new_v4().to_string();
    let paused_flag = Arc::new(AtomicBool::new(false));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = jobs.0.lock() {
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
    crate::jobs::spawn_guarded(ctx.events.clone(), "Loading tags", None, async move {
        if paths.is_empty() {
            if let Ok(mut map) = jobs.0.lock() {
                map.remove(&job_id);
            }
            tx.emit(load(&job_path, files_only(Vec::new()), None));
            return;
        }
        let total = paths.len();
        if total <= 300 {
            if let Ok(mut map) = jobs.0.lock() {
                map.remove(&job_id);
            }
            match tokio::task::spawn_blocking(move || {
                let existing: Vec<PathBuf> = paths.into_iter().filter(|p| p.exists()).collect();
                QuickTag::load_files_no_relink(existing, &separators)
            })
            .await
            {
                Ok(Ok(data)) => {
                    tx.emit(load(&job_path, data, None));
                }
                Ok(Err(e)) => {
                    tx.emit(CommonEvent::failure(&e));
                }
                Err(e) => {
                    tx.emit(CommonEvent::error(e));
                }
            }
            return;
        }

        tx.emit(load_start(&job_id, &job_path, total));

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
            tx.emit(load(
                &job_path,
                files_only(first_cached),
                Some((&job_id, loaded, total)),
            ));
            for chunk in rest_cached.chunks(500) {
                if cancel_flag.load(Ordering::SeqCst) {
                    if let Ok(mut map) = jobs.0.lock() {
                        map.remove(&job_id);
                    }
                    tx.emit(load_done(&job_id, &job_path, loaded, true, false));
                    return;
                }
                loaded += chunk.len();
                tx.emit(load_chunk(&job_id, &job_path, files_only(chunk), loaded, total));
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
                    if let Ok(mut map) = jobs.0.lock() {
                        map.remove(&job_id);
                    }
                    tx.emit(load_done(&job_id, &job_path, loaded, true, false));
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
                    tx.emit(if !sent_initial {
                        sent_initial = true;
                        load(&job_path, data, Some((&job_id, loaded, total)))
                    } else {
                        load_chunk(&job_id, &job_path, data, loaded, total)
                    });
                }
            }
        }

        if let Ok(mut map) = jobs.0.lock() {
            map.remove(&job_id);
        }
        tx.emit(load_done(&job_id, &job_path, total, false, false));
    });
}

/// Reload one track (after it changed on disk): `quickTagTrackLoaded`
pub fn quicktag_load_track(ctx: &AppContext, path: PathBuf, separators: TagSeparators) {
    let tx = ctx.events.clone();
    crate::jobs::spawn_guarded(ctx.events.clone(), "Loading tags", None, async move {
        if let Ok(Ok(data)) =
            tokio::task::spawn_blocking(move || QuickTag::load_files_no_relink(vec![path], &separators)).await
        {
            if let Some(file) = data.files.into_iter().next() {
                tx.emit(TagsEvent::QuickTagTrackLoaded { file }.into());
            }
        }
    });
}

pub fn quicktag_load_pause(ctx: &AppContext, job_id: &str, paused: bool) {
    if let Ok(map) = ctx.state::<QtLoadJobs>().0.lock() {
        if let Some(handle) = map.get(job_id) {
            handle.paused.store(paused, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

pub fn quicktag_load_cancel(ctx: &AppContext, job_id: &str) {
    if let Ok(map) = ctx.state::<QtLoadJobs>().0.lock() {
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
            TagsEvent::QuickTagSaved { path, file }.into()
        }
        Err(e) => TagsEvent::QuickTagSaveError {
            path,
            message: e.to_string(),
        }
        .into(),
    }
}

/// Folder listing for Quick Tag: `quickTagFolder {files, path}`
pub fn quicktag_folder(path: Option<String>, subdir: Option<String>) -> Result<Value, Error> {
    let (new_path, files) = FileBrowser::list_dir_or_default(path.map(PathBuf::from), subdir, true, false, false)?;
    Ok(TagsEvent::QuickTagFolder { files, path: new_path }.into())
}

/// Folder listing for the Tag Editor: `tagEditorFolder {files, path, recursive}`
pub fn tag_editor_folder(
    path: Option<String>,
    subdir: Option<String>,
    recursive: Option<bool>,
) -> Result<Value, Error> {
    let recursive = recursive.unwrap_or(false);
    let (new_path, files) = FileBrowser::list_dir_or_default(path.map(PathBuf::from), subdir, true, true, recursive)?;
    Ok(TagsEvent::TagEditorFolder {
        files,
        path: new_path,
        recursive,
    }
    .into())
}

/// Every tag of one file: `tagEditorLoad {data}`
pub fn tag_editor_load(path: &Path) -> Result<Value, Error> {
    Ok(TagsEvent::TagEditorLoad {
        data: TagEditor::load_file(path)?,
    }
    .into())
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
        out.push(
            TagsEvent::TrackMetadataUpdated {
                path: path.clone(),
                file,
            }
            .into(),
        );
    }
    out.push(TagsEvent::TagEditorSave.into());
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
                send(
                    TagsEvent::ManualTagInfo {
                        used_shazam: res.used_shazam,
                        shazam_enabled,
                        force_shazam,
                        shazam_error: res.shazam_error.clone(),
                        title: res.info.title.clone(),
                        artists: res.info.artists.clone(),
                    }
                    .into(),
                );
                if let Some(shazam_match) = res.shazam_match {
                    send(manual_tag_event("shazam", Ok(vec![shazam_match])));
                }
                for (platform, r) in res.receiver {
                    if !current() {
                        break;
                    }
                    send(manual_tag_event(&platform, r));
                }
            }
            Err(e) => send(manual_tag_event(if shazam_enabled { "shazam" } else { "file" }, Err(e))),
        }
        send(TagsEvent::ManualTagDone.into());
    });
}

/// Apply manual-tagger matches (writes the file): `manualTagApplied {status}`
pub fn manual_tag_apply(ctx: &AppContext, matches: Vec<TrackMatch>, path: PathBuf, config: TaggerConfig) {
    let ctx = ctx.clone();
    tokio::task::spawn_blocking(move || {
        let msg = match waxlab_autotag::manual_tagger_apply(matches, path.clone(), &config) {
            Ok(_) => {
                ctx.library.tags_updated(&path);
                TagsEvent::ManualTagApplied {
                    status: Status::Ok,
                    error: None,
                }
            }
            Err(e) => {
                error!("Failed applying manual tag: {e}");
                TagsEvent::ManualTagApplied {
                    status: Status::Error,
                    error: Some(e.to_string()),
                }
            }
        };
        ctx.events.emit(msg.into());
    });
}

/// Embedded Serato cues of a file: `trackCuesLoaded {path, ok, data | error}`
pub fn track_cues_load(ctx: &AppContext, path: PathBuf) {
    let tx = ctx.events.clone();
    crate::jobs::spawn_guarded(ctx.events.clone(), "Loading tags", None, async move {
        let p = path.clone();
        let res = tokio::task::spawn_blocking(move || waxlab_tag::serato::read_track_cues(&p)).await;
        tx.emit(Value::from(match res {
            Ok(Ok(data)) => TagsEvent::TrackCuesLoaded {
                path,
                ok: true,
                data: Some(data),
                error: None,
            },
            Ok(Err(e)) => cues_failed(path, e),
            Err(e) => cues_failed(path, e),
        }));
    });
}

/// Write Serato cues (one write at a time): `trackCuesSaved {path, ok[, error]}`
pub fn track_cues_save(ctx: &AppContext, path: PathBuf, data: waxlab_tag::serato::TrackCueData) {
    static WRITE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let tx = ctx.events.clone();
    crate::jobs::spawn_guarded(ctx.events.clone(), "Loading tags", None, async move {
        let p = path.clone();
        let res = tokio::task::spawn_blocking(move || {
            let _guard = WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            waxlab_tag::serato::write_track_cues(&p, &data)
        })
        .await;
        tx.emit(Value::from(match res {
            Ok(Ok(())) => TagsEvent::TrackCuesSaved {
                path,
                ok: true,
                error: None,
            },
            Ok(Err(e)) => TagsEvent::TrackCuesSaved {
                path,
                ok: false,
                error: Some(e.to_string()),
            },
            Err(e) => TagsEvent::TrackCuesSaved {
                path,
                ok: false,
                error: Some(e.to_string()),
            },
        }));
    });
}

fn files_only(files: impl Into<Vec<QuickTagFile>>) -> QuickTagData {
    QuickTagData {
        files: files.into(),
        failed: vec![],
    }
}

/// `quickTagLoad`: the first files of a folder (a streamed load adds its job and counts)
fn load(path: &str, data: QuickTagData, job: Option<(&str, usize, usize)>) -> Value {
    TagsEvent::QuickTagLoad {
        path: path.to_string(),
        data,
        job_id: job.map(|j| j.0.to_string()),
        loaded: job.map(|j| j.1),
        total: job.map(|j| j.2),
    }
    .into()
}

fn load_start(job_id: &str, path: &str, total: usize) -> Value {
    TagsEvent::QuickTagLoadStart {
        job_id: job_id.to_string(),
        path: path.to_string(),
        total,
    }
    .into()
}

fn load_chunk(job_id: &str, path: &str, data: QuickTagData, loaded: usize, total: usize) -> Value {
    TagsEvent::QuickTagLoadChunk {
        job_id: job_id.to_string(),
        path: path.to_string(),
        data,
        loaded,
        total,
    }
    .into()
}

/// `quickTagLoadDone`; `disconnected` when the folder went away (a drive unplugged)
fn load_done(job_id: &str, path: &str, total: usize, cancelled: bool, disconnected: bool) -> Value {
    TagsEvent::QuickTagLoadDone {
        job_id: job_id.to_string(),
        path: path.to_string(),
        total,
        cancelled,
        disconnected: disconnected.then_some(true),
    }
    .into()
}

fn manual_tag_event(platform: &str, result: Result<Vec<TrackMatch>, Error>) -> Value {
    TagsEvent::ManualTag {
        platform: platform.to_string(),
        outcome: match result {
            Ok(matches) => ManualTagOutcome::Ok { matches },
            Err(e) => ManualTagOutcome::Error { error: e.to_string() },
        },
    }
    .into()
}

fn cues_failed(path: PathBuf, e: impl std::fmt::Display) -> TagsEvent {
    TagsEvent::TrackCuesLoaded {
        path,
        ok: false,
        data: None,
        error: Some(e.to_string()),
    }
}

/// A platform's answer in the manual tagger
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ManualTagOutcome {
    Ok { matches: Vec<TrackMatch> },
    Error { error: String },
}

/// Events of Quick Tag, the Tag Editor, the manual tagger and the Serato cues
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum TagsEvent {
    /// A folder whose parent is already being loaded (recursively)
    #[serde(rename_all = "camelCase")]
    QuickTagCoveredByParent {
        parent_path: String,
        child_path: String,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoad {
        path: String,
        data: QuickTagData,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        job_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        loaded: Option<usize>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        total: Option<usize>,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadStart {
        job_id: String,
        path: String,
        total: usize,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadChunk {
        job_id: String,
        path: String,
        data: QuickTagData,
        loaded: usize,
        total: usize,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadScanning {
        job_id: String,
        path: String,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadDone {
        job_id: String,
        path: String,
        total: usize,
        cancelled: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        disconnected: Option<bool>,
    },
    QuickTagTrackLoaded {
        file: QuickTagFile,
    },
    QuickTagSaved {
        path: PathBuf,
        file: QuickTagFile,
    },
    QuickTagSaveError {
        path: PathBuf,
        message: String,
    },
    QuickTagFolder {
        files: Vec<FolderEntry>,
        path: PathBuf,
    },
    TagEditorFolder {
        files: Vec<FolderEntry>,
        path: PathBuf,
        recursive: bool,
    },
    TagEditorLoad {
        data: TagEditorFile,
    },
    TrackMetadataUpdated {
        path: PathBuf,
        file: QuickTagFile,
    },
    TagEditorSave,
    #[serde(rename_all = "camelCase")]
    ManualTagInfo {
        used_shazam: bool,
        shazam_enabled: bool,
        force_shazam: bool,
        shazam_error: Option<String>,
        title: Option<String>,
        artists: Vec<String>,
    },
    ManualTag {
        platform: String,
        #[serde(flatten)]
        outcome: ManualTagOutcome,
    },
    ManualTagDone,
    ManualTagApplied {
        status: Status,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    TrackCuesLoaded {
        path: PathBuf,
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        data: Option<waxlab_tag::serato::TrackCueData>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
    TrackCuesSaved {
        path: PathBuf,
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
    },
}
crate::event_value!(TagsEvent);
