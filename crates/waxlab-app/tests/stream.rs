//! Streaming use case (task 3.16), offline only: status, errors that ask for sign-in, matching
//! that always answers, and downloads (injected downloader) that are remembered, converted on
//! request, and report failures with the track id. Data folder isolated (`WAXLAB_DATA_DIR`): the
//! sign-in store and the library database live there.

use serde_json::json;
use std::sync::{Mutex, MutexGuard, OnceLock};
use waxlab_app::stream::{self, DownloadRequest};
use waxlab_app::testing::TestApp;
use waxlab_stream::{Platform, StreamTrack};
use waxlab_test_support::{list_names, TestDir};

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("stream_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn track(platform: Platform, id: &str) -> StreamTrack {
    serde_json::from_value(json!({
        "platform": platform, "id": id, "title": "Song", "artists": ["A"], "album": null,
        "duration": 1000, "isrc": "XX0000000001", "url": "", "art": null, "explicit": false
    }))
    .unwrap()
}

fn request(t: StreamTrack, convert: Option<&str>) -> DownloadRequest {
    DownloadRequest {
        track: t,
        output_dir: String::new(),
        template: String::new(),
        tidal_quality: None,
        convert_format: convert.map(String::from),
    }
}

#[test]
fn status_lists_every_platform_signed_out() {
    let _g = isolated();
    let s = stream::status();
    assert_eq!(s["action"], "streamStatus");
    assert_eq!(s["platforms"].as_array().unwrap().len(), 5, "{s}");
}

#[test]
fn signed_out_or_unsupported_playback_is_a_stream_error() {
    let _g = isolated();
    let e = stream::player(waxlab_stream::spotify::PlayerCommand::Pause);
    assert_eq!(e["action"], "streamError");
    assert_eq!(e["context"], "player");
    assert_eq!(e["needsLogin"], true);
    let e = stream::tidal_play("1", None);
    assert_eq!(
        (e["action"].as_str(), e["platform"].as_str()),
        (Some("streamError"), Some("tidal"))
    );
    let e = stream::audio_play(Platform::Spotify, "1", "");
    assert!(e["message"].as_str().unwrap().contains("not supported"), "{e}");
    let e = stream::library(Platform::Spotify);
    assert_eq!(e["context"], "library");
}

#[test]
fn match_always_answers_and_asks_for_sign_in() {
    let _g = isolated();
    let t = track(Platform::Youtube, "y1");
    // The source platform itself is skipped
    let only_self = stream::match_track(&t, &[Platform::Youtube]);
    assert_eq!(only_self.len(), 1);
    assert_eq!(only_self[0]["results"], json!({}));
    // A signed-out target: its error in the results, then the status
    let out = stream::match_track(&t, &[Platform::Spotify]);
    assert_eq!(out[0]["action"], "streamMatch");
    assert!(out[0]["results"]["spotify"]["error"].is_string(), "{}", out[0]);
    assert_eq!(out[1]["action"], "streamStatus");
}

#[test]
fn download_is_remembered_and_failures_carry_the_track_id() {
    let _g = isolated();
    let d = TestDir::new("stream_dl");
    let app = TestApp::new();
    let file = d.join("Song.mp3");
    let ok = stream::download_with(&app.ctx, request(track(Platform::Bandcamp, "b1"), None), |_| {
        std::fs::write(&file, b"audio")?;
        Ok(file.clone())
    });
    assert_eq!(ok["action"], "streamDownload", "{ok}");
    assert_eq!(ok["trackId"], "b1");
    assert_eq!(ok["dir"], json!(d.path().to_string_lossy()));
    let keys = stream::downloaded_keys();
    assert!(
        keys["keys"].as_array().unwrap().contains(&json!("bandcamp:b1")),
        "{keys}"
    );

    let err = stream::download_with(&app.ctx, request(track(Platform::Bandcamp, "b2"), None), |_| {
        Err(anyhow::anyhow!("network down"))
    });
    assert_eq!(err["action"], "streamError");
    assert_eq!(err["context"], "download");
    assert_eq!(err["trackId"], "b2");
    assert!(!stream::downloaded_keys()["keys"]
        .as_array()
        .unwrap()
        .contains(&json!("bandcamp:b2")));
}

#[test]
fn download_converts_when_asked() {
    let _g = isolated();
    let d = TestDir::new("stream_dl_conv");
    let app = TestApp::new();
    let file = d.join("Song.wav");
    let ok = stream::download_with(
        &app.ctx,
        request(track(Platform::Bandcamp, "c1"), Some("mp3_320")),
        |_| {
            std::fs::write(&file, b"audio")?;
            Ok(file.clone())
        },
    );
    assert_eq!(ok["action"], "streamDownload", "{ok}");
    assert!(ok["path"].as_str().unwrap().ends_with(".mp3"), "{ok}");
    assert!(list_names(d.path()).iter().any(|n| n.ends_with(".mp3")));
    // An empty format means no conversion
    let file2 = d.join("Other.wav");
    let same = stream::download_with(&app.ctx, request(track(Platform::Bandcamp, "c2"), Some(" ")), |_| {
        std::fs::write(&file2, b"audio")?;
        Ok(file2.clone())
    });
    assert_eq!(same["path"], json!(file2.to_string_lossy()));
}

#[test]
fn a_failed_conversion_still_reports_the_downloaded_file() {
    // Bug: the error hid a file that was on disk; retrying downloaded a "(1)" copy
    let _g = isolated();
    let d = TestDir::new("stream_dl_conv_fail");
    let app = TestApp::with(
        std::sync::Arc::new(waxlab_fs::RealFs),
        waxlab_media::FakeTranscoder::failing("encoder broke"),
    );
    let file = d.join("Song.wav");
    let r = stream::download_with(
        &app.ctx,
        request(track(Platform::Bandcamp, "f1"), Some("mp3_320")),
        |_| {
            std::fs::write(&file, b"audio")?;
            Ok(file.clone())
        },
    );
    assert_eq!(r["action"], "streamDownload", "{r}");
    assert_eq!(r["path"], json!(file.to_string_lossy()));
    assert!(r["convertError"].as_str().unwrap().contains("encoder broke"), "{r}");
    assert!(stream::downloaded_keys()["keys"]
        .as_array()
        .unwrap()
        .contains(&json!("bandcamp:f1")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn downloads_run_in_the_background_a_few_at_a_time() {
    // Bug: a download held the connection: nothing else was answered until it finished
    let _g = isolated();
    let app = TestApp::new();
    let d = TestDir::new("stream_dl_bg");
    let running = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let most = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let gate = std::sync::Arc::new(Mutex::new(gate));
    let mut handles = vec![];
    for i in 0..5 {
        let (running, most, gate) = (running.clone(), most.clone(), gate.clone());
        let file = d.join(format!("s{i}.mp3"));
        handles.push(stream::start_download_with(
            &app.ctx,
            request(track(Platform::Bandcamp, &format!("bg{i}")), None),
            move |_| {
                let now = running.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                most.fetch_max(now, std::sync::atomic::Ordering::SeqCst);
                let _ = gate.lock().unwrap_or_else(std::sync::PoisonError::into_inner).recv();
                std::fs::write(&file, b"audio")?;
                running.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                Ok(file)
            },
        ));
    }
    // Every call returned at once, with the downloads still waiting
    assert!(app.events.of("streamDownload").is_empty());
    for _ in 0..5 {
        release.send(()).unwrap();
    }
    for h in handles {
        h.await.unwrap();
    }
    assert_eq!(app.events.of("streamDownload").len(), 5);
    let most = most.load(std::sync::atomic::Ordering::SeqCst);
    assert!((1..=stream::PARALLEL_DOWNLOADS).contains(&most), "{most} at once");
}
