//! Protocol test: Quick Tag / Tag Editor / cues actions through the websocket reach
//! `waxlab_app::tags` (task 3.8). The data directory (library cache) is a temporary folder.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn quicktag_load_save_tag_editor_and_cues() {
    let dir = TestDir::new("proto_tags");
    let Some(f) = Fixture::new(Format::Flac)
        .name("a.flac")
        .tag("title", "Old")
        .write(dir.path())
    else {
        return;
    };
    let server = TestServer::start().await;
    let mut ws = server.ws().await;
    let separators = json!({ "id3": ", ", "vorbis": null, "mp4": ", " });

    // Small folder: one reply with every file
    ws.send(json!({
        "action": "quickTagLoad", "path": dir.path(), "playlist": null,
        "recursive": false, "separators": separators, "limit": false
    }))
    .await;
    let (load, _) = ws.expect("quickTagLoad", T).await;
    let files = load["data"]["files"].as_array().unwrap();
    assert_eq!(files.len(), 1, "{load}");
    assert_eq!(files[0]["title"], "Old");

    let changes = |title: &str| {
        json!({
            "path": &f, "changes": [{ "type": "raw", "tag": "TITLE", "value": [title] }],
            "separators": separators, "id3v24": false, "id3CommLang": null
        })
    };
    ws.send(json!({ "action": "quickTagSave", "changes": changes("New") }))
        .await;
    let (saved, _) = ws.expect("quickTagSaved", T).await;
    assert_eq!(saved["file"]["title"], "New", "{saved}");

    ws.send(json!({ "action": "tagEditorSave", "changes": changes("Edited") }))
        .await;
    let (meta, _) = ws.expect("trackMetadataUpdated", T).await;
    assert_eq!(meta["file"]["title"], "Edited");
    ws.expect("tagEditorSave", T).await;

    ws.send(json!({ "action": "tagEditorLoad", "path": &f })).await;
    let (te, _) = ws.expect("tagEditorLoad", T).await;
    assert_eq!(te["data"]["tags"]["TITLE"], "Edited", "{te}");

    ws.send(json!({ "action": "trackCuesSave", "path": &f, "mainCueMs": 2500, "hotCues": [] }))
        .await;
    let (cs, _) = ws.expect("trackCuesSaved", T).await;
    assert_eq!(cs["ok"], true, "{cs}");
    ws.send(json!({ "action": "trackCuesLoad", "path": &f })).await;
    let (cl, _) = ws.expect("trackCuesLoaded", T).await;
    assert_eq!(cl["data"]["mainCueMs"], 2500, "{cl}");
}
