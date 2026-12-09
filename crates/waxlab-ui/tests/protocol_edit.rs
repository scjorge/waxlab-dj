//! Protocol test: Edit actions through the websocket reach `waxlab_app::edit` (task 3.10). Real
//! ffmpeg on generated files; the data directory (projects) is a temporary folder.
mod common;

use common::*;
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;

const T: Duration = Duration::from_secs(60);

#[tokio::test(flavor = "multi_thread")]
async fn edit_export_mixdown_and_projects() {
    let dir = TestDir::new("proto_edit");
    let Some(src) = Fixture::new(Format::Wav).seconds(3.0).write(dir.path()) else {
        return;
    };
    let server = TestServer::start().await;
    let mut ws = server.ws().await;

    ws.send(json!({
        "action": "editExport", "path": &src, "startSec": 0.5, "endSec": 2.0, "fadeInSec": 0.2,
        "fadeOutSec": 0.2, "gainDb": 0.0, "options": { "format": "flac" }, "overwrite": false
    }))
    .await;
    let (exp, _) = ws.expect("editExportDone", T).await;
    assert_eq!(exp["status"], "ok", "{exp}");
    let out = PathBuf::from(exp["outputPath"].as_str().unwrap());
    assert_eq!(out, dir.join("sine (edit).flac"));
    assert!(std::fs::metadata(&out).unwrap().len() > 0);

    let clip = json!({ "path": &src, "timelineStart": 0.0, "trimStart": 0.0, "trimEnd": 1.0,
        "fadeIn": 0.0, "fadeOut": 0.0, "gainDb": 0.0, "pan": 0.0 });
    ws.send(json!({
        "action": "editMixdown", "clips": [clip], "options": { "format": "wav" },
        "outputDir": dir.join("mix"), "outputName": "m"
    }))
    .await;
    let (mix, _) = ws.expect("editMixdownDone", T).await;
    assert_eq!(mix["status"], "ok", "{mix}");
    assert!(dir.join("mix/m.wav").exists());

    ws.send(json!({ "action": "editCreateProject", "name": "Set", "copyAudio": true }))
        .await;
    let (created, _) = ws.expect("editProjectLoaded", T).await;
    let id = created["project"]["id"].as_str().unwrap().to_string();
    ws.send(json!({ "action": "editImportAudio", "projectId": &id, "path": &src, "copyAudio": true }))
        .await;
    let (imp, _) = ws.expect("editAudioImported", T).await;
    assert!(imp["path"].as_str().unwrap().contains(&id), "{imp}");
    // Two clips 1 s apart join into one file in the project's audio folder
    let at = |start: f64| {
        let mut c = clip.clone();
        c["timelineStart"] = json!(start);
        c
    };
    ws.send(
        json!({ "action": "editJoinClips", "joinId": "j", "projectId": &id, "name": "sine.wav",
        "clips": [at(0.0), at(2.0)] }),
    )
    .await;
    let (joined, _) = ws.expect("editJoinDone", T).await;
    assert_eq!(joined["joinId"], "j", "{joined}");
    assert_eq!(joined["outcome"]["status"], "ok", "{joined}");
    let file = PathBuf::from(joined["outcome"]["outputPath"].as_str().unwrap());
    assert!(
        file.ends_with(PathBuf::from(&id).join("audio").join("sine (joined).wav")),
        "{joined}"
    );
    ws.send(json!({ "action": "editListProjects" })).await;
    let (list, _) = ws.expect("editProjectsList", T).await;
    assert_eq!(list["projects"].as_array().unwrap().len(), 1, "{list}");

    // R-027: an id out of the projects folder is refused, the data folder stays
    ws.send(json!({ "action": "editDeleteProject", "id": ".." })).await;
    ws.expect("error", T).await;
    ws.send(json!({ "action": "editDeleteProject", "id": &id })).await;
    let (list, _) = ws.expect("editProjectsList", T).await;
    assert!(list["projects"].as_array().unwrap().is_empty());
    assert!(src.exists(), "deleting a project never touches the original audio");
}
