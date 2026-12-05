//! Protocol test: system actions through the websocket reach `waxlab_app::system` (task 3.17).
//! Data directory isolated. `init` is not sent: it creates the default download folders in the
//! user's Music folder (covered in `waxlab-app/tests/system.rs` with a disk that refuses).
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn settings_log_folder_browser_and_image() {
    let dir = TestDir::new("proto_system");
    std::fs::create_dir(dir.join("Sets")).unwrap();
    let png = dir.join("c.png");
    std::fs::write(&png, [1u8, 2, 3]).unwrap();
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({ "action": "saveSettings", "settings": { "theme": "light", "libraryRoots": [] } }))
        .await;
    ws.send(json!({ "action": "loadSettings" })).await;
    let (s, _) = ws.expect("loadSettings", T).await;
    assert_eq!(s["settings"]["theme"], "light");

    ws.send(json!({ "action": "getLog" })).await;
    ws.expect("log", T).await;
    ws.send(json!({ "action": "defaultCustomPlatformSettings" })).await;
    ws.expect("defaultCustomPlatformSettings", T).await;

    ws.send(json!({ "action": "folderBrowser", "path": dir.path(), "child": "", "base": false }))
        .await;
    let (fb, _) = ws.expect("folderBrowser", T).await;
    assert!(fb.to_string().contains("Sets"), "{fb}");
    // A missing folder: an error, the connection keeps working
    ws.send(json!({ "action": "folderBrowser", "path": dir.path(), "child": "nope", "base": false }))
        .await;
    ws.expect("error", T).await;

    ws.send(json!({ "action": "readImageFile", "path": png })).await;
    let (img, _) = ws.expect("imageFileRead", T).await;
    assert_eq!(img["data"], "data:image/png;base64,AQID");

    ws.send(json!({ "action": "externalStorages" })).await;
    let (ext, _) = ws.expect("externalStorages", T).await;
    assert!(ext["storages"].is_array());
}
