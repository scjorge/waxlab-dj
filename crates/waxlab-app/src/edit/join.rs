//! Join clips (spec `docs/specs/edit-join-clips.md`): the selected clips of one track rendered into
//! one lossless file with the mixdown graph, from the start of the first clip to the end of the
//! last. Gaps are silence and overlaps are mixed. The interface decides what is baked: it sends the
//! clips with the sound they must have in the file (dry when the new clip keeps their effects).
//! The file goes to the project's `audio/` folder (or the edits folder of an unsaved project)
//! under a free name; the sources are only read.

use super::mixdown::{mixdown_dir, mixdown_report, MixdownRequest, RenderTargets};
use super::options::ExportOptions;
use super::{EditEvent, MixdownClip, Projects, RenderOutcome, RenderReport, Watch};
use crate::context::AppContext;
use anyhow::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Join these clips (of one track) into one file
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct JoinRequest {
    /// Chosen by the interface, sent back in `editJoinDone`
    pub join_id: String,
    /// The open project, whose `audio/` folder gets the file; none: an unsaved project
    #[serde(default)]
    pub project_id: Option<String>,
    /// The first clip's name: the file is `<name> (joined).wav`
    pub name: String,
    /// The clips as they sit on the timeline, with the sound they must have in the file
    pub clips: Vec<MixdownClip>,
}

/// Join in the background: `editRenderProgress`…, then `editJoinDone`
pub fn join_with(ctx: &AppContext, req: &JoinRequest, watch: &Watch) -> Value {
    let dir = match req.project_id.as_deref() {
        Some(id) => Projects::new(ctx).and_then(|p| p.audio_dir(id)),
        None => Ok(mixdown_dir(None, &req.clips)),
    };
    match dir {
        Ok(dir) => join_into(ctx, req, &dir, watch),
        Err(e) => done(req, RenderOutcome::failure(&e, Vec::new())),
    }
}

/// [`join_with`] into a given folder
pub fn join_into(ctx: &AppContext, req: &JoinRequest, dir: &Path, watch: &Watch) -> Value {
    let mut report = RenderReport::default();
    match mixdown_of(ctx, req, dir) {
        Ok(mix) => report = mixdown_report(ctx, &mix, watch),
        Err(e) => report.error = Some(e),
    }
    done(req, report.into())
}

fn done(req: &JoinRequest, outcome: RenderOutcome) -> Value {
    EditEvent::EditJoinDone {
        join_id: req.join_id.clone(),
        outcome,
    }
    .into()
}

/// The mixdown that renders the joined clip: the clips moved so the first starts at 0, without the
/// track's pan (it stays the track's), as 32-bit float WAV at the sources' rate
fn mixdown_of(ctx: &AppContext, req: &JoinRequest, dir: &Path) -> Result<MixdownRequest, Error> {
    if req.clips.len() < 2 {
        return Err(anyhow!("Select two or more clips of a track to join"));
    }
    // A missing source would only fail inside ffmpeg: say which file it is
    for c in &req.clips {
        ctx.fs.metadata(&c.path)?;
    }
    let start = req.clips.iter().map(|c| c.timeline_start).fold(f64::INFINITY, f64::min);
    let clips = req
        .clips
        .iter()
        .map(|c| MixdownClip {
            timeline_start: (c.timeline_start - start).max(0.0),
            pan: 0.0,
            ..c.clone()
        })
        .collect();
    Ok(MixdownRequest {
        clips,
        options: ExportOptions {
            bit_depth: Some("f32".to_string()),
            ..ExportOptions::default()
        },
        output_dir: Some(path_text(dir)),
        output_name: Some(format!("{} (joined)", strip_ext(&req.name))),
        range: None,
        targets: RenderTargets::Master,
    })
}

fn path_text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// A clip named after its file loses the extension: "song.mp3" joins into "song (joined).wav"
fn strip_ext(name: &str) -> String {
    let p = PathBuf::from(name.trim());
    match (p.file_stem(), p.extension()) {
        (Some(stem), Some(ext)) if waxlab_media::formats::is_supported(&ext.to_string_lossy()) => {
            stem.to_string_lossy().into_owned()
        }
        _ => name.trim().to_string(),
    }
}
