//! Protocol tests: Converter actions through the websocket reach `waxlab_app::converter` and
//! answer with the same events as before the move (task 3.5).
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(60);

#[tokio::test(flavor = "multi_thread")]
async fn converter_batch_and_single_conversion() {
    let dir = TestDir::new("proto_converter");
    let Some(wav) = Fixture::new(Format::Wav).seconds(1.0).write(dir.path()) else {
        return;
    };
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({
        "action": "converterStart",
        "config": { "path": dir.path(), "format": "flac", "copyTags": false },
    }))
    .await;
    let (start, _) = ws.expect("converterStart", T).await;
    assert_eq!(start["files"], 1);
    let (progress, _) = ws.expect("converterProgress", T).await;
    assert_eq!(progress["status"]["state"], "done", "{progress}");
    let (done, _) = ws.expect("converterDone", T).await;
    assert_eq!(done["stopped"], false);
    assert!(dir.join("sine.flac").is_file());
    assert!(wav.exists(), "original kept");

    ws.send(json!({ "action": "convertAudio", "path": wav, "format": "mp3_192", "deleteOriginal": false }))
        .await;
    let (single, _) = ws.expect("convertAudioDone", T).await;
    assert_eq!(single["status"], "ok", "{single}");
    assert!(dir.join("sine.mp3").is_file());
}
