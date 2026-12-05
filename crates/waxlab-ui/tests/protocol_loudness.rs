//! Protocol test: Loudness through the websocket reaches `waxlab_app::loudness` (task 3.6).
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(60);

#[tokio::test(flavor = "multi_thread")]
async fn loudness_dry_run_reports_and_finishes() {
    let dir = TestDir::new("proto_loudness");
    let Some(wav) = Fixture::new(Format::Wav).seconds(1.0).write(dir.path()) else {
        return;
    };
    let before = std::fs::read(&wav).unwrap();
    let server = TestServer::start().await;
    let mut ws = server.ws().await;
    ws.send(json!({ "action": "loudnessStart", "config": { "path": dir.path(), "dryRun": true } }))
        .await;
    let (start, _) = ws.expect("loudnessStart", T).await;
    assert_eq!(start["files"], 1);
    let (progress, _) = ws.expect("loudnessProgress", T).await;
    assert!(progress["status"]["track"]["path"].as_str().is_some());
    ws.expect("loudnessDone", T).await;
    assert_eq!(std::fs::read(&wav).unwrap(), before);
}
