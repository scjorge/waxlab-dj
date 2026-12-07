//! Library standardize (spec `docs/specs/library-standardize.md`): the phases run in the fixed
//! order, each on the files the one before handed on; a file that failed or is gone leaves the
//! run; Stop then Resume finishes without redoing finished phases or files; Simulate writes nothing.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use waxlab_app::analyzer::{AnalyzerConfig, AnalyzerFileResult};
use waxlab_app::converter::ConverterConfig;
use waxlab_app::standardize::{self, Hooks, StandardizeRequest, StandardizeScope, StandardizeSteps};
use waxlab_app::testing::TestApp;
use waxlab_app::tooljobs::{self, ItemQuery, ItemState, JobLog, ToolJobStatus, ToolJobSummary, ToolJobs, ToolKind};
use waxlab_renamer::RenamerConfig;
use waxlab_tag::repair::RepairFileResult;
use waxlab_tag::StopToken;
use waxlab_test_support::{Fixture, Format, TestDir};

/// The library folders are global: one test at a time
fn library_lock() -> &'static tokio::sync::Mutex<()> {
    static LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

fn app_in_library(d: &TestDir) -> TestApp {
    waxlab_app::similarity::set_library_scope(vec![d.path().to_string_lossy().into_owned()], vec![]);
    let mut app = TestApp::new();
    app.ctx.tool_jobs = Arc::new(ToolJobs::at(d.join("app_data")));
    app
}

/// Three tagged FLAC files in `<d>/music` (None without ffmpeg)
fn music(d: &TestDir) -> Option<PathBuf> {
    let dir = d.join("music");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, title) in [("a.flac", "One"), ("b.flac", "Two"), ("c.flac", "Three")] {
        Fixture::new(Format::Flac)
            .name(name)
            .tag("artist", "Band")
            .tag("title", title)
            .write(&dir)?;
    }
    Some(dir)
}

fn file_name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

fn analyzed(p: &Path) -> AnalyzerFileResult {
    AnalyzerFileResult {
        path: p.to_path_buf(),
        state: "done".into(),
        bpm: None,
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

fn repaired(p: &Path, state: &str) -> RepairFileResult {
    RepairFileResult {
        path: p.to_path_buf(),
        state: state.into(),
        issues: vec![],
        actions: vec![],
        error: (state == "failed").then(|| "broken".into()),
    }
}

/// Hooks that record the files each tool got; Repair fails the file named `fail`
fn recording(fail: &'static str) -> (Hooks, Arc<Mutex<Vec<String>>>, Arc<Mutex<Vec<(String, bool)>>>) {
    let analyzed_files = Arc::new(Mutex::new(vec![]));
    let repaired_files = Arc::new(Mutex::new(vec![]));
    let (a, r) = (analyzed_files.clone(), repaired_files.clone());
    let hooks = Hooks {
        repair: Arc::new(move |p: &Path, fix: bool| {
            r.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((file_name(p), fix));
            repaired(p, if file_name(p) == fail { "failed" } else { "ok" })
        }),
        analyze: Arc::new(move |p: &Path, _: &AnalyzerConfig, _: &StopToken| {
            a.lock().unwrap_or_else(PoisonError::into_inner).push(file_name(p));
            analyzed(p)
        }),
    };
    (hooks, analyzed_files, repaired_files)
}

fn steps(repair: bool, analyzer: bool, renamer: bool, converter: bool) -> StandardizeSteps {
    StandardizeSteps {
        repair,
        analyzer: analyzer.then(|| serde_json::from_value(json!({ "analyzeSimilarity": false })).unwrap()),
        renamer: renamer.then(|| RenamerConfig::default_with_paths("/elsewhere", "%artist% - %title%")),
        converter: converter.then(|| ConverterConfig {
            copy_tags: false,
            ..ConverterConfig::single("mp3_320", None)
        }),
        ..Default::default()
    }
}

fn request(folder: &Path, steps: StandardizeSteps, simulate: bool) -> StandardizeRequest {
    StandardizeRequest {
        profile: "Test".into(),
        scope: StandardizeScope::Folder {
            path: folder.to_path_buf(),
        },
        steps,
        simulate,
    }
}

/// The run's parent job once its done event came (Start returns at once)
async fn finished(app: &TestApp, runs: usize) -> (ToolJobSummary, Vec<ToolJobSummary>) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while app.events.of("standardizeDone").len() < runs && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let jobs = app.ctx.tool_jobs.with(|s| s.list_jobs(10)).unwrap();
    let parent = jobs.iter().find(|j| j.kind == ToolKind::Standardize).unwrap().clone();
    let children = app.ctx.tool_jobs.with(|s| s.children(&parent.job_id)).unwrap();
    (parent, children)
}

fn rows(app: &TestApp, job: &str) -> Vec<waxlab_app::tooljobs::ToolJobItem> {
    let q = ItemQuery {
        limit: 100,
        ..Default::default()
    };
    app.ctx.tool_jobs.with(|s| s.items_page(job, &q)).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn phases_run_in_order_on_the_files_handed_on_and_a_failed_file_leaves() {
    let _one = library_lock().lock().await;
    let d = TestDir::new("std_chain");
    let Some(dir) = music(&d) else { return };
    let app = app_in_library(&d);
    let (hooks, analyzed_files, _) = recording("b.flac");

    let started = standardize::start_with(&app.ctx, request(&dir, steps(true, true, true, true), false), hooks);
    assert!(started.is_none(), "{started:?}");
    let (parent, children) = finished(&app, 1).await;

    // The plan and the phases, in the fixed order
    assert_eq!(
        parent.plan,
        [
            ToolKind::Repair,
            ToolKind::Analyzer,
            ToolKind::Renamer,
            ToolKind::Converter
        ]
    );
    let kinds: Vec<_> = children.iter().map(|c| (c.phase.unwrap(), c.kind)).collect();
    assert_eq!(
        kinds,
        [
            (1, ToolKind::Repair),
            (2, ToolKind::Analyzer),
            (3, ToolKind::Renamer),
            (4, ToolKind::Converter)
        ]
    );
    // b failed in Repair: never analyzed, renamed or converted
    let mut got = analyzed_files.lock().unwrap_or_else(PoisonError::into_inner).clone();
    got.sort();
    assert_eq!(got, ["a.flac", "c.flac"]);
    assert!(dir.join("b.flac").exists());
    // The Converter got the renamed files
    let converted: Vec<String> = app
        .events
        .of("converterProgress")
        .iter()
        .map(|e| file_name(Path::new(e["status"]["path"].as_str().unwrap())))
        .collect();
    let mut converted = converted;
    converted.sort();
    assert_eq!(converted, ["Band - One.flac", "Band - Three.flac"]);
    // The summary: 3 listed, 2 through every step, 1 left in Repair
    assert_eq!(parent.status, ToolJobStatus::CompletedWithErrors);
    assert_eq!((parent.total, parent.done, parent.failed, parent.missing), (3, 2, 1, 0));
    let done = &app.events.of("standardizeDone")[0];
    assert_eq!((done["through"].clone(), done["left"].clone()), (json!(2), json!(1)));
    // The listing is the parent's log
    assert_eq!(rows(&app, &parent.job_id).len(), 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_then_resume_finishes_without_redoing_phases_or_files() {
    let _one = library_lock().lock().await;
    let d = TestDir::new("std_resume");
    let Some(dir) = music(&d) else { return };
    let app = app_in_library(&d);
    let calls = Arc::new(Mutex::new(vec![]));
    let stopped_once = Arc::new(AtomicBool::new(false));
    let stop_sent = Arc::new(AtomicBool::new(false));
    let (c, once, sent, ctx) = (calls.clone(), stopped_once.clone(), stop_sent.clone(), app.ctx.clone());
    let (base, _, repaired_files) = recording("none");
    // The first file analyzed stops the run. The analyzer works on two files at once: the other
    // one waits until the stop was sent, so it cannot finish and take the third file first (on a
    // slow machine all three were analyzed before the stop, and the test failed now and then)
    let hooks = Hooks {
        analyze: Arc::new(move |p: &Path, _: &AnalyzerConfig, _: &StopToken| {
            c.lock().unwrap_or_else(PoisonError::into_inner).push(file_name(p));
            if !once.swap(true, Ordering::SeqCst) {
                standardize::stop(&ctx);
                sent.store(true, Ordering::SeqCst);
            } else {
                let deadline = Instant::now() + Duration::from_secs(5);
                while !sent.load(Ordering::SeqCst) && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
            analyzed(p)
        }),
        ..base
    };
    let req = request(&dir, steps(true, true, true, false), false);
    assert!(standardize::start_with(&app.ctx, req.clone(), hooks.clone()).is_none());
    let (parent, children) = finished(&app, 1).await;
    assert_eq!(parent.status, ToolJobStatus::Stopped);
    assert_eq!(
        children.len(),
        2,
        "Repair done, Analyzer stopped, Renamer never started"
    );
    assert_eq!(children[1].status, ToolJobStatus::Stopped);
    let analyzed_before = calls.lock().unwrap_or_else(PoisonError::into_inner).len();
    assert!(analyzed_before < 3);

    assert!(standardize::resume_with(&app.ctx, &parent.job_id, req, hooks).is_none());
    let (parent, children) = finished(&app, 2).await;
    assert_eq!(parent.status, ToolJobStatus::Completed);
    assert_eq!((parent.done, parent.total), (3, 3));
    assert_eq!(children.len(), 3, "the same phases, plus the Renamer");
    // Repair ran once per file, the Analyzer once per file over both runs
    assert_eq!(repaired_files.lock().unwrap_or_else(PoisonError::into_inner).len(), 3);
    let mut all = calls.lock().unwrap_or_else(PoisonError::into_inner).clone();
    all.sort();
    assert_eq!(all, ["a.flac", "b.flac", "c.flac"]);
    assert!(dir.join("Band - Two.flac").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_gone_between_phases_is_not_found_and_leaves() {
    let _one = library_lock().lock().await;
    let d = TestDir::new("std_gone");
    let Some(dir) = music(&d) else { return };
    let app = app_in_library(&d);
    let (base, _, _) = recording("none");
    // b disappears once analyzed (moved by hand, drive unplugged)
    let hooks = Hooks {
        analyze: Arc::new(|p: &Path, _: &AnalyzerConfig, _: &StopToken| {
            if file_name(p) == "b.flac" {
                std::fs::remove_file(p).unwrap();
            }
            analyzed(p)
        }),
        ..base
    };
    assert!(standardize::start_with(&app.ctx, request(&dir, steps(false, true, true, false), false), hooks).is_none());
    let (parent, children) = finished(&app, 1).await;
    assert_eq!((parent.done, parent.missing), (2, 1));
    let renamer = rows(&app, &children[1].job_id);
    let b = renamer.iter().find(|r| r.path.ends_with("b.flac")).unwrap();
    assert_eq!(b.state, ItemState::Missing);
    assert!(
        !dir.join("Band - Two.flac").exists(),
        "nothing written for the gone file"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_simulation_writes_nothing_and_shows_each_phase() {
    let _one = library_lock().lock().await;
    let d = TestDir::new("std_simulate");
    let Some(dir) = music(&d) else { return };
    let app = app_in_library(&d);
    let (hooks, _, repaired_files) = recording("none");
    let before: Vec<Vec<u8>> = ["a.flac", "b.flac", "c.flac"]
        .iter()
        .map(|f| std::fs::read(dir.join(f)).unwrap())
        .collect();

    assert!(standardize::start_with(&app.ctx, request(&dir, steps(true, false, true, true), true), hooks).is_none());
    let (parent, children) = finished(&app, 1).await;
    assert_eq!(parent.status, ToolJobStatus::Completed);
    // Repair only scanned; nothing renamed or converted
    assert!(repaired_files
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .all(|(_, fix)| !fix));
    let after: Vec<Vec<u8>> = ["a.flac", "b.flac", "c.flac"]
        .iter()
        .map(|f| std::fs::read(dir.join(f)).unwrap())
        .collect();
    assert_eq!(before, after);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3);
    assert!(app.events.of("converterProgress").is_empty());
    // The Renamer's phase shows the new names; the Converter's lists its files
    let renamed = rows(&app, &children[1].job_id);
    assert!(renamed
        .iter()
        .any(|r| r.output.as_deref().is_some_and(|o| o.ends_with("Band - One.flac"))));
    let converter = rows(&app, &children[2].job_id);
    assert_eq!(converter.len(), 3);
    assert!(converter.iter().all(|r| r.state == ItemState::Skipped));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_is_refused_when_it_cant_run() {
    let _one = library_lock().lock().await;
    let d = TestDir::new("std_refused");
    let app = app_in_library(&d);
    let folder = d.join("music");
    std::fs::create_dir_all(&folder).unwrap();
    let reason = |v: Option<Value>| v.map(|v| v["reason"].clone());
    let start = |req| reason(standardize::start(&app.ctx, req));

    assert_eq!(
        start(request(&folder, StandardizeSteps::default(), false)),
        Some(json!("noSteps"))
    );
    let outside = TestDir::new("std_outside");
    assert_eq!(
        start(request(outside.path(), steps(true, false, false, false), false)),
        Some(json!("outsideLibrary"))
    );
    assert_eq!(
        start(request(&d.join("gone"), steps(true, false, false, false), false)),
        Some(json!("folderGone"))
    );
    let autotag = StandardizeSteps {
        autotag: Some(waxlab_app::autotag::TaggerConfigs::AutoTagger(
            waxlab_tagger::TaggerConfig {
                platforms: vec![],
                ..Default::default()
            },
        )),
        ..Default::default()
    };
    assert_eq!(start(request(&folder, autotag, false)), Some(json!("noPlatforms")));
    // One batch at a time
    let running = JobLog::begin(&app.ctx.tool_jobs, ToolKind::Loudness, &json!({}));
    assert_eq!(
        start(request(&folder, steps(true, false, false, false), false)),
        Some(json!("busy"))
    );
    running.finish(false);
    assert!(app
        .ctx
        .tool_jobs
        .with(|s| s.list_jobs(10))
        .unwrap()
        .iter()
        .all(|j| j.kind != ToolKind::Standardize));
    let _ = tooljobs::PAGE_ROWS;
}
