//! Stems use case (task 3.11) with the separation replaced by a fake: event sequence and echoes,
//! progress throttling, cancel by job id, failures and crashes. Real separation needs the models
//! (hundreds of MB) and isn't run here. The cache lookups use an isolated data folder.

use serde_json::Value;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;
use waxlab_app::stems::{self, SeparateRequest, StemFileOutput, StemProgress};
use waxlab_app::testing::TestApp;
use waxlab_test_support::TestDir;

fn isolate_data() {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    DATA.get_or_init(|| {
        let d = TestDir::new("stems_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
}

fn req(job: &str) -> SeparateRequest {
    serde_json::from_value(serde_json::json!({
        "path": "/music/a.flac", "modelId": "m", "jobId": job, "context": "edit", "clipId": "c1"
    }))
    .unwrap()
}

fn progress(stage: &str, progress: f32) -> StemProgress {
    StemProgress {
        stage: stage.into(),
        progress,
        downloaded_bytes: 0,
        total_bytes: 0,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn separation_reports_start_throttled_progress_and_done() {
    let app = TestApp::new();
    let h = stems::separate_with(
        &app.ctx,
        req("j1"),
        |_: &Path, _: &str, _, _: &AtomicBool, on: &mut dyn FnMut(StemProgress)| {
            on(progress("download", 0.0));
            for i in 1..50 {
                on(progress("download", i as f32 / 100.0)); // same stage, fast: throttled
            }
            on(progress("separate", 0.5)); // stage change: always sent
            on(progress("separate", 1.0)); // completion: always sent
            Ok(vec![StemFileOutput {
                name: "vocals".into(),
                path: "/cache/vocals.wav".into(),
            }])
        },
    );
    h.await.unwrap();
    let actions = app.events.actions();
    assert_eq!(actions.first().unwrap(), "stemsStart");
    assert_eq!(actions.last().unwrap(), "stemsDone");
    let stages: Vec<String> = app
        .events
        .of("stemsProgress")
        .iter()
        .map(|p| format!("{}:{}", p["stage"].as_str().unwrap(), p["progress"]))
        .collect();
    assert_eq!(stages, ["download:0.0", "separate:0.5", "separate:1.0"]);
    let done = &app.events.of("stemsDone")[0];
    assert_eq!(
        (
            done["jobId"].as_str(),
            done["context"].as_str(),
            done["clipId"].as_str()
        ),
        (Some("j1"), Some("edit"), Some("c1"))
    );
    assert_eq!(done["stems"][0]["name"], "vocals");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancel_by_job_id_ends_with_a_cancelled_error() {
    let app = TestApp::new();
    let h = stems::separate_with(
        &app.ctx,
        req("j2"),
        |_: &Path, _: &str, _, cancel: &AtomicBool, _: &mut dyn FnMut(StemProgress)| {
            for _ in 0..500 {
                if cancel.load(Ordering::SeqCst) {
                    return Err(anyhow::anyhow!("Cancelled"));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(anyhow::anyhow!("never cancelled"))
        },
    );
    stems::cancel_job(&app.ctx, "other-job"); // another job's cancel changes nothing here
    tokio::time::sleep(Duration::from_millis(30)).await;
    stems::cancel_job(&app.ctx, "j2");
    h.await.unwrap();
    let err = &app.events.of("stemsError")[0];
    assert_eq!(err["cancelled"], true, "{err}");
    assert_eq!(err["error"], "Cancelled");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failure_and_crash_are_errors_not_cancels() {
    let app = TestApp::new();
    stems::separate_with(
        &app.ctx,
        req("j3"),
        |_: &Path, _: &str, _, _: &AtomicBool, _: &mut dyn FnMut(StemProgress)| {
            Err(anyhow::anyhow!("model download failed"))
        },
    )
    .await
    .unwrap();
    stems::separate_with(
        &app.ctx,
        req("j4"),
        |_: &Path,
         _: &str,
         _,
         _: &AtomicBool,
         _: &mut dyn FnMut(StemProgress)|
         -> anyhow::Result<Vec<StemFileOutput>> { panic!("onnx exploded") },
    )
    .await
    .unwrap();
    let errs: Vec<Value> = app.events.of("stemsError");
    assert_eq!(errs.len(), 2);
    assert_eq!(errs[0]["cancelled"], false);
    assert_eq!(errs[0]["error"], "model download failed");
    assert_eq!(errs[1]["cancelled"], false);
    assert!(
        errs[1]["error"].as_str().unwrap().starts_with("Stems worker crashed"),
        "{}",
        errs[1]
    );
}

#[test]
fn models_and_cache_replies() {
    isolate_data();
    let models = stems::models_reply();
    assert_eq!(models["action"], "stemsModels");
    assert!(!models["models"].as_array().unwrap().is_empty());
    let id = models["models"][0]["id"].as_str().unwrap().to_string();
    let d = TestDir::new("stems_cache");
    let f = d.join("a.wav");
    std::fs::write(&f, b"x").unwrap();
    let r = stems::cache_reply(&f, &id);
    assert_eq!(r["action"], "stemsCacheResult");
    assert_eq!(r["ready"], false, "{r}");
    assert_eq!(r["stems"], serde_json::json!([]));
}
