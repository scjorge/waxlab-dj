//! Transfer use case (task 3.14): commands reach the worker, its events become UI messages, and a
//! missing worker is an `error` reply. The end-to-end test runs the worker in a thread over a
//! temporary data folder (never the app's); it is skipped under Wine like the transfer crate's own
//! (`scripts/test-all.sh`) and runs on real Windows in CI.

use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use waxlab_app::testing::TestApp;
use waxlab_app::transfer::{self, Command, Transfers};
use waxlab_test_support::TestDir;
use waxlab_transfer::{TransferBridge, TransferOp, WorkerEvent};

fn app_over(dir: &std::path::Path) -> TestApp {
    let mut app = TestApp::new();
    app.ctx.transfers = Arc::new(Transfers::with(TransferBridge::new_at(dir.to_path_buf(), false)));
    app
}

#[test]
fn worker_events_become_ui_messages() {
    let m = transfer::event_message(WorkerEvent::JobRemoved { job_id: "j".into() }).unwrap();
    assert_eq!(m, json!({ "action": "transferJobRemoved", "jobId": "j" }));
    let m = transfer::event_message(WorkerEvent::Error {
        message: "disk full".into(),
    })
    .unwrap();
    assert_eq!(m, json!({ "action": "error", "message": "disk full" }));
    let m = transfer::event_message(WorkerEvent::Snapshot { jobs: vec![] }).unwrap();
    assert_eq!(m, json!({ "action": "transferSnapshot", "jobs": [] }));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn without_a_worker_commands_answer_an_error_and_touch_nothing() {
    let d = TestDir::new("transfer_noworker");
    let src = d.join("a.mp3");
    std::fs::write(&src, b"audio").unwrap();
    let app = app_over(&d.join("data"));
    let req = waxlab_app::explorer::transfer_request(
        TransferOp::DeletePermanent,
        vec![src.clone()],
        None,
        None,
        Default::default(),
    );
    tokio::time::timeout(Duration::from_secs(20), transfer::submit(&app.ctx, req))
        .await
        .unwrap()
        .unwrap();
    tokio::time::timeout(
        Duration::from_secs(20),
        transfer::command(&app.ctx, Command::Resume("j".into())),
    )
    .await
    .unwrap()
    .unwrap();
    // Pausing with no worker has nothing to pause; bookkeeping errors aren't shown either
    tokio::time::timeout(
        Duration::from_secs(20),
        transfer::command(&app.ctx, Command::Pause("j".into())),
    )
    .await
    .unwrap()
    .unwrap();
    tokio::time::timeout(
        Duration::from_secs(20),
        transfer::command(&app.ctx, Command::MarkUiSynced("j".into())),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(app.events.actions(), ["error", "error"]);
    assert!(src.exists(), "nothing ran");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn transfer_copy_through_the_worker_end_to_end() {
    let d = TestDir::new("transfer_e2e");
    let data = d.join("data");
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::create_dir_all(d.join("dst")).unwrap();
    let src = d.join("src/mix.mp3");
    std::fs::write(&src, vec![7u8; 4096]).unwrap();
    let worker_data = data.clone();
    let worker = std::thread::spawn(move || waxlab_transfer::run_worker(Some(worker_data), None));
    for _ in 0..100 {
        if waxlab_transfer::TransferDb::open_at(&data).is_ok() && data.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let app = app_over(&data);
    let bridge = app.ctx.transfers.bridge().unwrap();
    let mut rx = bridge.subscribe();
    let req = waxlab_app::explorer::transfer_request(
        TransferOp::Copy,
        vec![src.clone()],
        Some(d.join("dst")),
        Some("left".into()),
        Default::default(),
    );
    // The worker may still be starting: retry the submit for a moment (up to 10 s: with the
    // whole workspace testing in parallel, 2.5 s was not always enough). An attempt succeeded
    // when it added no error: the errors of earlier attempts stay recorded, so checking for none
    // at all made the first failure final (seen on ubuntu-24.04 CI)
    let mut submitted = false;
    for _ in 0..200 {
        let errors_before = app.events.of("error").len();
        transfer::submit(&app.ctx, req.clone()).await.unwrap();
        if app.events.of("error").len() == errors_before {
            submitted = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(submitted, "{:?}", app.events.events());
    let mut done = false;
    for _ in 0..200 {
        if let Ok(Ok(ev)) = tokio::time::timeout(Duration::from_millis(50), rx.recv()).await {
            if let Some(m) = transfer::event_message(ev) {
                if m["action"] == "transferJobUpdated" && m["job"]["status"] == "completed" {
                    done = true;
                    break;
                }
            }
        }
    }
    assert!(done || d.join("dst/mix.mp3").exists(), "copy finished");
    let snap = transfer::snapshot(&app.ctx).unwrap();
    assert_eq!(snap["action"], "transferSnapshot");
    assert!(!snap["jobs"].as_array().unwrap().is_empty());
    assert_eq!(std::fs::read(d.join("dst/mix.mp3")).unwrap(), vec![7u8; 4096]);
    assert!(src.exists(), "a copy keeps the source");

    app.ctx.transfers.shutdown_if_idle();
    let _ = worker.join();
}
