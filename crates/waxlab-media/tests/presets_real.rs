//! Every preset, run through the installed ffmpeg, produces a file ffmpeg decodes back with the
//! right duration. The encoder fallbacks are forced too, so they are tested even on builds that
//! have the preferred encoder.

use std::path::Path;
use waxlab_media::presets::{self, Encoding, PRESETS};

fn run(ffmpeg: &str, args: &[&str]) -> std::process::Output {
    waxlab_media::command(ffmpeg)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap()
}

/// Decoded duration in seconds (from ffmpeg's own decode, not the header)
fn decoded_seconds(ffmpeg: &str, file: &Path) -> f64 {
    let out = run(
        ffmpeg,
        &["-hide_banner", "-i", file.to_str().unwrap(), "-f", "null", "-"],
    );
    assert!(
        out.status.success(),
        "decoding {file:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    let t = err.rsplit("time=").next().unwrap().split_whitespace().next().unwrap();
    let mut secs = 0.0;
    for part in t.split(':') {
        secs = secs * 60.0 + part.parse::<f64>().unwrap();
    }
    secs
}

fn encode(ffmpeg: &str, src: &Path, dir: &Path, e: &Encoding, name: &str) -> std::path::PathBuf {
    let out = dir.join(format!("{name}.{}", e.ext));
    let mut args = vec!["-hide_banner", "-loglevel", "error", "-i", src.to_str().unwrap()];
    args.extend(e.args.iter());
    args.extend(["-y", out.to_str().unwrap()]);
    let r = run(ffmpeg, &args);
    assert!(r.status.success(), "{name}: {}", String::from_utf8_lossy(&r.stderr));
    out
}

fn source(ffmpeg: &str, dir: &Path) -> std::path::PathBuf {
    let src = dir.join("src.wav");
    let r = run(
        ffmpeg,
        &[
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=2",
            "-ac",
            "1",
            "-y",
            src.to_str().unwrap(),
        ],
    );
    assert!(r.status.success());
    src
}

#[test]
fn every_preset_produces_a_decodable_file_of_the_right_duration() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("every_preset_produces_a_decodable_file") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let src = source(ff, dir.path());
    for p in PRESETS {
        let e = p.resolve().unwrap_or_else(|err| panic!("{}: {err}", p.id));
        let out = encode(ff, &src, dir.path(), &e, p.id);
        let secs = decoded_seconds(ff, &out);
        assert!((secs - 2.0).abs() < 0.05, "{} ({}): {secs}s", p.id, e.encoder);
    }
}

#[test]
fn every_fallback_encoder_works_too() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("every_fallback_encoder_works_too") else {
        return;
    };
    let encoders = presets::available_encoders(ff).expect("encoder listing");
    let dir = tempfile::tempdir().unwrap();
    let src = source(ff, dir.path());
    for p in PRESETS.iter().filter(|p| p.options.len() > 1) {
        for (i, o) in p.options.iter().enumerate() {
            if !encoders.contains(o.encoder) {
                eprintln!("SKIP {} via {}: not in this ffmpeg", p.id, o.encoder);
                continue;
            }
            let e = p.resolve_with(|name| name == o.encoder).unwrap();
            let out = encode(ff, &src, dir.path(), &e, &format!("{}_{i}", p.id));
            let secs = decoded_seconds(ff, &out);
            assert!((secs - 2.0).abs() < 0.05, "{} via {}: {secs}s", p.id, o.encoder);
        }
    }
}
