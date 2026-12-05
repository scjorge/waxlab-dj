//! Tags use case (task 3.8): Quick Tag / Tag Editor saves, cues, folder listings, manual tagger
//! generations. Audio files are generated with ffmpeg in a temporary folder.
//!
//! Quick Tag folder loading reads the library cache (global database), so it is covered by the
//! protocol test (`waxlab-ui/tests/protocol_tags.rs`), where the data directory is isolated.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;
use waxlab_app::jobs::{JobKind, Policy};
use waxlab_app::tags;
use waxlab_app::testing::TestApp;
use waxlab_tag::TagChanges;
use waxlab_test_support::{Fixture, Format, TestDir};

fn changes(path: &Path, title: &str) -> TagChanges {
    serde_json::from_value(json!({
        "path": path,
        "changes": [{ "type": "raw", "tag": "TITLE", "value": [title] }],
        "separators": { "id3": ", ", "vorbis": null, "mp4": ", " },
        "id3v24": false,
        "id3CommLang": null
    }))
    .unwrap()
}

fn flac(dir: &TestDir, name: &str) -> Option<PathBuf> {
    Fixture::new(Format::Flac)
        .name(name)
        .tag("title", "Old")
        .write(dir.path())
}

#[test]
fn quicktag_save_writes_the_file_and_refreshes_the_library() {
    let d = TestDir::new("tags_qt_save");
    let Some(f) = flac(&d, "a.flac") else { return };
    let app = TestApp::new();
    let msg = tags::quicktag_save(&app.ctx, changes(&f, "New title"));
    assert_eq!(msg["action"], "quickTagSaved", "{msg}");
    assert_eq!(msg["file"]["title"], "New title");
    assert_eq!(app.library.calls(), [format!("tags {}", f.display())]);
    // Really on disk
    let data = tags::tag_editor_load(&f).unwrap();
    assert_eq!(data["data"]["tags"]["TITLE"], "New title", "{data}");
}

#[test]
fn quicktag_save_error_is_reported_and_nothing_is_created() {
    let d = TestDir::new("tags_qt_err");
    let missing = d.join("missing.flac");
    let app = TestApp::new();
    let msg = tags::quicktag_save(&app.ctx, changes(&missing, "x"));
    assert_eq!(msg["action"], "quickTagSaveError", "{msg}");
    assert!(msg["message"].as_str().is_some_and(|m| !m.is_empty()));
    assert!(!missing.exists());
    assert!(app.library.calls().is_empty(), "no write, no library update");
}

#[test]
fn tag_editor_save_replies_metadata_then_saved() {
    let d = TestDir::new("tags_te_save");
    let Some(f) = flac(&d, "b.flac") else { return };
    let app = TestApp::new();
    let out = tags::tag_editor_save(&app.ctx, changes(&f, "Edited")).unwrap();
    let actions: Vec<&str> = out.iter().map(|v| v["action"].as_str().unwrap()).collect();
    assert_eq!(actions, ["trackMetadataUpdated", "tagEditorSave"]);
    assert_eq!(out[0]["file"]["title"], "Edited");
    assert_eq!(app.library.calls().len(), 1);

    // A file that can't be written is an error (the handler reports it), library untouched
    let app = TestApp::new();
    assert!(tags::tag_editor_save(&app.ctx, changes(&d.join("nope.flac"), "x")).is_err());
    assert!(app.library.calls().is_empty());
}

#[test]
fn folder_listings_quicktag_folders_tag_editor_files() {
    let d = TestDir::new("tags_folders");
    let Some(_) = flac(&d, "c.flac") else { return };
    std::fs::create_dir(d.join("sub")).unwrap();
    std::fs::write(d.join("notes.txt"), b"x").unwrap();
    let names = |v: &Value| -> Vec<String> {
        let mut n: Vec<String> = v["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["filename"].as_str().unwrap_or_default().to_string())
            .collect();
        n.sort();
        n
    };
    let qt = tags::quicktag_folder(Some(d.path().to_string_lossy().into()), None).unwrap();
    assert_eq!(qt["action"], "quickTagFolder");
    // Quick Tag navigates folders (and playlists): files are loaded with the folder
    assert_eq!(names(&qt), ["sub"], "{qt}");
    let te = tags::tag_editor_folder(Some(d.path().to_string_lossy().into()), None, None).unwrap();
    assert_eq!(te["action"], "tagEditorFolder");
    assert_eq!(te["recursive"], false);
    assert_eq!(names(&te), ["c.flac", "sub"], "{te}");
}

async fn wait_for(app: &TestApp, action: &str) -> Value {
    for _ in 0..200 {
        if let Some(v) = app.events.of(action).into_iter().next() {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("no {action}: {:?}", app.events.actions());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn track_cues_save_then_load_round_trip() {
    let d = TestDir::new("tags_cues");
    let Some(f) = flac(&d, "d.flac") else { return };
    let app = TestApp::new();
    let data: waxlab_tag::serato::TrackCueData = serde_json::from_value(json!({ "mainCueMs": 1500 })).unwrap();
    tags::track_cues_save(&app.ctx, f.clone(), data);
    let saved = wait_for(&app, "trackCuesSaved").await;
    assert_eq!(saved["ok"], true, "{saved}");
    tags::track_cues_load(&app.ctx, f.clone());
    let loaded = wait_for(&app, "trackCuesLoaded").await;
    assert_eq!(loaded["ok"], true, "{loaded}");
    assert_eq!(loaded["data"]["mainCueMs"], 1500, "{loaded}");

    // Unsupported file: an error reply, not a crash
    let txt = d.join("x.txt");
    std::fs::write(&txt, b"x").unwrap();
    let app = TestApp::new();
    tags::track_cues_load(&app.ctx, txt);
    assert_eq!(wait_for(&app, "trackCuesLoaded").await["ok"], false);
}

#[test]
fn a_newer_manual_tag_request_supersedes_the_older_one() {
    // The manual tagger reports only while its generation is current (was MANUAL_TAG_GEN)
    let app = TestApp::new();
    let old = app.ctx.jobs.begin(JobKind::ManualTag, Policy::Restart).unwrap();
    let old = old.token().clone();
    assert!(old.is_current());
    let new = app.ctx.jobs.begin(JobKind::ManualTag, Policy::Restart).unwrap();
    assert!(!old.is_current(), "results of the older lookup are discarded");
    assert!(new.token().is_current());
}
