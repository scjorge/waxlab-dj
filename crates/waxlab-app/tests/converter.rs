//! Converter use case with `FakeTranscoder`: event sequence, failures, Stop, name claims, what
//! happens to the original, what the library is told. Real encodes are in `converter_real.rs`.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use waxlab_app::converter::{self, ConverterConfig};
use waxlab_app::testing::TestApp;
use waxlab_fs::{FaultFs, Op, RealFs};
use waxlab_media::FakeTranscoder;
use waxlab_test_support::{list_names, TestDir};

fn cfg(format: &str) -> ConverterConfig {
    ConverterConfig {
        copy_tags: false,
        ..ConverterConfig::single(format, None)
    }
}

fn touch(p: &Path) -> PathBuf {
    fs::write(p, b"source audio").unwrap();
    p.to_path_buf()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn batch_converts_a_folder_and_reports_each_file() {
    let d = TestDir::new("conv_batch");
    touch(&d.join("a.wav"));
    touch(&d.join("b.flac"));
    touch(&d.join("notes.txt"));
    let app = TestApp::new();
    let config = ConverterConfig {
        path: Some(d.path().to_path_buf()),
        ..cfg("mp3_320")
    };
    converter::start(&app.ctx, config, None).await.unwrap();

    assert_eq!(
        app.events.actions(),
        [
            "converterStart",
            "converterProgress",
            "converterProgress",
            "converterDone"
        ]
    );
    assert_eq!(app.events.of("converterStart")[0]["files"], 2);
    for p in app.events.of("converterProgress") {
        assert_eq!(p["status"]["state"], "done", "{p}");
    }
    assert_eq!(app.events.of("converterDone")[0]["stopped"], false);
    assert_eq!(list_names(d.path()), ["a.mp3", "a.wav", "b.flac", "b.mp3", "notes.txt"]);
    assert_eq!(fs::read(d.join("a.mp3")).unwrap(), b"fake audio");
    assert_eq!(
        app.library.calls().len(),
        2,
        "library carries analysis to the new files"
    );
    assert!(app.library.calls().iter().all(|c| c.ends_with("keep=true")));
    // The preset reached the transcoder
    let (args, _) = &app.media.calls()[0];
    assert!(args.windows(2).any(|w| w == ["-c:a", "libmp3lame"]), "{args:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failure_is_reported_and_leaves_the_original_and_no_output() {
    let d = TestDir::new("conv_fail");
    let src = touch(&d.join("a.wav"));
    let app = TestApp::with(Arc::new(RealFs), FakeTranscoder::failing("Unknown encoder"));
    converter::start(&app.ctx, cfg("mp3_320"), Some(vec![src.clone()]))
        .await
        .unwrap();
    let p = &app.events.of("converterProgress")[0]["status"];
    assert_eq!(p["state"], "failed");
    assert!(p["error"].as_str().unwrap().contains("Unknown encoder"), "{p}");
    assert_eq!(list_names(d.path()), ["a.wav"], "no output, no temporary");
    assert!(app.library.calls().is_empty());
}

// One thread: the spawned job can't run (and finish) before `stop`, so the Stop really comes first
#[tokio::test(flavor = "current_thread")]
async fn stop_before_start_converts_nothing_and_says_stopped() {
    let d = TestDir::new("conv_stop");
    let src = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let h = converter::start(&app.ctx, cfg("flac"), Some(vec![src]));
    converter::stop(&app.ctx);
    h.await.unwrap();
    assert_eq!(app.events.actions(), ["converterStart", "converterDone"]);
    assert_eq!(app.events.of("converterDone")[0]["stopped"], true);
    assert_eq!(list_names(d.path()), ["a.wav"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_start_stops_the_running_batch() {
    let d = TestDir::new("conv_restart");
    let src = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let first = converter::start(&app.ctx, cfg("flac"), Some(vec![src.clone()]));
    let second = converter::start(&app.ctx, cfg("mp3_320"), Some(vec![src]));
    first.await.unwrap();
    second.await.unwrap();
    let done = app.events.of("converterDone");
    assert_eq!(done.len(), 2);
    assert_eq!(done[0]["stopped"], true, "the first run was stopped by the second");
    assert_eq!(done[1]["stopped"], false);
    assert!(d.join("a.mp3").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn same_stem_inputs_get_distinct_outputs() {
    // R-008: a.flac and a.wav both map to a.mp3
    let d = TestDir::new("conv_claims");
    let files = vec![touch(&d.join("a.flac")), touch(&d.join("a.wav"))];
    let app = TestApp::new();
    converter::start(&app.ctx, cfg("mp3_320"), Some(files)).await.unwrap();
    let mut outs: Vec<String> = app
        .events
        .of("converterProgress")
        .iter()
        .map(|p| p["status"]["outputPath"].as_str().unwrap().to_string())
        .collect();
    outs.sort();
    outs.dedup();
    assert_eq!(outs.len(), 2, "{outs:?}");
    assert!(d.join("a.mp3").exists() && d.join("a (converted).mp3").exists());
}

#[test]
fn existing_output_is_kept_unless_overwrite() {
    let d = TestDir::new("conv_existing");
    let src = touch(&d.join("a.wav"));
    fs::write(d.join("a.mp3"), b"mine").unwrap();
    let app = TestApp::new();
    let (out, _) = converter::convert_file(&app.ctx, &src, &cfg("mp3_320"), None, None).unwrap();
    assert_eq!(out, d.join("a (converted).mp3"));
    assert_eq!(fs::read(d.join("a.mp3")).unwrap(), b"mine");
    let over = ConverterConfig {
        overwrite: true,
        ..cfg("mp3_320")
    };
    let (out, _) = converter::convert_file(&app.ctx, &src, &over, None, None).unwrap();
    assert_eq!(out, d.join("a.mp3"));
    assert_eq!(fs::read(&out).unwrap(), b"fake audio");
}

#[test]
fn skip_same_format_touches_nothing() {
    let d = TestDir::new("conv_skip");
    let src = touch(&d.join("a.MP3"));
    let app = TestApp::new();
    let c = ConverterConfig {
        skip_same_format: true,
        ..cfg("mp3_192")
    };
    assert_eq!(
        converter::convert_file(&app.ctx, &src, &c, None, None).unwrap(),
        (src, true)
    );
    assert!(app.media.calls().is_empty());
}

#[test]
fn delete_original_happens_only_after_a_complete_output() {
    let d = TestDir::new("conv_delete");
    let src = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let c = ConverterConfig {
        original_action: "delete".into(),
        ..cfg("flac")
    };
    let (out, _) = converter::convert_file(&app.ctx, &src, &c, None, None).unwrap();
    assert!(!src.exists() && out.exists());
    assert_eq!(
        app.library.calls(),
        [format!("moved {} -> {} keep=false", src.display(), out.display())]
    );

    // Failed encode: the original stays
    let src = touch(&d.join("b.wav"));
    let failing = TestApp::with(Arc::new(RealFs), FakeTranscoder::failing("boom"));
    assert!(converter::convert_file(&failing.ctx, &src, &c, None, None).is_err());
    assert!(src.exists());
}

#[test]
fn delete_refused_by_the_disk_keeps_both_files() {
    let d = TestDir::new("conv_delete_fault");
    let src = touch(&d.join("a.wav"));
    let app = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(
        Op::RemoveFile,
        1,
        ErrorKind::PermissionDenied,
    )));
    let c = ConverterConfig {
        original_action: "delete".into(),
        ..cfg("flac")
    };
    assert!(converter::convert_file(&app.ctx, &src, &c, None, None).is_err());
    assert_eq!(fs::read(&src).unwrap(), b"source audio");
    assert!(d.join("a.flac").exists(), "the finished output is kept");
}

#[test]
fn output_folder_keeps_the_subfolder_structure_when_asked() {
    let d = TestDir::new("conv_outdir");
    fs::create_dir_all(d.join("in/sub")).unwrap();
    let src = touch(&d.join("in/sub/a.wav"));
    let app = TestApp::new();
    let c = ConverterConfig {
        out_dir: Some(d.join("out")),
        keep_subfolders: true,
        ..cfg("flac")
    };
    let (out, _) = converter::convert_file(&app.ctx, &src, &c, Some(&d.join("in")), None).unwrap();
    assert_eq!(out, d.join("out/sub/a.flac"));
    let flat = ConverterConfig {
        keep_subfolders: false,
        ..c
    };
    let (out, _) = converter::convert_file(&app.ctx, &src, &flat, Some(&d.join("in")), None).unwrap();
    assert_eq!(out, d.join("out/a.flac"));
}

#[test]
fn unknown_preset_is_an_error_before_touching_anything() {
    let d = TestDir::new("conv_unknown");
    let src = touch(&d.join("a.wav"));
    let app = TestApp::new();
    assert!(converter::convert_file(&app.ctx, &src, &cfg("nope"), None, None).is_err());
    assert_eq!(list_names(d.path()), ["a.wav"]);
}
