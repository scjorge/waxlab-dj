//! Protocol test: Stems actions through the websocket reach `waxlab_app::stems` (task 3.11). The
//! separation itself needs the models (hundreds of MB): only the listing, the cache lookup and a
//! failing separation (missing file) go through here. Data directory isolated.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn stems_models_cache_and_missing_file() {
    let dir = TestDir::new("proto_stems");
    let f = dir.join("a.wav");
    std::fs::write(&f, b"x").unwrap();
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({ "action": "stemsListModels" })).await;
    let (models, _) = ws.expect("stemsModels", T).await;
    let id = models["models"][0]["id"].as_str().unwrap().to_string();

    ws.send(json!({ "action": "stemsCheckCache", "path": &f, "modelId": &id }))
        .await;
    let (cache, _) = ws.expect("stemsCacheResult", T).await;
    assert_eq!(cache["ready"], false, "{cache}");

    let missing = dir.join("missing.wav");
    ws.send(json!({
        "action": "stemsSeparate", "path": &missing, "modelId": &id, "jobId": "j1", "clipId": "c"
    }))
    .await;
    let (start, _) = ws.expect("stemsStart", T).await;
    assert_eq!(start["jobId"], "j1");
    let (err, _) = ws.expect("stemsError", T).await;
    assert_eq!(err["cancelled"], false);
    assert!(err["error"].as_str().unwrap().contains("not found"), "{err}");
}
