//! Edit use case (task 3.10) with `FakeTranscoder`: clip export names and filters, mixdown never
//! overwriting, project folders and index, imported audio copies. R-027: a project id can never
//! point outside the projects folder.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use waxlab_app::edit::{self, ExportRequest, MixdownRequest, Normalize, Projects};
use waxlab_app::testing::TestApp;
use waxlab_fs::RealFs;
use waxlab_media::FakeTranscoder;
use waxlab_test_support::{list_names, Fixture, Format, TestDir};

fn touch(p: &Path, data: &[u8]) -> PathBuf {
    fs::write(p, data).unwrap();
    p.to_path_buf()
}

fn export_req(path: &Path, format: &str, overwrite: bool) -> ExportRequest {
    serde_json::from_value(json!({
        "path": path, "startSec": 1.0, "endSec": 11.0, "fadeInSec": 2.0, "fadeOutSec": 0.0,
        "gainDb": 3.0, "options": { "format": format }, "overwrite": overwrite
    }))
    .unwrap()
}

fn clip(path: &Path, start: f64) -> Value {
    json!({
        "path": path, "timelineStart": start, "trimStart": 0.0, "trimEnd": 5.0,
        "fadeIn": 0.0, "fadeOut": 0.0, "gainDb": 0.0, "pan": 0.0
    })
}

fn mix_req(clips: Vec<Value>, dir: &Path, name: &str, format: &str) -> MixdownRequest {
    serde_json::from_value(json!({
        "clips": clips, "options": { "format": format }, "outputDir": dir, "outputName": name
    }))
    .unwrap()
}

#[test]
fn export_names_never_overwrite_unless_asked() {
    let d = TestDir::new("edit_export");
    let src = touch(&d.join("song.mp3"), b"source");
    let app = TestApp::new();
    let r = edit::export(&app.ctx, &export_req(&src, "mp3_320", false));
    assert_eq!(r["action"], "editExportDone");
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(
        PathBuf::from(r["outputPath"].as_str().unwrap()),
        d.join("song (edit).mp3")
    );
    let r = edit::export(&app.ctx, &export_req(&src, "mp3_320", false));
    assert_eq!(
        PathBuf::from(r["outputPath"].as_str().unwrap()),
        d.join("song (edit 2).mp3")
    );
    assert_eq!(fs::read(&src).unwrap(), b"source");

    // Overwrite with the same format replaces the source (through the transcoder's atomic swap)
    let r = edit::export(&app.ctx, &export_req(&src, "mp3_320", true));
    assert_eq!(PathBuf::from(r["outputPath"].as_str().unwrap()), src);

    // The clip window and the filters reach ffmpeg
    let (args, _) = &app.media.calls()[0];
    let joined = args.join(" ");
    assert!(joined.contains("-ss 1.0000 -to 11.0000"), "{joined}");
    assert!(joined.contains("volume=3.00dB,afade=t=in:st=0:d=2.000"), "{joined}");
}

#[test]
fn failed_export_reports_and_leaves_nothing() {
    let d = TestDir::new("edit_export_fail");
    let src = touch(&d.join("song.wav"), b"source");
    let app = TestApp::with(Arc::new(RealFs), FakeTranscoder::failing("boom"));
    let r = edit::export(&app.ctx, &export_req(&src, "flac", false));
    assert_eq!(r["status"], "error");
    assert!(r["error"].as_str().unwrap().contains("boom"), "{r}");
    assert_eq!(list_names(d.path()), ["song.wav"]);
}

#[test]
fn mixdown_creates_the_folder_and_never_overwrites() {
    // R-018
    let d = TestDir::new("edit_mix");
    let a = touch(&d.join("a.wav"), b"a");
    let b = touch(&d.join("b.wav"), b"b");
    let out = d.join("out");
    let app = TestApp::new();
    let r = edit::mixdown(
        &app.ctx,
        &mix_req(vec![clip(&a, 0.0), clip(&b, 2.5)], &out, "my mix", "mp3_320"),
    );
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(list_names(&out), ["my mix.mp3"]);
    fs::write(out.join("my mix.mp3"), b"mine").unwrap();
    let r = edit::mixdown(&app.ctx, &mix_req(vec![clip(&a, 0.0)], &out, "my mix", "mp3_320"));
    assert_eq!(r["status"], "ok");
    assert_eq!(
        fs::read(out.join("my mix.mp3")).unwrap(),
        b"mine",
        "the existing file is kept"
    );
    assert_eq!(list_names(&out).len(), 2);

    let (args, _) = &app.media.calls()[0];
    let joined = args.join(" ");
    assert!(joined.contains("amix=inputs=2"), "{joined}");
    assert!(joined.contains("adelay=2500|2500"), "{joined}");
}

#[test]
fn mixdown_cleans_the_name_and_falls_back_to_wav() {
    let d = TestDir::new("edit_mix_name");
    let a = touch(&d.join("a.wav"), b"a");
    let app = TestApp::new();
    let r = edit::mixdown(&app.ctx, &mix_req(vec![clip(&a, 0.0)], d.path(), "x/y:z?.wav", "nope"));
    assert_eq!(
        PathBuf::from(r["outputPath"].as_str().unwrap()),
        d.join("x_y_z_.wav"),
        "{r}"
    );

    let r = edit::mixdown(&app.ctx, &mix_req(vec![], d.path(), "m", "wav"));
    assert_eq!(r["status"], "error");
    assert_eq!(r["error"], "No active clips to export");
}

#[test]
fn atempo_chains_tempos_outside_its_range() {
    let mut c = String::new();
    edit::append_atempo_chain(&mut c, 3.0);
    assert_eq!(c, "atempo=2.0,atempo=1.50000");
    let mut c = String::from("x");
    edit::append_atempo_chain(&mut c, 0.3);
    assert_eq!(c, "x,atempo=0.5,atempo=0.60000");
}

fn names(list: &Value) -> Vec<String> {
    list["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn projects_create_save_rename_list_and_delete() {
    let d = TestDir::new("edit_projects");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, d.join("edit_projects")).unwrap();
    let created = projects.create("My Set!", true).unwrap();
    let mut project = created["project"].clone();
    let id = project["id"].as_str().unwrap().to_string();
    assert!(id.starts_with("my_set_"), "{id}");
    assert!(d.join("edit_projects").join(&id).join("audio").is_dir());
    assert_eq!(project["tracks"].as_array().unwrap().len(), 2);

    project["clips"] = json!([{ "id": "c1" }]);
    let saved = projects.save(project).unwrap();
    assert_eq!(saved["action"], "editProjectSaved");
    assert_eq!(projects.load(&id).unwrap()["project"]["clips"][0]["id"], "c1");

    let list = projects.rename(&id, "  Renamed ").unwrap();
    assert_eq!(names(&list), ["Renamed"]);
    assert_eq!(list["projects"][0]["clipCount"], 1);
    // Blank name: nothing changes
    assert_eq!(names(&projects.rename(&id, "  ").unwrap()), ["Renamed"]);

    let list = projects.delete(&id).unwrap();
    assert!(names(&list).is_empty());
    let left = list_names(&d.join("edit_projects"));
    assert!(
        left.iter().all(|n| n.starts_with("index.db")),
        "only the index is left: {left:?}"
    );
}

#[test]
fn the_list_follows_the_folders() {
    let d = TestDir::new("edit_projects_sync");
    let root = d.join("edit_projects");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, root.clone()).unwrap();
    // A project folder the index doesn't know (copied in by hand, old version)
    fs::create_dir(root.join("old")).unwrap();
    fs::write(
        root.join("old/project.json"),
        r#"{"id":"old","name":"Old","tracks":[],"clips":[]}"#,
    )
    .unwrap();
    assert_eq!(names(&projects.list().unwrap()), ["Old"]);
    // Its folder removed by hand: gone from the list
    fs::remove_dir_all(root.join("old")).unwrap();
    assert!(names(&projects.list().unwrap()).is_empty());
}

#[test]
fn imported_audio_is_copied_once_and_name_clashes_get_a_suffix() {
    let d = TestDir::new("edit_import");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, d.join("edit_projects")).unwrap();
    let id = projects.create("p", true).unwrap()["project"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let audio = d.join("edit_projects").join(&id).join("audio");
    fs::create_dir(d.join("music")).unwrap();
    let a = touch(&d.join("music/a.wav"), b"first");

    let r = projects.import_audio(&id, &a, true).unwrap();
    assert_eq!(PathBuf::from(r["path"].as_str().unwrap()), audio.join("a.wav"));
    assert_eq!(r["originalPath"], a.to_string_lossy().as_ref());
    // Same file again: reused
    let r = projects.import_audio(&id, &a, true).unwrap();
    assert_eq!(PathBuf::from(r["path"].as_str().unwrap()), audio.join("a.wav"));
    // Another a.wav (different size): its own copy, the first untouched
    fs::create_dir(d.join("other")).unwrap();
    let b = touch(&d.join("other/a.wav"), b"second file");
    let r = projects.import_audio(&id, &b, true).unwrap();
    assert_eq!(PathBuf::from(r["path"].as_str().unwrap()), audio.join("a_1.wav"));
    assert_eq!(fs::read(audio.join("a.wav")).unwrap(), b"first");
    // Without copying: the original path
    let r = projects.import_audio(&id, &a, false).unwrap();
    assert_eq!(PathBuf::from(r["path"].as_str().unwrap()), a);
    assert_eq!(fs::read(&a).unwrap(), b"first");
}

#[test]
fn r027_a_project_id_never_reaches_outside_the_projects_folder() {
    let d = TestDir::new("edit_r027");
    let root = d.join("data").join("edit_projects");
    fs::create_dir_all(&root).unwrap();
    let settings = touch(&d.join("data").join("settings.json"), b"{}");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, root.clone()).unwrap();
    for id in ["..", ".", "", "../data", "x/../..", "..\\data", "C:\\x"] {
        assert!(projects.delete(id).is_err(), "delete {id:?}");
        assert!(projects.load(id).is_err(), "load {id:?}");
        assert!(projects.save(json!({ "id": id, "name": "x" })).is_err(), "save {id:?}");
        assert!(projects.import_audio(id, &settings, true).is_err(), "import {id:?}");
    }
    assert_eq!(fs::read(&settings).unwrap(), b"{}", "the data folder is intact");
    assert!(root.is_dir());
    assert_eq!(list_names(&d.join("data")), ["edit_projects", "settings.json"]);
}

#[test]
fn mixdown_builds_each_clip_effect_into_the_filter_chain() {
    let d = TestDir::new("edit_mix_fx");
    let a = touch(&d.join("a.wav"), b"a");
    let b = touch(&d.join("b.wav"), b"b");
    let c = touch(&d.join("c.wav"), b"c");
    let mut fx = clip(&a, 0.0);
    for (k, v) in [
        ("pitchSemitones", json!(3)),
        ("tempoRatio", json!(1.25)),
        ("hpfHz", json!(120.0)),
        ("lpfHz", json!(9000.0)),
        ("eqLowDb", json!(-3.0)),
        ("eqMidDb", json!(2.0)),
        ("eqHighDb", json!(1.5)),
        ("comp", json!(true)),
        ("delayMix", json!(0.4)),
        ("reverbMix", json!(0.3)),
        ("normalize", json!(true)),
        ("gainDb", json!(-2.0)),
        ("pan", json!(-0.5)),
        ("fadeIn", json!(0.5)),
        ("fadeOut", json!(1.0)),
    ] {
        fx[k] = v;
    }
    // Tempo without keeping the pitch: a resample; pitch without keeping the tempo: both
    let mut varispeed = clip(&b, 1.0);
    varispeed["tempoRatio"] = json!(0.8);
    varispeed["preservePitch"] = json!(false);
    let mut pitch_only = clip(&c, 2.0);
    pitch_only["pitchSemitones"] = json!(-2);
    pitch_only["preservePitch"] = json!(false);
    let app = TestApp::new();
    let r = edit::mixdown(
        &app.ctx,
        &mix_req(vec![fx, varispeed, pitch_only], d.path(), "fx", "wav"),
    );
    assert_eq!(r["status"], "ok", "{r}");
    let (args, _) = &app.media.calls()[0];
    let joined = args.join(" ");
    for part in [
        "asetrate=44100*1.189207",
        "atempo=",
        "highpass=f=120.0",
        "lowpass=f=9000.0",
        "bass=g=-3.00",
        "equalizer=f=1000",
        "treble=g=1.50",
        "acompressor=",
        "aecho=0.85:0.8:250",
        "aecho=0.85:0.88:55|115|205",
        "loudnorm=I=-14.0",
        "volume=-2.00dB",
        "pan=stereo|c0=c0+0.70711*c1|c1=0.70711*c1",
        "afade=t=in:st=0:d=0.500",
        "afade=t=out:st=3.000:d=1.000",
        "asetrate=44100*0.80000",
        "asetrate=44100*0.890899",
        "amix=inputs=3",
    ] {
        assert!(joined.contains(part), "{part} missing from {joined}");
    }
}

#[test]
fn the_editor_loads_tags_and_analyzes_a_clip_key_without_writing() {
    let d = TestDir::new("edit_load");
    let Some(song) = Fixture::new(Format::Flac)
        .name("song.flac")
        .seconds(4.0)
        .tag("title", "Loaded")
        .write(d.path())
    else {
        return; // no ffmpeg on this machine
    };
    let before = fs::read(&song).unwrap();
    let r = edit::load(&song);
    assert_eq!(r["action"], "editLoaded");
    assert_eq!(r["meta"]["tags"]["TITLE"][0], "Loaded", "{r}");
    let k = edit::analyze_key(&song, "clip-1");
    assert_eq!(k["action"], "editKeyAnalyzed");
    assert_eq!(k["clipId"], "clip-1");
    assert!(k["error"].is_null() || k["error"].is_string(), "{k}");
    assert_eq!(fs::read(&song).unwrap(), before, "a dry run writes nothing");
    let missing = edit::load(&d.join("gone.flac"));
    assert!(missing["meta"].is_null());
}

const LOUDNESS: Normalize = Normalize::Loudness {
    lufs: -14.0,
    ceiling: -1.0,
};

fn fake_at_rate(rate: u32) -> FakeTranscoder {
    let mut media = FakeTranscoder::default();
    media.probe.sample_rate = Some(rate);
    media
}

fn joined_args(app: &TestApp, call: usize) -> String {
    app.media.calls()[call].0.join(" ")
}

#[test]
fn an_export_with_every_edit_name_taken_replaces_none_of_them() {
    // Bug: once "(edit)" to "(edit 999)" all existed, the export overwrote "(edit)"
    let d = TestDir::new("edit_export_full");
    let src = touch(&d.join("song.mp3"), b"source");
    touch(&d.join("song (edit).mp3"), b"mine");
    for i in 2..1000 {
        touch(&d.join(format!("song (edit {i}).mp3")), b"mine");
    }
    let app = TestApp::new();
    let r = edit::export(&app.ctx, &export_req(&src, "mp3_320", false));
    assert_eq!(r["status"], "error", "{r}");
    assert_eq!(fs::read(d.join("song (edit).mp3")).unwrap(), b"mine");
    assert!(app.media.calls().is_empty(), "nothing was encoded");
}

#[test]
fn overwriting_in_place_compares_formats_not_extension_spellings() {
    // Bug: "song.aif" exported as AIFF with overwrite made "song (edit).aiff"
    let d = TestDir::new("edit_export_aif");
    let src = touch(&d.join("song.aif"), b"source");
    let app = TestApp::new();
    let r = edit::export(&app.ctx, &export_req(&src, "aiff", true));
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(PathBuf::from(r["outputPath"].as_str().unwrap()), src);
    assert_eq!(list_names(d.path()), ["song.aif"]);
}

#[test]
fn normalizing_keeps_the_source_sample_rate() {
    // Bug: loudnorm resamples to 192 kHz when no output rate is given
    let d = TestDir::new("edit_rate");
    let src = touch(&d.join("song.wav"), b"source");
    let app = TestApp::with(Arc::new(RealFs), fake_at_rate(48_000));
    let mut req = export_req(&src, "wav", false);
    req.options.normalize = LOUDNESS;
    assert_eq!(edit::export(&app.ctx, &req)["status"], "ok");
    // Two passes (measure, then encode with the gain): both at the source rate
    for call in [0, 1] {
        assert!(
            joined_args(&app, call).contains("-ar 48000"),
            "{}",
            joined_args(&app, call)
        );
    }

    let mut fx = clip(&src, 0.0);
    fx["normalize"] = json!(true);
    let mut req = mix_req(vec![fx, clip(&src, 1.0)], d.path(), "m", "wav");
    req.options.normalize = LOUDNESS;
    assert_eq!(edit::mixdown(&app.ctx, &req)["status"], "ok");
    for call in [2, 3] {
        assert!(
            joined_args(&app, call).contains("-ar 48000"),
            "{}",
            joined_args(&app, call)
        );
    }
}

#[test]
fn mixdown_pan_matches_the_constant_power_panner_of_playback() {
    // Bug: the mixdown boosted one side by 6 dB and dropped the other channel
    let d = TestDir::new("edit_pan");
    let a = touch(&d.join("a.wav"), b"a");
    let mut left = clip(&a, 0.0);
    left["pan"] = json!(-0.5);
    let mut right = clip(&a, 0.0);
    right["pan"] = json!(1.0);
    let app = TestApp::new();
    let r = edit::mixdown(&app.ctx, &mix_req(vec![left, right], d.path(), "p", "wav"));
    assert_eq!(r["status"], "ok", "{r}");
    let joined = joined_args(&app, 0);
    assert!(
        joined.contains("aformat=channel_layouts=stereo,pan=stereo|c0=c0+0.70711*c1|c1=0.70711*c1"),
        "{joined}"
    );
    assert!(joined.contains("pan=stereo|c0=0.00000*c0|c1=c1+1.00000*c0"), "{joined}");
}

#[test]
fn an_import_reuses_a_copy_only_when_the_content_is_the_same() {
    // Bug: two different WAVs with the same name and size became one
    let d = TestDir::new("edit_import_same_size");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, d.join("edit_projects")).unwrap();
    let id = projects.create("p", true).unwrap()["project"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let audio = d.join("edit_projects").join(&id).join("audio");
    for dir in ["one", "two", "three"] {
        fs::create_dir(d.join(dir)).unwrap();
    }
    let a = touch(&d.join("one/kick.wav"), b"AAAA");
    let b = touch(&d.join("two/kick.wav"), b"BBBB");
    let b_again = touch(&d.join("three/kick.wav"), b"BBBB");
    let path_of = |r: Value| PathBuf::from(r["path"].as_str().unwrap());
    assert_eq!(
        path_of(projects.import_audio(&id, &a, true).unwrap()),
        audio.join("kick.wav")
    );
    assert_eq!(
        path_of(projects.import_audio(&id, &b, true).unwrap()),
        audio.join("kick_1.wav")
    );
    // The same content as kick_1 is reused, not copied a third time
    assert_eq!(
        path_of(projects.import_audio(&id, &b_again, true).unwrap()),
        audio.join("kick_1.wav")
    );
    assert_eq!(fs::read(audio.join("kick.wav")).unwrap(), b"AAAA");
    assert_eq!(fs::read(audio.join("kick_1.wav")).unwrap(), b"BBBB");
    assert_eq!(list_names(&audio).len(), 2);
}

#[test]
fn two_projects_created_in_the_same_millisecond_get_their_own_folders() {
    // Bug: the id was name + millisecond, so the second create overwrote the first project
    let d = TestDir::new("edit_projects_same_ms");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, d.join("edit_projects")).unwrap();
    let first = projects.create_at("Set", false, 1_000).unwrap()["project"]["id"].clone();
    let second = projects.create_at("Set", false, 1_000).unwrap()["project"]["id"].clone();
    assert_ne!(first, second);
    assert_eq!(projects.list().unwrap()["projects"].as_array().unwrap().len(), 2);
}

#[test]
fn real_ffmpeg_exports_panned_normalized_audio_at_the_source_rate() {
    let d = TestDir::new("edit_real_rate");
    let (Some(stereo), Some(mono)) = (
        Fixture::new(Format::Wav).name("s.wav").seconds(3.0).write(d.path()),
        Fixture::new(Format::Wav)
            .name("m.wav")
            .seconds(3.0)
            .mono()
            .write(d.path()),
    ) else {
        return; // no ffmpeg on this machine
    };
    let app = TestApp::real_media();
    let probe = |r: &Value| {
        assert_eq!(r["status"], "ok", "{r}");
        app.ctx
            .media
            .probe(Path::new(r["outputPath"].as_str().unwrap()))
            .unwrap()
    };
    let mut req = export_req(&stereo, "flac", false);
    (req.start_sec, req.end_sec, req.options.normalize) = (0.5, 2.5, LOUDNESS);
    let p = probe(&edit::export(&app.ctx, &req));
    assert_eq!((p.sample_rate, p.channels), (Some(48_000), Some(2)));

    let mut left = clip(&stereo, 0.0);
    (left["pan"], left["normalize"], left["trimEnd"]) = (json!(-0.5), json!(true), json!(2.0));
    let mut right = clip(&mono, 1.0);
    (right["pan"], right["trimEnd"]) = (json!(1.0), json!(2.0));
    let mut req = mix_req(vec![left, right], d.path(), "mix", "wav");
    req.options.normalize = LOUDNESS;
    let p = probe(&edit::mixdown(&app.ctx, &req));
    assert_eq!((p.sample_rate, p.channels), (Some(48_000), Some(2)));
}
