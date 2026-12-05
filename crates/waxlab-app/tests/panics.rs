//! Phase 5.5: a panic inside a job becomes an error event, the job still says it ended, and the
//! app keeps working (the next run of the same kind starts).

use std::fs;
use std::sync::Arc;
use std::time::Duration;
use waxlab_app::converter::{self, ConverterConfig};
use waxlab_app::testing::TestApp;
use waxlab_app::{spawn_guarded, JobKind, Policy};
use waxlab_fs::RealFs;
use waxlab_media::FakeTranscoder;
use waxlab_test_support::TestDir;

fn cfg() -> ConverterConfig {
    ConverterConfig {
        copy_tags: false,
        ..ConverterConfig::single("mp3_320", None)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_panic_in_a_batch_worker_is_reported_and_the_batch_still_ends() {
    let d = TestDir::new("panic_batch");
    fs::write(d.join("a.wav"), b"x").unwrap();
    let app = TestApp::with(Arc::new(RealFs), FakeTranscoder::panicking("bug in the encoder"));
    converter::start(&app.ctx, cfg(), Some(vec![d.join("a.wav")]))
        .await
        .unwrap();
    let actions = app.events.actions();
    assert!(actions.contains(&"error".to_string()), "{actions:?}");
    assert_eq!(actions.last().map(String::as_str), Some("converterDone"), "{actions:?}");
    let error = &app.events.of("error")[0]["message"];
    assert!(error.as_str().unwrap().contains("unexpectedly"), "{error}");

    // The app keeps working: the next batch of the same kind runs
    let ok = TestApp::new();
    let ok = TestApp {
        ctx: waxlab_app::AppContext {
            jobs: app.ctx.jobs.clone(),
            ..ok.ctx
        },
        ..ok
    };
    converter::start(&ok.ctx, cfg(), Some(vec![d.join("a.wav")]))
        .await
        .unwrap();
    assert_eq!(ok.events.of("converterProgress")[0]["status"]["state"], "done");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_panic_converting_one_file_still_answers_the_ui() {
    let d = TestDir::new("panic_one");
    fs::write(d.join("a.wav"), b"x").unwrap();
    let app = TestApp::with(Arc::new(RealFs), FakeTranscoder::panicking("bug in the encoder"));
    let _ = converter::convert_one(&app.ctx, d.join("a.wav"), "mp3_320".into(), false).await;
    let done = app.events.of("convertAudioDone");
    assert_eq!(done.len(), 1, "{:?}", app.events.actions());
    assert_eq!(done[0]["status"], "error");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_panicking_job_task_reports_ends_and_frees_its_slot() {
    let app = TestApp::new();
    const K: JobKind = JobKind::Other("panics");
    let ticket = app.ctx.jobs.begin(K, Policy::Exclusive).unwrap();
    let done = serde_json::json!({ "action": "testDone" });
    spawn_guarded(app.ctx.events.clone(), "Test job", Some(done), async move {
        let _run = ticket.run().await;
        panic!("bug in the job");
    })
    .await
    .unwrap();
    assert_eq!(app.events.actions(), ["error", "testDone"]);
    assert!(app.events.of("error")[0]["message"]
        .as_str()
        .unwrap()
        .contains("bug in the job"));
    // The slot was released while unwinding: an exclusive job of the same kind starts again
    let again = tokio::time::timeout(Duration::from_secs(5), async {
        app.ctx.jobs.begin(K, Policy::Exclusive).unwrap().run().await
    })
    .await;
    assert!(again.is_ok(), "the slot stayed taken after the panic");
}
