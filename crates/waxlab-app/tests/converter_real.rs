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
