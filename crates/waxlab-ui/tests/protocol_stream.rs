//! Protocol test: streaming actions through the websocket reach `waxlab_app::stream` (task 3.16).
//! Offline only (every platform signed out); data directory isolated. The waveform is covered by
//! `protocol_audio.rs`.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn stream_status_errors_match_and_downloads() {
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({ "action": "streamStatus" })).await;
    let (s, _) = ws.expect("streamStatus", T).await;
    assert_eq!(s["platforms"].as_array().unwrap().len(), 5);

    // Signed out: an error that asks for sign-in, the connection keeps working
    ws.send(json!({ "action": "streamPlayer", "player": { "command": "pause" } }))
        .await;
    let (e, _) = ws.expect("streamError", T).await;
    assert_eq!(e["needsLogin"], true);
    ws.send(json!({ "action": "streamAudioPlay", "platform": "spotify", "trackId": "1", "url": "" }))
        .await;
    let (e, _) = ws.expect("streamError", T).await;
    assert_eq!(e["context"], "player");

    let track = json!({
        "platform": "youtube", "id": "y1", "title": "Song", "artists": ["A"], "album": null,
        "duration": 1000, "isrc": null, "url": "", "art": null, "explicit": false
    });
    ws.send(json!({ "action": "streamMatch", "track": track, "targets": ["youtube"] }))
        .await;
    let (m, _) = ws.expect("streamMatch", T).await;
    assert_eq!(m["results"], json!({}));

    ws.send(json!({ "action": "streamDownloadedKeys" })).await;
    let (k, _) = ws.expect("streamDownloadedKeys", T).await;
    assert!(k["keys"].is_array());

    ws.send(json!({ "action": "streamLoginCancel", "platform": "tidal" }))
        .await;
    ws.expect("streamStatus", T).await;
}
