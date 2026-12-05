//! Protocol test: Autotag and platform actions through the websocket reach `waxlab_app::autotag`
//! (task 3.15). Data directory isolated; no platform runs, nothing touches the network.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn autotag_platforms_tagging_and_spotify_state() {
    let dir = TestDir::new("proto_autotag");
    let song = dir.join("a.mp3");
    std::fs::write(&song, b"x").unwrap();
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({ "action": "loadPlatforms" })).await;
    let (p, _) = ws.expect("loadPlatforms", T).await;
    assert!(!p["platforms"].as_array().unwrap().is_empty());

    // An Auto Tagger run with no platform: starts with the file count and finishes
    let mut config = serde_json::to_value(waxlab_tagger::TaggerConfig::default()).unwrap();
    config["type"] = json!("autoTagger");
    config["platforms"] = json!([]);
    config["path"] = json!(dir.path());
    ws.send(json!({ "action": "startTagging", "config": config, "playlist": null }))
        .await;
    let (start, _) = ws.expect("startTagging", T).await;
    assert_eq!(start["files"], 1);
    assert_eq!(start["type"], "autoTagger");
    ws.expect("taggingDone", T).await;
    assert_eq!(std::fs::read(&song).unwrap(), b"x");
    ws.send(json!({ "action": "stopTagging" })).await;

    // Audio Features without signing in to Spotify: an error, the connection keeps working
    let mut af = serde_json::to_value(waxlab_autotag::audiofeatures::AudioFeaturesConfig::default()).unwrap();
    af["type"] = json!("audioFeatures");
    ws.send(json!({ "action": "startTagging", "config": af, "playlist": null }))
        .await;
    ws.expect("error", T).await;
    ws.send(json!({ "action": "spotifyAuthorized" })).await;
    let (sp, _) = ws.expect("spotifyAuthorized", T).await;
    assert_eq!(sp["value"], false);

    ws.send(json!({ "action": "installPlatform", "id": "x", "version": "1", "isNative": false }))
        .await;
    let (inst, _) = ws.expect("installPlatform", T).await;
    assert_eq!(inst["status"], "error");
}
