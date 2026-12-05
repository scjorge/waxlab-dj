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

fn png() -> Vec<u8> {
    let img = image::RgbImage::from_pixel(64, 48, image::Rgb([200, 30, 90]));
    let mut out = vec![];
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

#[test]
fn tag_editor_and_quick_tag_read_the_pictures_without_writing() {
    use waxlab_tag::{CoverType, Tag};
    let d = TestDir::new("tags_art");
    let Some(f) = Fixture::new(Format::Mp3)
        .name("art.mp3")
        .tag("title", "Pic")
        .write(d.path())
    else {
        return;
    };
    {
        let mut t = Tag::load_file(&f, false).unwrap();
        t.tag_mut()
            .set_art(CoverType::CoverFront, "image/png", Some("front"), png());
        t.tag_mut()
            .set_art(CoverType::CoverBack, "image/png", None, b"not an image".to_vec());
        t.tag_mut().save_file(&f).unwrap();
    }
    let before = std::fs::read(&f).unwrap();
    let r = tags::tag_editor_load(&f).unwrap();
    assert_eq!(r["action"], "tagEditorLoad");
    let images = r["data"]["images"].as_array().unwrap();
    assert_eq!(images.len(), 1, "the unreadable picture is left out: {images:?}");
    assert_eq!(images[0]["width"], 64);
    assert_eq!(images[0]["height"], 48);
    assert_eq!(images[0]["description"], "front");
    assert!(images[0]["data"]
        .as_str()
        .unwrap()
        .starts_with("data:image/png;base64,"));
    assert!(r["data"]["id3"].is_object(), "MP3: the ID3 extras");

    let thumb = waxlab_app::quicktag::QuickTagFile::get_art(&f).unwrap();
    let img = image::load_from_memory(&thumb).unwrap();
    assert_eq!((img.width(), img.height()), (50, 50));
    assert_eq!(std::fs::read(&f).unwrap(), before, "reading writes nothing");

    let plain = flac(&d, "plain.flac").unwrap();
    assert!(
        waxlab_app::quicktag::QuickTagFile::get_art(&plain).is_err(),
        "no picture"
    );
    // An MP3 without ID3 opens with empty tags (in memory only: nothing is created)
    let gone = d.join("gone.mp3");
    let r = tags::tag_editor_load(&gone).unwrap();
    assert_eq!(r["data"]["tags"], json!({}));
    assert!(!gone.exists());
    assert!(tags::tag_editor_load(&d.join("gone.flac")).is_err());
}

#[test]
fn quick_tag_file_lists_follow_playlists_and_stop_at_the_limit() {
    use waxlab_app::quicktag::QuickTag;
    let d = TestDir::new("tags_lists");
    for n in ["a.flac", "b.flac", "c.flac"] {
        if flac(&d, n).is_none() {
            return;
        }
    }
    std::fs::write(d.join("notes.txt"), b"x").unwrap();
    std::fs::create_dir_all(d.join("sub")).unwrap();
    flac(&d, "sub/d.flac").unwrap();
    std::fs::write(d.join("set.m3u"), "#EXTM3U\nc.flac\na.flac\nsub/d.flac\n").unwrap();

    let all = QuickTag::collect_folder_files(d.path(), false, None).unwrap();
    assert_eq!(all, [d.join("a.flac"), d.join("b.flac"), d.join("c.flac")]);
    assert_eq!(
        QuickTag::collect_folder_files(d.path(), false, Some(2)).unwrap().len(),
        2
    );
    assert_eq!(
        QuickTag::collect_folder_files(d.path(), true, Some(4)).unwrap().len(),
        4
    );
    let list = QuickTag::collect_folder_files(d.join("set.m3u"), false, None).unwrap();
    assert_eq!(list.len(), 3);
    assert!(list[0].ends_with("c.flac"), "playlist order: {list:?}");
    assert_eq!(
        QuickTag::collect_folder_files(d.join("set.m3u"), false, Some(1))
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manual_tag_without_platforms_reports_the_file_and_finishes() {
    let d = TestDir::new("tags_manual");
    let Some(f) = Fixture::new(Format::Flac)
        .name("m.flac")
        .tag("artist", "Someone")
        .tag("title", "Manual")
        .write(d.path())
    else {
        return;
    };
    let before = std::fs::read(&f).unwrap();
    let mut config = waxlab_tagger::TaggerConfig::default();
    config.platforms = vec!["no-such-platform".into()];
    config.enable_shazam = false;
    let app = TestApp::new();
    tags::manual_tag(&app.ctx, config.clone(), f.clone());
    wait_for(&app, "manualTagDone").await;
    let info = &app.events.of("manualTagInfo")[0];
    assert_eq!(info["title"], "Manual", "{info}");
    assert_eq!(info["usedShazam"], false);

    // A file that can't be read: an error from the file, then done
    let app = TestApp::new();
    tags::manual_tag(&app.ctx, config.clone(), d.join("gone.flac"));
    wait_for(&app, "manualTagDone").await;
    let err = &app.events.of("manualTag")[0];
    assert_eq!(err["status"], "error");
    assert_eq!(err["platform"], "file");

    // Applying no match writes nothing but still refreshes the library
    let app = TestApp::new();
    tags::manual_tag_apply(&app.ctx, vec![], f.clone(), config);
    let applied = wait_for(&app, "manualTagApplied").await;
    assert_eq!(applied["status"], "ok");
    assert_eq!(std::fs::read(&f).unwrap(), before);
    assert_eq!(app.library.calls().len(), 1);
}
