//! Explorer info (docs/specs/explorer-info.md): folder totals, progress, stopping, unreadable
//! subfolders, audio details, and that nothing is ever written.

use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use waxlab_app::explorer_info::{self, gather};
use waxlab_app::testing::TestApp;
use waxlab_fs::{FaultFs, RealFs};
use waxlab_media::{FakeTranscoder, Probe, SampleDepth};
use waxlab_test_support::TestDir;

fn write(p: PathBuf, len: usize) -> PathBuf {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, vec![0u8; len]).unwrap();
    p
}

fn last(app: &TestApp) -> Value {
    app.events.of("explorerInfo").pop().expect("an explorerInfo event")
}

fn never() -> bool {
    false
}

#[test]
fn a_folder_shows_its_size_counts_and_space_per_format() {
    let d = TestDir::new("info_folder");
    write(d.join("set/a.mp3"), 100);
    write(d.join("set/b.mp3"), 50);
    write(d.join("set/sub/c.flac"), 400);
    write(d.join("set/sub/notes.txt"), 7);
    let fs = Arc::new(FaultFs::new(RealFs));
    let app = TestApp::with_fs(fs.clone());
    gather(&app.ctx, 1, &[d.join("set")], Duration::from_secs(60), &never);
    let e = last(&app);
    assert_eq!(e["done"], true);
    assert_eq!(e["stopped"], false);
    assert_eq!(e["items"][0]["dir"], true);
    assert_eq!(e["items"][0]["name"], "set");
    let t = &e["totals"];
    assert_eq!((t["bytes"].as_u64(), t["files"].as_u64()), (Some(557), Some(4)));
    assert_eq!((t["dirs"].as_u64(), t["audioFiles"].as_u64()), (Some(1), Some(3)));
    assert_eq!(t["formats"][0]["format"], "flac");
    assert_eq!(t["formats"][0]["bytes"], 400);
    assert_eq!(t["formats"][1]["format"], "mp3");
    assert_eq!(t["formats"][1]["files"], 2);
    assert!(e["audio"].is_null(), "a folder has no audio details");
    assert!(fs.log().is_empty(), "info never changes the disk");
    assert_eq!(
        app.events.of("explorerInfo").len(),
        1,
        "no progress before the interval"
    );
}

#[test]
fn totals_are_sent_as_they_grow_then_once_done() {
    let d = TestDir::new("info_progress");
    for i in 0..5 {
        write(d.join(format!("{i}.wav")), 10);
    }
    let app = TestApp::new();
    gather(&app.ctx, 7, &[d.path().to_path_buf()], Duration::ZERO, &never);
    let events = app.events.of("explorerInfo");
    assert!(events.len() >= 6, "{} events", events.len());
    assert!(events[..events.len() - 1]
        .iter()
        .all(|e| e["done"] == false && e["id"] == 7));
    let files: Vec<u64> = events.iter().map(|e| e["totals"]["files"].as_u64().unwrap()).collect();
    assert!(files.windows(2).all(|w| w[0] <= w[1]), "{files:?}");
    assert_eq!(last(&app)["totals"]["files"], 5);
}

#[test]
fn stopping_midway_sends_the_partial_totals_marked_stopped() {
    let d = TestDir::new("info_stop");
    for i in 0..20 {
        write(d.join(format!("{i}.mp3")), 1);
    }
    let app = TestApp::new();
    let checks = AtomicUsize::new(0);
    let stop = || checks.fetch_add(1, Ordering::SeqCst) >= 3;
    gather(&app.ctx, 2, &[d.path().to_path_buf()], Duration::from_secs(60), &stop);
    let e = last(&app);
    assert_eq!((e["done"].as_bool(), e["stopped"].as_bool()), (Some(true), Some(true)));
    assert_eq!(e["totals"]["files"], 3);
}

#[test]
fn a_new_request_or_cancel_stops_the_walk_of_the_old_one() {
    let app = TestApp::new();
    explorer_info::begin(&app.ctx, 1);
    assert!(!explorer_info::is_stopped(&app.ctx, 1));
    explorer_info::begin(&app.ctx, 2);
    assert!(explorer_info::is_stopped(&app.ctx, 1));
    explorer_info::cancel(&app.ctx, 1);
    assert!(
        !explorer_info::is_stopped(&app.ctx, 2),
        "cancelling an old request leaves the new one"
    );
    explorer_info::cancel(&app.ctx, 2);
    assert!(explorer_info::is_stopped(&app.ctx, 2));
}

#[test]
fn run_stops_at_once_when_cancelled_before_it_starts() {
    let d = TestDir::new("info_run");
    write(d.join("a.mp3"), 3);
    let app = TestApp::new();
    explorer_info::begin(&app.ctx, 5);
    explorer_info::cancel(&app.ctx, 5);
    explorer_info::run(&app.ctx, 5, &[d.path().to_path_buf()]);
    assert_eq!(last(&app)["stopped"], true);
}

// A subfolder without permission must not hide the total of the rest
#[test]
fn an_unreadable_subfolder_is_counted_and_the_rest_still_adds_up() {
    let d = TestDir::new("info_denied");
    write(d.join("a.mp3"), 10);
    write(d.join("locked/b.mp3"), 99);
    let app = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).deny_read_dir(&d.join("locked"))));
    gather(&app.ctx, 3, &[d.path().to_path_buf()], Duration::from_secs(60), &never);
    let t = &last(&app)["totals"];
    assert_eq!((t["unreadable"].as_u64(), t["bytes"].as_u64()), (Some(1), Some(10)));
}

#[test]
fn an_item_gone_says_so_with_a_typed_error() {
    let d = TestDir::new("info_gone");
    let app = TestApp::new();
    gather(&app.ctx, 4, &[d.join("gone")], Duration::ZERO, &never);
    assert!(app.events.of("explorerInfo").is_empty());
    let e = app.events.of("explorerInfoFailed").pop().unwrap();
    assert_eq!(e["id"], 4);
    assert_eq!(e["code"], "fs.notFound");
}

#[test]
fn several_items_add_up_together() {
    let d = TestDir::new("info_many");
    let a = write(d.join("a.mp3"), 10);
    write(d.join("f/b.mp3"), 5);
    let app = TestApp::new();
    gather(&app.ctx, 6, &[a, d.join("f")], Duration::from_secs(60), &never);
    let e = last(&app);
    assert_eq!(e["items"].as_array().unwrap().len(), 2);
    assert_eq!(e["totals"]["bytes"], 15);
    assert_eq!(e["totals"]["files"], 2);
    assert!(e["audio"].is_null(), "audio details only for a single file");
}

#[test]
fn an_audio_file_shows_its_sound_and_average_bitrate() {
    let d = TestDir::new("info_audio");
    // 1 MB over 8 s is 1000 kbps
    let f = write(d.join("track.wav"), 1_000_000);
    let media = FakeTranscoder {
        probe: Probe {
            duration_ms: Some(8_000),
            sample_rate: Some(44_100),
            channels: Some(2),
            depth: Some(SampleDepth::Int(16)),
        },
        ..FakeTranscoder::default()
    };
    let app = TestApp::with(Arc::new(RealFs), media);
    gather(&app.ctx, 8, &[f], Duration::from_secs(60), &never);
    let e = last(&app);
    assert_eq!(e["items"][0]["format"], "wav");
    let a = &e["audio"];
    assert_eq!(a["durationMs"], 8000);
    assert_eq!(a["sampleRate"], 44100);
    assert_eq!(a["channels"], 2);
    assert_eq!(a["bitDepth"], 16);
    assert_eq!(a["bitrateKbps"], 1000);
    assert!(a["title"].is_null(), "an untagged file has no title");
}

// An MP3 showed "32 bit float": ffmpeg decodes lossy files to floats, which says nothing of them
#[test]
fn a_lossy_file_shows_no_bit_depth() {
    let d = TestDir::new("info_lossy");
    let f = write(d.join("track.mp3"), 1000);
    let media = FakeTranscoder {
        probe: Probe {
            duration_ms: Some(1_000),
            sample_rate: Some(44_100),
            channels: Some(2),
            depth: Some(SampleDepth::Float),
        },
        ..FakeTranscoder::default()
    };
    let app = TestApp::with(Arc::new(RealFs), media);
    gather(&app.ctx, 9, &[f], Duration::from_secs(60), &never);
    let a = &last(&app)["audio"];
    assert!(a["bitDepth"].is_null());
    assert_eq!(a["float"], false);
    assert_eq!(a["bitrateKbps"], 8);
}
