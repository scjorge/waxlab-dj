//! Analyzer job (task 3.9) with the per-file analysis replaced by a fake: event sequence, Stop,
//! drive disconnection, a new Start waiting for the old run. The analysis itself (models, ffmpeg)
//! is the engine's and isn't exercised here.

use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use waxlab_app::analyzer::{self, AnalyzerConfig, AnalyzerFileResult};
use waxlab_app::jobs::{JobKind, Policy};
use waxlab_app::testing::TestApp;
use waxlab_tag::StopToken;
use waxlab_test_support::TestDir;

fn config(path: Option<&Path>) -> AnalyzerConfig {
    serde_json::from_value(json!({ "path": path, "analyzeSimilarity": false })).unwrap()
}

fn result(path: &Path, state: &str) -> AnalyzerFileResult {
    AnalyzerFileResult {
        path: path.to_path_buf(),
        state: state.into(),
        bpm: Some(124.0),
        key: None,
        camelot: None,
        open_key: None,
        standard_key: None,
        confidence: None,
        detected_genre: None,
        similarity_status: None,
        track_id: None,
        error: None,
    }
}

fn ok(path: &Path, _: &AnalyzerConfig, _: &StopToken) -> AnalyzerFileResult {
    result(path, "done")
}

fn files(d: &TestDir, names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|n| {
            let p = d.join(n);
            std::fs::write(&p, b"x").unwrap();
            p
        })
        .collect()
}

async fn run(
    app: &TestApp,
    cfg: AnalyzerConfig,
    list: Option<Vec<PathBuf>>,
    f: impl Fn(&Path, &AnalyzerConfig, &StopToken) -> AnalyzerFileResult + Send + Sync + 'static,
) {
    let ticket = app.ctx.jobs.begin(JobKind::Analyzer, Policy::Restart).unwrap();
    analyzer::run_with(app.ctx.clone(), ticket, cfg, list, f).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scans_the_folder_and_reports_every_file() {
    let d = TestDir::new("an_scan");
    files(&d, &["a.mp3", "b.flac", "notes.txt"]);
    let app = TestApp::new();
    run(&app, config(Some(d.path())), None, ok).await;
    let actions = app.events.actions();
    assert_eq!(actions[0], "analyzerScanning");
    let tail: Vec<&str> = actions
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "analyzerScanning")
        .collect();
    assert_eq!(
        tail,
        ["analyzerStart", "analyzerProgress", "analyzerProgress", "analyzerDone"]
    );
    assert_eq!(app.events.of("analyzerStart")[0]["files"], 2);
    let done = &app.events.of("analyzerDone")[0];
    assert_eq!(
        (done["stopped"].clone(), done["disconnected"].clone()),
        (json!(false), json!(false))
    );
}

// One thread: the spawned run cannot start before `stop` (a true "stop before start")
#[tokio::test(flavor = "current_thread")]
async fn stop_before_start_analyzes_nothing() {
    let d = TestDir::new("an_stop0");
    let list = files(&d, &["a.mp3"]);
    let app = TestApp::new();
    let h = analyzer::start(&app.ctx, config(None), Some(list));
    analyzer::stop(&app.ctx);
    h.await.unwrap();
    assert_eq!(app.events.actions(), ["analyzerDone"]);
    assert_eq!(app.events.of("analyzerDone")[0]["stopped"], true);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_mid_run_drains_and_hides_cancelled_files() {
    let d = TestDir::new("an_stop");
    let list = files(&d, &["1.mp3", "2.mp3", "3.mp3", "4.mp3", "5.mp3", "6.mp3"]);
    let app = TestApp::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    // The first file stops the run (as a Stop click would) and ends "cancelled"
    let f = move |p: &Path, _: &AnalyzerConfig, stop: &StopToken| {
        if c.fetch_add(1, Ordering::SeqCst) == 0 {
            stop.stop();
            return result(p, "cancelled");
        }
        std::thread::sleep(Duration::from_millis(20));
        result(p, if stop.is_stopped() { "cancelled" } else { "done" })
    };
    run(&app, config(None), Some(list), f).await;
    assert!(calls.load(Ordering::SeqCst) <= 2, "no file starts after the Stop");
    for p in app.events.of("analyzerProgress") {
        assert_ne!(p["status"]["state"], "cancelled", "{p}");
    }
    assert_eq!(app.events.actions().last().unwrap(), "analyzerDone");
    assert_eq!(app.events.of("analyzerDone")[0]["stopped"], true);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_folder_disappearing_stops_with_disconnected() {
    let d = TestDir::new("an_unplug");
    let root = d.join("drive");
    std::fs::create_dir(&root).unwrap();
    for n in ["1.mp3", "2.mp3", "3.mp3", "4.mp3"] {
        std::fs::write(root.join(n), b"x").unwrap();
    }
    let app = TestApp::new();
    let r = root.clone();
    // "Unplug" the drive while the first file is analyzed
    let f = move |p: &Path, _: &AnalyzerConfig, _: &StopToken| {
        let _ = std::fs::remove_dir_all(&r);
        result(p, "failed")
    };
    run(&app, config(Some(&root)), None, f).await;
    let done = &app.events.of("analyzerDone")[0];
    assert_eq!(done["disconnected"], true, "{done}");
    assert_eq!(done["stopped"], true);
    assert!(app.events.of("analyzerProgress").len() < 4);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_start_waits_for_the_stopped_run_to_drain() {
    let d = TestDir::new("an_restart");
    let list = files(&d, &["a.mp3", "b.mp3"]);
    let app = TestApp::new();
    let slow = |p: &Path, _: &AnalyzerConfig, _: &StopToken| {
        std::thread::sleep(Duration::from_millis(150));
        result(p, "done")
    };
    let t1 = app.ctx.jobs.begin(JobKind::Analyzer, Policy::Restart).unwrap();
    let first = tokio::spawn(analyzer::run_with(
        app.ctx.clone(),
        t1,
        config(None),
        Some(list.clone()),
        slow,
    ));
    tokio::time::sleep(Duration::from_millis(50)).await;
    let t2 = app.ctx.jobs.begin(JobKind::Analyzer, Policy::Restart).unwrap();
    let second = tokio::spawn(analyzer::run_with(app.ctx.clone(), t2, config(None), Some(list), ok));
    first.await.unwrap();
    second.await.unwrap();
    let actions = app.events.actions();
    let first_done = actions.iter().position(|a| a == "analyzerDone").unwrap();
    let second_start = actions.iter().rposition(|a| a == "analyzerStart").unwrap();
    assert!(first_done < second_start, "{actions:?}");
    let done = app.events.of("analyzerDone");
    assert_eq!(done[0]["stopped"], true);
    assert_eq!(done[1]["stopped"], false);
}
