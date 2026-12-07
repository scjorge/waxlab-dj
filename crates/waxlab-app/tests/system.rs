//! System use case (task 3.17): settings round trip, init reply (without creating anything when
//! the disk refuses), folder browser, cover image reading, and single-file conversion replies.
//! Data folder isolated (`WAXLAB_DATA_DIR`).

use serde_json::json;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use waxlab_app::testing::TestApp;
use waxlab_app::{converter, system};
use waxlab_fs::{FaultFs, RealFs};
use waxlab_media::FakeTranscoder;
use waxlab_test_support::TestDir;

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("system_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn settings_round_trip() {
    let _g = isolated();
    let ui = json!({ "volume": 0.4, "libraryRoots": [], "theme": "dark" });
    system::save_settings(&ui).unwrap();
    let loaded = system::load_settings().unwrap();
    assert_eq!(loaded["action"], "loadSettings");
    assert_eq!(loaded["settings"]["theme"], "dark");
    assert_eq!(loaded["settings"]["volume"], 0.4);
}

#[test]
fn init_reply_echoes_the_start_context_and_creates_nothing_when_refused() {
    let _g = isolated();
    // The disk refuses every change: the default folders are not created, init still answers
    let fs = Arc::new(FaultFs::new(RealFs).crash_after(0));
    let app = TestApp::with_fs(fs.clone());
    let v = system::init(&app.ctx, json!({ "serverMode": false }), "abc123");
    assert_eq!(v["action"], "init");
    assert_eq!(v["protocolVersion"], "abc123");
    assert_eq!(v["startContext"]["serverMode"], false);
    assert_eq!(v["os"], std::env::consts::OS);
    assert!(
        v["renamerDocs"].is_object() || v["renamerDocs"].is_array(),
        "{}",
        v["renamerDocs"]
    );
    for k in [
        "music",
        "downloads",
        "documents",
        "desktop",
        "defaultStreamDir",
        "defaultEditsDir",
    ] {
        assert!(v["systemDirs"].get(k).is_some(), "{k}");
    }
    assert!(fs.log().is_empty());
}

#[test]
fn folder_browser_lists_subfolders_and_missing_is_an_error() {
    let d = TestDir::new("system_fb");
    std::fs::create_dir(d.join("Crates")).unwrap();
    std::fs::write(d.join("song.mp3"), b"x").unwrap();
    let v = system::folder_browser(d.path(), "", false).unwrap();
    assert_eq!(v["action"], "folderBrowser");
    assert!(v.to_string().contains("Crates"), "{v}");
    let v = system::folder_browser(d.path(), "Crates", false).unwrap();
    assert!(v["path"].as_str().unwrap().ends_with("Crates"));
    assert!(system::folder_browser(d.path(), "nope", false).is_err());
}

#[test]
fn cover_image_is_a_data_url_and_limits_are_errors() {
    let d = TestDir::new("system_img");
    let png = d.join("cover.png");
    std::fs::write(&png, [0x89, b'P', b'N', b'G']).unwrap();
    let v = system::read_image(&png.to_string_lossy());
    assert_eq!(v["action"], "imageFileRead");
    assert_eq!(v["data"], "data:image/png;base64,iVBORw==");
    assert!(v["error"].is_null());

    let txt = d.join("notes.txt");
    std::fs::write(&txt, b"x").unwrap();
    assert!(system::read_image(&txt.to_string_lossy())["error"].is_string());

    let big = d.join("big.jpg");
    std::fs::File::create(&big).unwrap().set_len(31 * 1024 * 1024).unwrap();
    let v = system::read_image(&big.to_string_lossy());
    assert!(v["data"].is_null() && v["error"].is_string(), "{}", v["error"]);
    assert!(system::read_image(&d.join("gone.png").to_string_lossy())["error"].is_string());
}

#[test]
fn small_replies() {
    let _g = isolated();
    assert_eq!(system::log()["action"], "log");
    assert_eq!(
        system::default_custom_platform_settings()["action"],
        "defaultCustomPlatformSettings"
    );
    assert_eq!(
        system::update_status("error", Some("x".into())),
        json!({ "action": "appUpdateStatus", "status": "error", "message": "x" })
    );
    assert_eq!(system::update_status("downloading", None)["status"], "downloading");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn convert_one_answers_done_with_the_output_or_the_error() {
    let d = TestDir::new("system_conv");
    let src = d.join("a.wav");
    std::fs::write(&src, b"audio").unwrap();
    let app = TestApp::new();
    converter::convert_one(&app.ctx, src.clone(), "mp3_320".into(), false)
        .await
        .unwrap();
    let done = app.events.of("convertAudioDone");
    assert_eq!(done[0]["status"], "ok", "{:?}", done);
    assert!(done[0]["outputPath"].as_str().unwrap().ends_with(".mp3"));
    assert!(src.exists(), "original kept");

    let failing = TestApp::with(Arc::new(RealFs), FakeTranscoder::failing("boom"));
    converter::convert_one(&failing.ctx, src.clone(), "mp3_320".into(), true)
        .await
        .unwrap();
    let done = failing.events.of("convertAudioDone");
    assert_eq!(done[0]["status"], "error");
    // 5.2: the interface translates the failure from its code
    assert_eq!(done[0]["code"], "media.ffmpeg", "{:?}", done);
    assert_eq!(done[0]["params"]["detail"], "boom", "{:?}", done);
    assert!(src.exists(), "a failed conversion never deletes the original");
}

/// A folder refused by mistake on macOS can only be granted again in System Settings: the error
/// dialog's "Open Settings" button lands on Full Disk Access there, and does nothing elsewhere
#[test]
fn privacy_settings_open_full_disk_access_on_macos_only() {
    assert_eq!(
        system::privacy_settings_url("macos"),
        Some("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
    );
    assert_eq!(system::privacy_settings_url("windows"), None);
    assert_eq!(system::privacy_settings_url("linux"), None);

    let app = TestApp::new();
    system::open_privacy_settings(&app.ctx);
    let expected: Vec<(String, std::path::PathBuf)> = system::privacy_settings_url(std::env::consts::OS)
        .map(|url| ("open".to_string(), url.into()))
        .into_iter()
        .collect();
    assert_eq!(app.desktop.calls(), expected);
}
