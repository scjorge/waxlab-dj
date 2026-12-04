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

pub mod analyzer;
pub mod browser;
pub mod quicktag;
pub mod similarity;
pub mod socket;
pub mod stems;
pub mod streaming;
pub mod tageditor;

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

/// Windows Explorer with the file selected. Explorer parses its own command line: the path must
/// be quoted on its own (`/select,"C:\a b\c.mp3"`), which std's argument quoting can't produce.
#[cfg(windows)]
pub(crate) fn reveal_in_explorer(path: &std::path::Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn();
}

pub(crate) fn find_ffmpeg() -> Option<String> {
    waxlab_shared::sys::ffmpeg().map(String::from)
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
            || matches!(
                upper.as_str(),
                "APIC"
                    | "COVR"
                    | "METADATA_BLOCK_PICTURE"
                    | "PRIV"
                    | "TSSE"
                    | "©TOO"
                    | "TDRC"
                    | "TYER"
                    | "TDAT"
                    | "DATE"
                    | "©DAY"
            )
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
            let desc = if pic.description.is_empty() {
                None
            } else {
                Some(pic.description.as_str())
            };
            dst.set_art(pic.kind, &pic.mime, desc, pic.data);
        }
    }

    dst.save_file(dst_path)?;
    Ok(())
}

fn default_true() -> bool {
    true
}
fn default_keep() -> String {
    "keep".to_string()
}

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
        "mp3_320" => Ok((
            "mp3",
            vec!["-vn", "-c:a", "libmp3lame", "-b:a", "320k", "-id3v2_version", "3"],
        )),
        "mp3_256" => Ok((
            "mp3",
            vec!["-vn", "-c:a", "libmp3lame", "-b:a", "256k", "-id3v2_version", "3"],
        )),
        "mp3_192" => Ok((
            "mp3",
            vec!["-vn", "-c:a", "libmp3lame", "-b:a", "192k", "-id3v2_version", "3"],
        )),
        "mp3_v0" => Ok((
            "mp3",
            vec!["-vn", "-c:a", "libmp3lame", "-q:a", "0", "-id3v2_version", "3"],
        )),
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
/// Output paths currently being written by a converter worker
static CONVERT_OUTPUTS: std::sync::Mutex<std::collections::BTreeSet<std::path::PathBuf>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());
static CONVERT_TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Releases a claimed converter output path when the conversion ends (success or not)
struct OutputClaim(std::path::PathBuf);
impl Drop for OutputClaim {
    fn drop(&mut self) {
        CONVERT_OUTPUTS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.0);
    }
}

pub(crate) fn convert_audio_with_config(
    path: &std::path::Path,
    config: &ConverterConfig,
    base_dir: Option<&std::path::Path>,
    stop: Option<&waxlab_tag::StopToken>,
) -> Result<(std::path::PathBuf, bool), Error> {
    let ffmpeg = find_ffmpeg().ok_or_else(|| anyhow!("ffmpeg not found"))?;
    let (ext, args) = format_ffmpeg_args(&config.format)?;

    let same_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case(ext))
        .unwrap_or(false);
    if config.skip_same_format && same_ext {
        return Ok((path.to_path_buf(), true));
    }

    let orig_parent = path.parent().ok_or_else(|| anyhow!("Invalid file path"))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("Invalid file name"))?;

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
        }
        None => orig_parent.to_path_buf(),
    };
    std::fs::create_dir_all(&dest_dir)?;

    let desired_output = dest_dir.join(format!("{stem}.{ext}"));
    // Same file under another spelling counts too ("Track.MP3" -> "Track.mp3" on macOS/Windows)
    let replacing_self = waxlab_shared::sys::same_file(&desired_output, path);
    // Converter workers run in parallel: an output name claimed by another worker counts as taken,
    // so two inputs with the same stem (a.flac + a.wav) can never write the same file.
    let mut reserved = CONVERT_OUTPUTS.lock().unwrap_or_else(|e| e.into_inner());
    let taken = |p: &std::path::Path| reserved.contains(p) || p.exists();
    let output = if reserved.contains(&desired_output) {
        None
    } else if replacing_self
        && (config.overwrite || config.original_action == "delete" || config.original_action == "trash")
    {
        Some(desired_output.clone())
    } else if !desired_output.exists() || (config.overwrite && !replacing_self) {
        Some(desired_output.clone())
    } else {
        None
    };
    let output = match output {
        Some(o) => o,
        None => (1..1000)
            .map(|i| {
                if i == 1 {
                    dest_dir.join(format!("{stem} (converted).{ext}"))
                } else {
                    dest_dir.join(format!("{stem} (converted {i}).{ext}"))
                }
            })
            .find(|c| !taken(c))
            .ok_or_else(|| anyhow!("No free output name for {:?}", desired_output))?,
    };
    reserved.insert(output.clone());
    drop(reserved);
    let _claim = OutputClaim(output.clone());

    // ffmpeg writes into a hidden temp next to the output; it is only renamed over the final
    // name once complete. A crash/power loss mid-conversion leaves the original untouched and
    // never a half-written file under the real name (stale temps are reclaimed by the library scan).
    let out_stem = output.file_stem().and_then(|s| s.to_str()).unwrap_or(stem);
    let tmp_seq = CONVERT_TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp_output = dest_dir.join(format!(".{out_stem}.wlconv.{}-{tmp_seq}.{ext}", std::process::id()));
    let _ = std::fs::remove_file(&tmp_output);

    let mut cmd = waxlab_shared::sys::command(ffmpeg);
    cmd.arg("-y").arg("-v").arg("error").arg("-nostdin").arg("-i").arg(path);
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
    cmd.arg(&tmp_output);

    // Run ffmpeg as a child so Stop can kill it mid-file instead of waiting for it to finish
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return Err(e.into()),
    };
    let stderr_reader = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut buf = String::new();
            let _ = std::io::Read::read_to_string(&mut err, &mut buf);
            buf
        })
    });
    let status = loop {
        if stop.map_or(false, |s| s.is_stopped()) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&tmp_output);
            return Err(anyhow!("Stopped"));
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(e) => {
                let _ = child.kill();
                let _ = std::fs::remove_file(&tmp_output);
                return Err(e.into());
            }
        }
    };
    let stderr = stderr_reader.and_then(|h| h.join().ok()).unwrap_or_default();
    if !status.success() {
        let _ = std::fs::remove_file(&tmp_output);
        let err = stderr.trim().to_string();
        return Err(anyhow!(if err.is_empty() {
            "ffmpeg conversion failed".to_string()
        } else {
            err
        }));
    }

    if config.copy_tags {
        if let Err(e) = copy_tags_and_art(path, &tmp_output) {
            warn!(
                "Failed copying tags/artwork during conversion {:?} -> {:?}: {e}",
                path, output
            );
        }
    }

    // Make the data durable before it replaces anything
    if let Err(e) = waxlab_shared::sys::sync_file(&tmp_output) {
        let _ = std::fs::remove_file(&tmp_output);
        return Err(e.into());
    }
    if let Err(e) = std::fs::rename(&tmp_output, &output) {
        let _ = std::fs::remove_file(&tmp_output);
        return Err(e.into());
    }
    waxlab_shared::sys::sync_dir(&dest_dir);

    if !waxlab_shared::sys::same_file(&output, path) {
        match config.original_action.as_str() {
            "trash" => {
                trash::delete(path)?;
            }
            "delete" => {
                std::fs::remove_file(path)?;
            }
            _ => {}
        }
    }
    Ok((output, false))
}

/// Convert an audio file to `format` using ffmpeg, preserving all tags & artwork.
/// `delete_original`: `None` = keep, `Some(true)` = move to trash, `Some(false)` = delete permanently (replacing in-place if same extension).
pub(crate) fn convert_audio_file(
    path: &std::path::Path,
    format: &str,
    delete_original: Option<bool>,
) -> Result<std::path::PathBuf, Error> {
    let original_action = match delete_original {
        Some(true) => "trash",
        Some(false) => "delete",
        None => "keep",
    }
    .to_string();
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
    let (out, _) = convert_audio_with_config(path, &cfg, None, None)?;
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
        let out = waxlab_shared::sys::command(ffmpeg)
            .args([
                "-v",
                "error",
                "-i",
                &path,
                "-lavfi",
                &filter,
                "-f",
                "image2pipe",
                "-vcodec",
                "png",
                "-",
            ])
            .output()
            .map_err(|e| format!("Failed running ffmpeg: {e}"))?;
        if !out.status.success() || out.stdout.is_empty() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err.is_empty() {
                "Failed generating spectrogram".to_string()
            } else {
                err
            });
        }
        Ok(out.stdout)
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
        let Some(ffmpeg) = find_ffmpeg() else {
            return vec![];
        };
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

        match waxlab_shared::sys::command(ffmpeg)
            .arg("-y")
            .arg("-v")
            .arg("error")
            .arg("-i")
            .arg(&path)
            .arg("-filter:a")
            .arg(&chain)
            .arg("-f")
            .arg("wav")
            .arg("-c:a")
            .arg("pcm_s16le")
            .arg("pipe:1")
            .output()
        {
            Ok(out) if out.status.success() => out.stdout,
            Ok(out) => {
                warn!("ffmpeg atempo failed: {}", String::from_utf8_lossy(&out.stderr));
                vec![]
            }
            Err(e) => {
                warn!("Failed running ffmpeg atempo: {e}");
                vec![]
            }
        }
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

#[cfg(test)]
mod converter_tests {
    use super::*;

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
        let ok = std::process::Command::new(find_ffmpeg().expect("ffmpeg"))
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
        if waxlab_shared::sys::ffmpeg_for_test("parallel_workers_never_share_an_output").is_none() {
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
        {
            let claims = CONVERT_OUTPUTS.lock().unwrap();
            assert!(!claims.contains(&oa) && !claims.contains(&ob));
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn uppercase_extension_with_delete_keeps_the_output() {
        if waxlab_shared::sys::ffmpeg_for_test("uppercase_extension_with_delete_keeps_the_output").is_none() {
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
    fn converts_via_temp_and_replaces_in_place() {
        if waxlab_shared::sys::ffmpeg_for_test("converts_via_temp_and_replaces_in_place").is_none() {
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
}
