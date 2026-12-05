//! Stem models and the separation cache (task 3.11, coverage for phase 3): a model download is
//! verified (SHA-256) before it replaces anything, falls back to the second URL, can be cancelled,
//! and a good cached model isn't downloaded again; the cache answers only when every stem is
//! there. The downloads come from a local HTTP server (no network) into an isolated data folder.

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use waxlab_app::stems::{self, StemModelSpec, STEM_MODELS};
use waxlab_test_support::TestDir;

const GOOD: &[u8] = b"model weights, exactly as published";

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("stems_models_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

/// A local HTTP server: `/good` serves GOOD, `/bad` other bytes of the same size, anything else 404.
/// Counts the requests.
fn server() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            h.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 2048];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let path = req.split_whitespace().nth(1).unwrap_or("").to_string();
            let bad = vec![b'x'; GOOD.len()];
            let (status, body): (&str, &[u8]) = match path.as_str() {
                "/good" => ("200 OK", GOOD),
                "/bad" => ("200 OK", &bad),
                _ => ("404 Not Found", b""),
            };
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(head.as_bytes());
            let _ = s.write_all(body);
        }
    });
    (base, hits)
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn spec(filename: &str, primary: String, fallback: String) -> StemModelSpec {
    StemModelSpec {
        filename: leak(filename.to_string()),
        bytes: GOOD.len() as u64,
        sha256: leak(sha(GOOD)),
        primary_url: leak(primary),
        fallback_url: leak(fallback),
        ..STEM_MODELS[0]
    }
}

fn model_path(filename: &str) -> PathBuf {
    stems::models_dir().unwrap().join(filename)
}

#[test]
fn download_is_verified_and_a_good_cached_model_is_reused() {
    let _g = isolated();
    let (base, hits) = server();
    let s = spec("good.onnx", format!("{base}/good"), format!("{base}/missing"));
    let mut stages = vec![];
    let path = stems::ensure_model_downloaded(&s, &AtomicBool::new(false), &mut |p| {
        stages.push((p.stage, p.downloaded_bytes))
    })
    .unwrap();
    assert_eq!(path, model_path("good.onnx"));
    assert_eq!(std::fs::read(&path).unwrap(), GOOD);
    assert_eq!(stages.first().unwrap(), &("downloading".to_string(), 0));
    assert_eq!(stages.last().unwrap().1, GOOD.len() as u64);
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    // Already there and verified: no request
    stems::ensure_model_downloaded(&s, &AtomicBool::new(false), &mut |_| {}).unwrap();
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[test]
fn a_corrupt_cached_model_is_downloaded_again() {
    let _g = isolated();
    let (base, hits) = server();
    let s = spec("corrupt.onnx", format!("{base}/good"), format!("{base}/good"));
    std::fs::write(model_path("corrupt.onnx"), vec![b'z'; GOOD.len()]).unwrap();
    let path = stems::ensure_model_downloaded(&s, &AtomicBool::new(false), &mut |_| {}).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), GOOD);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[test]
fn a_failed_primary_falls_back_to_the_second_url() {
    let _g = isolated();
    let (base, hits) = server();
    let s = spec("fallback.onnx", format!("{base}/missing"), format!("{base}/good"));
    let path = stems::ensure_model_downloaded(&s, &AtomicBool::new(false), &mut |_| {}).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), GOOD);
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}

#[test]
fn a_checksum_mismatch_leaves_no_model_file() {
    let _g = isolated();
    let (base, _) = server();
    let s = spec("mismatch.onnx", format!("{base}/bad"), format!("{base}/bad"));
    let err = stems::ensure_model_downloaded(&s, &AtomicBool::new(false), &mut |_| {}).unwrap_err();
    assert!(err.to_string().contains("SHA-256 mismatch"), "{err}");
    assert!(!model_path("mismatch.onnx").exists(), "nothing unverified is kept");
    let leftovers: Vec<_> = std::fs::read_dir(stems::models_dir().unwrap())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.contains("mismatch"))
        .collect();
    assert!(leftovers.is_empty(), "no temp file left: {leftovers:?}");
}

#[test]
fn a_cancelled_download_requests_nothing() {
    let _g = isolated();
    let (base, hits) = server();
    let s = spec("cancelled.onnx", format!("{base}/good"), format!("{base}/good"));
    let err = stems::ensure_model_downloaded(&s, &AtomicBool::new(true), &mut |_| {}).unwrap_err();
    assert!(err.to_string().contains("Cancelled"), "{err}");
    assert_eq!(hits.load(Ordering::SeqCst), 0);
    assert!(!model_path("cancelled.onnx").exists());
}

#[test]
fn the_cache_answers_only_when_every_stem_is_complete() {
    let _g = isolated();
    let model = &STEM_MODELS[0];
    let d = TestDir::new("stems_cache_hit");
    let song = d.join("song.flac");
    std::fs::write(&song, b"pretend audio").unwrap();
    assert!(
        stems::check_cache(&song, model.id).unwrap().is_none(),
        "no cache folder yet"
    );

    let dir = stems::cache_dir_for(&song, model.id).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    for stem in model.stems {
        std::fs::write(dir.join(format!("{stem}.wav")), vec![0u8; 64]).unwrap();
    }
    let hit = stems::check_cache(&song, model.id).unwrap().expect("all stems there");
    let names: Vec<_> = hit.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, model.stems);
    assert!(hit.iter().all(|s| std::path::Path::new(&s.path).starts_with(&dir)));

    // A truncated stem (shorter than a WAV header) is not a hit
    std::fs::write(dir.join(format!("{}.wav", model.stems[0])), b"short").unwrap();
    assert!(stems::check_cache(&song, model.id).unwrap().is_none());
    // Nor a missing one
    std::fs::remove_file(dir.join(format!("{}.wav", model.stems[0]))).unwrap();
    assert!(stems::check_cache(&song, model.id).unwrap().is_none());
    // A missing audio file has no cache; an unknown model is an error
    assert!(stems::check_cache(&d.join("gone.flac"), model.id).unwrap().is_none());
    assert!(stems::check_cache(&song, "no-such-model").is_err());
}

/// A stand-in for the model: two stems (the mix and its inverse)
fn fake_infer(
    calls: &std::cell::Cell<usize>,
) -> impl FnOnce(
    &StemModelSpec,
    &std::path::Path,
    &[Vec<f32>; 2],
    &AtomicBool,
    &mut dyn FnMut(stems::StemProgress),
) -> anyhow::Result<stems::Stems>
       + '_ {
    move |_, model, mix, _, progress| {
        calls.set(calls.get() + 1);
        assert_eq!(std::fs::read(model).unwrap(), GOOD, "the verified model");
        progress(stems::StemProgress {
            stage: "separating".into(),
            progress: 0.5,
            downloaded_bytes: 0,
            total_bytes: 0,
        });
        let inv = [mix[0].iter().map(|v| -v).collect(), mix[1].iter().map(|v| -v).collect()];
        Ok(vec![("a", mix.clone()), ("b", inv)])
    }
}

#[test]
fn separation_writes_every_stem_in_the_cache_and_reuses_it() {
    let _g = isolated();
    let d = TestDir::new("stems_sep");
    let Some(song) = waxlab_test_support::Fixture::new(waxlab_test_support::Format::Flac)
        .name("sep.flac")
        .seconds(1.0)
        .write(d.path())
    else {
        return;
    };
    let (base, _) = server();
    let s = StemModelSpec {
        id: "test-model",
        stems: &["a", "b"],
        ..spec("sep.onnx", format!("{base}/good"), format!("{base}/good"))
    };
    let calls = std::cell::Cell::new(0);
    let mut stages = vec![];
    let out = stems::separate_track_with(
        &song,
        &s,
        false,
        &AtomicBool::new(false),
        |p| stages.push(p.stage),
        fake_infer(&calls),
    )
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(out.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    let dir = stems::cache_dir_for(&song, "test-model").unwrap();
    for o in &out {
        let wav = hound::WavReader::open(&o.path).unwrap();
        assert_eq!(wav.spec().channels, 2);
        assert_eq!(wav.spec().sample_rate, 44100);
        assert!(wav.duration() > 40_000, "about a second of audio");
        assert!(std::path::Path::new(&o.path).starts_with(&dir));
    }
    for stage in ["downloading", "decoding", "separating", "saving"] {
        assert!(stages.iter().any(|s| s == stage), "{stage}: {stages:?}");
    }

    // Cached: nothing separated again, unless forced
    let again = stems::separate_track_with(&song, &s, false, &AtomicBool::new(false), |_| {}, fake_infer(&calls));
    assert_eq!(again.unwrap().len(), 2);
    assert_eq!(calls.get(), 1);
    stems::separate_track_with(&song, &s, true, &AtomicBool::new(false), |_| {}, fake_infer(&calls)).unwrap();
    assert_eq!(calls.get(), 2);
}

#[test]
fn a_failed_or_cancelled_separation_writes_no_stems() {
    let _g = isolated();
    let d = TestDir::new("stems_sep_fail");
    let Some(song) = waxlab_test_support::Fixture::new(waxlab_test_support::Format::Wav)
        .name("f.wav")
        .seconds(1.0)
        .write(d.path())
    else {
        return;
    };
    let (base, _) = server();
    let s = StemModelSpec {
        id: "test-model-fail",
        stems: &["a", "b"],
        ..spec("fail.onnx", format!("{base}/good"), format!("{base}/good"))
    };
    let err = stems::separate_track_with(
        &song,
        &s,
        false,
        &AtomicBool::new(false),
        |_| {},
        |_, _, _, _, _| Err(anyhow::anyhow!("model crashed")),
    )
    .unwrap_err();
    assert!(err.to_string().contains("model crashed"), "{err}");
    assert!(!stems::cache_dir_for(&song, s.id).unwrap().exists(), "no partial stems");

    let calls = std::cell::Cell::new(0);
    let err =
        stems::separate_track_with(&song, &s, false, &AtomicBool::new(true), |_| {}, fake_infer(&calls)).unwrap_err();
    assert!(err.to_string().contains("Cancelled"));
    assert_eq!(calls.get(), 0);

    let gone = stems::separate_track_with(
        &d.join("gone.wav"),
        &s,
        false,
        &AtomicBool::new(false),
        |_| {},
        fake_infer(&calls),
    );
    assert!(gone.unwrap_err().to_string().contains("not found"));
    assert!(stems::separate_track(&song, "no-such-model", false, &AtomicBool::new(false), |_| {}).is_err());
}
