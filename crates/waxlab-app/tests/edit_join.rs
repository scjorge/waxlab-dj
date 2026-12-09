//! Join clips (spec `docs/specs/edit-join-clips.md`): each acceptance criterion and failure case
//! of the render, with `FakeTranscoder` and with the real ffmpeg.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use waxlab_app::edit::{self, JoinRequest, Projects, Watch};
use waxlab_app::testing::TestApp;
use waxlab_fs::RealFs;
use waxlab_media::FakeTranscoder;
use waxlab_test_support::{list_names, Fixture, Format, TestDir};

fn touch(p: &Path) -> PathBuf {
    fs::write(p, b"audio").unwrap();
    p.to_path_buf()
}

fn clip(path: &Path, start: f64) -> Value {
    json!({
        "path": path, "timelineStart": start, "trimStart": 0.0, "trimEnd": 1.0,
        "fadeIn": 0.0, "fadeOut": 0.0, "gainDb": 0.0, "pan": 0.0
    })
}

fn join(name: &str, clips: Vec<Value>) -> JoinRequest {
    serde_json::from_value(json!({ "joinId": "j1", "name": name, "clips": clips })).unwrap()
}

fn run(app: &TestApp, req: &JoinRequest, dir: &Path) -> Value {
    let done = edit::join_into(&app.ctx, req, dir, &Watch::none());
    assert_eq!(done["action"], "editJoinDone", "{done}");
    assert_eq!(done["joinId"], "j1", "{done}");
    done["outcome"].clone()
}

fn args(app: &TestApp) -> String {
    app.media.calls()[0].0.join(" ")
}

#[test]
fn clips_apart_render_from_the_first_start_with_the_gap_as_silence() {
    let d = TestDir::new("join_gap");
    let a = touch(&d.join("a.wav"));
    let b = touch(&d.join("b.wav"));
    let out = d.join("audio");
    let app = TestApp::new();
    // Panned by the track: the pan stays the track's, never baked
    let mut second = clip(&b, 7.0);
    second["pan"] = json!(-1.0);
    let r = run(&app, &join("Intro.mp3", vec![clip(&a, 5.0), second]), &out);
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(
        PathBuf::from(r["outputPath"].as_str().unwrap()),
        out.join("Intro (joined).wav")
    );
    assert_eq!(list_names(&out), ["Intro (joined).wav"]);
    let cmd = args(&app);
    // The first clip starts the file, the second 2 s later: the gap between them is silence
    assert!(!cmd.contains("adelay=5000"), "{cmd}");
    assert!(cmd.contains("adelay=2000|2000"), "{cmd}");
    assert!(cmd.contains("amix=inputs=2"), "{cmd}");
    assert!(!cmd.contains("pan=stereo"), "{cmd}");
    // Lossless: 32-bit float WAV
    assert!(cmd.contains("pcm_f32le"), "{cmd}");
    // The sources are only read
    assert_eq!(fs::read(&a).unwrap(), b"audio");
}

#[test]
fn the_sound_sent_is_the_sound_rendered() {
    let d = TestDir::new("join_baked");
    let a = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let mut loud = clip(&a, 0.0);
    loud["gainDb"] = json!(6.0);
    loud["fadeOut"] = json!(0.5);
    let r = run(&app, &join("a", vec![loud, clip(&a, 1.0)]), d.path());
    assert_eq!(r["status"], "ok", "{r}");
    let cmd = args(&app);
    assert!(cmd.contains("volume=6.00dB"), "{cmd}");
    assert!(cmd.contains("afade=t=out"), "{cmd}");
}

#[test]
fn a_taken_name_is_never_overwritten() {
    let d = TestDir::new("join_taken");
    let a = touch(&d.join("a.wav"));
    let out = d.join("audio");
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("a (joined).wav"), b"mine").unwrap();
    let app = TestApp::new();
    let r = run(&app, &join("a.wav", vec![clip(&a, 0.0), clip(&a, 1.0)]), &out);
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(
        PathBuf::from(r["outputPath"].as_str().unwrap()),
        out.join("a (joined) (copy).wav")
    );
    assert_eq!(fs::read(out.join("a (joined).wav")).unwrap(), b"mine");
}

#[test]
fn a_missing_source_renders_nothing_and_names_the_file() {
    let d = TestDir::new("join_missing");
    let a = touch(&d.join("a.wav"));
    let gone = d.join("gone.wav");
    let out = d.join("audio");
    let app = TestApp::new();
    let r = run(&app, &join("a", vec![clip(&a, 0.0), clip(&gone, 1.0)]), &out);
    assert_eq!(r["status"], "error", "{r}");
    assert_eq!(r["code"], "fs.notFound", "{r}");
    assert!(r["params"]["path"].as_str().unwrap().ends_with("gone.wav"), "{r}");
    assert!(app.media.calls().is_empty());
    assert!(!out.exists());
}

#[test]
fn a_single_clip_is_not_joined() {
    let d = TestDir::new("join_single");
    let a = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let r = run(&app, &join("a", vec![clip(&a, 0.0)]), &d.join("audio"));
    assert_eq!(r["status"], "error", "{r}");
    assert!(app.media.calls().is_empty());
}

#[test]
fn ffmpeg_failing_leaves_no_file() {
    let d = TestDir::new("join_fail");
    let a = touch(&d.join("a.wav"));
    let out = d.join("audio");
    let media = FakeTranscoder {
        fail_call: Some(0),
        ..FakeTranscoder::default()
    };
    let app = TestApp::with(Arc::new(RealFs), media);
    let r = run(&app, &join("a", vec![clip(&a, 0.0), clip(&a, 1.0)]), &out);
    assert_eq!(r["status"], "error", "{r}");
    assert!(r["error"].as_str().unwrap().contains("No space left"), "{r}");
    assert!(list_names(&out).is_empty(), "no partial file");
}

#[test]
fn a_stopped_join_leaves_no_file() {
    let d = TestDir::new("join_stop");
    let a = touch(&d.join("a.wav"));
    let out = d.join("audio");
    let stop = Arc::new(AtomicBool::new(false));
    let media = FakeTranscoder {
        stop_at_call: Some((0, stop.clone())),
        ..FakeTranscoder::default()
    };
    let app = TestApp::with(Arc::new(RealFs), media);
    let cancel = || stop.load(Ordering::SeqCst);
    let watch = Watch {
        cancel: &cancel,
        progress: &|_| {},
    };
    let done = edit::join_into(&app.ctx, &join("a", vec![clip(&a, 0.0), clip(&a, 1.0)]), &out, &watch);
    assert_eq!(done["outcome"]["status"], "cancelled", "{done}");
    assert!(list_names(&out).is_empty(), "no partial file");
}

#[test]
fn a_project_keeps_its_joined_clips_in_its_audio_folder() {
    let d = TestDir::new("join_project");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, d.join("edit_projects")).unwrap();
    assert_eq!(
        projects.audio_dir("p1").unwrap(),
        d.join("edit_projects").join("p1").join("audio")
    );
    assert!(projects.audio_dir("../p1").is_err());
}

#[tokio::test]
async fn a_join_job_with_an_invalid_project_writes_nothing_and_reports_its_id() {
    let d = TestDir::new("join_job");
    let a = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let mut req = join("a", vec![clip(&a, 0.0), clip(&a, 1.0)]);
    req.project_id = Some("../outside".to_string());
    // An invalid project id is refused before anything is written
    edit::start_join(&app.ctx, req).await.unwrap();
    let done = app.events.of("editJoinDone");
    assert_eq!(done.len(), 1, "{done:?}");
    assert_eq!(done[0]["joinId"], "j1");
    assert_eq!(done[0]["outcome"]["status"], "error");
    assert!(app.media.calls().is_empty());
}

/// The loudest sample between `from` and `to` seconds of a file, in dBFS (ffmpeg's volumedetect)
fn max_volume(path: &Path, from: f64, to: f64) -> f64 {
    let ff = waxlab_media::ffmpeg().unwrap();
    let mut cmd = waxlab_media::command(ff);
    cmd.arg("-hide_banner")
        .arg("-i")
        .arg(path)
        .arg("-af")
        .arg(format!("atrim=start={from}:end={to},volumedetect"))
        .arg("-f")
        .arg("null")
        .arg("-");
    let out = waxlab_media::output_with_timeout(&mut cmd, std::time::Duration::from_secs(30)).unwrap();
    let text = String::from_utf8_lossy(&out.stderr).to_string();
    text.split("max_volume: ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .map(|v| {
            if v == "-inf" {
                f64::NEG_INFINITY
            } else {
                v.parse().unwrap()
            }
        })
        .unwrap_or_else(|| panic!("no max_volume in {text}"))
}

#[test]
fn real_ffmpeg_joins_two_clips_with_the_gap_silent() {
    let d = TestDir::new("join_real");
    let Some(src) = Fixture::new(Format::Wav).seconds(1.0).write(d.path()) else {
        return;
    };
    let app = TestApp::real_media();
    let out = d.join("audio");
    // 1 s of sound at 10 s, 1 s of silence, 1 s of sound
    let r = run(&app, &join("tone", vec![clip(&src, 10.0), clip(&src, 12.0)]), &out);
    assert_eq!(r["status"], "ok", "{r}");
    let file = PathBuf::from(r["outputPath"].as_str().unwrap());
    let probe = app.ctx.media.probe(&file).unwrap();
    let secs = probe.duration_ms.unwrap() as f64 / 1000.0;
    assert!((secs - 3.0).abs() < 0.05, "{secs}");
    assert_eq!(probe.depth, Some(waxlab_media::SampleDepth::Float));
    assert!(max_volume(&file, 0.2, 0.8) > -30.0);
    assert!(max_volume(&file, 1.2, 1.8) < -80.0, "the gap is silence");
    assert!(max_volume(&file, 2.2, 2.8) > -30.0);
}
