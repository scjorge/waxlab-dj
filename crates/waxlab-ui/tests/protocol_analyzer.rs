//! Protocol test: Analyzer and Repair actions through the websocket reach `waxlab_app::analyzer`
//! and `waxlab_app::repair` (task 3.9). Dry runs on a generated file; data directory isolated.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(120);

#[tokio::test(flavor = "multi_thread")]
async fn analyzer_and_repair_dry_runs() {
    let dir = TestDir::new("proto_analyzer");
    let Some(f) = Fixture::new(Format::Mp3).seconds(3.0).write(dir.path()) else {
        return;
    };
    let before = std::fs::read(&f).unwrap();
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({
        "action": "analyzerStart",
        "config": { "path": dir.path(), "analyzeKey": false, "analyzeSimilarity": false, "dryRun": true },
        "files": null
    }))
    .await;
    let (start, _) = ws.expect("analyzerStart", T).await;
    assert_eq!(start["files"], 1, "{start}");
    let (done, _) = ws.expect("analyzerDone", T).await;
    assert_eq!(done["stopped"], false, "{done}");

    ws.send(json!({
        "action": "repairStart", "config": { "path": dir.path(), "dryRun": true }, "files": null
    }))
    .await;
    let (rstart, _) = ws.expect("repairStart", T).await;
    assert_eq!(rstart["dryRun"], true);
    let (rdone, _) = ws.expect("repairDone", T).await;
    assert_eq!(rdone["fixedCount"], 0, "{rdone}");

    assert_eq!(std::fs::read(&f).unwrap(), before, "dry runs never write");
}
