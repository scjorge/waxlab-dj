//! Quick Tag loading (tasks 3.8 / 3.22 coverage): small sets in one reply, large folders in chunks,
//! the library cache serving the next load (and refreshing a file that changed), playlists,
//! explicit file lists, cancel through a newer load of the same folder, and a folder already
//! covered by a running parent load. Audio is one generated FLAC copied many times; the library
//! database lives in a temporary data folder.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use waxlab_app::tags;
use waxlab_app::testing::TestApp;
use waxlab_tag::TagSeparators;
use waxlab_test_support::{Fixture, Format, TestDir};

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("qtload_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn seps() -> TagSeparators {
    serde_json::from_value(json!({ "id3": ", ", "vorbis": null, "mp4": ", " })).unwrap()
}

/// `n` copies of one generated FLAC in `dir` (None without ffmpeg)
fn songs(dir: &Path, n: usize) -> Option<Vec<PathBuf>> {
    std::fs::create_dir_all(dir).unwrap();
    let src = Fixture::new(Format::Flac)
        .name("src.flac")
        .tag("title", "T")
        .write(dir)?;
    let out: Vec<PathBuf> = (0..n)
        .map(|i| {
            let p = dir.join(format!("song{i:04}.flac"));
            std::fs::copy(&src, &p).unwrap();
            p
        })
        .collect();
    std::fs::remove_file(&src).unwrap();
    Some(out)
}

/// Wait for the `nth` (1-based) event named `action`
async fn wait(app: &TestApp, action: &str, nth: usize) -> Value {
    for _ in 0..1500 {
        let evs = app.events.of(action);
        if evs.len() >= nth {
            return evs[nth - 1].clone();
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no {action} #{nth}: {:?}", app.events.actions());
}

fn chunk_files(app: &TestApp) -> usize {
    app.events
        .of("quickTagLoadChunk")
        .iter()
        .map(|c| c["data"]["files"].as_array().map_or(0, |f| f.len()))
        .sum()
}

fn s(p: &Path) -> Option<String> {
    Some(p.to_string_lossy().to_string())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn small_folder_and_playlist_answer_in_one_reply() {
    let _g = isolated();
    let d = TestDir::new("qt_small");
    let Some(list) = songs(&d.join("music"), 2) else { return };
    std::fs::write(d.join("music/notes.txt"), b"x").unwrap();
    let app = TestApp::new();
    tags::quicktag_load(&app.ctx, s(&d.join("music")), None, Some(false), seps(), None);
    let v = wait(&app, "quickTagLoad", 1).await;
    assert_eq!(v["data"]["files"].as_array().unwrap().len(), 2, "{v}");

    let m3u = d.join("set.m3u");
    std::fs::write(&m3u, format!("{}\n{}\n", list[0].display(), list[1].display())).unwrap();
    tags::quicktag_load(&app.ctx, s(&m3u), None, None, seps(), None);
    let v = wait(&app, "quickTagLoad", 2).await;
    assert_eq!(v["data"]["files"].as_array().unwrap().len(), 2, "{v}");

    tags::quicktag_load(&app.ctx, s(&d.join("missing")), None, None, seps(), None);
    wait(&app, "error", 1).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn large_folder_streams_then_the_cache_serves_the_next_loads() {
    let _g = isolated();
    let d = TestDir::new("qt_large");
    let music = d.join("music");
    let Some(list) = songs(&music, 320) else { return };
    let app = TestApp::new();

    // First load: from disk, in chunks
    tags::quicktag_load(&app.ctx, s(&music), None, Some(false), seps(), None);
    let start = wait(&app, "quickTagLoadStart", 1).await;
    assert_eq!(start["total"], 320);
    let done = wait(&app, "quickTagLoadDone", 1).await;
    assert_eq!(
        (done["total"].clone(), done["cancelled"].clone()),
        (json!(320), json!(false))
    );
    assert_eq!(chunk_files(&app), 320);

    // Second full load: cached rows first, then the disk walk finds nothing new
    let app = TestApp::new();
    tags::quicktag_load(&app.ctx, s(&music), None, Some(false), seps(), None);
    let done = wait(&app, "quickTagLoadDone", 1).await;
    assert_eq!(done["cancelled"], false, "{done}");
    assert!(
        !app.events.of("quickTagLoadScanning").is_empty(),
        "{:?}",
        app.events.actions()
    );
    assert_eq!(chunk_files(&app), 320);

    // Limited load (first 300): straight from the cache; a file changed on disk is re-read
    let f = std::fs::File::options().write(true).open(&list[0]).unwrap();
    f.set_modified(std::time::SystemTime::now() + Duration::from_secs(5))
        .unwrap();
    drop(f);
    let app = TestApp::new();
    tags::quicktag_load(&app.ctx, s(&music), None, Some(false), seps(), Some(true));
    let v = wait(&app, "quickTagLoad", 1).await;
    assert_eq!(
        v["data"]["files"].as_array().unwrap().len(),
        300,
        "{}",
        v["data"]["failed"]
    );
}

// One thread: the second load of the same folder cancels the first before its task runs
#[tokio::test(flavor = "current_thread")]
async fn a_newer_load_of_the_same_folder_cancels_the_older() {
    let _g = isolated();
    let d = TestDir::new("qt_cancel");
    let music = d.join("music");
    if songs(&music, 310).is_none() {
        return;
    }
    let app = TestApp::new();
    tags::quicktag_load(&app.ctx, s(&music), None, Some(false), seps(), None);
    tags::quicktag_load(&app.ctx, s(&music), None, Some(false), seps(), None);
    wait(&app, "quickTagLoadDone", 2).await;
    let done = app.events.of("quickTagLoadDone");
    let cancelled: Vec<bool> = done.iter().map(|d| d["cancelled"] == true).collect();
    assert_eq!(cancelled.iter().filter(|c| **c).count(), 1, "{done:?}");
    // Pausing / cancelling a job that doesn't exist does nothing
    tags::quicktag_load_pause(&app.ctx, "nope", true);
    tags::quicktag_load_cancel(&app.ctx, "nope");
}

// One thread: the parent load is registered before the child asks
#[tokio::test(flavor = "current_thread")]
async fn a_folder_inside_a_running_recursive_load_is_covered_by_it() {
    let _g = isolated();
    let d = TestDir::new("qt_cover");
    let child = d.join("music/sub");
    if songs(&child, 2).is_none() {
        return;
    }
    let app = TestApp::new();
    tags::quicktag_load(&app.ctx, s(&d.join("music")), None, Some(true), seps(), None);
    tags::quicktag_load(&app.ctx, s(&child), None, Some(false), seps(), None);
    let c = wait(&app, "quickTagCoveredByParent", 1).await;
    assert_eq!(c["childPath"], json!(child.to_string_lossy()));
    wait(&app, "quickTagLoad", 1).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn explicit_file_lists_and_single_tracks() {
    let _g = isolated();
    let d = TestDir::new("qt_files");
    let Some(list) = songs(&d.join("music"), 2) else { return };
    let app = TestApp::new();
    tags::quicktag_load_files(&app.ctx, list.clone(), seps(), None);
    let v = wait(&app, "quickTagLoad", 1).await;
    assert_eq!(v["data"]["files"].as_array().unwrap().len(), 2, "{v}");
    tags::quicktag_load_files(&app.ctx, vec![], seps(), Some("empty".into()));
    let v = wait(&app, "quickTagLoad", 2).await;
    assert_eq!(v["data"]["files"].as_array().unwrap().len(), 0, "{v}");

    tags::quicktag_load_track(&app.ctx, list[0].clone(), seps());
    let t = wait(&app, "quickTagTrackLoaded", 1).await;
    assert_eq!(t["file"]["path"], json!(list[0].to_string_lossy()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_large_explicit_list_streams_and_reuses_the_cache() {
    let _g = isolated();
    let d = TestDir::new("qt_files_large");
    let Some(list) = songs(&d.join("music"), 330) else {
        return;
    };
    let app = TestApp::new();
    tags::quicktag_load_files(&app.ctx, list.clone(), seps(), Some("sel".into()));
    let done = wait(&app, "quickTagLoadDone", 1).await;
    assert_eq!(done["cancelled"], false, "{done}");
    // Again: now from the cache
    let app = TestApp::new();
    tags::quicktag_load_files(&app.ctx, list, seps(), Some("sel".into()));
    let done = wait(&app, "quickTagLoadDone", 1).await;
    assert_eq!(done["cancelled"], false, "{done}");
    assert!(!app.events.of("quickTagLoad").is_empty() || !app.events.of("quickTagLoadChunk").is_empty());
}
