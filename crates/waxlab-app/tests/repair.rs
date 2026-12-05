//! Repair job (task 3.9): batched progress, the library told about fixed files, Stop, and one
//! real dry run on a generated file (nothing may change).

use serde_json::json;
use std::path::{Path, PathBuf};
use waxlab_app::jobs::{JobKind, Policy};
use waxlab_app::repair::{self, RepairConfig};
use waxlab_app::testing::TestApp;
use waxlab_tag::repair::RepairFileResult;
use waxlab_test_support::{Fixture, Format, TestDir};

fn config(path: Option<&Path>, dry_run: bool) -> RepairConfig {
    serde_json::from_value(json!({ "path": path, "dryRun": dry_run })).unwrap()
}

fn res(path: &Path, state: &str) -> RepairFileResult {
    RepairFileResult {
        path: path.to_path_buf(),
        state: state.into(),
        issues: vec![],
        actions: vec![],
        error: None,
    }
}

/// The state is the file name's stem: ok.mp3 → "ok"
fn by_name(p: &Path) -> RepairFileResult {
    let stem = p.file_stem().unwrap().to_string_lossy();
    res(p, stem.split('_').next().unwrap())
}

async fn run(app: &TestApp, cfg: RepairConfig, list: Vec<PathBuf>) {
    let ticket = app.ctx.jobs.begin(JobKind::Repair, Policy::Restart).unwrap();
    repair::run_with(app.ctx.clone(), ticket, cfg, Some(list), by_name).await;
}

fn totals(app: &TestApp) -> (u64, Vec<String>) {
    let mut ok = 0;
    let mut states = vec![];
    for b in app.events.of("repairProgressBatch") {
        ok += b["okDelta"].as_u64().unwrap();
        for i in b["items"].as_array().unwrap() {
            states.push(i["state"].as_str().unwrap().to_string());
        }
    }
    states.sort();
    (ok, states)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reports_in_batches_and_tells_the_library_about_fixed_files() {
    let list: Vec<PathBuf> = ["ok.mp3", "fixed.mp3", "failed.mp3"]
        .iter()
        .map(PathBuf::from)
        .collect();
    let app = TestApp::new();
    run(&app, config(None, false), list).await;
    let actions = app.events.actions();
    assert_eq!(actions.first().unwrap(), "repairStart");
    assert_eq!(actions.last().unwrap(), "repairDone");
    assert_eq!(app.events.of("repairStart")[0]["dryRun"], false);
    assert_eq!(totals(&app), (1, vec!["failed".into(), "fixed".into(), "ok".into()]));
    let done = &app.events.of("repairDone")[0];
    assert_eq!(done["fixedCount"], 1);
    assert_eq!(done["stopped"], false);
    assert_eq!(app.library.calls(), ["tags fixed.mp3"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ok_files_are_counted_with_at_most_100_samples() {
    let list: Vec<PathBuf> = (0..150).map(|i| PathBuf::from(format!("ok_{i}.mp3"))).collect();
    let app = TestApp::new();
    run(&app, config(None, true), list).await;
    let (ok, states) = totals(&app);
    assert_eq!(ok, 150);
    assert!(states.len() <= 100, "{}", states.len());
    assert!(app.library.calls().is_empty());
}

// One thread: the spawned run cannot start before `stop` (a true "stop before start")
#[tokio::test(flavor = "current_thread")]
async fn stop_before_start_probes_nothing() {
    let app = TestApp::new();
    let h = repair::start(&app.ctx, config(None, true), Some(vec![PathBuf::from("a.mp3")]));
    repair::stop(&app.ctx);
    h.await.unwrap();
    assert_eq!(app.events.actions(), ["repairDone"]);
    assert_eq!(app.events.of("repairDone")[0]["stopped"], true);
    assert_eq!(app.events.of("repairDone")[0]["fixedCount"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_dry_run_scans_the_folder_and_changes_nothing() {
    let d = TestDir::new("repair_real");
    let Some(f) = Fixture::new(Format::Mp3).tag("title", "T").write(d.path()) else {
        return;
    };
    let before = std::fs::read(&f).unwrap();
    let app = TestApp::new();
    repair::start(&app.ctx, config(Some(d.path()), true), None)
        .await
        .unwrap();
    assert_eq!(app.events.actions().first().unwrap(), "repairScanning");
    assert_eq!(app.events.of("repairStart")[0]["files"], 1);
    assert_eq!(app.events.of("repairDone")[0]["fixedCount"], 0);
    assert_eq!(std::fs::read(&f).unwrap(), before, "dry run never writes");
    assert_eq!(waxlab_test_support::list_names(d.path()), ["sine.mp3"]);
}
