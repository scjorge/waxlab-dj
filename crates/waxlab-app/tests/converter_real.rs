//! Converter use case against the installed ffmpeg (were `waxlab-ui` `converter_tests` before
//! task 3.5): parallel claims (R-008), case-insensitive replace (R-003), Stop and failures (R-009),
//! OGG/Opus on any ffmpeg build (A8).

use waxlab_app::converter::{convert_file, ConverterConfig};
use waxlab_app::testing::TestApp;

fn convert_audio_with_config(
    path: &std::path::Path,
    config: &ConverterConfig,
    base: Option<&std::path::Path>,
    stop: Option<&waxlab_tag::StopToken>,
) -> anyhow::Result<(std::path::PathBuf, bool)> {
    convert_file(app(), path, config, base, stop)
}

/// One context for the whole binary: parallel conversions share its claims, like the app
fn app() -> &'static waxlab_app::AppContext {
    static APP: std::sync::OnceLock<waxlab_app::AppContext> = std::sync::OnceLock::new();
    APP.get_or_init(|| TestApp::real_media().ctx)
}

fn cfg(format: &str, overwrite: bool, action: &str) -> ConverterConfig {
    ConverterConfig {
        path: None,
        out_dir: None,
        subfolders: false,
        keep_subfolders: false,
        format: format.to_string(),
        sample_rate: None,
        channels: None,
        skip_same_format: false,
        overwrite,
        copy_tags: false,
        original_action: action.to_string(),
    }
}

fn sine(dir: &std::path::Path, name: &str, secs: u32) -> std::path::PathBuf {
    let p = dir.join(name);
    let ok = std::process::Command::new(waxlab_media::ffmpeg().expect("ffmpeg"))
        .args([
            "-v",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            &format!("sine=frequency=440:duration={secs}"),
        ])
        .arg(&p)
        .status()
        .unwrap()
        .success();
    assert!(ok);
    p
}

fn hidden(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
        .count()
}

#[test]
fn parallel_workers_never_share_an_output() {
    if waxlab_media::ffmpeg_for_test("parallel_workers_never_share_an_output").is_none() {
        return;
    }
    let d = std::env::temp_dir().join(format!("wl_conv_par_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    // Same stem, different formats: both map to x.mp3
    let a = sine(&d, "x.wav", 3);
    let b = sine(&d, "x.flac", 3);
    let ha = std::thread::spawn(move || {
        convert_audio_with_config(&a, &cfg("mp3_320", false, "keep"), None, None)
            .unwrap()
            .0
    });
    let hb = std::thread::spawn(move || {
        convert_audio_with_config(&b, &cfg("mp3_320", false, "keep"), None, None)
            .unwrap()
            .0
    });
    let (oa, ob) = (ha.join().unwrap(), hb.join().unwrap());
    assert_ne!(oa, ob);
    assert!(oa.exists() && ob.exists());
    assert_eq!(hidden(&d), 0);
    assert!(
        !app().claims.is_claimed(&oa) && !app().claims.is_claimed(&ob),
        "claims released"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn uppercase_extension_with_delete_keeps_the_output() {
    if waxlab_media::ffmpeg_for_test("uppercase_extension_with_delete_keeps_the_output").is_none() {
        return;
    }
    let d = std::env::temp_dir().join(format!("wl_conv_case_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let src = sine(&d, "t.mp3", 1);
    let upper = d.join("T.MP3");
    std::fs::rename(&src, &upper).unwrap();
    // Re-encode mp3 -> mp3 and delete the original: on case-insensitive disks the output
    // "T.mp3" IS the original, it must survive
    let (out, skipped) = convert_audio_with_config(&upper, &cfg("mp3_192", false, "delete"), None, None).unwrap();
    assert!(!skipped);
    assert!(out.exists(), "converted output was deleted: {out:?}");
    let files: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().collect();
    assert_eq!(files.len(), 1, "{files:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn temp_names_are_recognised_as_safe_temps() {
    // The library scan reclaims stale converter temps only if the name matches
    assert!(waxlab_tag::is_safe_rewrite_temp(".song.wlconv.123-4.mp3"));
    assert!(waxlab_tag::is_safe_rewrite_temp(".song.mp3.wltmp-bak99"));
}

#[test]
fn a8_converts_to_ogg_and_opus_on_any_ffmpeg_build() {
    // A8: the "ogg" preset was fixed to libvorbis, missing from Homebrew's ffmpeg
    if waxlab_media::ffmpeg_for_test("a8_converts_to_ogg_and_opus_on_any_ffmpeg_build").is_none() {
        return;
    }
    let d = std::env::temp_dir().join(format!("wl_conv_a8_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let wav = sine(&d, "a.wav", 1);
    for (preset, ext) in [("ogg", "ogg"), ("opus", "opus")] {
        let (out, skipped) = convert_audio_with_config(&wav, &cfg(preset, false, "keep"), None, None)
            .unwrap_or_else(|e| panic!("{preset}: {e}"));
        assert!(!skipped);
        assert_eq!(out, d.join(format!("a.{ext}")));
        assert!(std::fs::metadata(&out).unwrap().len() > 0);
    }
    assert_eq!(hidden(&d), 0);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn converts_via_temp_and_replaces_in_place() {
    if waxlab_media::ffmpeg_for_test("converts_via_temp_and_replaces_in_place").is_none() {
        return;
    }
    let d = std::env::temp_dir().join(format!("wl_conv_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();

    // New file next to the original
    let wav = sine(&d, "a.wav", 1);
    let (out, skipped) = convert_audio_with_config(&wav, &cfg("mp3_320", false, "keep"), None, None).unwrap();
    assert!(!skipped);
    assert_eq!(out, d.join("a.mp3"));
    assert!(wav.exists() && out.exists());
    assert_eq!(hidden(&d), 0);

    // Same format in place: original replaced atomically, nothing hidden left behind
    let before = std::fs::metadata(&out).unwrap().len();
    let (out2, _) = convert_audio_with_config(&out, &cfg("mp3_192", true, "keep"), None, None).unwrap();
    assert_eq!(out2, out);
    assert!(out2.exists() && std::fs::metadata(&out2).unwrap().len() > 0);
    let _ = before;
    assert_eq!(hidden(&d), 0);

    // Stop kills ffmpeg: no output, no temp, original untouched
    let long = sine(&d, "long.wav", 30);
    let stop = waxlab_tag::StopToken::default();
    stop.stop();
    let res = convert_audio_with_config(&long, &cfg("flac", false, "delete"), None, Some(&stop));
    assert!(res.is_err());
    assert!(long.exists());
    assert!(!d.join("long.flac").exists());
    assert_eq!(hidden(&d), 0);

    // Failure (bad input) leaves original in place
    let bad = d.join("bad.mp3");
    std::fs::write(&bad, b"not audio").unwrap();
    assert!(convert_audio_with_config(&bad, &cfg("mp3_320", true, "delete"), None, None).is_err());
    assert_eq!(std::fs::read(&bad).unwrap(), b"not audio");
    assert_eq!(hidden(&d), 0);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn copy_tags_and_art_carries_numbers_dates_ratings_custom_tags_and_pictures() {
    use waxlab_tag::{CoverType, Field, Tag, TagDate};
    use waxlab_test_support::{Fixture, Format, TestDir};
    let d = TestDir::new("conv_copy_tags");
    let Some(src) = Fixture::new(Format::Flac)
        .name("src.flac")
        .tag("title", "Copied")
        .write(d.path())
    else {
        return; // no ffmpeg on this machine
    };
    let dst = Fixture::new(Format::Mp3).name("dst.mp3").write(d.path()).unwrap();
    {
        let mut t = Tag::load_file(&src, false).unwrap();
        let tag = t.tag_mut();
        tag.set_field(Field::Artist, vec!["A".into(), "B".into()], true);
        tag.set_field(Field::Genre, vec!["".into()], true);
        tag.set_track_number("3", Some(12), true);
        tag.set_date(
            &TagDate {
                year: 2021,
                month: Some(4),
                day: Some(9),
            },
            true,
        );
        tag.set_rating(4, true);
        tag.set_raw("1T_CUSTOM", vec!["kept".into()], true);
        tag.set_art(CoverType::CoverFront, "image/png", None, vec![1, 2, 3, 4]);
        tag.set_art(CoverType::CoverBack, "image/png", None, vec![5, 6, 7]);
        tag.save_file(&src).unwrap();
    }
    waxlab_app::converter::copy_tags_and_art(&src, &dst).unwrap();
    let t = Tag::load_file(&dst, false).unwrap();
    let tag = t.tag();
    assert_eq!(tag.get_field(Field::Title).unwrap(), ["Copied"]);
    assert_eq!(
        tag.get_field(Field::Artist)
            .unwrap()
            .join("|")
            .replace(';', "|")
            .replace(", ", "|"),
        "A|B"
    );
    assert_eq!(
        tag.get_field(Field::TrackNumber).unwrap()[0].split('/').next().unwrap(),
        "3"
    );
    assert_eq!(tag.get_date().unwrap().year, 2021);
    assert_eq!(tag.get_rating(), Some(4));
    assert_eq!(tag.get_raw("1T_CUSTOM").unwrap(), ["kept"]);
    let art = tag.get_art();
    assert_eq!(art.len(), 2, "both pictures");
    // (FLAC pictures carry no description: only the kind and the bytes travel)
    assert!(art
        .iter()
        .any(|p| matches!(p.kind, CoverType::CoverFront) && p.data == [1, 2, 3, 4]));
    assert!(art
        .iter()
        .any(|p| matches!(p.kind, CoverType::CoverBack) && p.data == [5, 6, 7]));
    assert!(tag
        .get_field(Field::Genre)
        .is_none_or(|g| g.iter().all(|v| !v.is_empty())));
}

/// A 1 s 440 Hz tone written with extra ffmpeg output options (codec, sample format)
fn tone(dir: &std::path::Path, name: &str, out_args: &[&str]) -> std::path::PathBuf {
    let p = dir.join(name);
    let ok = std::process::Command::new(waxlab_media::ffmpeg().expect("ffmpeg"))
        .args([
            "-v",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=1",
        ])
        .args(out_args)
        .arg(&p)
        .status()
        .unwrap()
        .success();
    assert!(ok);
    p
}

#[test]
fn c4_c5_sample_rate_and_channel_options_fit_the_encoder() {
    // C4/C5: Opus only encodes 8/12/16/24/48 kHz and MP3 at most 48 kHz, the native Vorbis encoder
    // only stereo: the options the Converter offers must not make ffmpeg fail
    if waxlab_media::ffmpeg_for_test("c4_c5_sample_rate_and_channel_options_fit_the_encoder").is_none() {
        return;
    }
    let d = waxlab_test_support::TestDir::new("wl_conv_c4");
    let wav = tone(d.path(), "a.wav", &[]);
    for (preset, rate, channels) in [
        ("opus", Some(44_100), None),
        ("opus", Some(96_000), Some(1)),
        ("mp3_320", Some(96_000), None),
        ("ogg", Some(44_100), Some(1)),
    ] {
        let mut c = cfg(preset, true, "keep");
        c.sample_rate = rate;
        c.channels = channels;
        let (out, _) = convert_audio_with_config(&wav, &c, None, None)
            .unwrap_or_else(|e| panic!("{preset} {rate:?} {channels:?}: {e}"));
        assert!(std::fs::metadata(&out).unwrap().len() > 0);
    }
}

#[test]
fn c6_skip_same_format_knows_every_spelling_of_the_format() {
    // C6: "song.aif" converted to AIFF with "skip same format" was re-encoded
    if waxlab_media::ffmpeg_for_test("c6_skip_same_format_knows_every_spelling_of_the_format").is_none() {
        return;
    }
    let d = waxlab_test_support::TestDir::new("wl_conv_c6");
    let aif = tone(d.path(), "song.aif", &[]);
    let mut c = cfg("aiff", false, "keep");
    c.skip_same_format = true;
    let (out, skipped) = convert_audio_with_config(&aif, &c, None, None).unwrap();
    assert!(skipped);
    assert_eq!(out, aif);
    assert!(!d.path().join("song.aiff").exists());
}

#[test]
fn c1_same_format_keeps_24_bit_and_float_sources() {
    // C1: "same as source" wrote every WAV/AIFF as 16-bit, dropping the resolution of a 24-bit or
    // 32-bit float master
    if waxlab_media::ffmpeg_for_test("c1_same_format_keeps_24_bit_and_float_sources").is_none() {
        return;
    }
    let d = waxlab_test_support::TestDir::new("wl_conv_c1");
    for (name, codec, depth) in [
        ("s24.wav", "pcm_s24le", 24),
        ("f32.wav", "pcm_f32le", 32),
        ("s24.aiff", "pcm_s24be", 24),
        ("s16.wav", "pcm_s16le", 16),
        ("s24.flac", "flac", 24),
    ] {
        let fmt: &[&str] = if codec == "flac" { &["-sample_fmt", "s32"] } else { &[] };
        let src = tone(d.path(), name, &[&["-c:a", codec], fmt].concat());
        let mut c = cfg("same", false, "keep");
        c.channels = Some(1);
        let (out, _) = convert_audio_with_config(&src, &c, None, None).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_ne!(out, src);
        assert_eq!(waxlab_tag::read_audio_properties(&out).bit_depth, Some(depth), "{name}");
    }
}
