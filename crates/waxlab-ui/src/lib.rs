#[macro_use] extern crate log;
#[macro_use] extern crate anyhow;
#[macro_use] extern crate include_dir;
#[macro_use] extern crate waxlab_shared;

use std::net::SocketAddr;
use std::time::Duration;
use anyhow::Error;
use axum::body::Body;
use axum::extract::{Query, WebSocketUpgrade, State, Request};
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::Router;
use axum::routing::get;
use include_dir::Dir;
use waxlab_player::AudioSources;
use serde::{Serialize, Deserialize};
use quicktag::QuickTagFile;
use tokio::runtime::Builder;
use tokio::net::TcpListener;
use waxlab_shared::{PORT, WEBSERVER_CALLBACKS};

pub mod socket;
pub mod browser;
pub mod quicktag;
pub mod tageditor;
pub mod analyzer;
pub mod similarity;
pub mod stems;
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

fn start_async_runtime(context: StartContext) -> Result<(), Error> {
    waxlab_stream::ytdlp::update_in_background();
    let expose = context.expose;
    Builder::new_multi_thread().enable_all().build()?.block_on(async move {
        // Register routes
        let app = Router::new()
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
            .with_state(context);

        // Start http server
        let host = match expose {
            true => format!("0.0.0.0:{}", *PORT),
            false => format!("127.0.0.1:{}", *PORT)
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
        let mime = mime_guess::from_path(&path).first().unwrap_or(mime::APPLICATION_OCTET_STREAM);
        return (StatusCode::OK, [(CONTENT_TYPE, mime.to_string())], file.contents().to_vec());
    }

    (StatusCode::NOT_FOUND, [(CONTENT_TYPE, "text/plain".to_string())], "Not found".as_bytes().to_vec())
}

#[derive(Debug, Clone, Deserialize)]
struct GetQueryPath {
    path: String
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
    for candidate in ["ffmpeg", "/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg"] {
        if std::process::Command::new(candidate).arg("-version").output().is_ok() {
            return Some(candidate.to_string());
        }
    }
    None
}

pub(crate) fn copy_tags_and_art(src_path: &std::path::Path, dst_path: &std::path::Path) -> Result<(), Error> {
    use waxlab_tag::{Field, Tag};

    let src_wrap = Tag::load_file(src_path, false)?;
    let src_fmt = src_wrap.format();
    let src = src_wrap.tag();

    let mut dst_wrap = Tag::load_file(dst_path, true)?;
    let dst = dst_wrap.tag_mut();

    if let Some(sep) = src.get_separator() {
        dst.set_separator(&sep);
    }

    let fields = [
        Field::Title,
        Field::Artist,
        Field::Album,
        Field::AlbumArtist,
        Field::Key,
        Field::BPM,
        Field::Genre,
        Field::Style,
        Field::Label,
        Field::ISRC,
        Field::CatalogNumber,
        Field::Version,
        Field::Remixer,
        Field::Mood,
        Field::DiscNumber,
    ];

    for field in &fields {
        if let Some(vals) = src.get_field(field.clone()) {
            let clean: Vec<String> = vals.into_iter().filter(|v| !v.is_empty()).collect();
            if !clean.is_empty() {
                dst.set_field(field.clone(), clean, true);
            }
        }
    }

    if let Some(track_nums) = src.get_field(Field::TrackNumber) {
        if let Some(num) = track_nums.first().filter(|s| !s.is_empty()) {
            let total = src
                .get_field(Field::TrackTotal)
                .and_then(|v| v.first().and_then(|s| s.parse::<u16>().ok()));
            dst.set_track_number(num, total, true);
        }
    }

    if let Some(date) = src.get_date() {
        dst.set_date(&date, true);
    }

    if let Some(rating) = src.get_rating() {
        dst.set_rating(rating, true);
    }

    // Copy any custom / non-standard tags (e.g. 1T_*, comments, DJ tags)
    let mut handled_keys: Vec<&'static str> = fields.iter().map(|f| f.by_format(&src_fmt)).collect();
    handled_keys.push(Field::TrackNumber.by_format(&src_fmt));
    handled_keys.push(Field::TrackTotal.by_format(&src_fmt));
    handled_keys.push(Field::Duration.by_format(&src_fmt));

    for (key, vals) in src.all_tags() {
        let upper = key.to_uppercase();
        if handled_keys.iter().any(|k| k.eq_ignore_ascii_case(&key))
            || matches!(upper.as_str(), "APIC" | "COVR" | "METADATA_BLOCK_PICTURE" | "PRIV" | "TSSE" | "©TOO" | "TDRC" | "TYER" | "TDAT" | "DATE" | "©DAY")
        {
            continue;
        }
        let clean: Vec<String> = vals.into_iter().filter(|v| !v.is_empty()).collect();
        if !clean.is_empty() {
            dst.set_raw(&key, clean, true);
        }
    }

    // Copy all artwork
    for pic in src.get_art() {
        if !pic.data.is_empty() {
            let desc = if pic.description.is_empty() { None } else { Some(pic.description.as_str()) };
            dst.set_art(pic.kind, &pic.mime, desc, pic.data);
        }
    }

    dst.save_file(dst_path)?;
    Ok(())
}

fn default_true() -> bool { true }
fn default_keep() -> String { "keep".to_string() }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConverterConfig {
    pub path: Option<std::path::PathBuf>,
    pub out_dir: Option<std::path::PathBuf>,
    #[serde(default = "default_true")]
    pub subfolders: bool,
    #[serde(default)]
    pub keep_subfolders: bool,
    pub format: String,
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
    #[serde(default)]
    pub skip_same_format: bool,
    #[serde(default)]
    pub overwrite: bool,
    #[serde(default = "default_true")]
    pub copy_tags: bool,
    #[serde(default = "default_keep")]
    pub original_action: String,
}

fn format_ffmpeg_args(format: &str) -> Result<(&'static str, Vec<&'static str>), Error> {
    match format {
        "mp3_320" => Ok(("mp3", vec!["-vn", "-c:a", "libmp3lame", "-b:a", "320k", "-id3v2_version", "3"])),
        "mp3_256" => Ok(("mp3", vec!["-vn", "-c:a", "libmp3lame", "-b:a", "256k", "-id3v2_version", "3"])),
        "mp3_192" => Ok(("mp3", vec!["-vn", "-c:a", "libmp3lame", "-b:a", "192k", "-id3v2_version", "3"])),
        "mp3_v0" => Ok(("mp3", vec!["-vn", "-c:a", "libmp3lame", "-q:a", "0", "-id3v2_version", "3"])),
        "flac" => Ok(("flac", vec!["-vn", "-c:a", "flac"])),
        "wav" => Ok(("wav", vec!["-vn", "-c:a", "pcm_s16le"])),
        "wav_24" => Ok(("wav", vec!["-vn", "-c:a", "pcm_s24le"])),
        "aiff" => Ok(("aiff", vec!["-vn", "-c:a", "pcm_s16be"])),
        "aiff_24" => Ok(("aiff", vec!["-vn", "-c:a", "pcm_s24be"])),
        "m4a_256" => Ok(("m4a", vec!["-vn", "-c:a", "aac", "-b:a", "256k"])),
        "m4a_320" => Ok(("m4a", vec!["-vn", "-c:a", "aac", "-b:a", "320k"])),
        "ogg" => Ok(("ogg", vec!["-vn", "-c:a", "libvorbis", "-q:a", "8"])),
        "opus" => Ok(("opus", vec!["-vn", "-c:a", "libopus", "-b:a", "192k"])),
        other => Err(anyhow!("Unsupported target format: {other}")),
    }
}

pub(crate) fn is_hidden_or_system_entry(entry: &walkdir::DirEntry) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    name.starts_with('.')
        || name.eq_ignore_ascii_case("$RECYCLE.BIN")
        || name.eq_ignore_ascii_case("System Volume Information")
}

pub(crate) fn collect_converter_files(path: &std::path::Path, subfolders: bool) -> Vec<std::path::PathBuf> {
    let never_stop = std::sync::atomic::AtomicBool::new(false);
    collect_converter_files_with_progress(path, subfolders, &never_stop, |_, _| {})
}

pub(crate) fn collect_converter_files_with_progress<F>(
    path: &std::path::Path,
    subfolders: bool,
    stop: &std::sync::atomic::AtomicBool,
    mut on_progress: F,
) -> Vec<std::path::PathBuf>
where
    F: FnMut(usize, &std::path::Path),
{
    use std::sync::atomic::Ordering;
    const EXTS: &[&str] = &["mp3", "flac", "wav", "aiff", "aif", "m4a", "ogg", "opus", "aac", "wma"];
    let mut files = Vec::new();
    let walker = if subfolders {
        walkdir::WalkDir::new(path)
    } else {
        walkdir::WalkDir::new(path).max_depth(1)
    };
    let mut last_emit = std::time::Instant::now();
    for entry in walker
        .into_iter()
        .filter_entry(|e| !is_hidden_or_system_entry(e))
        .filter_map(|e| e.ok())
    {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        if entry.file_type().is_dir() {
            if last_emit.elapsed() >= std::time::Duration::from_millis(200) {
                on_progress(files.len(), entry.path());
                last_emit = std::time::Instant::now();
            }
        } else if entry.file_type().is_file() {
            if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                if EXTS.iter().any(|x| x.eq_ignore_ascii_case(ext)) {
                    files.push(entry.path().to_path_buf());
                    if last_emit.elapsed() >= std::time::Duration::from_millis(200) {
                        let parent = entry.path().parent().unwrap_or(path);
                        on_progress(files.len(), parent);
                        last_emit = std::time::Instant::now();
                    }
                }
            }
        }
    }
    files.sort();
    files
}

/// Convert an audio file according to `ConverterConfig`. Returns `(output_path, skipped)`.
pub(crate) fn convert_audio_with_config(
    path: &std::path::Path,
    config: &ConverterConfig,
    base_dir: Option<&std::path::Path>,
) -> Result<(std::path::PathBuf, bool), Error> {
    let ffmpeg = find_ffmpeg().ok_or_else(|| anyhow!("ffmpeg not found"))?;
    let (ext, args) = format_ffmpeg_args(&config.format)?;

    let same_ext = path.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case(ext)).unwrap_or(false);
    if config.skip_same_format && same_ext {
        return Ok((path.to_path_buf(), true));
    }

    let orig_parent = path.parent().ok_or_else(|| anyhow!("Invalid file path"))?;
    let stem = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| anyhow!("Invalid file name"))?;

    let dest_dir = match config.out_dir.as_ref().filter(|p| !p.as_os_str().is_empty()) {
        Some(out_root) => {
            if config.keep_subfolders {
                if let Some(base) = base_dir {
                    if let Ok(rel) = orig_parent.strip_prefix(base) {
                        out_root.join(rel)
                    } else {
                        out_root.to_path_buf()
                    }
                } else {
                    out_root.to_path_buf()
                }
            } else {
                out_root.to_path_buf()
            }
        },
        None => orig_parent.to_path_buf(),
    };
    std::fs::create_dir_all(&dest_dir)?;

    let desired_output = dest_dir.join(format!("{stem}.{ext}"));
    let replacing_self = desired_output == path;
    let (input_path, temp_input, output) = if replacing_self && (config.overwrite || config.original_action == "delete" || config.original_action == "trash") {
        let tmp = orig_parent.join(format!(".{stem}.onetagger-tmp.{ext}"));
        std::fs::rename(path, &tmp)?;
        (tmp.clone(), Some(tmp), desired_output)
    } else if !desired_output.exists() || config.overwrite {
        (path.to_path_buf(), None, desired_output)
    } else {
        let mut output = desired_output;
        for i in 1..1000 {
            let candidate = if i == 1 {
                dest_dir.join(format!("{stem} (converted).{ext}"))
            } else {
                dest_dir.join(format!("{stem} (converted {i}).{ext}"))
            };
            if !candidate.exists() {
                output = candidate;
                break;
            }
        }
        (path.to_path_buf(), None, output)
    };

    let mut cmd = std::process::Command::new(ffmpeg);
    cmd.arg("-y").arg("-v").arg("error").arg("-i").arg(&input_path);
    if config.copy_tags {
        cmd.arg("-map_metadata").arg("0");
    }
    for a in args {
        cmd.arg(a);
    }
    if let Some(sr) = config.sample_rate {
        cmd.arg("-ar").arg(sr.to_string());
    }
    if let Some(ch) = config.channels {
        cmd.arg("-ac").arg(ch.to_string());
    }
    cmd.arg(&output);

    let out = cmd.output();
    match out {
        Ok(o) if o.status.success() => {},
        Ok(o) => {
            if let Some(tmp) = temp_input {
                let _ = std::fs::rename(&tmp, path);
            }
            let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
            return Err(anyhow!(if err.is_empty() { "ffmpeg conversion failed".to_string() } else { err }));
        },
        Err(e) => {
            if let Some(tmp) = temp_input {
                let _ = std::fs::rename(&tmp, path);
            }
            return Err(e.into());
        }
    }

    if config.copy_tags {
        if let Err(e) = copy_tags_and_art(&input_path, &output) {
            warn!("Failed copying tags/artwork during conversion {:?} -> {:?}: {e}", input_path, output);
        }
    }

    if let Some(tmp) = temp_input {
        let _ = std::fs::remove_file(&tmp);
    } else if output != path {
        match config.original_action.as_str() {
            "trash" => { trash::delete(path)?; },
            "delete" => { std::fs::remove_file(path)?; },
            _ => {}
        }
    }
    Ok((output, false))
}

/// Convert an audio file to `format` using ffmpeg, preserving all tags & artwork.
/// `delete_original`: `None` = keep, `Some(true)` = move to trash, `Some(false)` = delete permanently (replacing in-place if same extension).
pub(crate) fn convert_audio_file(path: &std::path::Path, format: &str, delete_original: Option<bool>) -> Result<std::path::PathBuf, Error> {
    let original_action = match delete_original {
        Some(true) => "trash",
        Some(false) => "delete",
        None => "keep",
    }.to_string();
    let cfg = ConverterConfig {
        path: None,
        out_dir: None,
        subfolders: false,
        keep_subfolders: false,
        format: format.to_string(),
        sample_rate: None,
        channels: None,
        skip_same_format: false,
        overwrite: delete_original == Some(false),
        copy_tags: true,
        original_action,
    };
    let (out, _) = convert_audio_with_config(path, &cfg, None)?;
    Ok(out)
}

/// Serve spectrogram PNG generated via ffmpeg
async fn get_spectrogram(Query(GetSpectrogramQuery { path, scale }): Query<GetSpectrogramQuery>) -> impl IntoResponse {
    let scale = match scale.as_deref() {
        Some("log") => "log",
        _ => "lin",
    };

    let result = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, String> {
        let ffmpeg = find_ffmpeg().ok_or_else(|| "ffmpeg not found".to_string())?;
        let filter = format!("showspectrumpic=s=1200x560:mode=combined:color=intensity:legend=1:scale={scale}");
        let out = std::process::Command::new(ffmpeg)
            .args(["-v", "error", "-i", &path, "-lavfi", &filter, "-f", "image2pipe", "-vcodec", "png", "-"])
            .output()
            .map_err(|e| format!("Failed running ffmpeg: {e}"))?;
        if !out.status.success() || out.stdout.is_empty() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err.is_empty() { "Failed generating spectrogram".to_string() } else { err });
        }
        Ok(out.stdout)
    }).await.unwrap_or_else(|e| Err(format!("Task failed: {e}")));

    match result {
        Ok(png) => (StatusCode::OK, [(CONTENT_TYPE, "image/png".to_string())], png),
        Err(e) => {
            warn!("Spectrogram error: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, [(CONTENT_TYPE, "text/plain".to_string())], e.into_bytes())
        }
    }
}

/// Serve thumbnail
async fn get_thumb(Query(GetQueryPath { path }): Query<GetQueryPath>) -> impl IntoResponse {
    match QuickTagFile::get_art(&path) {
        Ok(art) => (StatusCode::OK, [(CONTENT_TYPE, "image/jpeg".to_string())], art),
        Err(e) => {
            warn!("Error loading album art: {} File: {}", e, path);
            (StatusCode::NOT_FOUND, [(CONTENT_TYPE, "text/plain".to_string())], format!("Error loading album art: {} File: {}", e, path).into_bytes())
        }
    }
}

/// Serve audio
async fn get_audio(Query(GetQueryPath { path }): Query<GetQueryPath>) -> impl IntoResponse {
    let data = tokio::task::spawn_blocking(move || {
        match AudioSources::from_path(&path).map(|s| s.generate_wav()) {
            Ok(Ok(wav)) => wav,
            Ok(Err(e)) => {
                warn!("Failed generating wav: {e}");
                vec![]
            },
            Err(e) => {
                warn!("Failed opening audio file {path}: {e}");
                vec![]
            }
        }
    }).await.unwrap_or(vec![]);

    // Empty 404 on error
    if data.is_empty() {
        return (StatusCode::NOT_FOUND, [(CONTENT_TYPE, "text/plain")], vec![]);
    }
    (StatusCode::OK, [(CONTENT_TYPE, "audio/wav")], data)
}

pub(crate) fn append_atempo_chain(chain: &mut String, tempo: f64) {
    let mut rem = tempo.clamp(0.125, 8.0);
    while rem > 2.0 {
        if !chain.is_empty() { chain.push(','); }
        chain.push_str("atempo=2.0");
        rem /= 2.0;
    }
    while rem < 0.5 {
        if !chain.is_empty() { chain.push(','); }
        chain.push_str("atempo=0.5");
        rem /= 0.5;
    }
    if !chain.is_empty() { chain.push(','); }
    chain.push_str(&format!("atempo={rem:.5}"));
}

async fn get_audio_stretch(Query(GetAudioStretchQuery { path, ratio, semitones }): Query<GetAudioStretchQuery>) -> impl IntoResponse {
    let data = tokio::task::spawn_blocking(move || -> Vec<u8> {
        let Some(ffmpeg) = find_ffmpeg() else { return vec![]; };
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

        match std::process::Command::new(ffmpeg)
            .arg("-y")
            .arg("-v").arg("error")
            .arg("-i").arg(&path)
            .arg("-filter:a").arg(&chain)
            .arg("-f").arg("wav")
            .arg("-c:a").arg("pcm_s16le")
            .arg("pipe:1")
            .output()
        {
            Ok(out) if out.status.success() => out.stdout,
            Ok(out) => {
                warn!("ffmpeg atempo failed: {}", String::from_utf8_lossy(&out.stderr));
                vec![]
            },
            Err(e) => {
                warn!("Failed running ffmpeg atempo: {e}");
                vec![]
            }
        }
    }).await.unwrap_or_default();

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
                Ok(_) => {},
                Err(e) => warn!("WS connection error: {e}"),
            }
            debug!("WS Disconnected!");
        }
    })
}

/// Spotify token callback
async fn get_spotify_callback(request: Request<Body>) -> impl IntoResponse {
    info!("Got Spotify token from callback");
    WEBSERVER_CALLBACKS.lock().unwrap().insert("spotify".to_string(), request.uri().to_string());
    (StatusCode::OK, [(CONTENT_TYPE, "text/html")], include_str!("../../../assets/spotify_callback.html"))
}

/// OAuth redirect for Stream platforms (Spotify / TIDAL / YouTube)
async fn get_oauth_callback(axum::extract::Path(platform): axum::extract::Path<String>, request: Request<Body>) -> impl IntoResponse {
    let Some(platform) = waxlab_stream::Platform::from_id(&platform) else {
        return (StatusCode::NOT_FOUND, [(CONTENT_TYPE, "text/plain")], "Unknown platform".to_string());
    };
    info!("Got OAuth callback for {}", platform.id());
    WEBSERVER_CALLBACKS.lock().unwrap().insert(waxlab_stream::oauth::callback_key(platform), request.uri().to_string());
    (StatusCode::OK, [(CONTENT_TYPE, "text/html")], include_str!("../../../assets/oauth_callback.html").to_string())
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

