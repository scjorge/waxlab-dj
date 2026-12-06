//! `FfmpegTranscoder` against the installed ffmpeg: atomic output, progress, cancel (no process
//! left, no partial file), errors with ffmpeg's own message, probe and PCM decoding.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use waxlab_media::{presets, Control, FfmpegJob, FfmpegTranscoder, MediaError, PcmSpec, Transcoder};

fn sine(dir: &Path, name: &str, secs: u32) -> std::path::PathBuf {
    let out = dir.join(name);
    let t = FfmpegTranscoder::default();
    let job = FfmpegJob::new()
        .input_with(["-f", "lavfi"], format!("sine=frequency=440:duration={secs}"))
        .args(["-ac", "2"]);
    t.transcode(&job, &out, &Control::default()).unwrap();
    out
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}

#[test]
fn transcode_reports_progress_and_replaces_atomically() {
    if waxlab_media::ffmpeg_for_test("transcode_reports_progress").is_none() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let src = sine(d.path(), "src.wav", 3);
    let out = d.path().join("out.flac");
    std::fs::write(&out, b"previous").unwrap();
    let last_us = AtomicU64::new(0);
    let progress = |t: Duration| last_us.store(t.as_micros() as u64, Ordering::SeqCst);
    let ctl = Control {
        cancel: None,
        progress: Some(&progress),
    };
    let enc = presets::preset("flac").unwrap().resolve().unwrap();
    let t = FfmpegTranscoder::default();
    t.transcode(&FfmpegJob::new().input(&src).encoding(&enc), &out, &ctl)
        .unwrap();
    assert!(last_us.load(Ordering::SeqCst) >= 2_500_000, "progress reached the end");
    let p = t.probe(&out).unwrap();
    assert!((p.duration_ms.unwrap() as i64 - 3000).abs() <= 50, "{p:?}");
    assert_eq!((p.sample_rate, p.channels), (Some(44_100), Some(2)));
    assert_eq!(names(d.path()), ["out.flac", "src.wav"]);
}

#[test]
fn cancel_kills_ffmpeg_and_leaves_no_partial_file() {
    if waxlab_media::ffmpeg_for_test("cancel_kills_ffmpeg").is_none() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let out = d.path().join("endless.wav");
    std::fs::write(&out, b"previous").unwrap();
    let started = AtomicBool::new(false);
    let progress = |_t: Duration| started.store(true, Ordering::SeqCst);
    let begin = Instant::now();
    // Stop once ffmpeg is writing (it would run for an hour otherwise)
    let cancel = || started.load(Ordering::SeqCst) && begin.elapsed() > Duration::from_millis(300);
    let ctl = Control {
        cancel: Some(&cancel),
        progress: Some(&progress),
    };
    let job = FfmpegJob::new()
        .input_with(["-f", "lavfi", "-re"], "sine=frequency=440:duration=3600")
        .args(["-c:a", "pcm_s16le"]);
    let r = FfmpegTranscoder::default().transcode(&job, &out, &ctl);
    assert!(matches!(r, Err(MediaError::Cancelled)), "{r:?}");
    assert!(begin.elapsed() < Duration::from_secs(20));
    assert_eq!(std::fs::read(&out).unwrap(), b"previous", "existing file untouched");
    assert_eq!(names(d.path()), ["endless.wav"], "no temporary left");
    #[cfg(unix)]
    {
        // No ffmpeg still writing into this folder
        let dir = d.path().to_string_lossy().to_string();
        let ps = std::process::Command::new("ps")
            .args(["-axo", "command"])
            .output()
            .unwrap();
        let ps = String::from_utf8_lossy(&ps.stdout);
        assert!(
            !ps.lines().any(|l| l.contains("ffmpeg") && l.contains(&dir)),
            "ffmpeg still alive"
        );
    }
}

#[test]
fn failure_carries_ffmpeg_message_and_keeps_the_existing_file() {
    if waxlab_media::ffmpeg_for_test("failure_carries_ffmpeg_message").is_none() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let bad = d.path().join("bad.mp3");
    std::fs::write(&bad, b"not audio at all").unwrap();
    let out = d.path().join("out.wav");
    std::fs::write(&out, b"previous").unwrap();
    let t = FfmpegTranscoder::default();
    let err = t
        .transcode(&FfmpegJob::new().input(&bad), &out, &Control::default())
        .unwrap_err();
    match &err {
        MediaError::Ffmpeg { detail } => assert!(!detail.trim().is_empty() && detail.lines().count() <= 12),
        other => panic!("{other:?}"),
    }
    assert_eq!(std::fs::read(&out).unwrap(), b"previous");
    assert_eq!(names(d.path()), ["bad.mp3", "out.wav"]);
    assert!(t.probe(&bad).is_err());
}

#[test]
fn decode_pcm_streams_the_requested_layout_from_an_offset() {
    if waxlab_media::ffmpeg_for_test("decode_pcm_streams").is_none() {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let src = sine(d.path(), "src.wav", 2);
    let t = FfmpegTranscoder::default();
    let spec = PcmSpec {
        sample_rate: 22_050,
        channels: 1,
    };
    let mut pcm = Vec::new();
    std::io::Read::read_to_end(&mut t.decode_pcm(&src, spec, 500).unwrap(), &mut pcm).unwrap();
    let ms = pcm.len() as f64 / 2.0 / 22_050.0 * 1000.0;
    assert!((ms - 1500.0).abs() < 50.0, "{ms} ms");
    // Dropping a stream early stops the decoder (no hang, no zombie)
    let mut s = t.decode_pcm(&src, spec, 0).unwrap();
    let mut buf = [0u8; 64];
    std::io::Read::read_exact(&mut s, &mut buf).unwrap();
    drop(s);
}

/// R-026: package-manager shims (Chocolatey, Scoop on Windows) run the real ffmpeg as a child.
/// Cancel killed only the shim; the real ffmpeg kept encoding and holding the pipes, so the
/// conversion "stopped" only when the whole file was done.
#[test]
fn r026_cancel_stops_ffmpeg_started_through_a_shim() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("r026_cancel_through_shim") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let shim_dir = tempfile::tempdir().unwrap();
    #[cfg(windows)]
    let shim = {
        let p = shim_dir.path().join("ffmpeg-shim.cmd");
        std::fs::write(&p, format!("@\"{ff}\" %*\r\n")).unwrap();
        p
    };
    #[cfg(unix)]
    let shim = {
        use std::os::unix::fs::PermissionsExt;
        let p = shim_dir.path().join("ffmpeg-shim");
        // No `exec`: ffmpeg runs as a child of the shell, like a shim
        std::fs::write(&p, format!("#!/bin/sh\n\"{ff}\" \"$@\"\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        wait_until_executable(&p);
        p
    };
    let out = d.path().join("endless.wav");
    std::fs::write(&out, b"previous").unwrap();
    let begin = Instant::now();
    // Real time: with the bug this takes the full minute
    let cancel = || begin.elapsed() > Duration::from_millis(1500);
    let ctl = Control {
        cancel: Some(&cancel),
        progress: None,
    };
    let job = FfmpegJob::new()
        .input_with(["-f", "lavfi", "-re"], "sine=frequency=440:duration=60")
        .args(["-c:a", "pcm_s16le"]);
    let t = FfmpegTranscoder { ffmpeg: Some(shim) };
    let r = t.transcode(&job, &out, &ctl);
    assert!(matches!(r, Err(MediaError::Cancelled)), "{r:?}");
    assert!(begin.elapsed() < Duration::from_secs(20), "took {:?}", begin.elapsed());
    assert_eq!(std::fs::read(&out).unwrap(), b"previous", "existing file untouched");
    // The temporary goes away only if nothing holds it (Windows) or writes it any more
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(names(d.path()), ["endless.wav"], "no temporary left");
}

/// Run a script just written until Linux stops refusing it with ETXTBSY ("Text file busy"):
/// another test thread may fork while the script is open for writing, and its child keeps that
/// descriptor until it execs. Once one run succeeds no process holds it, so the test is not flaky.
#[cfg(unix)]
fn wait_until_executable(script: &std::path::Path) {
    for _ in 0..50 {
        match std::process::Command::new(script).arg("-version").output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(Duration::from_millis(20))
            }
            Err(e) => panic!("shim does not run: {e}"),
            Ok(_) => return,
        }
    }
    panic!("shim still busy after 1 s");
}
