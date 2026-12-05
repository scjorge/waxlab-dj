//! Protocol test: Transfer actions through the websocket reach `waxlab_app::transfer` (task
//! 3.14). Only actions that never start the detached worker are sent here (in a test the worker
//! would be the test binary itself); the worker end to end is in `waxlab-app/tests/transfer.rs`.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn transfer_list_and_pause_without_a_worker() {
    let server = TestServer::start().await;
    let mut ws = server.ws().await;
    ws.send(json!({ "action": "transferList" })).await;
    let (snap, _) = ws.expect("transferSnapshot", T).await;
    assert!(snap["jobs"].is_array(), "{snap}");
    // No worker running: nothing to pause, no error; the connection keeps answering
    ws.send(json!({ "action": "transferPause", "jobId": "nope" })).await;
    ws.send(json!({ "action": "transferList" })).await;
    ws.expect("transferSnapshot", T).await;
}

/// R-029: the test server's connections never start the detached transfer worker (in a test it
/// would be the test binary itself, launched again with `--transfer-worker`; under Wine on an
/// emulated x86 that child crashed the emulator)
#[tokio::test(flavor = "multi_thread")]
async fn r029_the_test_server_never_starts_a_transfer_worker() {
    let server = TestServer::start().await;
    let mut ws = server.ws().await;
    ws.send(json!({ "action": "transferList" })).await;
    ws.expect("transferSnapshot", T).await;
    let bridge = waxlab_ui::transfers().bridge().unwrap();
    assert!(!bridge.spawns_worker());
}
