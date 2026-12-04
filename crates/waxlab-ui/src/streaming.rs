//! Streaming playback support for the player bar.
//!
//! The regular `/audio` route decodes a whole track to WAV (in the backend and again in the
//! webview), which costs ~10 MB/min here and ~21 MB/min in the page. For long tracks (or when the
//! user picks "always stream"), the client plays the original file through an `<audio>` element
//! fed by `/audio_file` (HTTP Range), and draws a waveform computed here with constant memory.

use std::collections::VecDeque;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use axum::body::{Body, Bytes};
use axum::extract::Query;
use axum::http::header::{ACCEPT_RANGES, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use waxlab_player::rodio::Source;
use waxlab_player::AudioSources;

#[derive(Debug, Clone, Deserialize)]
pub struct PathQuery {
    path: String,
}

/// Mime type the webview can play natively, by extension.
fn native_mime(path: &str) -> Option<&'static str> {
    let ext = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "aif" | "aiff" => "audio/aiff",
        "flac" => "audio/flac",
        "m4a" | "mp4" | "alac" => "audio/mp4",
        "aac" => "audio/aac",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "webm" => "audio/webm",
        _ => return None,
    })
}

/// Duration (from headers, fast) and the mime the client should check with canPlayType.
pub async fn get_audio_info(Query(PathQuery { path }): Query<PathQuery>) -> impl IntoResponse {
    let res = tokio::task::spawn_blocking(move || {
        let duration_ms = AudioSources::from_path(&path).map(|s| s.duration() as u64).ok();
        serde_json::json!({
            "durationMs": duration_ms,
            "mime": native_mime(&path),
        })
    })
    .await
    .unwrap_or(serde_json::json!({ "durationMs": null, "mime": null }));
    ([(CONTENT_TYPE, "application/json")], res.to_string())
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
    let end: u64 = if b.is_empty() { len - 1 } else { b.parse::<u64>().ok()?.min(len - 1) };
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

    let range = headers.get(RANGE).and_then(|v| v.to_str().ok()).map(|r| parse_range(r, len));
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
                Some((Ok::<Bytes, std::io::Error>(Bytes::from(buf)), (file, pos + n as u64, remaining - n as u64)))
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

/// Latest waveform request; older decodes stop as soon as the player moves on.
static WAVE_GENERATION: AtomicU64 = AtomicU64::new(0);
/// Small cache so re-opening a long mix does not decode it again.
static WAVE_CACHE: OnceLock<Mutex<VecDeque<(String, Arc<Vec<u8>>)>>> = OnceLock::new();
const WAVE_CACHE_LEN: usize = 4;

fn wave_cache() -> &'static Mutex<VecDeque<(String, Arc<Vec<u8>>)>> {
    WAVE_CACHE.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn wave_cache_key(path: &str) -> String {
    let meta = std::fs::metadata(path).ok();
    let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{path}|{size}|{mtime}")
}

/// Target bucket rate; the real one is `sample_rate / floor(sample_rate / TARGET)`.
const TARGET_BUCKETS_PER_SEC: u32 = 150;

/// Compute the RGB waveform (same filters/normalisation as the client's computeRgbWave).
/// Output: f32 LE buckets-per-second, u32 LE count, then `count` × [low, mid, high] as u8.
fn compute_waveform(path: &str, generation: u64) -> Result<Vec<u8>, String> {
    let source = AudioSources::from_path(path).map_err(|e| e.to_string())?;
    let decoder = source.get_source().map_err(|e| e.to_string())?;
    let channels = decoder.channels().max(1) as usize;
    let sr = decoder.sample_rate().max(1) as f32;
    let step = ((sr as u32) / TARGET_BUCKETS_PER_SEC).max(1) as usize;
    let bucket_rate = sr / step as f32;
    let stride = ((sr / 22050.0).floor() as usize).max(1);
    let eff_sr = sr / stride as f32;
    let a_low = (2.0 * std::f32::consts::PI * 220.0) / (eff_sr + 2.0 * std::f32::consts::PI * 220.0);
    let a_high = (2.0 * std::f32::consts::PI * 2200.0) / (eff_sr + 2.0 * std::f32::consts::PI * 2200.0);

    let est = (source.duration() as f32 / 1000.0 * bucket_rate) as usize + 16;
    let mut low: Vec<f32> = Vec::with_capacity(est);
    let mut mid: Vec<f32> = Vec::with_capacity(est);
    let mut high: Vec<f32> = Vec::with_capacity(est);

    let (mut lp1, mut lp2) = (0f32, 0f32);
    let (mut s_l, mut s_m, mut s_h, mut n) = (0f32, 0f32, 0f32, 0u32);
    let mut frame_idx: usize = 0; // frame index inside the current bucket
    let mut ch = 0usize;
    let mut acc = 0f32;
    let mut processed: usize = 0;

    for sample in decoder {
        acc += sample as f32 / 32768.0;
        ch += 1;
        if ch < channels {
            continue;
        }
        let x = acc / channels as f32;
        acc = 0.0;
        ch = 0;

        if frame_idx % stride == 0 {
            lp1 += a_low * (x - lp1);
            lp2 += a_high * (x - lp2);
            let l = lp1;
            let m = lp2 - lp1;
            let h = x - lp2;
            s_l += l * l;
            s_m += m * m;
            s_h += h * h;
            n += 1;
        }
        frame_idx += 1;
        if frame_idx >= step {
            let inv = 1.0 / n.max(1) as f32;
            low.push((s_l * inv).sqrt());
            mid.push((s_m * inv).sqrt());
            high.push((s_h * inv).sqrt());
            s_l = 0.0;
            s_m = 0.0;
            s_h = 0.0;
            n = 0;
            frame_idx = 0;
        }

        processed += 1;
        if processed % 262_144 == 0 && WAVE_GENERATION.load(Ordering::Relaxed) != generation {
            return Err("cancelled".into());
        }
    }
    if n > 0 {
        let inv = 1.0 / n as f32;
        low.push((s_l * inv).sqrt());
        mid.push((s_m * inv).sqrt());
        high.push((s_h * inv).sqrt());
    }

    let mut max_val = 0.001f32;
    for i in 0..low.len() {
        max_val = max_val.max(low[i] + mid[i] + high[i]);
    }
    let scale = 1.0 / max_val;
    let count = low.len();
    let mut out = Vec::with_capacity(8 + count * 3);
    out.extend_from_slice(&bucket_rate.to_le_bytes());
    out.extend_from_slice(&(count as u32).to_le_bytes());
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    for i in 0..count {
        out.push(q(low[i] * scale * 1.45));
        out.push(q(mid[i] * scale * 1.45));
        out.push(q(high[i] * scale * 1.65));
    }
    Ok(out)
}

pub async fn get_waveform(Query(PathQuery { path }): Query<PathQuery>) -> Response {
    let generation = WAVE_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let res = tokio::task::spawn_blocking(move || -> Result<Arc<Vec<u8>>, String> {
        let key = wave_cache_key(&path);
        if let Ok(cache) = wave_cache().lock() {
            if let Some((_, data)) = cache.iter().find(|(k, _)| *k == key) {
                return Ok(data.clone());
            }
        }
        let data = Arc::new(compute_waveform(&path, generation)?);
        if let Ok(mut cache) = wave_cache().lock() {
            cache.retain(|(k, _)| *k != key);
            cache.push_back((key, data.clone()));
            while cache.len() > WAVE_CACHE_LEN {
                cache.pop_front();
            }
        }
        Ok(data)
    })
    .await;
    match res {
        Ok(Ok(data)) => (
            StatusCode::OK,
            [(CONTENT_TYPE, "application/octet-stream")],
            data.as_ref().clone(),
        )
            .into_response(),
        Ok(Err(e)) if e == "cancelled" => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(e)) => {
            warn!("Waveform failed: {e}");
            (StatusCode::NOT_FOUND, e).into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
