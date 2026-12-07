//! Resume (spec `docs/specs/background-tools.md`, failure case "the worker is killed midway"): an
//! interrupted or stopped job starts again from where it stopped. The files its log lists are not
//! done again; the file that was in progress (no row) is done again from its original.

use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use waxlab_app::analyzer::AnalyzerConfig;
use waxlab_app::autotag::TaggerConfigs;
use waxlab_app::converter::ConverterConfig;
use waxlab_app::repair::RepairConfig;
use waxlab_app::testing::TestApp;
use waxlab_app::tooljobs::{
    self, ItemQuery, ItemState, JobLog, ResumeRefusal, ToolJobItem, ToolJobStatus, ToolJobSummary, ToolJobs, ToolKind,
};
use waxlab_loudness::LoudnessConfig;
use waxlab_renamer::RenamerConfig;
use waxlab_test_support::TestDir;

fn app_logging_to(d: &TestDir) -> TestApp {
    let mut app = TestApp::new();
    app.ctx.tool_jobs = Arc::new(ToolJobs::at(d.join("app_data")));
    app
}

fn touch(d: &TestDir, name: &str) -> PathBuf {
    let p = d.join(name);
    std::fs::write(&p, b"audio").unwrap();
    p
}

fn job(app: &TestApp, id: &str) -> ToolJobSummary {
    app.ctx.tool_jobs.with(|s| s.job(id)).flatten().unwrap()
}

fn rows(app: &TestApp, id: &str) -> Vec<ToolJobItem> {
    let q = ItemQuery {
        limit: 1000,
        ..Default::default()
    };
    app.ctx.tool_jobs.with(|s| s.items_page(id, &q)).unwrap()
}

/// The job once its tool said it is done (`resume` starts the run and returns at once)
async fn settled(app: &TestApp, id: &str, done_event: &str) -> ToolJobSummary {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if !app.events.of(done_event).is_empty() || Instant::now() > deadline {
            return job(app, id);
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn converter_config() -> ConverterConfig {
    ConverterConfig {
        copy_tags: false,
        ..ConverterConfig::single("mp3_320", None)
    }
}

/// A converter job that finished `done` and was interrupted (its process died): its log as the
/// converter writes it, then dropped without finishing
fn interrupted_converter_job(app: &TestApp, files: &[PathBuf], done: &[PathBuf]) -> String {
    let request = json!({ "config": converter_config(), "files": files });
    let log = JobLog::begin(&app.ctx.tool_jobs, ToolKind::Converter, &request);
    log.set_total(files.len());
    for f in done {
        log.file(f, ItemState::Done, None, Some(&f.with_extension("mp3")));
    }
    let id = log.job_id().unwrap().to_string();
    drop(log);
    id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_interrupted_job_resumes_without_redoing_the_files_it_finished() {
    let d = TestDir::new("tjr_converter");
    let app = app_logging_to(&d);
    let files = vec![touch(&d, "a.wav"), touch(&d, "b.wav"), touch(&d, "c.wav")];
    let id = interrupted_converter_job(&app, &files, &files[..1]);
    assert_eq!(job(&app, &id).status, ToolJobStatus::Interrupted);

    assert!(tooljobs::resume(&app.ctx, &id).is_none(), "it starts");
    let j = settled(&app, &id, "converterDone").await;

    // The same job, completed, with the first file counted once
    assert_eq!(j.status, ToolJobStatus::Completed);
    assert_eq!((j.total, j.done), (3, 3));
    let r = rows(&app, &id);
    let names: Vec<_> = r
        .iter()
        .map(|r| r.path.rsplit(['/', '\\']).next().unwrap().to_string())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert_eq!(names[0], "a.wav");
    assert!(names.contains(&"b.wav".to_string()) && names.contains(&"c.wav".to_string()));
    // Row numbers go on after the old ones
    assert!(r.windows(2).all(|w| w[0].seq < w[1].seq));
    // Only the other two files were converted
    let converted: Vec<String> = app
        .events
        .of("converterProgress")
        .iter()
        .map(|e| e["status"]["path"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(converted.len(), 2, "{converted:?}");
    assert!(converted.iter().all(|p| !p.ends_with("a.wav")));
    assert_eq!(app.events.of("converterStart")[0]["files"], 2);
}

// A stopped folder job counted its own outputs on resume: the folder is listed again, and the
// files the first run wrote (a.mp3) came back as inputs ("25 of 25, Done 24, Skipped 1" in the
// Converter e2e test)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resumed_folder_job_does_not_take_its_own_outputs_as_inputs() {
    let d = TestDir::new("tjr_outputs");
    let app = app_logging_to(&d);
    let dir = d.join("in");
    std::fs::create_dir_all(&dir).unwrap();
    // Paths as the folder walk gives them (one separator on Windows)
    let write = |name: &str| {
        let p = dir.join(name);
        std::fs::write(&p, b"audio").unwrap();
        p
    };
    let files: Vec<PathBuf> = ["a.wav", "b.wav", "c.wav"].iter().map(|n| write(n)).collect();
    // The first run converted a.wav, then stopped
    let output = write("a.mp3");
    let config = ConverterConfig {
        path: Some(dir.clone()),
        ..converter_config()
    };
    let request = json!({ "config": config, "files": Value::Null });
    let log = JobLog::begin(&app.ctx.tool_jobs, ToolKind::Converter, &request);
    log.set_total(files.len());
    log.file(&files[0], ItemState::Done, None, Some(&output));
    let id = log.job_id().unwrap().to_string();
    drop(log);

    assert!(tooljobs::resume(&app.ctx, &id).is_none(), "it starts");
    let j = settled(&app, &id, "converterDone").await;

    assert_eq!(
        app.events.of("converterStart")[0]["files"],
        2,
        "b.wav and c.wav, not a.mp3"
    );
    assert_eq!((j.total, j.done, j.skipped), (3, 3, 0));
    assert!(rows(&app, &id).iter().all(|r| !r.path.ends_with("a.mp3")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resume_is_refused_while_a_batch_runs_and_for_a_completed_job() {
    let d = TestDir::new("tjr_refused");
    let app = app_logging_to(&d);
    let files = vec![touch(&d, "a.wav")];
    let id = interrupted_converter_job(&app, &files, &[]);
    let reason = |v: Option<Value>| v.map(|v| v["reason"].clone());

    // Another batch is running: one at a time
    let running = JobLog::begin(&app.ctx.tool_jobs, ToolKind::Loudness, &json!({}));
    assert_eq!(reason(tooljobs::resume(&app.ctx, &id)), Some(json!("busy")));
    assert_eq!(job(&app, &id).status, ToolJobStatus::Interrupted, "left as it was");
    running.finish(false);

    // A completed job, and one that doesn't exist
    let done = running.job_id().unwrap().to_string();
    assert_eq!(reason(tooljobs::resume(&app.ctx, &done)), Some(json!("notResumable")));
    assert_eq!(reason(tooljobs::resume(&app.ctx, "nope")), Some(json!("notResumable")));

    // A request this version can't read back
    let odd = JobLog::begin(&app.ctx.tool_jobs, ToolKind::Converter, &json!({ "config": 1 }));
    let odd_id = odd.job_id().unwrap().to_string();
    drop(odd);
    assert_eq!(reason(tooljobs::resume(&app.ctx, &odd_id)), Some(json!("badRequest")));
    let _ = ResumeRefusal::Busy;
}

/// A run that never reaches its files (a bad template) leaves no empty job behind
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_that_ends_before_its_files_leaves_no_job() {
    let d = TestDir::new("tjr_abandon");
    let app = app_logging_to(&d);
    touch(&d, "a.mp3");
    let config = RenamerConfig::default_with_paths(d.path(), "");
    waxlab_app::renamer::start(&app.ctx, config, None).await.unwrap();
    assert_eq!(app.ctx.tool_jobs.with(|s| s.list_jobs(10)).unwrap(), vec![]);
}

/// The run continues the armed job only when its request is the job's: each tool's config must
/// read back to the same request it recorded
#[test]
fn every_tool_request_reads_back_the_same() {
    fn same<C: Serialize + serde::de::DeserializeOwned>(config: C, files: Value) {
        let request = json!({ "config": config, "files": files });
        let back: C = serde_json::from_value(request["config"].clone()).unwrap();
        assert_eq!(json!({ "config": back, "files": files }), request);
    }
    let files = json!(["/m/a.mp3"]);
    same(converter_config(), files.clone());
    same(LoudnessConfig::default(), Value::Null);
    same(RenamerConfig::default_with_paths("/m", "%title%"), files.clone());
    same(
        serde_json::from_value::<RepairConfig>(json!({ "dryRun": false })).unwrap(),
        files.clone(),
    );
    same(
        serde_json::from_value::<AnalyzerConfig>(json!({})).unwrap(),
        files.clone(),
    );
    same(TaggerConfigs::AutoTagger(Default::default()), json!([]));
}
