//! Protocol tests: audio info / waveform / peaks / decoded WAV over HTTP and websocket.
mod common;

use common::*;
use serde_json::json;
use std::time::Duration;

const T: Duration = Duration::from_secs(30);

#[tokio::test(flavor = "multi_thread")]
async fn audio_endpoints_serve_opus_through_ffmpeg_fallback() {
    let dir = TestDir::new("proto_audio");
    let Some(opus) = Fixture::new(Format::Opus).seconds(3.0).write(dir.path()) else {
        return;
    };
    let path = opus.to_string_lossy().to_string();
    let server = TestServer::start().await;

    let (status, body) = server.get("/audio_info", &[("path", &path)]).await;
    assert_eq!(status, 200);
    let info: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let ms = info["durationMs"].as_u64().expect("durationMs");
    assert!((ms as i64 - 3000).abs() < 100, "{info}");

    // Decoded WAV: 48 kHz stereo 16-bit, ~3 s
    let (status, wav) = server.get("/audio", &[("path", &path)]).await;
    assert_eq!(status, 200);
    let secs = (wav.len() - 44) as f64 / (48000.0 * 2.0 * 2.0);
    assert!((secs - 3.0).abs() < 0.1, "{secs}");

    for endpoint in ["/waveform", "/peaks"] {
        let (status, body) = server.get(endpoint, &[("path", &path)]).await;
        assert_eq!(status, 200, "{endpoint}");
        assert!(body.len() > 12, "{endpoint} returned {} bytes", body.len());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_file_is_an_error_not_a_crash() {
    let server = TestServer::start().await;
    let dir = TestDir::new("proto_missing");
    let missing = dir.join("nope.mp3").to_string_lossy().to_string();
    let (status, _) = server.get("/audio", &[("path", &missing)]).await;
    assert_eq!(status, 404);
    // The server keeps serving after the failure
    let (status, _) = server.get("/audio_info", &[("path", &missing)]).await;
    assert_eq!(status, 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn websocket_waveform_streams_until_done() {
    let dir = TestDir::new("proto_wave");
    let Some(flac) = Fixture::new(Format::Flac).seconds(2.0).write(dir.path()) else {
        return;
    };
    let server = TestServer::start().await;
    let mut ws = server.ws().await;
    ws.send(json!({ "action": "waveform", "path": flac })).await;
    let mut waves = 0;
    loop {
        let m = ws.next(T).await;
        match m["action"].as_str() {
            Some("waveformWave") => {
                waves += 1;
                // The server waits for an acknowledgement after each chunk
                ws.send(json!({ "action": "waveformAck" })).await;
            }
            Some("waveformDone") => break,
            _ => {}
        }
    }
    assert!(waves > 0, "no waveform chunks received");
}

#[tokio::test(flavor = "multi_thread")]
async fn app_data_is_isolated_from_the_user() {
    let _server = TestServer::start().await;
    let dir = waxlab_shared::Settings::get_folder().unwrap();
    let tmp = std::env::temp_dir();
    let canon = |p: &std::path::Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    assert!(
        canon(&dir).starts_with(canon(&tmp)),
        "app data dir {dir:?} is not inside the temp dir {tmp:?}"
    );
}
