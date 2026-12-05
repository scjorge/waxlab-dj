//! Streaming playback support for the player bar.
//!
//! The regular `/audio` route decodes a whole track to WAV (in the backend and again in the
//! webview), which costs ~10 MB/min here and ~21 MB/min in the page. For long tracks (or when the
//! user picks "always stream"), the client plays the original file through an `<audio>` element
//! fed by `/audio_file` (HTTP Range), and draws a waveform computed (with constant memory) by
//! `waxlab_app::audioview`.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use axum::body::{Body, Bytes};
use axum::extract::Query;
use axum::http::header::{ACCEPT_RANGES, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use waxlab_app::audioview::{self, ViewError};
use waxlab_player::AudioSources;

#[derive(Debug, Clone, Deserialize)]
pub struct PathQuery {
    path: String,
}

/// Mime type the webview can play natively, by extension.
fn native_mime(path: &str) -> Option<&'static str> {
    let ext = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
    // webm only comes from stream previews: not a library format
    if ext == "webm" {
        return Some("audio/webm");
    }
    Some(waxlab_media::formats::by_extension(&ext)?.mime)
}

/// Duration (from headers, fast) and the mime the client should check with canPlayType.
pub async fn get_audio_info(Query(PathQuery { path }): Query<PathQuery>) -> impl IntoResponse {
    let res = tokio::task::spawn_blocking(move || {
        let duration_ms = AudioSources::from_path(&path).map(|s| s.duration() as u64).ok();
        AudioInfo {
            duration_ms,
            mime: native_mime(&path).map(str::to_string),
        }
    })
    .await
    .unwrap_or(AudioInfo {
        duration_ms: None,
        mime: None,
    });
    let body = serde_json::to_string(&res).unwrap_or_default();
    ([(CONTENT_TYPE, "application/json")], body)
}

/// `GET /audio-info` answer
#[derive(Debug, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct AudioInfo {
    pub duration_ms: Option<u64>,
    pub mime: Option<String>,
}

/// Parse a single `bytes=start-end` range (suffix ranges included).
fn parse_range(header: &str, len: u64) -> Option<(u64, u64)> {
    let spec = header.trim().strip_prefix("bytes=")?;
    let spec = spec.split(',').next()?.trim();
    let (a, b) = spec.split_once('-')?;
    if len == 0 {
        return None;
    }
    if a.is_empty() {
        let n: u64 = b.parse().ok()?;
        if n == 0 {
            return None;
        }
        return Some((len.saturating_sub(n), len - 1));
    }
    let start: u64 = a.parse().ok()?;
    let end: u64 = if b.is_empty() {
        len - 1
    } else {
        b.parse::<u64>().ok()?.min(len - 1)
    };
    if start > end || start >= len {
        return None;
    }
    Some((start, end))
}

const CHUNK: usize = 256 * 1024;

/// Serve the original audio file, honouring Range requests (WebKit's media loader needs them).
pub async fn get_audio_file(Query(PathQuery { path }): Query<PathQuery>, headers: HeaderMap) -> Response {
    let Some(mime) = native_mime(&path) else {
        return (StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported").into_response();
    };
    let file = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(_) => return (StatusCode::NOT_FOUND, "not found").into_response(),
    };
    let len = match file.metadata() {
        Ok(m) => m.len(),
        Err(_) => return (StatusCode::NOT_FOUND, "not found").into_response(),
    };

    let range = headers
        .get(RANGE)
        .and_then(|v| v.to_str().ok())
        .map(|r| parse_range(r, len));
    let (status, start, end) = match range {
        Some(Some((s, e))) => (StatusCode::PARTIAL_CONTENT, s, e),
        Some(None) => {
            return Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(CONTENT_RANGE, format!("bytes */{len}"))
                .body(Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        }
        None => (StatusCode::OK, 0, len.saturating_sub(1)),
    };
    let total = if len == 0 { 0 } else { end - start + 1 };

    // Stream the requested bytes in chunks so a multi-GB WAV never sits in memory.
    let state = (file, start, total);
    let stream = futures_util::stream::unfold(state, |(mut file, pos, remaining)| async move {
        if remaining == 0 {
            return None;
        }
        let want = remaining.min(CHUNK as u64) as usize;
        let res = tokio::task::spawn_blocking(move || {
            let mut buf = vec![0u8; want];
            let r = file.seek(SeekFrom::Start(pos)).and_then(|_| file.read(&mut buf));
            (file, buf, r)
        })
        .await;
        match res {
            Ok((file, mut buf, Ok(n))) if n > 0 => {
                buf.truncate(n);
                Some((
                    Ok::<Bytes, std::io::Error>(Bytes::from(buf)),
                    (file, pos + n as u64, remaining - n as u64),
                ))
            }
            Ok((file, _, Err(e))) => Some((Err(e), (file, pos, 0))),
            _ => None,
        }
    });

    let mut builder = Response::builder()
        .status(status)
        .header(CONTENT_TYPE, mime)
        .header(ACCEPT_RANGES, "bytes")
        .header(CONTENT_LENGTH, total)
        .header(CACHE_CONTROL, "no-store");
    if status == StatusCode::PARTIAL_CONTENT {
        builder = builder.header(CONTENT_RANGE, format!("bytes {start}-{end}/{len}"));
    }
    builder
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// The player bar waveform (`waxlab_app::audioview::waveform`); 204 when a newer request took over
pub async fn get_waveform(Query(PathQuery { path }): Query<PathQuery>) -> Response {
    let ctx = crate::app::base().clone();
    let res = tokio::task::spawn_blocking(move || audioview::waveform(&ctx, &path)).await;
    match res {
        Ok(Ok(data)) => bytes(&data),
        Ok(Err(ViewError::Cancelled)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(e)) => {
            warn!("Waveform failed: {e}");
            (StatusCode::NOT_FOUND, e.to_string()).into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// The Edit view peaks (`waxlab_app::audioview::peaks`)
pub async fn get_peaks(Query(PathQuery { path }): Query<PathQuery>) -> Response {
    let ctx = crate::app::base().clone();
    let res = tokio::task::spawn_blocking(move || audioview::peaks(&ctx, &path)).await;
    match res {
        Ok(Ok(data)) => bytes(&data),
        Ok(Err(e)) => {
            warn!("Peaks failed: {e}");
            (StatusCode::NOT_FOUND, e).into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn bytes(data: &[u8]) -> Response {
    (
        StatusCode::OK,
        [(CONTENT_TYPE, "application/octet-stream")],
        data.to_vec(),
    )
        .into_response()
}
