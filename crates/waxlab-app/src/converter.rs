//! Converter (task 3.5): batch conversion (`ConverterStart/Stop`) and single conversions
//! (`ConvertAudio`, stream downloads).
//!
//! Every output is written through the transcoder's temporary + atomic replace, its name is
//! claimed while it is being written (R-008), and the original is only trashed / deleted once the
//! output is complete and is not the original itself (R-003).

use crate::context::AppContext;
use crate::jobs::{run_pool, JobKind, Policy, Ticket};
use anyhow::{anyhow, Error};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use waxlab_tag::StopToken;

/// Converter events
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum ConverterEvent {
    /// One file converted from another feature (Explorer, downloads)
    ConvertAudioDone(crate::events::FileOutcome),
    ConverterStart {
        files: usize,
    },
    ConverterProgress {
        status: ConvertStatus,
    },
    ConverterDone {
        stopped: bool,
    },
}

/// One file of a converter run
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ConvertStatus {
    pub path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub output_path: Option<PathBuf>,
    pub state: ConvertState,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum ConvertState {
    Done,
    Skipped,
    Failed,
}

crate::event_value!(ConverterEvent);

fn default_true() -> bool {
    true
}
fn default_keep() -> String {
    "keep".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct ConverterConfig {
    pub path: Option<PathBuf>,
    pub out_dir: Option<PathBuf>,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub subfolders: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub keep_subfolders: bool,
    /// Preset id (`waxlab_media::presets`) or `"same"`
    pub format: String,
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub skip_same_format: bool,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub overwrite: bool,
    #[serde(default = "default_true")]
    #[ts(as = "Option<bool>", optional)]
    pub copy_tags: bool,
    /// `keep`, `trash` or `delete`
    #[serde(default = "default_keep")]
    #[ts(as = "Option<String>", optional)]
    pub original_action: String,
}

impl ConverterConfig {
    /// One file to `format`, keeping it, trashing it or deleting it afterwards
    pub fn single(format: &str, delete_original: Option<bool>) -> ConverterConfig {
        ConverterConfig {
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
            original_action: match delete_original {
                Some(true) => "trash",
                Some(false) => "delete",
                None => "keep",
            }
            .to_string(),
        }
    }
}

/// Where the output of `path` goes
fn dest_dir(path: &Path, config: &ConverterConfig, base_dir: Option<&Path>) -> Result<PathBuf, Error> {
    let orig_parent = path.parent().ok_or_else(|| anyhow!("Invalid file path"))?;
    Ok(match config.out_dir.as_ref().filter(|p| !p.as_os_str().is_empty()) {
        Some(out_root) => match base_dir.filter(|_| config.keep_subfolders) {
            Some(base) => match orig_parent.strip_prefix(base) {
                Ok(rel) => out_root.join(rel),
                Err(_) => out_root.clone(),
            },
            None => out_root.clone(),
        },
        None => orig_parent.to_path_buf(),
    })
}

/// Two extensions of one format ("aif" and "aiff", "oga" and "ogg") count as the same (C6)
fn same_format(a: &str, b: &str) -> bool {
    use waxlab_media::formats::by_extension;
    a.eq_ignore_ascii_case(b) || matches!((by_extension(a), by_extension(b)), (Some(x), Some(y)) if x.id == y.id)
}

/// Convert one file. Returns `(output, skipped)`. `stop` kills ffmpeg mid-file.
pub fn convert_file(
    ctx: &AppContext,
    path: &Path,
    config: &ConverterConfig,
    base_dir: Option<&Path>,
    stop: Option<&StopToken>,
) -> Result<(PathBuf, bool), Error> {
    let src_ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
    let encoding = ctx.media.resolve_for(&config.format, path)?;
    let ext = encoding.ext;
    if config.skip_same_format && same_format(src_ext, ext) {
        return Ok((path.to_path_buf(), true));
    }
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("Invalid file name"))?;

    let fs = ctx.fs.as_ref();
    let dest_dir = dest_dir(path, config, base_dir)?;
    waxlab_fs::create_dir_all(fs, &dest_dir)?;
    let exists = |p: &Path| fs.symlink_metadata(p).is_ok();

    let desired = dest_dir.join(format!("{stem}.{ext}"));
    // Same file under another spelling counts too ("Track.MP3" -> "Track.mp3" on macOS/Windows)
    let replacing_self = fs.same_file(&desired, path);
    let claim = ctx.claims.reserve(|claimed| {
        let taken = |p: &Path| claimed(p) || exists(p);
        let replace_ok = if replacing_self {
            config.overwrite || config.original_action == "delete" || config.original_action == "trash"
        } else {
            !exists(&desired) || config.overwrite
        };
        if !claimed(&desired) && replace_ok {
            return Ok(desired.clone());
        }
        (1..1000)
            .map(|i| match i {
                1 => dest_dir.join(format!("{stem} (converted).{ext}")),
                _ => dest_dir.join(format!("{stem} (converted {i}).{ext}")),
            })
            .find(|c| !taken(c))
            .ok_or_else(|| anyhow!("No free output name for {:?}", desired))
    })?;
    let output = claim.path().to_path_buf();

    let mut job = waxlab_media::FfmpegJob::new().input(path);
    if config.copy_tags {
        job = job.args(["-map_metadata", "0"]);
    }
    job = job
        .encoding(&encoding)
        .args(encoding.rate_and_channel_args(config.sample_rate, config.channels));
    let cancel = || stop.is_some_and(|s| s.is_stopped());
    let ctl = waxlab_media::Control {
        cancel: Some(&cancel),
        progress: None,
    };
    ctx.media.transcode_with(&job, &output, &ctl, &|tmp| {
        if config.copy_tags {
            if let Err(e) = copy_tags_and_art(path, tmp) {
                log::warn!("Failed copying tags/artwork during conversion {path:?} -> {output:?}: {e}");
            }
        }
        Ok(())
    })?;

    if !fs.same_file(&output, path) {
        match config.original_action.as_str() {
            "trash" => waxlab_fs::trash(fs, &[path.to_path_buf()])?,
            "delete" => waxlab_fs::delete_permanently(fs, path)?,
            _ => {}
        }
    }
    ctx.library.file_moved(path, &output, config.original_action == "keep");
    Ok((output, false))
}

/// Convert one file to `format` with tags and artwork. `delete_original`: None keeps it,
/// `Some(true)` trashes it, `Some(false)` deletes it (replacing in place when the format is the
/// same).
pub fn convert_audio(
    ctx: &AppContext,
    path: &Path,
    format: &str,
    delete_original: Option<bool>,
) -> Result<PathBuf, Error> {
    Ok(convert_file(ctx, path, &ConverterConfig::single(format, delete_original), None, None)?.0)
}

/// Convert one file (player / context menu) in the background:
/// `convertAudioDone {status: ok, outputPath}` or `{status: error, error}`
pub fn convert_one(
    ctx: &AppContext,
    path: PathBuf,
    format: String,
    delete_original: bool,
) -> tokio::task::JoinHandle<()> {
    let ctx = ctx.clone();
    // A bug while converting still answers the UI (5.5)
    let done = ConverterEvent::ConvertAudioDone(crate::events::FileOutcome::error("internal error (see the log)"));
    crate::jobs::spawn_blocking_guarded(ctx.events.clone(), "The conversion", Some(done.into()), move || {
        let result = convert_audio(&ctx, &path, &format, delete_original.then_some(true));
        let msg = ConverterEvent::ConvertAudioDone(result.into());
        ctx.events.emit(msg.into());
    })
}

/// Start a batch: stops a previous one, which drains before this one converts anything
pub fn start(ctx: &AppContext, config: ConverterConfig, files: Option<Vec<PathBuf>>) -> tokio::task::JoinHandle<()> {
    let ticket = ctx.jobs.begin(JobKind::Converter, Policy::Restart);
    let ctx = ctx.clone();
    let done = ConverterEvent::ConverterDone { stopped: false };
    crate::jobs::spawn_guarded(ctx.events.clone(), "The converter", Some(done.into()), async move {
        match ticket {
            Ok(t) => run(ctx, t, config, files).await,
            Err(e) => log::error!("converter: {e}"),
        }
    })
}

pub fn stop(ctx: &AppContext) {
    ctx.jobs.stop(JobKind::Converter);
}

/// Events: `converterStart {files}`, `converterProgress {status}` per file (none for files cut
/// by Stop), `converterDone {stopped}` once nothing is writing any more
pub async fn run(ctx: AppContext, ticket: Ticket, config: ConverterConfig, files: Option<Vec<PathBuf>>) {
    let run = ticket.run().await;
    let request = serde_json::json!({ "config": &config, "files": &files });
    // Folder walk can take long on big/external drives
    let cfg = config.clone();
    let (list, base_dir) = tokio::task::spawn_blocking(move || {
        let base_dir = match (&files, cfg.path.as_deref()) {
            (None, Some(p)) if crate::scan::is_m3u_file(p) => p.parent().map(Path::to_path_buf),
            _ => cfg.path.clone(),
        };
        (
            crate::scan::batch_files(files, cfg.path.as_deref(), cfg.subfolders),
            base_dir,
        )
    })
    .await
    .unwrap_or_default();
    let log = crate::tooljobs::JobLog::begin(&ctx.tool_jobs, crate::tooljobs::ToolKind::Converter, &request);
    let list = log.remaining(list);
    ctx.events
        .emit(ConverterEvent::ConverterStart { files: list.len() }.into());
    log.set_total(list.len());

    // A few files at a time: ffmpeg encoders are mostly single threaded
    let workers = std::thread::available_parallelism()
        .map(|n| n.get() / 2)
        .unwrap_or(2)
        .clamp(1, 4);
    let worker_ctx = ctx.clone();
    let token = run.token.clone();
    let out = run_pool(
        list,
        workers,
        &run.token,
        move |file: PathBuf, t| {
            let res = convert_file(&worker_ctx, &file, &config, base_dir.as_deref(), Some(t.stop_token()));
            (file, res)
        },
        |(file, res)| {
            // Killed by Stop: not a failure
            if res.is_err() && token.is_stopped() {
                return;
            }
            let status = match res {
                Ok((out, skipped)) => ConvertStatus {
                    path: file,
                    output_path: Some(out),
                    state: if skipped {
                        ConvertState::Skipped
                    } else {
                        ConvertState::Done
                    },
                    error: None,
                },
                Err(e) => ConvertStatus {
                    path: file,
                    output_path: None,
                    state: ConvertState::Failed,
                    error: Some(e.to_string()),
                },
            };
            log.converter(ctx.fs.as_ref(), &status);
            ctx.events.emit(ConverterEvent::ConverterProgress { status }.into());
        },
    )
    .await;
    crate::jobs::report_panicked(&ctx.events, "The converter", &out);
    log.finish(out.stopped);
    ctx.events
        .emit(ConverterEvent::ConverterDone { stopped: out.stopped }.into());
}

/// Copy every tag and picture of `src` into `dst` (a freshly converted file)
pub fn copy_tags_and_art(src_path: &Path, dst_path: &Path) -> Result<(), Error> {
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
