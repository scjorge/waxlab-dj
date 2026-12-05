//! Protocol test: Renamer actions through the websocket reach `waxlab_app::renamer` (task 3.7).
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn renamer_highlight_preview_and_rename() {
    let dir = TestDir::new("proto_renamer");
    let Some(_) = Fixture::new(Format::Flac)
        .name("x.flac")
        .tag("artist", "Ana")
        .tag("title", "Tema")
        .write(dir.path())
    else {
        return;
    };
    let server = TestServer::start().await;
    let mut ws = server.ws().await;
    let template = "%artist% - %title%";

    ws.send(json!({ "action": "renamerSyntaxHighlight", "template": template }))
        .await;
    let (hl, _) = ws.expect("renamerSyntaxHighlight", T).await;
    assert!(hl["html"].as_str().is_some_and(|h| !h.is_empty()));

    ws.send(json!({ "action": "renamerAutocomplete", "template": "%ar" }))
        .await;
    let (ac, _) = ws.expect("renamerAutocomplete", T).await;
    assert!(ac["suggestions"].is_array() && ac["offset"].is_number(), "{ac}");

    let config = json!({
        "path": dir.path(), "template": template, "copy": false, "subfolders": true,
        "overwrite": false, "separator": ", ", "keepSubfolders": false, "outDir": null
    });
    ws.send(json!({ "action": "renamerPreview", "config": config })).await;
    let (preview, _) = ws.expect("renamerPreview", T).await;
    assert_eq!(preview["files"].as_array().unwrap().len(), 1, "{preview}");

    ws.send(json!({ "action": "renamerStart", "config": config })).await;
    let (done, _) = ws.expect("renamerDone", T).await;
    assert_eq!(done["stopped"], false, "{done}");
    assert!(dir.join("Ana - Tema.flac").exists());
}
