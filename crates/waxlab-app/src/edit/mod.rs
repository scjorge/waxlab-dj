//! Edit (task 3.10): the clip editor and the multitrack projects. Encoding goes through the
//! `Transcoder` port (temporary output swapped in atomically: a failed ffmpeg never leaves a half
//! file nor destroys the one being replaced, R-017); folders and copies through `ctx.fs`.
//!
//! Exports (spec `docs/specs/edit-export-options.md`) take one `ExportOptions` (format, encoding,
//! rate, channels, dither, normalization, tags), run as an `EditRender` job (one at a time, with
//! progress and stop) and report the files they finished, also on a failure or a stop.
//!
//! Replies: `editLoaded`, `editKeyAnalyzed`, `editRenderProgress {progress}`,
//! `editExportDone` / `editMixdownDone {status: ok | cancelled | error, files, …}`,
//! `editJoinDone {joinId, outcome}`,
//! `editProjectsList`, `editProjectLoaded`, `editProjectSaved`, `editAudioImported`.

use crate::context::AppContext;
use anyhow::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use waxlab_media::FfmpegJob;
use waxlab_tag::TagSeparators;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct MixdownClip {
    pub path: PathBuf,
    /// The track the clip is on: track files of a mixdown group by it
    #[serde(default)]
    #[ts(optional)]
    pub track_id: Option<String>,
    /// Name of that track (the name of its file)
    #[serde(default)]
    #[ts(optional)]
    pub track_name: Option<String>,
    pub timeline_start: f64,
    pub trim_start: f64,
    pub trim_end: f64,
    pub fade_in: f64,
    pub fade_out: f64,
    pub gain_db: f64,
    pub pan: f64,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub normalize: bool,
    #[serde(default = "default_loudness_lufs")]
    #[ts(as = "Option<f64>", optional)]
    pub loudness_lufs: f64,
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub comp: bool,
    #[serde(default)]
    #[ts(as = "Option<f64>", optional)]
    pub hpf_hz: f64,
    #[serde(default = "default_lpf_hz")]
    #[ts(as = "Option<f64>", optional)]
    pub lpf_hz: f64,
    #[serde(default)]
    #[ts(as = "Option<f64>", optional)]
    pub eq_low_db: f64,
    #[serde(default)]
    #[ts(as = "Option<f64>", optional)]
    pub eq_mid_db: f64,
    #[serde(default)]
    #[ts(as = "Option<f64>", optional)]
    pub eq_high_db: f64,
    #[serde(default)]
    #[ts(as = "Option<f64>", optional)]
    pub delay_mix: f64,
    #[serde(default = "default_delay_ms")]
    #[ts(as = "Option<f64>", optional)]
    pub delay_ms: f64,
    #[serde(default)]
    #[ts(as = "Option<f64>", optional)]
    pub reverb_mix: f64,
    #[serde(default = "default_tempo_ratio")]
    #[ts(as = "Option<f64>", optional)]
    pub tempo_ratio: f64,
    #[serde(default = "default_preserve_pitch")]
    #[ts(as = "Option<bool>", optional)]
    pub preserve_pitch: bool,
    #[serde(default)]
    #[ts(as = "Option<i32>", optional)]
    pub pitch_semitones: i32,
}

fn default_lpf_hz() -> f64 {
    20000.0
}
fn default_loudness_lufs() -> f64 {
    -14.0
}
fn default_delay_ms() -> f64 {
    250.0
}
fn default_tempo_ratio() -> f64 {
    1.0
}
fn default_preserve_pitch() -> bool {
    true
}

/// Tags and duration of the file opened in the editor: `editLoaded {path, meta}`
pub fn load(path: &Path) -> Value {
    let meta = crate::quicktag::QuickTagFile::from_path(path, &TagSeparators::default()).ok();
    EditEvent::EditLoaded {
        path: path.to_path_buf(),
        meta,
    }
    .into()
}

/// Key of a clip (dry run, nothing written): `editKeyAnalyzed {clipId, camelot, openKey, …}`
pub fn analyze_key(path: &Path, clip_id: &str) -> Value {
    let cfg = crate::analyzer::AnalyzerConfig {
        path: None,
        subfolders: false,
        analyze_bpm: false,
        analyze_key: true,
        key_format: "camelot".to_string(),
        overwrite_bpm: false,
        overwrite_key: false,
        dry_run: true,
        round_bpm: true,
        analyze_similarity: false,
        force_reanalyze_similarity: false,
        use_discogs_effnet: false,
        save_genre_from_model: false,
        overwrite_genre: false,
    };
    let res = crate::analyzer::analyze_file(path, &cfg);
    EditEvent::EditKeyAnalyzed {
        clip_id: clip_id.to_string(),
        camelot: res.camelot,
        open_key: res.open_key,
        standard_key: res.standard_key,
        confidence: res.confidence,
        error: res.error,
    }
    .into()
}

/// One clip cut from a file
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct ExportRequest {
    pub path: PathBuf,
    pub start_sec: f64,
    pub end_sec: f64,
    pub fade_in_sec: f64,
    pub fade_out_sec: f64,
    pub gain_db: f64,
    /// Format `"same"` keeps the source format
    pub options: ExportOptions,
    /// Replace the source when the format is the same; otherwise `<stem> (edit).<ext>`
    pub overwrite: bool,
}

/// Export a clip: `editExportDone`
pub fn export(ctx: &AppContext, req: &ExportRequest) -> Value {
    export_with(ctx, req, &Watch::none())
}

/// [`export`] that can be stopped and reports its progress
pub fn export_with(ctx: &AppContext, req: &ExportRequest, watch: &Watch) -> Value {
    let mut report = RenderReport::default();
    match export_clip(ctx, req, watch, &mut report) {
        Ok(out) => {
            (watch.progress)(1.0);
            report.output_path = Some(out.clone());
            report.files.push(out);
        }
        Err(e) => report.error = Some(e),
    }
    EditEvent::EditExportDone(report.into()).into()
}

/// What a render finished: the files written (kept on a failure or a stop) and its error
#[derive(Debug, Default)]
pub struct RenderReport {
    /// The master file (or the track folder of a tracks-only mixdown)
    pub output_path: Option<PathBuf>,
    /// Every finished file
    pub files: Vec<PathBuf>,
    /// The rate written, after fitting it to the encoder
    pub sample_rate: Option<u32>,
    pub error: Option<Error>,
}

/// How an export ended
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum RenderOutcome {
    #[serde(rename_all = "camelCase")]
    Ok {
        output_path: PathBuf,
        files: Vec<PathBuf>,
        sample_rate: Option<u32>,
    },
    /// Stopped: the files already finished are kept
    Cancelled { files: Vec<PathBuf> },
    /// Failed: the files already finished are kept
    Error {
        error: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        code: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        params: Option<BTreeMap<String, String>>,
        files: Vec<PathBuf>,
    },
}

impl RenderOutcome {
    pub fn failure(e: &Error, files: Vec<PathBuf>) -> RenderOutcome {
        let code = crate::errors::describe_anyhow(e);
        RenderOutcome::Error {
            error: e.to_string(),
            code: code.as_ref().map(|c| c.code.to_string()),
            params: code.map(|c| c.params),
            files,
        }
    }
}

impl From<RenderReport> for RenderOutcome {
    fn from(r: RenderReport) -> RenderOutcome {
        match (r.error, r.output_path) {
            (Some(e), _) if is_cancel(&e) => RenderOutcome::Cancelled { files: r.files },
            (Some(e), _) => RenderOutcome::failure(&e, r.files),
            (None, Some(output_path)) => RenderOutcome::Ok {
                output_path,
                files: r.files,
                sample_rate: r.sample_rate,
            },
            (None, None) => RenderOutcome::failure(&anyhow!("Nothing was exported"), r.files),
        }
    }
}

fn is_cancel(e: &Error) -> bool {
    e.chain().any(|c| {
        matches!(
            c.downcast_ref::<waxlab_media::MediaError>(),
            Some(waxlab_media::MediaError::Cancelled)
        ) || matches!(
            c.downcast_ref::<waxlab_fs::FsError>(),
            Some(waxlab_fs::FsError::Cancelled)
        )
    })
}

/// Where an exported clip goes: the source itself (overwrite, same format), else
/// `<stem> (edit).<ext>`, `<stem> (edit 2).<ext>`… (a taken name is kept unless overwrite).
/// The name stays claimed while the export runs, so two exports never pick the same one.
fn export_target(
    ctx: &AppContext,
    path: &Path,
    ext: &str,
    src_ext: &str,
    overwrite: bool,
) -> Result<crate::claims::Claim, Error> {
    let parent = path.parent().ok_or_else(|| anyhow!("Invalid file path"))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("Invalid file name"))?;
    // "song.aif" exported as AIFF is the same format: compare formats, not spellings
    let same_format = waxlab_media::formats::by_extension(src_ext).is_some_and(|f| f.id == ext);
    let exists = |p: &Path| ctx.fs.symlink_metadata(p).is_ok();
    ctx.claims.reserve(|claimed| {
        if overwrite && same_format && !claimed(path) {
            return Ok(path.to_path_buf());
        }
        let first = parent.join(format!("{stem} (edit).{ext}"));
        if !claimed(&first) && (overwrite || !exists(&first)) {
            return Ok(first);
        }
        (2..1000)
            .map(|i| parent.join(format!("{stem} (edit {i}).{ext}")))
            .find(|c| !claimed(c) && !exists(c))
            .ok_or_else(|| anyhow!("No free output name for {:?}", first))
    })
}

/// `loudnorm` to `lufs`, then cut back into small frames: on a clip under its 3 s window it
/// emits one huge frame, which the FLAC encoder refuses ("invalid block size")
fn loudnorm(lufs: f64) -> String {
    format!("loudnorm=I={lufs:.1}:TP=-1.0:LRA=11,asetnsamples=n=4096:p=0")
}

/// The highest sample rate of the sources. The output gets it with `-ar`: `loudnorm` alone would
/// resample to 192 kHz.
fn source_rate<'a>(ctx: &AppContext, sources: impl IntoIterator<Item = &'a Path>) -> Option<u32> {
    sources
        .into_iter()
        .filter_map(|p| ctx.media.probe(p).ok().and_then(|pr| pr.sample_rate))
        .max()
}

fn export_clip(
    ctx: &AppContext,
    req: &ExportRequest,
    watch: &Watch,
    report: &mut RenderReport,
) -> Result<PathBuf, Error> {
    let path = &req.path;
    let src_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("wav")
        .to_lowercase();
    let opts = &req.options;
    let enc = ctx.media.resolve_for(&opts.preset_id(), path)?;
    let claim = export_target(ctx, path, enc.ext, &src_ext, req.overwrite)?;
    let final_out = claim.path().to_path_buf();
    let rate = opts
        .sample_rate
        .or_else(|| source_rate(ctx, [path.as_path()]))
        .unwrap_or(44_100);
    report.sample_rate = Some(enc.fit_rate(rate));

    let clip_dur = (req.end_sec - req.start_sec).max(0.05);
    let mut filters: Vec<String> = Vec::new();
    if req.gain_db.abs() > 0.05 {
        filters.push(format!("volume={:.2}dB", req.gain_db));
    }
    if req.fade_in_sec > 0.01 {
        let d = req.fade_in_sec.min(clip_dur);
        filters.push(format!("afade=t=in:st=0:d={:.3}", d));
    }
    if req.fade_out_sec > 0.01 && clip_dur > req.fade_out_sec {
        let st = (clip_dur - req.fade_out_sec).max(0.0);
        filters.push(format!("afade=t=out:st={:.3}:d={:.3}", st, req.fade_out_sec));
    }
    if filters.is_empty() {
        filters.push("anull".to_string());
    }
    let job = FfmpegJob::new()
        .input_with(
            [
                "-ss".to_string(),
                format!("{:.4}", req.start_sec.max(0.0)),
                "-to".to_string(),
                format!("{:.4}", req.end_sec.max(0.05)),
            ],
            path,
        )
        .args(["-map_metadata", "0"]);
    let src = render::Source {
        job,
        graph: format!("[0:a]{}[mix]", filters.join(",")),
        seconds: clip_dur,
    };
    let plan = render::Plan { opts, enc: &enc, rate };
    render::render(ctx, &src, &final_out, &plan, watch, &|write_target| {
        if let Err(e) = crate::converter::copy_tags_and_art(path, write_target) {
            warn!("Failed copying tags/art on edit export: {e}");
        }
        if let Err(e) = options::write_tags(write_target, &opts.tags) {
            warn!("Could not write the export tags: {e}");
        }
        Ok(())
    })?;
    Ok(final_out)
}

mod folders;
mod jobs;
mod join;
mod mixdown;
pub mod options;
mod projects;
mod render;
pub use folders::{EditProjectFolder, LegacyFolders};
pub use jobs::{start_export, start_join, start_mixdown, stop_render};
pub use join::{join_into, join_with, JoinRequest};
pub use mixdown::{append_atempo_chain, mixdown, mixdown_dir, mixdown_with, MixdownRequest, RenderTargets, TimeRange};
pub use options::{ExportOptions, ExportTags, Normalize};
pub use projects::{EditProjectSummary, Projects};
pub use render::Watch;

/// Events of the editor. A project document is the interface's own format (it is stored and sent
/// back as it came), so it travels untyped.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum EditEvent {
    /// The file chosen in the system dialog (null: none)
    EditFilePicked {
        path: Option<String>,
    },
    EditLoaded {
        path: PathBuf,
        meta: Option<crate::quicktag::QuickTagFile>,
    },
    #[serde(rename_all = "camelCase")]
    EditKeyAnalyzed {
        clip_id: String,
        camelot: Option<String>,
        open_key: Option<String>,
        standard_key: Option<String>,
        confidence: Option<f32>,
        error: Option<String>,
    },
    /// Progress of the running export, 0.0 to 1.0
    EditRenderProgress {
        progress: f64,
    },
    EditExportDone(RenderOutcome),
    EditMixdownDone(RenderOutcome),
    /// The end of a join: the file of the joined clip, or why it stopped (the timeline is only
    /// changed on `ok`)
    #[serde(rename_all = "camelCase")]
    EditJoinDone {
        join_id: String,
        outcome: RenderOutcome,
    },
    EditProjectsList {
        projects: Vec<EditProjectSummary>,
        folders: Vec<EditProjectFolder>,
    },
    EditProjectLoaded {
        #[ts(type = "{ id: string, [key: string]: JsonValue }")]
        project: Value,
    },
    #[serde(rename_all = "camelCase")]
    EditProjectSaved {
        id: String,
        updated_at: u64,
    },
    #[serde(rename_all = "camelCase")]
    EditAudioImported {
        original_path: String,
        path: PathBuf,
    },
}
crate::event_value!(EditEvent);
