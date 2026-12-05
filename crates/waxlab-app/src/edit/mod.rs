//! Edit (task 3.10): the clip editor and the multitrack projects. Encoding goes through the
//! `Transcoder` port (temporary output swapped in atomically: a failed ffmpeg never leaves a half
//! file nor destroys the one being replaced, R-017); folders and copies through `ctx.fs`.
//!
//! Replies: `editLoaded`, `editKeyAnalyzed`, `editExportDone {status, outputPath | error}`,
//! `editMixdownDone {…}`, `editProjectsList`, `editProjectLoaded`, `editProjectSaved`,
//! `editAudioImported`.

use crate::context::AppContext;
use anyhow::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use waxlab_media::{Control, FfmpegJob};
use waxlab_tag::TagSeparators;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct MixdownClip {
    pub path: PathBuf,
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
    pub normalize: bool,
    /// Preset id; `"same"` keeps the source format
    pub format: String,
    /// Replace the source when the format is the same; otherwise `<stem> (edit).<ext>`
    pub overwrite: bool,
}

/// Export a clip: `editExportDone`
pub fn export(ctx: &AppContext, req: &ExportRequest) -> Value {
    EditEvent::EditExportDone(export_clip(ctx, req).into()).into()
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

fn export_clip(ctx: &AppContext, req: &ExportRequest) -> Result<PathBuf, Error> {
    let path = &req.path;
    let src_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("wav")
        .to_lowercase();
    let enc = ctx.media.resolve_for(&req.format, path)?;
    let claim = export_target(ctx, path, enc.ext, &src_ext, req.overwrite)?;
    let final_out = claim.path().to_path_buf();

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
    if req.normalize {
        filters.push(loudnorm(-14.0));
    }
    let mut job = FfmpegJob::new()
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
    if !filters.is_empty() {
        job = job.arg("-af").arg(filters.join(","));
    }
    job = job
        .args(enc.args.iter())
        .args(enc.rate_and_channel_args(source_rate(ctx, [path.as_path()]), None));
    ctx.media
        .transcode_with(&job, &final_out, &Control::default(), &|write_target| {
            if let Err(e) = crate::converter::copy_tags_and_art(path, write_target) {
                warn!("Failed copying tags/art on edit export: {e}");
            }
            Ok(())
        })?;
    Ok(final_out)
}

mod mixdown;
mod projects;
pub use mixdown::{append_atempo_chain, mixdown, mixdown_dir, MixdownRequest};
pub use projects::{EditProjectSummary, Projects};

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
    EditExportDone(crate::events::FileOutcome),
    EditMixdownDone(crate::events::FileOutcome),
    EditProjectsList {
        projects: Vec<EditProjectSummary>,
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
