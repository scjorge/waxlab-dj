//! Loudness use case: event sequence, dry run leaves files untouched, Stop during the scan,
//! playlists. Measurement accuracy is tested in `waxlab-loudness`.

use std::fs;
use std::time::Duration;
use waxlab_app::loudness;
use waxlab_app::testing::TestApp;
use waxlab_loudness::LoudnessConfig;
use waxlab_test_support::{Fixture, Format, TestDir};

fn config(path: &std::path::Path) -> LoudnessConfig {
    LoudnessConfig {
        path: path.to_path_buf(),
        dry_run: true,
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dry_run_measures_every_file_and_writes_nothing() {
    let d = TestDir::new("app_loud");
    let Some(a) = Fixture::new(Format::Wav).name("a.wav").write(d.path()) else {
        return;
    };
    Fixture::new(Format::Flac).name("b.flac").frequency(880).write(d.path());
    let before: Vec<_> = [&a, &d.join("b.flac")].iter().map(|p| fs::read(p).unwrap()).collect();
    let app = TestApp::new();
    tokio::time::timeout(
        Duration::from_secs(60),
        loudness::start(&app.ctx, config(d.path()), None),
    )
    .await
    .unwrap()
    .unwrap();
    let actions = app.events.actions();
    assert_eq!(actions.first().map(String::as_str), Some("loudnessStart"));
    assert_eq!(actions.last().map(String::as_str), Some("loudnessDone"));
    assert_eq!(app.events.of("loudnessStart")[0]["files"], 2);
    // Album mode reports each track again with the album values: count distinct files
    let mut measured: Vec<String> = app
        .events
        .of("loudnessProgress")
        .into_iter()
        .filter(|e| e["status"]["track"]["loudness"].is_number())
        .map(|e| e["status"]["track"]["path"].as_str().unwrap().to_string())
        .collect();
    measured.sort();
    measured.dedup();
    assert_eq!(measured.len(), 2, "{:?}", app.events.events());
    let after: Vec<_> = [&a, &d.join("b.flac")].iter().map(|p| fs::read(p).unwrap()).collect();
    assert_eq!(before, after, "dry run never writes");
}

// One thread: the spawned run cannot start before `stop`
#[tokio::test(flavor = "current_thread")]
async fn stop_right_after_start_ends_with_done_only() {
    let d = TestDir::new("app_loud_stop");
    fs::write(d.join("a.wav"), b"not really audio").unwrap();
    let app = TestApp::new();
    let h = loudness::start(&app.ctx, config(d.path()), None);
    loudness::stop(&app.ctx);
    h.await.unwrap();
    assert_eq!(app.events.actions(), ["loudnessDone"]);
    assert_eq!(app.events.of("loudnessDone")[0]["path"], serde_json::json!(d.path()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_playlist_path_measures_the_listed_files() {
    let d = TestDir::new("app_loud_m3u");
    let Some(_) = Fixture::new(Format::Wav).name("a.wav").write(d.path()) else {
        return;
    };
    Fixture::new(Format::Wav).name("b.wav").write(d.path());
    fs::write(d.join("set.m3u"), "a.wav\n").unwrap();
    let app = TestApp::new();
    loudness::start(&app.ctx, config(&d.join("set.m3u")), None)
        .await
        .unwrap();
    assert_eq!(app.events.of("loudnessStart")[0]["files"], 1);
}
