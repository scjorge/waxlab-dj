//! Edit export options (spec `docs/specs/edit-export-options.md`): each acceptance criterion and
//! failure case, with `FakeTranscoder` and with the real ffmpeg.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use waxlab_app::edit::{self, ExportRequest, MixdownRequest, Watch};
use waxlab_app::testing::TestApp;
use waxlab_fs::RealFs;
use waxlab_media::FakeTranscoder;
use waxlab_test_support::{list_names, Fixture, Format, TestDir};

fn touch(p: &Path) -> PathBuf {
    fs::write(p, b"audio").unwrap();
    p.to_path_buf()
}

fn clip(path: &Path, start: f64, track: &str) -> Value {
    json!({
        "path": path, "timelineStart": start, "trimStart": 0.0, "trimEnd": 2.0,
        "fadeIn": 0.0, "fadeOut": 0.0, "gainDb": 0.0, "pan": 0.0,
        "trackId": track, "trackName": track
    })
}

fn mix(clips: Vec<Value>, dir: &Path, options: Value, extra: Value) -> MixdownRequest {
    let mut req = json!({ "clips": clips, "options": options, "outputDir": dir, "outputName": "mix" });
    if let (Some(r), Some(e)) = (req.as_object_mut(), extra.as_object()) {
        r.extend(e.clone());
    }
    serde_json::from_value(req).unwrap()
}

fn export_req(path: &Path, options: Value) -> ExportRequest {
    serde_json::from_value(json!({
        "path": path, "startSec": 0.0, "endSec": 2.0, "fadeInSec": 0.0, "fadeOutSec": 0.0,
        "gainDb": 0.0, "options": options, "overwrite": false
    }))
    .unwrap()
}

fn args(app: &TestApp, call: usize) -> String {
    app.media.calls()[call].0.join(" ")
}

fn paths(v: &Value) -> Vec<PathBuf> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| PathBuf::from(p.as_str().unwrap()))
        .collect()
}

#[test]
fn the_chosen_encoding_rate_and_channels_reach_the_encoder() {
    let d = TestDir::new("edit_opts_args");
    let a = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let opts = json!({ "format": "mp3", "vbrQuality": 2, "sampleRate": 96000, "mono": true, "dither": true });
    let r = edit::mixdown(&app.ctx, &mix(vec![clip(&a, 0.0, "A")], d.path(), opts, json!({})));
    assert_eq!(r["status"], "ok", "{r}");
    // MP3 can't take 96 kHz: fitted, and reported
    assert_eq!(r["sampleRate"], 48000);
    let joined = args(&app, 0);
    assert!(
        joined.contains("-c:a libmp3lame -id3v2_version 3 -q:a 2 -ar 48000 -ac 1"),
        "{joined}"
    );
    assert!(!joined.contains("-b:a"), "{joined}");
    // Dither on a lossy format is ignored
    assert!(!joined.contains("dither_method"), "{joined}");
}

#[test]
fn the_source_rate_is_the_default_and_dither_applies_only_to_16_bit() {
    let d = TestDir::new("edit_opts_dither");
    let a = touch(&d.join("a.wav"));
    let mut media = FakeTranscoder::default();
    media.probe.sample_rate = Some(88_200);
    let app = TestApp::with(Arc::new(RealFs), media);
    let run = |opts: Value| edit::mixdown(&app.ctx, &mix(vec![clip(&a, 0.0, "A")], d.path(), opts, json!({})));
    let r = run(json!({ "format": "wav", "bitDepth": "16", "dither": true }));
    assert_eq!(r["sampleRate"], 88200, "{r}");
    let joined = args(&app, 0);
    assert!(
        joined.contains("aresample=88200,aresample=osf=s16:dither_method=triangular"),
        "{joined}"
    );
    assert!(joined.contains("-c:a pcm_s16le -ar 88200"), "{joined}");
    run(json!({ "format": "wav", "bitDepth": "f32", "dither": true }));
    assert!(!args(&app, 1).contains("dither_method"), "float: no dither");
    run(json!({ "format": "flac", "bitDepth": "16", "dither": true, "compression": 5 }));
    let joined = args(&app, 2);
    assert!(joined.contains("dither_method=triangular"), "{joined}");
    assert!(joined.contains("-compression_level 5 -sample_fmt s16"), "{joined}");
}

#[test]
fn loudness_is_measured_then_applied_and_the_measuring_temporary_goes() {
    let d = TestDir::new("edit_opts_loud");
    let a = touch(&d.join("a.wav"));
    let out = d.join("out");
    let app = TestApp::new();
    let opts = json!({ "format": "flac", "normalize": { "mode": "loudness", "lufs": -14.0, "ceiling": -1.0 } });
    let r = edit::mixdown(&app.ctx, &mix(vec![clip(&a, 0.0, "A")], &out, opts, json!({})));
    assert_eq!(r["status"], "ok", "{r}");
    let calls = app.media.calls();
    assert_eq!(calls.len(), 2, "measure pass, then the encode");
    assert!(args(&app, 0).contains("-c:a pcm_f32le"), "{}", args(&app, 0));
    // The fake measures -20 LUFS: +6 dB, and its peak stays under the ceiling (no limiter)
    let second = args(&app, 1);
    assert!(second.contains("volume=6.000dB"), "{second}");
    assert!(!second.contains("alimiter"), "{second}");
    assert_eq!(list_names(&out), ["mix.flac"], "no temporary left");

    // Mono is measured as written (a downmix is quieter than the stereo mix)
    let opts = json!({ "format": "wav", "mono": true, "normalize": { "mode": "peak", "db": -1.0 } });
    edit::mixdown(&app.ctx, &mix(vec![clip(&a, 0.0, "A")], &out, opts, json!({})));
    assert!(
        args(&app, 2).contains("-c:a pcm_f32le -ar 44100 -ac 1"),
        "{}",
        args(&app, 2)
    );
}

#[test]
fn track_files_go_to_a_merged_folder_and_overwrite_nothing() {
    let d = TestDir::new("edit_opts_tracks");
    let a = touch(&d.join("a.wav"));
    let b = touch(&d.join("b.wav"));
    let c = touch(&d.join("c.wav"));
    let out = d.join("out");
    fs::create_dir_all(out.join("mix")).unwrap();
    fs::write(out.join("mix").join("Drums.wav"), b"mine").unwrap();
    fs::write(out.join("mix").join("notes.txt"), b"mine").unwrap();
    let app = TestApp::new();
    let clips = vec![
        clip(&a, 0.0, "Drums"),
        clip(&b, 1.0, "Bass"),
        clip(&a, 3.0, "Drums"),
        // Outside the loop region: no file for this track
        clip(&c, 20.0, "Pads"),
    ];
    let extra = json!({ "targets": "both", "range": { "startSec": 0.5, "endSec": 4.0 } });
    let r = edit::mixdown(&app.ctx, &mix(clips, &out, json!({ "format": "wav" }), extra));
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(PathBuf::from(r["outputPath"].as_str().unwrap()), out.join("mix.wav"));
    assert_eq!(
        paths(&r["files"]),
        [
            out.join("mix.wav"),
            out.join("mix").join("Drums (copy).wav"),
            out.join("mix").join("Bass.wav"),
        ]
    );
    assert_eq!(fs::read(out.join("mix").join("Drums.wav")).unwrap(), b"mine");
    assert_eq!(fs::read(out.join("mix").join("notes.txt")).unwrap(), b"mine");
    // The master has every track, cut to the region; the drums file has only its two clips
    assert!(args(&app, 0).contains("amix=inputs=4"), "{}", args(&app, 0));
    assert!(
        args(&app, 0).contains("atrim=start=0.5000:end=4.0000"),
        "{}",
        args(&app, 0)
    );
    assert!(args(&app, 1).contains("amix=inputs=2"), "{}", args(&app, 1));
    assert!(!args(&app, 2).contains("amix"), "{}", args(&app, 2));
}

#[test]
fn tracks_only_reports_the_folder_and_names_go_through_sanitize() {
    let d = TestDir::new("edit_opts_names");
    let a = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let clips = vec![clip(&a, 0.0, "CON"), clip(&a, 0.0, "a/b:c")];
    let r = edit::mixdown(
        &app.ctx,
        &mix(
            clips,
            d.path(),
            json!({ "format": "wav" }),
            json!({ "targets": "tracks" }),
        ),
    );
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(PathBuf::from(r["outputPath"].as_str().unwrap()), d.join("mix"));
    assert_eq!(list_names(&d.join("mix")), ["_CON.wav", "a_b_c.wav"]);
}

#[test]
fn a_failure_midway_keeps_and_reports_the_finished_files_and_leaves_no_partial() {
    let d = TestDir::new("edit_opts_fail");
    let a = touch(&d.join("a.wav"));
    let out = d.join("out");
    let media = FakeTranscoder {
        fail_call: Some(1),
        ..FakeTranscoder::default()
    };
    let app = TestApp::with(Arc::new(RealFs), media);
    let clips = vec![clip(&a, 0.0, "Drums"), clip(&a, 0.0, "Bass")];
    let r = edit::mixdown(
        &app.ctx,
        &mix(clips, &out, json!({ "format": "wav" }), json!({ "targets": "both" })),
    );
    assert_eq!(r["status"], "error", "{r}");
    assert!(r["error"].as_str().unwrap().contains("No space left"), "{r}");
    assert_eq!(paths(&r["files"]), [out.join("mix.wav")]);
    assert_eq!(list_names(&out), ["mix", "mix.wav"]);
    assert!(list_names(&out.join("mix")).is_empty(), "no partial track file");
}

#[test]
fn a_stop_midway_drops_the_file_being_written_and_keeps_the_finished_ones() {
    let d = TestDir::new("edit_opts_stop");
    let a = touch(&d.join("a.wav"));
    let out = d.join("out");
    let stop = Arc::new(AtomicBool::new(false));
    let media = FakeTranscoder {
        stop_at_call: Some((2, stop.clone())),
        ..FakeTranscoder::default()
    };
    let app = TestApp::with(Arc::new(RealFs), media);
    let clips = vec![clip(&a, 0.0, "Drums"), clip(&a, 0.0, "Bass"), clip(&a, 0.0, "Keys")];
    let cancel = || stop.load(Ordering::SeqCst);
    let watch = Watch {
        cancel: &cancel,
        progress: &|_| {},
    };
    let req = mix(clips, &out, json!({ "format": "wav" }), json!({ "targets": "tracks" }));
    let r = edit::mixdown_with(&app.ctx, &req, &watch);
    assert_eq!(r["status"], "cancelled", "{r}");
    assert_eq!(
        paths(&r["files"]),
        [out.join("mix").join("Drums.wav"), out.join("mix").join("Bass.wav")]
    );
    assert_eq!(list_names(&out.join("mix")), ["Bass.wav", "Drums.wav"]);
    assert_eq!(app.media.calls().len(), 3, "nothing starts after the stop");
}

#[test]
fn a_stopped_normalized_export_leaves_neither_the_output_nor_the_measuring_temporary() {
    let d = TestDir::new("edit_opts_stop_loud");
    let src = touch(&d.join("song.wav"));
    let stop = Arc::new(AtomicBool::new(false));
    let media = FakeTranscoder {
        stop_at_call: Some((1, stop.clone())),
        ..FakeTranscoder::default()
    };
    let app = TestApp::with(Arc::new(RealFs), media);
    let cancel = || stop.load(Ordering::SeqCst);
    let watch = Watch {
        cancel: &cancel,
        progress: &|_| {},
    };
    let opts = json!({ "format": "wav", "normalize": { "mode": "peak", "db": -1.0 } });
    let r = edit::export_with(&app.ctx, &export_req(&src, opts), &watch);
    assert_eq!(r["status"], "cancelled", "{r}");
    assert_eq!(list_names(d.path()), ["song.wav"]);
}

#[test]
fn clip_export_takes_the_options_and_writes_the_chosen_tags() {
    let d = TestDir::new("edit_opts_clip");
    let Some(src) = Fixture::new(Format::Wav).seconds(1.0).write(d.path()) else {
        return;
    };
    let app = TestApp::real_media();
    let opts = json!({
        "format": "flac", "bitDepth": "24", "sampleRate": 44100,
        "tags": { "title": "My edit", "bpm": "128", "key": "8A", "artist": " " }
    });
    let r = edit::export(&app.ctx, &export_req(&src, opts));
    assert_eq!(r["status"], "ok", "{r}");
    let out = PathBuf::from(r["outputPath"].as_str().unwrap());
    assert_eq!(out, d.join("sine (edit).flac"));
    let tag = waxlab_tag::Tag::load_file(&out, false).unwrap();
    let tag = tag.tag();
    assert_eq!(
        tag.get_field(waxlab_tag::Field::Title),
        Some(vec!["My edit".to_string()])
    );
    assert_eq!(tag.get_field(waxlab_tag::Field::BPM), Some(vec!["128".to_string()]));
    assert_eq!(tag.get_field(waxlab_tag::Field::Key), Some(vec!["8A".to_string()]));
    assert_eq!(
        tag.get_field(waxlab_tag::Field::Artist),
        None,
        "blank tags are left out"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_export_job_reports_progress_and_refuses_a_second_one_meanwhile() {
    let d = TestDir::new("edit_opts_job");
    let a = touch(&d.join("a.wav"));
    let app = TestApp::new();
    let req = mix(
        vec![clip(&a, 0.0, "A")],
        d.path(),
        json!({ "format": "wav" }),
        json!({}),
    );
    let first = edit::start_mixdown(&app.ctx, req.clone());
    // The slot is taken when the job begins: a second start is refused at once
    edit::start_mixdown(&app.ctx, req).await.unwrap();
    first.await.unwrap();
    let done = app.events.of("editMixdownDone");
    assert_eq!(done.len(), 2, "{done:?}");
    assert_eq!(done[0]["status"], "error");
    assert_eq!(done[0]["code"], "jobs.busy");
    assert_eq!(done[1]["status"], "ok", "{:?}", done[1]);
    let progress = app.events.of("editRenderProgress");
    assert_eq!(progress.last().unwrap()["progress"], 1.0);
    assert_eq!(list_names(d.path()), ["a.wav", "mix.wav"]);
}

/// Codec name, rate, channels and depth of a file, as ffmpeg reads it back
fn read_back(app: &TestApp, path: &Path) -> (String, Option<u32>, Option<u16>, Option<waxlab_media::SampleDepth>) {
    let ff = waxlab_media::ffmpeg().unwrap();
    let mut cmd = waxlab_media::command(ff);
    cmd.arg("-hide_banner").arg("-i").arg(path);
    let out = waxlab_media::output_with_timeout(&mut cmd, std::time::Duration::from_secs(30)).unwrap();
    let text = String::from_utf8_lossy(&out.stderr).to_string();
    let codec = text
        .split("Audio: ")
        .nth(1)
        .and_then(|r| r.split([' ', ',']).next())
        .unwrap_or_default()
        .to_string();
    let p = app.ctx.media.probe(path).unwrap();
    (codec, p.sample_rate, p.channels, p.depth)
}

#[test]
fn real_ffmpeg_writes_each_format_with_the_chosen_codec_rate_depth_and_channels() {
    use waxlab_media::SampleDepth::{Float, Int};
    let d = TestDir::new("edit_opts_matrix");
    let Some(src) = Fixture::new(Format::Wav).seconds(1.0).write(d.path()) else {
        return;
    };
    let app = TestApp::real_media();
    let cases = [
        (
            json!({ "format": "wav", "bitDepth": "16", "sampleRate": 44100, "mono": true, "dither": true }),
            "pcm_s16le",
            44_100,
            1,
            Some(Int(16)),
        ),
        (
            json!({ "format": "wav", "bitDepth": "24", "sampleRate": 96000 }),
            "pcm_s24le",
            96_000,
            2,
            Some(Int(24)),
        ),
        (
            json!({ "format": "wav", "bitDepth": "f32" }),
            "pcm_f32le",
            48_000,
            2,
            Some(Float),
        ),
        (
            json!({ "format": "aiff", "bitDepth": "24" }),
            "pcm_s24be",
            48_000,
            2,
            Some(Int(24)),
        ),
        (
            json!({ "format": "flac", "bitDepth": "16", "compression": 8 }),
            "flac",
            48_000,
            2,
            Some(Int(16)),
        ),
        (
            json!({ "format": "flac", "bitDepth": "24", "sampleRate": 88200 }),
            "flac",
            88_200,
            2,
            Some(Int(24)),
        ),
        (
            json!({ "format": "mp3", "vbrQuality": 2, "sampleRate": 96000 }),
            "mp3",
            48_000,
            2,
            None,
        ),
        (
            json!({ "format": "mp3", "bitrateKbps": 128, "mono": true }),
            "mp3",
            48_000,
            1,
            None,
        ),
        (
            json!({ "format": "m4a", "bitrateKbps": 192, "sampleRate": 44100 }),
            "aac",
            44_100,
            2,
            None,
        ),
        (
            json!({ "format": "ogg", "vorbisQuality": 5 }),
            "vorbis",
            48_000,
            2,
            None,
        ),
        (
            json!({ "format": "opus", "bitrateKbps": 96, "sampleRate": 44100 }),
            "opus",
            48_000,
            2,
            None,
        ),
    ];
    for (opts, codec, rate, channels, depth) in cases {
        let r = edit::mixdown(
            &app.ctx,
            &mix(vec![clip(&src, 0.0, "A")], d.path(), opts.clone(), json!({})),
        );
        assert_eq!(r["status"], "ok", "{opts}: {r}");
        assert_eq!(r["sampleRate"], rate, "{opts}: the rate shown is the one written");
        let got = read_back(&app, Path::new(r["outputPath"].as_str().unwrap()));
        assert_eq!(got.0, codec, "{opts}");
        assert_eq!((got.1, got.2), (Some(rate), Some(channels)), "{opts}");
        if depth.is_some() {
            assert_eq!(got.3, depth, "{opts}");
        }
    }
}

#[test]
fn real_ffmpeg_loudness_reaches_the_target_and_the_true_peak_stays_under_the_ceiling() {
    let d = TestDir::new("edit_opts_lufs");
    let (Some(low), Some(high)) = (
        Fixture::new(Format::Wav).name("low.wav").seconds(4.0).write(d.path()),
        Fixture::new(Format::Wav)
            .name("high.wav")
            .seconds(4.0)
            .frequency(1500)
            .write(d.path()),
    ) else {
        return;
    };
    let app = TestApp::real_media();
    let measure = |r: &Value| {
        assert_eq!(r["status"], "ok", "{r}");
        app.ctx
            .media
            .measure(Path::new(r["outputPath"].as_str().unwrap()))
            .unwrap()
    };
    let mut long = clip(&low, 0.0, "A");
    long["trimEnd"] = json!(4.0);
    let opts = json!({ "format": "wav", "bitDepth": "24",
        "normalize": { "mode": "loudness", "lufs": -14.0, "ceiling": -1.0 } });
    let level = measure(&edit::mixdown(
        &app.ctx,
        &mix(vec![long.clone()], d.path(), opts, json!({})),
    ));
    let lufs = level.integrated_lufs.unwrap();
    assert!((lufs + 14.0).abs() <= 1.0, "{level:?}");
    assert!(level.true_peak_db.unwrap() <= -1.0, "{level:?}");

    // A mono downmix reaches the target too
    let opts = json!({ "format": "wav", "bitDepth": "24", "mono": true,
        "normalize": { "mode": "loudness", "lufs": -14.0, "ceiling": -1.0 } });
    let level = measure(&edit::mixdown(
        &app.ctx,
        &mix(vec![long.clone()], d.path(), opts, json!({})),
    ));
    assert!((level.integrated_lufs.unwrap() + 14.0).abs() <= 1.0, "mono: {level:?}");

    // Two sines add up to peaks the gain would push past the ceiling: the limiter holds it
    let mut other = clip(&high, 0.0, "B");
    other["trimEnd"] = json!(4.0);
    let opts = json!({ "format": "wav", "bitDepth": "24",
        "normalize": { "mode": "loudness", "lufs": -6.0, "ceiling": -2.0 } });
    let level = measure(&edit::mixdown(
        &app.ctx,
        &mix(vec![long, other], d.path(), opts, json!({})),
    ));
    assert!(level.true_peak_db.unwrap() <= -2.0, "{level:?}");
}
