//! Protocol test: Playlist actions through the websocket reach `waxlab_app::playlists` (task
//! 3.13). Data directory isolated.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn playlist_tree_items_and_m3u() {
    let dir = TestDir::new("proto_playlists");
    let a = dir.join("a.mp3");
    std::fs::write(&a, b"x").unwrap();
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({ "action": "playlistCreateNode", "parentId": null, "kind": "playlist", "name": "P", "smartLimit": null }))
        .await;
    let (created, _) = ws.expect("playlistNodeCreated", T).await;
    let pid = created["node"]["nodeId"].as_str().unwrap().to_string();

    ws.send(json!({ "action": "playlistAddTracks", "playlistId": &pid, "paths": [&a] }))
        .await;
    let (added, _) = ws.expect("playlistTracksAdded", T).await;
    assert_eq!(added["added"], 1);

    ws.send(json!({ "action": "playlistUpdateNode", "nodeId": &pid, "name": "Renamed" }))
        .await;
    let (upd, _) = ws.expect("playlistNodeUpdated", T).await;
    assert_eq!(upd["node"]["name"], "Renamed");

    let m3u = dir.join("p.m3u");
    ws.send(json!({ "action": "playlistExportM3u", "nodeId": &pid, "destPath": &m3u }))
        .await;
    let (exp, _) = ws.expect("playlistM3uExported", T).await;
    assert_eq!(exp["count"], 1);
    assert!(m3u.exists());

    ws.send(json!({ "action": "playlistDeleteNode", "nodeId": &pid })).await;
    ws.expect("playlistNodeDeleted", T).await;
    assert!(a.exists(), "deleting a playlist never touches the audio");

    // Unknown playlist: an error reply, the connection keeps working
    ws.send(json!({ "action": "playlistGetTracks", "nodeId": "nope" }))
        .await;
    ws.expect("error", T).await;
    ws.send(json!({ "action": "playlistListTree" })).await;
    ws.expect("playlistTree", T).await;
}
