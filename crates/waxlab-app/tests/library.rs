//! Library use case (task 3.12): scanning roots into the database, rescans, scope, cancel, stale
//! temp cleanup, queries and the `SqliteLibrary` notifications.
//!
//! The database and the library scope are process-wide: every test here takes `LOCK` and the data
//! folder is a temporary one (never the user's library).

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, SystemTime};
use waxlab_app::context::LibraryRepo;
use waxlab_app::library::{self, SqliteLibrary};
use waxlab_app::testing::TestApp;
use waxlab_test_support::{Fixture, Format, TestDir};

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("library_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn s(p: &Path) -> String {
    p.to_string_lossy().to_string()
}

/// The paths of the library listing under `root`
fn listed(root: &Path) -> Vec<String> {
    let v = library::tracks(&TestApp::new().ctx, None, false, None);
    assert_eq!(v["ok"], true, "{v}");
    let mut out: Vec<String> = v["data"]["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["path"].as_str())
        .filter(|p| Path::new(p).starts_with(root))
        .map(|p| {
            Path::new(p)
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    out.sort();
    out
}

async fn scan(app: &TestApp, roots: &[&Path], excluded: &[&Path]) -> Value {
    library::scan(
        &app.ctx,
        roots.iter().map(|p| s(p)).collect(),
        excluded.iter().map(|p| s(p)).collect(),
    )
    .await
    .unwrap();
    app.events.of("libraryScanDone").pop().expect("libraryScanDone")
}

fn fixture(dir: &Path, name: &str, title: &str) -> Option<PathBuf> {
    std::fs::create_dir_all(dir).unwrap();
    Fixture::new(Format::Flac).name(name).tag("title", title).write(dir)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scan_indexes_new_files_then_only_changed_ones() {
    let _g = isolated();
    let d = TestDir::new("lib_scan");
    let root = d.join("music");
    let Some(a) = fixture(&root, "a.flac", "A") else { return };
    fixture(&root.join("sub"), "b.flac", "B").unwrap();
    std::fs::write(root.join("notes.txt"), b"x").unwrap();
    std::fs::write(root.join(".hidden.flac"), b"x").unwrap();

    let app = TestApp::new();
    let done = scan(&app, &[&root], &[]).await;
    assert_eq!(done["ok"], true, "{done}");
    assert_eq!(done["cancelled"], false);
    assert_eq!(done["added"], 2);
    assert_eq!(listed(&root), ["a.flac", "sub/b.flac"]);
    assert!(app
        .events
        .of("libraryScanProgress")
        .iter()
        .any(|p| p["stage"] == "indexing"));

    // Nothing changed: nothing read again
    let app = TestApp::new();
    let done = scan(&app, &[&root], &[]).await;
    assert_eq!(
        (done["added"].as_u64(), done["updated"].as_u64()),
        (Some(0), Some(0)),
        "{done}"
    );

    // A changed file is read again
    std::fs::remove_file(&a).unwrap();
    fixture(&root, "a.flac", "A2").unwrap();
    let f = std::fs::File::options().write(true).open(&a).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(5)).unwrap();
    let app = TestApp::new();
    let done = scan(&app, &[&root], &[]).await;
    assert_eq!(done["updated"], 1, "{done}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn excluded_folders_are_not_indexed() {
    let _g = isolated();
    let d = TestDir::new("lib_excluded");
    let root = d.join("music");
    let Some(_) = fixture(&root, "keep.flac", "K") else {
        return;
    };
    fixture(&root.join("samples"), "skip.flac", "S").unwrap();
    let app = TestApp::new();
    let done = scan(&app, &[&root], &[&root.join("samples")]).await;
    assert_eq!(done["added"], 1, "{done}");
    assert_eq!(listed(&root), ["keep.flac"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_rewrite_leftovers_are_removed_fresh_ones_kept() {
    let _g = isolated();
    let d = TestDir::new("lib_temp");
    let root = d.join("music");
    let Some(a) = fixture(&root, "a.flac", "A") else { return };
    let stale = waxlab_fs::ops::temp_path_for(&a).unwrap();
    std::fs::write(&stale, b"half").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&stale)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(2 * 3600))
        .unwrap();
    let fresh = waxlab_fs::ops::temp_path_for(&a).unwrap();
    std::fs::write(&fresh, b"being written").unwrap();
    let app = TestApp::new();
    scan(&app, &[&root], &[]).await;
    assert!(!stale.exists(), "an interrupted write from hours ago is reclaimed");
    assert!(fresh.exists(), "a write that may still be running is left alone");
    assert!(a.exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancel_ends_the_scan_without_indexing() {
    let _g = isolated();
    let d = TestDir::new("lib_cancel");
    let root = d.join("music");
    let Some(_) = fixture(&root, "a.flac", "A") else { return };
    let app = TestApp::new();
    let h = library::scan(&app.ctx, vec![s(&root)], vec![]);
    library::scan_cancel(&app.ctx);
    h.await.unwrap();
    let done = app.events.of("libraryScanDone").pop().unwrap();
    assert_eq!(done["cancelled"], true, "{done}");
    assert_eq!(done["added"], 0);
    assert!(listed(&root).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn notifications_keep_the_listing_in_step() {
    let _g = isolated();
    let d = TestDir::new("lib_notify");
    let root = d.join("music");
    let Some(a) = fixture(&root, "a.flac", "A") else { return };
    fixture(&root, "b.flac", "B").unwrap();
    let app = TestApp::new();
    scan(&app, &[&root], &[]).await;
    assert_eq!(listed(&root), ["a.flac", "b.flac"]);

    let renamed = root.join("renamed.flac");
    std::fs::rename(&a, &renamed).unwrap();
    SqliteLibrary.paths_moved(&[(s(&a), s(&renamed))]);
    assert_eq!(listed(&root), ["b.flac", "renamed.flac"]);

    std::fs::remove_file(root.join("b.flac")).unwrap();
    SqliteLibrary.files_deleted(&[s(&root.join("b.flac"))]);
    assert_eq!(listed(&root), ["renamed.flac"]);
}

#[test]
fn queries_answer_ok_with_their_payload() {
    let _g = isolated();
    for (v, action, key) in [
        (library::dashboard(), "libraryDashboard", "data"),
        (library::analyzed_paths(), "libraryAnalyzedPaths", "paths"),
        (library::stats(), "similarityStats", "stats"),
    ] {
        assert_eq!(v["action"], action);
        assert_eq!(v["ok"], true, "{v}");
        assert!(!v[key].is_null(), "{v}");
    }
    assert_eq!(library::duplicate_paths()["action"], "libraryDuplicatePaths");
    let roots = library::roots(None).unwrap();
    assert_eq!(roots["action"], "similarityRoots");
    assert!(roots["roots"].is_array());
    let relinked = library::relink_root("no-such-root", Path::new("/nowhere")).unwrap();
    assert_eq!(relinked["updated"], 0);
}

#[test]
fn reply_shapes() {
    use library::LibraryEvent;
    let (ok, paths, error) = library::outcome(Ok::<_, anyhow::Error>(vec!["a".to_string()]));
    let v = serde_json::Value::from(LibraryEvent::LibraryAnalyzedPaths { ok, paths, error });
    assert_eq!(
        v,
        serde_json::json!({ "action": "libraryAnalyzedPaths", "ok": true, "paths": ["a"] })
    );
    let (ok, paths, error) = library::outcome::<Vec<String>>(Err(anyhow::anyhow!("boom")));
    let v = serde_json::Value::from(LibraryEvent::LibraryAnalyzedPaths { ok, paths, error });
    assert_eq!(
        v,
        serde_json::json!({ "action": "libraryAnalyzedPaths", "ok": false, "error": "boom" })
    );
}
