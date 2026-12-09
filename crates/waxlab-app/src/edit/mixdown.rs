//! The timeline mixdown: one ffmpeg graph mixing every clip with its effects. It renders the
//! master, each track to its own file (in a folder named after the export, merged if it exists),
//! or both; the whole arrangement or the loop region. Every file gets a free name: nothing is
//! ever overwritten.

use super::options::ExportOptions;
use super::render::{self, Plan, Source, Watch};
use super::{EditEvent, MixdownClip, RenderReport};
use crate::context::AppContext;
use anyhow::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use waxlab_media::presets::Encoding;
use waxlab_media::FfmpegJob;

/// Mix the timeline down
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct MixdownRequest {
    pub clips: Vec<MixdownClip>,
    pub options: ExportOptions,
    #[serde(default)]
    pub output_dir: Option<String>,
    #[serde(default)]
    pub output_name: Option<String>,
    /// Only this part of the timeline (the loop region); none: the whole arrangement
    #[serde(default)]
    pub range: Option<TimeRange>,
    #[serde(default)]
    pub targets: RenderTargets,
}

/// A part of the timeline, in seconds
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TimeRange {
    pub start_sec: f64,
    pub end_sec: f64,
}

/// What a mixdown writes
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ts_rs::TS, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum RenderTargets {
    /// One file with every track
    #[default]
    Master,
    /// One file per track
    Tracks,
    Both,
}

/// Mixdown: `editMixdownDone`. Never overwrites an existing file (R-018): a taken name gets
/// " (copy)", " (copy 2)"…
pub fn mixdown(ctx: &AppContext, req: &MixdownRequest) -> Value {
    mixdown_with(ctx, req, &Watch::none())
}

/// [`mixdown`] that can be stopped and reports its progress
pub fn mixdown_with(ctx: &AppContext, req: &MixdownRequest, watch: &Watch) -> Value {
    EditEvent::EditMixdownDone(mixdown_report(ctx, req, watch).into()).into()
}

/// The folder a mixdown goes to: the chosen one, else `Music/waxlab/edits`, else the first clip's
pub fn mixdown_dir(output_dir: Option<&str>, clips: &[MixdownClip]) -> PathBuf {
    output_dir
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            directories::UserDirs::new()
                .and_then(|d| d.audio_dir().map(|p| p.to_path_buf()))
                .or_else(|| {
                    std::env::var_os("HOME")
                        .or_else(|| std::env::var_os("USERPROFILE"))
                        .map(|h| PathBuf::from(h).join("Music"))
                })
                .map(|m| m.join("waxlab").join("edits"))
        })
        .unwrap_or_else(|| {
            clips
                .first()
                .and_then(|c| c.path.parent())
                .map(|p| p.to_path_buf())
                .unwrap_or_default()
        })
}

/// A file name valid on every OS, without the extension it is about to get
fn clean_stem(raw: Option<&str>, fallback: &str, ext: &str) -> String {
    let raw = raw.map(str::trim).filter(|s| !s.is_empty()).unwrap_or(fallback);
    let clean = waxlab_fs::sanitize_component(raw, fallback);
    let stem = clean.strip_suffix(&format!(".{ext}")).unwrap_or(&clean).trim();
    let stem = waxlab_fs::sanitize_component(stem, fallback);
    // Leave room for " (copy 99)" and the extension under the 255-byte limit
    let mut end = stem.len().min(200);
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    stem[..end].to_string()
}

/// One file to render: its source graph, the folder, the name and its tags
struct Item {
    src: Source,
    dir: PathBuf,
    stem: String,
    tags: super::options::ExportTags,
}

pub(super) fn mixdown_report(ctx: &AppContext, req: &MixdownRequest, watch: &Watch) -> RenderReport {
    let mut report = RenderReport::default();
    if let Err(e) = mixdown_files(ctx, req, watch, &mut report) {
        report.error = Some(e);
    }
    report
}

fn mixdown_files(
    ctx: &AppContext,
    req: &MixdownRequest,
    watch: &Watch,
    report: &mut RenderReport,
) -> Result<(), Error> {
    if req.clips.is_empty() {
        return Err(anyhow!("No active clips to export"));
    }
    let opts = &req.options;
    // Unknown ids keep the old behaviour: WAV
    let id = opts.preset_id();
    let id = if waxlab_media::presets::preset(&id).is_some() {
        id
    } else {
        "wav".to_string()
    };
    let enc = ctx.media.resolve(&id, "wav", None)?;
    let rate = opts
        .sample_rate
        .or_else(|| super::source_rate(ctx, req.clips.iter().map(|c| c.path.as_path())))
        .unwrap_or(44_100);
    report.sample_rate = Some(enc.fit_rate(rate));
    let dir = mixdown_dir(req.output_dir.as_deref(), &req.clips);
    let stem = clean_stem(req.output_name.as_deref(), "mixdown", enc.ext);
    let items = plan_items(req, &dir, &stem, rate);
    if items.is_empty() {
        return Err(anyhow!("No active clips to export"));
    }
    let plan = Plan { opts, enc: &enc, rate };
    let count = items.len() as f64;
    for (i, item) in items.iter().enumerate() {
        let progress = |p: f64| (watch.progress)((i as f64 + p) / count);
        let file_watch = Watch {
            cancel: watch.cancel,
            progress: &progress,
        };
        let out = render_item(ctx, item, &plan, &enc, &file_watch)?;
        if report.output_path.is_none() {
            report.output_path = Some(if item.dir == dir { out.clone() } else { item.dir.clone() });
        }
        report.files.push(out);
        (watch.progress)((i + 1) as f64 / count);
    }
    Ok(())
}

/// The files of a mixdown, master first
fn plan_items(req: &MixdownRequest, dir: &Path, stem: &str, rate: u32) -> Vec<Item> {
    let mut items = Vec::new();
    let tags = &req.options.tags;
    if req.targets != RenderTargets::Tracks {
        items.push(Item {
            src: mix_source(&req.clips, rate, req.range),
            dir: dir.to_path_buf(),
            stem: stem.to_string(),
            tags: tags.clone(),
        });
    }
    if req.targets != RenderTargets::Master {
        let folder = dir.join(stem);
        for (name, clips) in tracks_of(&req.clips) {
            // A track with nothing in the rendered part would be a silent file
            if !clips.iter().any(|c| overlaps(c, req.range)) {
                continue;
            }
            items.push(Item {
                src: mix_source(&clips, rate, req.range),
                dir: folder.clone(),
                stem: waxlab_fs::sanitize_component(&name, "Track"),
                tags: tags.for_track(&name),
            });
        }
    }
    items
}

/// The clips grouped by track, in the order the tracks first appear
fn tracks_of(clips: &[MixdownClip]) -> Vec<(String, Vec<MixdownClip>)> {
    let mut groups: Vec<(Option<String>, String, Vec<MixdownClip>)> = Vec::new();
    for (i, c) in clips.iter().enumerate() {
        let id = c.track_id.clone();
        match groups.iter_mut().find(|g| id.is_some() && g.0 == id) {
            Some(g) => g.2.push(c.clone()),
            None => {
                let name = c
                    .track_name
                    .clone()
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| format!("Track {}", i + 1));
                groups.push((id, name, vec![c.clone()]));
            }
        }
    }
    groups.into_iter().map(|(_, name, clips)| (name, clips)).collect()
}

/// Length of a clip on the timeline (after its tempo change)
fn clip_seconds(c: &MixdownClip) -> f64 {
    ((c.trim_end - c.trim_start) / c.tempo_ratio.clamp(0.25, 4.0)).max(0.05)
}

fn overlaps(c: &MixdownClip, range: Option<TimeRange>) -> bool {
    let start = c.timeline_start.max(0.0);
    range.is_none_or(|r| start < r.end_sec && start + clip_seconds(c) > r.start_sec)
}

/// Render one file under a free (claimed) name in its folder, created or merged
fn render_item(ctx: &AppContext, item: &Item, plan: &Plan, enc: &Encoding, watch: &Watch) -> Result<PathBuf, Error> {
    waxlab_fs::create_dir_all(ctx.fs.as_ref(), &item.dir)
        .map_err(|e| anyhow::Error::new(e).context("Failed to create the output folder"))?;
    let name = format!("{}.{}", item.stem, enc.ext);
    let claim = ctx.claims.reserve::<Error>(|claimed| {
        Ok(waxlab_fs::unique_dest_path_where(
            ctx.fs.as_ref(),
            &item.dir,
            &name,
            false,
            claimed,
        ))
    })?;
    let out = claim.path().to_path_buf();
    let tags = &item.tags;
    render::render(ctx, &item.src, &out, plan, watch, &|tmp| {
        if let Err(e) = super::options::write_tags(tmp, tags) {
            warn!("Could not write the export tags: {e}");
        }
        Ok(())
    })?;
    Ok(out)
}

/// `atempo` only takes 0.5–2.0: larger changes are chained
pub fn append_atempo_chain(chain: &mut String, tempo: f64) {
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

/// The constant-power pan of the Web Audio `StereoPannerNode` that plays the timeline, so the
/// file sounds like the preview: panning left keeps the left channel and folds the right one
/// into it, never louder than the source (a mono clip is made stereo first)
fn pan_filter(pan: f64) -> String {
    let p = pan.clamp(-1.0, 1.0);
    let x = if p <= 0.0 { p + 1.0 } else { p };
    let (gl, gr) = (
        (x * std::f64::consts::FRAC_PI_2).cos(),
        (x * std::f64::consts::FRAC_PI_2).sin(),
    );
    if p <= 0.0 {
        format!(",aformat=channel_layouts=stereo,pan=stereo|c0=c0+{gl:.5}*c1|c1={gr:.5}*c1")
    } else {
        format!(",aformat=channel_layouts=stereo,pan=stereo|c0={gl:.5}*c0|c1=c1+{gr:.5}*c0")
    }
}

/// The ffmpeg graph of a mixdown: each clip trimmed, stretched, filtered, delayed to its timeline
/// position, then mixed into `[mix]` (cut to `range` when there is one)
fn mix_source(clips: &[MixdownClip], rate: u32, range: Option<TimeRange>) -> Source {
    let mut job = FfmpegJob::new();
    let mut parts = Vec::new();
    let mut inputs = String::new();
    for (i, c) in clips.iter().enumerate() {
        job = job.input(&c.path);
        parts.push(clip_chain(i, c, rate));
        inputs.push_str(&format!("[c{i}]"));
    }
    let mut mix = if clips.len() == 1 {
        "[c0]anull".to_string()
    } else {
        format!("{inputs}amix=inputs={}:duration=longest:normalize=0", clips.len())
    };
    let end = clips
        .iter()
        .map(|c| c.timeline_start.max(0.0) + clip_seconds(c))
        .fold(0.0, f64::max);
    let seconds = match range {
        Some(r) => {
            let (from, to) = (r.start_sec.max(0.0), r.end_sec.max(r.start_sec.max(0.0) + 0.05));
            mix.push_str(&format!(",atrim=start={from:.4}:end={to:.4},asetpts=PTS-STARTPTS"));
            to - from
        }
        None => end,
    };
    parts.push(format!("{mix}[mix]"));
    Source {
        job,
        graph: parts.join(";"),
        seconds,
    }
}

/// The chain of one clip, labeled `[c<i>]`
fn clip_chain(i: usize, c: &MixdownClip, rate: u32) -> String {
    let ratio = c.tempo_ratio.clamp(0.25, 4.0);
    let dur = clip_seconds(c);
    let mut chain = format!(
        "[{i}:a]atrim=start={:.4}:end={:.4},asetpts=PTS-STARTPTS",
        c.trim_start.max(0.0),
        c.trim_end.max(0.05)
    );
    let st = c.pitch_semitones.clamp(-12, 12);
    if st != 0 {
        let p = 2.0f64.powf(st as f64 / 12.0);
        let rate_mult = if c.preserve_pitch { p } else { ratio * p };
        let tempo_comp = if c.preserve_pitch { ratio / p } else { 1.0 / p };
        chain.push_str(&format!(
            ",aresample={rate},asetrate={rate}*{rate_mult:.6},aresample={rate}"
        ));
        append_atempo_chain(&mut chain, tempo_comp);
    } else if (ratio - 1.0).abs() > 0.002 {
        if c.preserve_pitch {
            append_atempo_chain(&mut chain, ratio);
        } else {
            chain.push_str(&format!(
                ",aresample={rate},asetrate={rate}*{ratio:.5},aresample={rate}"
            ));
        }
    }
    chain.push_str(&effects(c));
    if c.gain_db.abs() > 0.05 {
        chain.push_str(&format!(",volume={:.2}dB", c.gain_db));
    }
    if c.pan.abs() > 0.02 {
        chain.push_str(&pan_filter(c.pan));
    }
    if c.fade_in > 0.01 {
        let d = c.fade_in.min(dur);
        chain.push_str(&format!(",afade=t=in:st=0:d={d:.3}"));
    }
    if c.fade_out > 0.01 && dur > c.fade_out {
        let st = (dur - c.fade_out).max(0.0);
        chain.push_str(&format!(",afade=t=out:st={st:.3}:d={:.3}", c.fade_out));
    }
    let delay_ms = (c.timeline_start.max(0.0) * 1000.0).round() as u64;
    if delay_ms > 0 {
        chain.push_str(&format!(",adelay={delay_ms}|{delay_ms}"));
    }
    chain.push_str(&format!("[c{i}]"));
    chain
}

/// The clip's filters, EQ, dynamics, echoes and loudness, as in the preview
fn effects(c: &MixdownClip) -> String {
    let mut chain = String::new();
    if c.hpf_hz > 25.0 {
        chain.push_str(&format!(",highpass=f={:.1}", c.hpf_hz.clamp(20.0, 4000.0)));
    }
    if c.lpf_hz > 100.0 && c.lpf_hz < 19500.0 {
        chain.push_str(&format!(",lowpass=f={:.1}", c.lpf_hz.clamp(200.0, 20000.0)));
    }
    if c.eq_low_db.abs() > 0.1 {
        chain.push_str(&format!(",bass=g={:.2}:f=200", c.eq_low_db.clamp(-12.0, 12.0)));
    }
    if c.eq_mid_db.abs() > 0.1 {
        chain.push_str(&format!(
            ",equalizer=f=1000:t=q:w=0.9:g={:.2}",
            c.eq_mid_db.clamp(-12.0, 12.0)
        ));
    }
    if c.eq_high_db.abs() > 0.1 {
        chain.push_str(&format!(",treble=g={:.2}:f=3500", c.eq_high_db.clamp(-12.0, 12.0)));
    }
    if c.comp {
        chain.push_str(",acompressor=threshold=-18dB:ratio=4:attack=5:release=80");
    }
    if c.delay_mix > 0.02 {
        let d_ms = c.delay_ms.clamp(60.0, 900.0);
        let decay = (0.35 * c.delay_mix.clamp(0.0, 0.9)).clamp(0.05, 0.7);
        chain.push_str(&format!(",aecho=0.85:0.8:{d_ms:.0}:{decay:.2}"));
    }
    if c.reverb_mix > 0.02 {
        let d1 = (0.42 * c.reverb_mix.clamp(0.0, 0.9)).clamp(0.05, 0.6);
        let d2 = (0.30 * c.reverb_mix.clamp(0.0, 0.9)).clamp(0.04, 0.5);
        let d3 = (0.20 * c.reverb_mix.clamp(0.0, 0.9)).clamp(0.03, 0.4);
        chain.push_str(&format!(",aecho=0.85:0.88:55|115|205:{d1:.2}|{d2:.2}|{d3:.2}"));
    }
    if c.normalize {
        let target_i = c.loudness_lufs.clamp(-30.0, -5.0);
        chain.push_str(&format!(",{}", super::loudnorm(target_i)));
    }
    chain
}
