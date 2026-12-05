//! Protocol tests: Explorer actions through the websocket reach `waxlab_app::explorer` and answer
//! with the same events as before the move (task 3.4).
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(20);

#[tokio::test(flavor = "multi_thread")]
async fn explorer_list_mkdir_and_rename() {
    let dir = TestDir::new("proto_explorer");
    std::fs::write(dir.join("b.mp3"), b"x").unwrap();
    std::fs::create_dir(dir.join("A folder")).unwrap();
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({ "action": "explorerList", "path": dir.path(), "paneId": "left" }))
        .await;
    let (list, _) = ws.expect("explorerList", T).await;
    assert_eq!(list["paneId"], "left");
    let names: Vec<_> = list["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["filename"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["A folder", "b.mp3"]);
    assert_eq!(list["entries"][1]["isAudio"], true);

    ws.send(json!({ "action": "explorerMkdir", "parent": dir.path(), "name": "New", "paneId": "left" }))
        .await;
    let (done, _) = ws.expect("explorerOpDone", T).await;
    assert_eq!(done["op"], "mkdir");
    assert!(dir.join("New").is_dir());

    ws.send(json!({ "action": "explorerRename", "path": dir.join("b.mp3"), "newName": "c.mp3", "paneId": "left" }))
        .await;
    let (done, _) = ws.expect("explorerOpDone", T).await;
    assert_eq!(done["op"], "rename");
    assert!(dir.join("c.mp3").exists() && !dir.join("b.mp3").exists());

    // Never overwrites: renaming onto an existing name is an error, both files stay
    std::fs::write(dir.join("d.mp3"), b"d").unwrap();
    ws.send(json!({ "action": "explorerRename", "path": dir.join("c.mp3"), "newName": "d.mp3", "paneId": "left" }))
        .await;
    let (err, _) = ws.expect("error", T).await;
    assert!(err["message"].as_str().is_some());
    assert_eq!(std::fs::read(dir.join("d.mp3")).unwrap(), b"d");
    assert!(dir.join("c.mp3").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn explorer_list_of_a_missing_folder_still_answers_the_pane() {
    let dir = TestDir::new("proto_explorer_missing");
    let server = TestServer::start().await;
    let mut ws = server.ws().await;
    ws.send(json!({ "action": "explorerList", "path": dir.join("nope"), "paneId": "right" }))
        .await;
    let (list, _) = ws.expect("explorerList", T).await;
    assert_eq!(list["paneId"], "right");
    assert!(list["error"].as_str().is_some(), "{list}");
}
