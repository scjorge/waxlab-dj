//! Protocol test: Library / similarity actions through the websocket reach `waxlab_app::library`
//! (task 3.12). A generated folder is scanned into the isolated data directory's database.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(60);

#[tokio::test(flavor = "multi_thread")]
async fn library_scan_and_queries() {
    let dir = TestDir::new("proto_library");
    let Some(f) = Fixture::new(Format::Flac)
        .name("a.flac")
        .tag("title", "Tema")
        .write(dir.path())
    else {
        return;
    };
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({ "action": "libraryScanRoots", "roots": [dir.path()], "excluded": [] }))
        .await;
    let (done, _) = ws.expect("libraryScanDone", T).await;
    assert_eq!(done["ok"], true, "{done}");
    assert_eq!(done["added"], 1);

    ws.send(json!({ "action": "libraryGetTracks", "query": null, "onlyUnanalyzed": false, "limit": null }))
        .await;
    let (tracks, _) = ws.expect("libraryTracksResults", T).await;
    let paths: Vec<&str> = tracks["data"]["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["path"].as_str())
        .collect();
    assert!(paths.contains(&f.to_string_lossy().as_ref()), "{paths:?}");

    for (action, reply) in [
        ("libraryDashboard", "libraryDashboard"),
        ("similarityStats", "similarityStats"),
        ("libraryGetAnalyzedPaths", "libraryAnalyzedPaths"),
    ] {
        ws.send(json!({ "action": action })).await;
        let (v, _) = ws.expect(reply, T).await;
        assert_eq!(v["ok"], true, "{v}");
    }
    ws.send(json!({ "action": "similarityRootsList", "streamDownloadDir": null }))
        .await;
    ws.expect("similarityRoots", T).await;
    ws.send(json!({ "action": "libraryScanCancel" })).await;
    ws.send(json!({ "action": "libraryDuplicatePaths" })).await;
    ws.expect("libraryDuplicatePaths", T).await;
}
