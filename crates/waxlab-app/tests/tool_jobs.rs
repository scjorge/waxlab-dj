//! Each batch tool records its run in the job log (spec `docs/specs/background-tools.md`): one row
//! per file with its state, counts in the job, and the job's final status. A file gone before its
//! turn is "missing", not a generic failure.

use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use waxlab_app::analyzer::{self, AnalyzerConfig, AnalyzerFileResult};
use waxlab_app::converter::{self, ConverterConfig};
use waxlab_app::jobs::{JobKind, Policy};
use waxlab_app::loudness;
use waxlab_app::renamer;
use waxlab_app::repair::{self, RepairConfig};
use waxlab_app::testing::TestApp;
use waxlab_app::tooljobs::{ItemQuery, ItemState, ToolJobItem, ToolJobStatus, ToolJobSummary, ToolJobs, ToolKind};
use waxlab_fs::RealFs;
use waxlab_loudness::LoudnessConfig;
use waxlab_media::FakeTranscoder;
use waxlab_renamer::RenamerConfig;
use waxlab_tag::repair::RepairFileResult;
use waxlab_tag::StopToken;
use waxlab_test_support::{Fixture, Format, TestDir};

/// A test app whose job log lives in `d`
fn app_logging_to(d: &TestDir) -> TestApp {
    let mut app = TestApp::new();
    app.ctx.tool_jobs = Arc::new(ToolJobs::at(d.join("app_data")));
    app
}

fn last_job(app: &TestApp) -> (ToolJobSummary, Vec<ToolJobItem>) {
    let job = app.ctx.tool_jobs.with(|s| s.list_jobs(1)).unwrap().remove(0);
    let rows = app
        .ctx
        .tool_jobs
        .with(|s| {
            s.items_page(
                &job.job_id,
                &ItemQuery {
                    limit: 100,
                    ..Default::default()
                },
            )
        })
        .unwrap();
    (job, rows)
}

fn touch(d: &TestDir, name: &str) -> PathBuf {
    let p = d.join(name);
    std::fs::write(&p, b"audio").unwrap();
    p
}

fn states(rows: &[ToolJobItem]) -> Vec<(String, ItemState)> {
    rows.iter()
        .map(|r| {
            (
                Path::new(&r.path).file_name().unwrap().to_string_lossy().into_owned(),
                r.state,
            )
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_converter_run_is_logged_file_by_file() {
    let d = TestDir::new("tj_converter");
    let app = app_logging_to(&d);
    let cfg = ConverterConfig {
        copy_tags: false,
        ..ConverterConfig::single("mp3_320", None)
    };
    converter::start(&app.ctx, cfg, Some(vec![touch(&d, "a.wav")]))
        .await
        .unwrap();

    let (job, rows) = last_job(&app);
    assert_eq!(job.kind, ToolKind::Converter);
    assert_eq!(job.status, ToolJobStatus::Completed);
    assert_eq!((job.total, job.done), (1, 1));
    assert_eq!(states(&rows), [("a.wav".into(), ItemState::Done)]);
    assert!(rows[0].output.as_deref().unwrap().ends_with("a.mp3"), "{rows:?}");
    // The request is kept, to resume the job
    let request = app.ctx.tool_jobs.with(|s| s.request(&job.job_id)).flatten().unwrap();
    assert_eq!(request["config"]["format"], "mp3_320");
}

/// Spec: a file gone before its turn (moved, renamed, drive unplugged) is "not found", apart from
/// the files that failed
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_file_and_a_gone_file_are_told_apart() {
    let d = TestDir::new("tj_converter_fail");
    let mut app = TestApp::with(Arc::new(RealFs), FakeTranscoder::failing("encoder error"));
    app.ctx.tool_jobs = Arc::new(ToolJobs::at(d.join("app_data")));
    let cfg = ConverterConfig {
        copy_tags: false,
        ..ConverterConfig::single("mp3_320", None)
    };
    converter::start(&app.ctx, cfg, Some(vec![touch(&d, "a.wav"), d.join("gone.wav")]))
        .await
        .unwrap();

    let (job, rows) = last_job(&app);
    assert_eq!(job.status, ToolJobStatus::CompletedWithErrors);
    assert_eq!((job.total, job.done, job.failed, job.missing), (2, 0, 1, 1));
    let mut got = states(&rows);
    got.sort_by(|x, y| x.0.cmp(&y.0));
    assert_eq!(
        got,
        [
            ("a.wav".into(), ItemState::Failed),
            ("gone.wav".into(), ItemState::Missing)
        ]
    );
    assert!(rows.iter().all(|r| r.message.is_some()), "the errors are kept");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repair_run_logs_what_it_found_and_fixed() {
    let d = TestDir::new("tj_repair");
    let app = app_logging_to(&d);
    let list = vec![touch(&d, "ok.mp3"), touch(&d, "fixed.mp3"), touch(&d, "failed.mp3")];
    let probe = |p: &Path| RepairFileResult {
        path: p.to_path_buf(),
        state: p.file_stem().unwrap().to_string_lossy().into_owned(),
        issues: vec!["bad date".into()],
        actions: vec!["fixed date".into()],
        error: None,
    };
    let cfg: RepairConfig = serde_json::from_value(json!({ "dryRun": false })).unwrap();
    let ticket = app.ctx.jobs.begin(JobKind::Repair, Policy::Restart).unwrap();
    repair::run_with(app.ctx.clone(), ticket, cfg, Some(list), probe).await;

    let (job, rows) = last_job(&app);
    assert_eq!(job.kind, ToolKind::Repair);
    assert_eq!((job.done, job.skipped, job.failed), (1, 1, 1));
    assert_eq!(job.status, ToolJobStatus::CompletedWithErrors);
    let fixed = rows.iter().find(|r| r.path.ends_with("fixed.mp3")).unwrap();
    assert_eq!(fixed.message.as_deref(), Some("fixed date"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_analyzer_run_logs_the_detected_values() {
    let d = TestDir::new("tj_analyzer");
    let app = app_logging_to(&d);
    let list = vec![touch(&d, "a.mp3"), touch(&d, "b.mp3")];
    let analyze = |p: &Path, _: &AnalyzerConfig, _: &StopToken| AnalyzerFileResult {
        path: p.to_path_buf(),
        state: if p.ends_with("a.mp3") { "done" } else { "reused" }.into(),
        bpm: Some(124.0),
        key: None,
        camelot: Some("8A".into()),
        open_key: None,
        standard_key: None,
        confidence: None,
        detected_genre: None,
        similarity_status: None,
        track_id: None,
        error: None,
    };
    let cfg: AnalyzerConfig = serde_json::from_value(json!({ "analyzeSimilarity": false })).unwrap();
    let ticket = app.ctx.jobs.begin(JobKind::Analyzer, Policy::Restart).unwrap();
    analyzer::run_with(app.ctx.clone(), ticket, cfg, Some(list), analyze).await;

    let (job, rows) = last_job(&app);
    assert_eq!(job.status, ToolJobStatus::Completed);
    assert_eq!((job.done, job.skipped), (1, 1));
    let a = rows.iter().find(|r| r.path.ends_with("a.mp3")).unwrap();
    assert_eq!(a.message.as_deref(), Some("124 BPM · 8A"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stopped_run_is_logged_as_stopped() {
    let d = TestDir::new("tj_stopped");
    let app = app_logging_to(&d);
    let list = vec![touch(&d, "a.mp3"), touch(&d, "b.mp3"), touch(&d, "c.mp3")];
    let ticket = app.ctx.jobs.begin(JobKind::Analyzer, Policy::Restart).unwrap();
    let token = ticket.token().clone();
    // The first file stops the run: the others never start
    let analyze = move |p: &Path, _: &AnalyzerConfig, _: &StopToken| {
        token.stop();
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
    };
    let cfg: AnalyzerConfig = serde_json::from_value(json!({ "analyzeSimilarity": false })).unwrap();
    analyzer::run_with(app.ctx.clone(), ticket, cfg, Some(list), analyze).await;
    let (job, _) = last_job(&app);
    assert_eq!(job.status, ToolJobStatus::Stopped);
    assert_eq!(job.total, 3);
    assert!(job.done < 3, "{job:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_a_log_folder_the_tools_still_run() {
    let d = TestDir::new("tj_disabled");
    let app = TestApp::new();
    let a = touch(&d, "a.wav");
    let cfg = ConverterConfig {
        copy_tags: false,
        ..ConverterConfig::single("mp3_320", None)
    };
    converter::start(&app.ctx, cfg, Some(vec![a])).await.unwrap();
    assert_eq!(app.events.of("converterProgress")[0]["status"]["state"], "done");
    assert!(app.ctx.tool_jobs.with(|s| s.list_jobs(1)).is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_renamer_run_logs_each_new_name() {
    let d = TestDir::new("tj_renamer");
    let tagged = |name: &str, title: &str| {
        Fixture::new(Format::Flac)
            .name(name)
            .tag("artist", "A")
            .tag("title", title)
            .write(d.path())
    };
    let Some(_) = tagged("x1.flac", "One") else {
        return;
    };
    tagged("x2.flac", "Two");
    let app = app_logging_to(&d);
    let config = RenamerConfig::default_with_paths(d.path(), "%artist% - %title%");
    renamer::start(&app.ctx, config, None).await.unwrap();

    let (job, rows) = last_job(&app);
    assert_eq!(job.kind, ToolKind::Renamer);
    assert_eq!((job.status, job.total, job.done), (ToolJobStatus::Completed, 2, 2));
    let mut outputs: Vec<String> = rows
        .iter()
        .map(|r| {
            Path::new(r.output.as_deref().unwrap())
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    outputs.sort();
    assert_eq!(outputs, ["A - One.flac", "A - Two.flac"]);
}

/// Loudness reports a file more than once (analyzed, then again with the album values): the log
/// keeps one row per file
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_loudness_dry_run_logs_one_row_per_file() {
    let d = TestDir::new("tj_loudness");
    let music = d.join("music");
    std::fs::create_dir_all(&music).unwrap();
    let Some(_) = Fixture::new(Format::Wav).name("a.wav").write(&music) else {
        return;
    };
    Fixture::new(Format::Flac).name("b.flac").frequency(880).write(&music);
    let app = app_logging_to(&d);
    let config = LoudnessConfig {
        path: music.clone(),
        dry_run: true,
        ..Default::default()
    };
    tokio::time::timeout(
        std::time::Duration::from_secs(60),
        loudness::start(&app.ctx, config, None),
    )
    .await
    .unwrap()
    .unwrap();

    let (job, rows) = last_job(&app);
    assert_eq!(job.kind, ToolKind::Loudness);
    assert_eq!(
        (job.status, job.total, job.done),
        (ToolJobStatus::Completed, 2, 2),
        "{rows:?}"
    );
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|r| r.message.as_deref().is_some_and(|m| m.contains("LUFS"))),
        "{rows:?}"
    );
}

/// The panel's use cases: list, pages with an end marker, live updates to every window, Clear
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_panel_lists_pages_hears_updates_and_clears() {
    use waxlab_app::tooljobs::{self, JobLog, ToolJobsEvent};
    let d = TestDir::new("tj_panel");
    let app = app_logging_to(&d);
    let mut updates = app.ctx.tool_jobs.subscribe();

    let log = JobLog::begin(&app.ctx.tool_jobs, ToolKind::Converter, &json!({}));
    let id = log.job_id().unwrap().to_string();
    log.set_total(250);
    for i in 0..250 {
        log.file(&PathBuf::from(format!("/m/{i:03}.wav")), ItemState::Done, None, None);
    }
    // Still running: Clear refuses it, with an error the window shows
    let refused = tooljobs::delete(&app.ctx, id.clone());
    assert_eq!(refused["action"], "error", "{refused}");
    log.finish(false);

    // Updates: the total, at least one batch with its latest file, and the end
    let mut seen = vec![];
    while let Ok(ev) = updates.try_recv() {
        if let ToolJobsEvent::ToolJobUpdated { job, current } = ev {
            seen.push((job.status, job.done, current));
        }
    }
    assert!(seen.iter().any(|(_, done, cur)| *done > 0 && cur.is_some()), "{seen:?}");
    assert_eq!(seen.last().map(|s| s.0), Some(ToolJobStatus::Completed));

    let listed = tooljobs::list(&app.ctx);
    assert_eq!(listed["jobs"][0]["jobId"], json!(id));
    let first = tooljobs::items(&app.ctx, id.clone(), ItemQuery::default());
    assert_eq!(first["items"].as_array().unwrap().len(), tooljobs::PAGE_ROWS);
    assert_eq!(first["end"], false);
    let last_seq = first["items"][tooljobs::PAGE_ROWS - 1]["seq"].as_i64();
    let rest = tooljobs::items(
        &app.ctx,
        id.clone(),
        ItemQuery {
            after_seq: last_seq,
            ..Default::default()
        },
    );
    assert_eq!(rest["items"].as_array().unwrap().len(), 50);
    assert_eq!(rest["end"], true);

    // Stop on a finished job does nothing
    tooljobs::stop(&app.ctx, &id);
    let cleared = tooljobs::clear_finished(&app.ctx);
    assert_eq!(cleared["jobs"], json!([]));
    let removed = tooljobs::delete(&app.ctx, "no-such-job".into());
    assert_eq!(removed["action"], "toolJobRemoved");
}
