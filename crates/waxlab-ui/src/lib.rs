#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;
#[macro_use]
extern crate include_dir;
#[macro_use]
extern crate waxlab_shared;

use anyhow::Error;
use axum::body::Body;
use axum::extract::{Query, Request, State, WebSocketUpgrade};
use axum::http::header::CONTENT_TYPE;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use include_dir::Dir;
use quicktag::QuickTagFile;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::runtime::Builder;
use waxlab_player::AudioSources;
use waxlab_shared::{PORT, WEBSERVER_CALLBACKS};

mod app;
pub mod browser;
// Moved to waxlab-app (refactor phase 3); old paths kept for callers
pub use waxlab_app::{analyzer, quicktag, similarity, stems, tageditor};
pub mod socket;
pub mod streaming;

static CLIENT_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../client/dist");

// Should have data from arguments and other flags (eg. port / host in future)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartContext {
    pub server_mode: bool,
    pub start_path: Option<String>,
    pub expose: bool,
    pub browser: bool,
}

/// HTTP + websocket routes of the app (also used by the protocol tests)
pub fn build_router(context: StartContext) -> Router {
    Router::new()
        .route("/thumb", get(get_thumb))
        .route("/audio", get(get_audio))
        .route("/audio_stretch", get(get_audio_stretch))
        .route("/audio_info", get(streaming::get_audio_info))
        .route("/audio_file", get(streaming::get_audio_file))
        .route("/waveform", get(streaming::get_waveform))
        .route("/peaks", get(streaming::get_peaks))
        .route("/spectrogram", get(get_spectrogram))
        .route("/ws", get(get_ws))
        .route("/spotify", get(get_spotify_callback))
        .route("/oauth/{platform}", get(get_oauth_callback))
        .route("/{*path}", get(get_static_file))
        .route("/", get(get_static_file))
        .with_state(context)
}

fn start_async_runtime(context: StartContext) -> Result<(), Error> {
    waxlab_stream::ytdlp::update_in_background();
    let expose = context.expose;
    Builder::new_multi_thread().enable_all().build()?.block_on(async move {
        let app = build_router(context);

        // Start http server
        let host = match expose {
            true => format!("0.0.0.0:{}", *PORT),
            false => format!("127.0.0.1:{}", *PORT),
        };
        info!("Starting web server on: http://{host}");
        let listener = TcpListener::bind(host).await?;
        axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await?;

        Ok::<(), Error>(())
    })?;
    Ok(())
}

/// Serve assets file
async fn get_static_file(request: Request<Body>) -> impl IntoResponse {
    let mut path = request.uri().to_string();
    // Index HTML
    if path == "/" {
        path = "/index.html".to_string();
    }
    path = path[1..].to_string();

    // Static files
    if let Some(file) = CLIENT_DIR.get_file(&path) {
        let mime = mime_guess::from_path(&path)
            .first()
            .unwrap_or(mime::APPLICATION_OCTET_STREAM);
        return (
            StatusCode::OK,
            [(CONTENT_TYPE, mime.to_string())],
            file.contents().to_vec(),
        );
    }

    (
        StatusCode::NOT_FOUND,
        [(CONTENT_TYPE, "text/plain".to_string())],
        "Not found".as_bytes().to_vec(),
    )
}

#[derive(Debug, Clone, Deserialize)]
struct GetQueryPath {
    path: String,
}

#[derive(Debug, Clone, Deserialize)]
struct GetAudioStretchQuery {
    path: String,
    ratio: f64,
    #[serde(default)]
    semitones: i32,
}

#[derive(Debug, Clone, Deserialize)]
struct GetSpectrogramQuery {
    path: String,
    scale: Option<String>,
}

pub(crate) fn find_ffmpeg() -> Option<String> {
    waxlab_media::ffmpeg().map(String::from)
}

/// Serve spectrogram PNG generated via ffmpeg
async fn get_spectrogram(Query(GetSpectrogramQuery { path, scale }): Query<GetSpectrogramQuery>) -> impl IntoResponse {
    let scale = match scale.as_deref() {
        Some("log") => "log",
        _ => "lin",
    };

    let result = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, String> {
        let filter = format!("showspectrumpic=s=1200x560:mode=combined:color=intensity:legend=1:scale={scale}");
        let job =
            waxlab_media::FfmpegJob::new()
                .input(&path)
                .args(["-lavfi", &filter, "-f", "image2pipe", "-vcodec", "png"]);
        waxlab_media::capture(&job, &waxlab_media::Control::default())
            .map_err(|e| format!("Failed generating spectrogram: {e}"))
    })
    .await
    .unwrap_or_else(|e| Err(format!("Task failed: {e}")));

    match result {
        Ok(png) => (StatusCode::OK, [(CONTENT_TYPE, "image/png".to_string())], png),
        Err(e) => {
            warn!("Spectrogram error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                [(CONTENT_TYPE, "text/plain".to_string())],
                e.into_bytes(),
            )
        }
    }
}

/// Serve thumbnail
async fn get_thumb(Query(GetQueryPath { path }): Query<GetQueryPath>) -> impl IntoResponse {
    match QuickTagFile::get_art(&path) {
        Ok(art) => (StatusCode::OK, [(CONTENT_TYPE, "image/jpeg".to_string())], art),
        Err(e) => {
            warn!("Error loading album art: {} File: {}", e, path);
            (
                StatusCode::NOT_FOUND,
                [(CONTENT_TYPE, "text/plain".to_string())],
                format!("Error loading album art: {} File: {}", e, path).into_bytes(),
            )
        }
    }
}

/// Serve audio
async fn get_audio(Query(GetQueryPath { path }): Query<GetQueryPath>) -> impl IntoResponse {
    let data = tokio::task::spawn_blocking(move || match AudioSources::from_path(&path).map(|s| s.generate_wav()) {
        Ok(Ok(wav)) => wav,
        Ok(Err(e)) => {
            warn!("Failed generating wav: {e}");
            vec![]
        }
        Err(e) => {
            warn!("Failed opening audio file {path}: {e}");
            vec![]
        }
    })
    .await
    .unwrap_or(vec![]);

    // Empty 404 on error
    if data.is_empty() {
        return (StatusCode::NOT_FOUND, [(CONTENT_TYPE, "text/plain")], vec![]);
    }
    (StatusCode::OK, [(CONTENT_TYPE, "audio/wav")], data)
}

pub(crate) fn append_atempo_chain(chain: &mut String, tempo: f64) {
    let mut rem = tempo.clamp(0.125, 8.0);
    while rem > 2.0 {
        if !chain.is_empty() {
            chain.push(',');
        }
        chain.push_str("atempo=2.0");
        rem /= 2.0;
    }
    while rem < 0.5 {
        if !chain.is_empty() {
            chain.push(',');
        }
        chain.push_str("atempo=0.5");
        rem /= 0.5;
    }
    if !chain.is_empty() {
        chain.push(',');
    }
    chain.push_str(&format!("atempo={rem:.5}"));
}

async fn get_audio_stretch(
    Query(GetAudioStretchQuery { path, ratio, semitones }): Query<GetAudioStretchQuery>,
) -> impl IntoResponse {
    let data = tokio::task::spawn_blocking(move || -> Vec<u8> {
        let r = ratio.clamp(0.25, 4.0);
        let st = semitones.clamp(-12, 12);
        let mut chain = String::new();
        if st != 0 {
            let p = 2.0f64.powf(st as f64 / 12.0);
            chain.push_str(&format!("aresample=44100,asetrate=44100*{p:.6},aresample=44100"));
            append_atempo_chain(&mut chain, r / p);
        } else {
            append_atempo_chain(&mut chain, r);
        }

        let job =
            waxlab_media::FfmpegJob::new()
                .input(&path)
                .args(["-filter:a", &chain, "-f", "wav", "-c:a", "pcm_s16le"]);
        waxlab_media::capture(&job, &waxlab_media::Control::default()).unwrap_or_else(|e| {
            warn!("ffmpeg atempo failed: {e}");
            vec![]
        })
    })
    .await
    .unwrap_or_default();

    if data.is_empty() {
        return (StatusCode::NOT_FOUND, [(CONTENT_TYPE, "text/plain")], vec![]);
    }
    (StatusCode::OK, [(CONTENT_TYPE, "audio/wav")], data)
}

/// WS connection
async fn get_ws(ws: WebSocketUpgrade, State(context): State<StartContext>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| {
        debug!("WS Connected!");
        async move {
            match socket::handle_ws_connection(socket, context).await {
                Ok(_) => {}
                Err(e) => warn!("WS connection error: {e}"),
            }
            debug!("WS Disconnected!");
        }
    })
}

/// Spotify token callback
async fn get_spotify_callback(request: Request<Body>) -> impl IntoResponse {
    info!("Got Spotify token from callback");
    WEBSERVER_CALLBACKS
        .lock()
        .unwrap()
        .insert("spotify".to_string(), request.uri().to_string());
    (
        StatusCode::OK,
        [(CONTENT_TYPE, "text/html")],
        include_str!("../../../assets/spotify_callback.html"),
    )
}

/// OAuth redirect for Stream platforms (Spotify / TIDAL / YouTube)
async fn get_oauth_callback(
    axum::extract::Path(platform): axum::extract::Path<String>,
    request: Request<Body>,
) -> impl IntoResponse {
    let Some(platform) = waxlab_stream::Platform::from_id(&platform) else {
        return (
            StatusCode::NOT_FOUND,
            [(CONTENT_TYPE, "text/plain")],
            "Unknown platform".to_string(),
        );
    };
    info!("Got OAuth callback for {}", platform.id());
    WEBSERVER_CALLBACKS
        .lock()
        .unwrap()
        .insert(waxlab_stream::oauth::callback_key(platform), request.uri().to_string());
    (
        StatusCode::OK,
        [(CONTENT_TYPE, "text/html")],
        include_str!("../../../assets/oauth_callback.html").to_string(),
    )
}

// Start everything
pub fn start_all(context: StartContext) -> Result<(), Error> {
    if context.expose {
        warn!("Server is exposed to public!");
    }

    // Open in browser with 1s delay to allow the srever to load
    if context.browser {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(1));
            webbrowser::open(&format!("http://localhost:{}", *PORT)).ok();
        });
    }

    start_async_runtime(context.clone())?;
    Ok(())
}

/// Ask an idle detached transfer worker (if running) to exit cleanly on app shutdown.
pub fn shutdown_transfer_worker_if_idle() {
    socket::transfer_bridge().shutdown_worker_if_idle();
}
