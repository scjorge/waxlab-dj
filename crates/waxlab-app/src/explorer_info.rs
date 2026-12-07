//! Explorer info: what a file, a folder or a selection holds (docs/specs/explorer-info.md).
//!
//! Read-only: nothing is written. A folder is walked with `waxlab_fs::walk` and its totals are
//! sent as they grow; a newer request, Stop or closing the dialog ends the walk. It runs on its
//! own thread, never on the `JobRunner`, so it neither waits for a running tool nor blocks one.

use crate::context::AppContext;
use serde::Serialize;
use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, UNIX_EPOCH};
use ts_rs::TS;
use waxlab_fs::Visit;
use waxlab_tag::{Field, Tag};

/// How often a growing total is sent
pub const PROGRESS_EVERY: Duration = Duration::from_millis(200);

/// One item the user asked about
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExplorerInfoItem")]
pub struct Item {
    pub path: PathBuf,
    pub name: String,
    pub dir: bool,
    /// Lowercase extension, empty for a folder
    pub ext: String,
    /// The audio format (`FORMATS` id), when it is an audio file
    pub format: Option<String>,
    pub modified_sec: Option<i64>,
    pub readonly: bool,
}

/// Space and count of one audio format
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExplorerInfoFormat")]
pub struct FormatShare {
    pub format: String,
    pub files: u64,
    pub bytes: u64,
}

/// What the items hold, folders walked
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExplorerInfoTotals")]
pub struct Totals {
    pub bytes: u64,
    pub files: u64,
    pub dirs: u64,
    pub audio_files: u64,
    /// Folders or items that could not be read (no permission, gone)
    pub unreadable: u64,
    /// Space per audio format, largest first
    pub formats: Vec<FormatShare>,
}

/// One audio file's sound and main tags
#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExplorerInfoAudio")]
pub struct Audio {
    pub duration_ms: Option<u64>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    /// Integer bits per sample; None for floating point or unknown
    pub bit_depth: Option<u8>,
    pub float: bool,
    /// Average bitrate: size over duration
    pub bitrate_kbps: Option<u32>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub bpm: Option<String>,
    pub key: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum ExplorerInfoEvent {
    /// The info of request `id`, sent as the totals grow and once more with `done`
    #[serde(rename = "explorerInfo", rename_all = "camelCase")]
    Info {
        id: u32,
        items: Vec<Item>,
        totals: Totals,
        /// Only for a single audio file
        audio: Option<Audio>,
        done: bool,
        /// Stopped before the end: the totals are partial
        stopped: bool,
    },
    /// An item that could not be read at all (gone, renamed, no permission)
    #[serde(rename = "explorerInfoFailed", rename_all = "camelCase")]
    Failed {
        id: u32,
        message: String,
        code: Option<String>,
        params: BTreeMap<String, String>,
    },
}

crate::event_value!(ExplorerInfoEvent);

/// The request whose walk may run; any other stops
#[derive(Default)]
pub struct Current(AtomicU32);

/// Make `id` the request that runs (stops the previous one)
pub fn begin(ctx: &AppContext, id: u32) {
    ctx.state::<Current>().0.store(id, Ordering::SeqCst);
}

/// Stop the walk of request `id` (Stop, or the dialog closed). A newer request is left alone.
pub fn cancel(ctx: &AppContext, id: u32) {
    let _ = ctx
        .state::<Current>()
        .0
        .compare_exchange(id, 0, Ordering::SeqCst, Ordering::SeqCst);
}

/// Whether request `id` was stopped
pub fn is_stopped(ctx: &AppContext, id: u32) -> bool {
    ctx.state::<Current>().0.load(Ordering::SeqCst) != id
}

/// Gather and send the info of `paths` for request `id` (call `begin` first)
pub fn run(ctx: &AppContext, id: u32, paths: &[PathBuf]) {
    let state = ctx.state::<Current>();
    let stop = || state.0.load(Ordering::SeqCst) != id;
    gather(ctx, id, paths, PROGRESS_EVERY, &stop);
}

/// `run` with its progress interval and stop check given (tests)
pub fn gather(ctx: &AppContext, id: u32, paths: &[PathBuf], every: Duration, stop: &dyn Fn() -> bool) {
    let mut items = Vec::with_capacity(paths.len());
    for p in paths {
        match item(ctx, p) {
            Ok(i) => items.push(i),
            Err(e) => {
                ctx.events.emit(failed(id, &e));
                return;
            }
        }
    }
    let audio = match items.as_slice() {
        [one] if one.format.is_some() => Some(audio(ctx, &one.path)),
        _ => None,
    };
    let send = |totals: &Totals, done: bool, stopped: bool| {
        ctx.events.emit(
            ExplorerInfoEvent::Info {
                id,
                items: items.clone(),
                totals: totals.clone(),
                audio: audio.clone(),
                done,
                stopped,
            }
            .into(),
        );
    };
    let mut sum = Sum::default();
    let mut last = Instant::now();
    let mut flow = ControlFlow::Continue(());
    for p in paths {
        flow = waxlab_fs::walk(ctx.fs.as_ref(), p, &mut |v| {
            if stop() {
                return ControlFlow::Break(());
            }
            sum.add(v);
            if last.elapsed() >= every {
                send(&sum.totals(), false, false);
                last = Instant::now();
            }
            ControlFlow::Continue(())
        });
        if flow.is_break() {
            break;
        }
    }
    send(&sum.totals(), true, flow.is_break());
}

/// `explorerInfoFailed` for a gathering that died (a panic): the dialog never stays waiting
pub fn crashed_reply(id: u32, message: &str) -> serde_json::Value {
    ExplorerInfoEvent::Failed {
        id,
        message: message.to_string(),
        code: None,
        params: BTreeMap::new(),
    }
    .into()
}

fn failed(id: u32, e: &waxlab_fs::FsError) -> serde_json::Value {
    let known = crate::errors::describe(e);
    ExplorerInfoEvent::Failed {
        id,
        message: e.to_string(),
        code: known.as_ref().map(|c| c.code.to_string()),
        params: known.map(|c| c.params).unwrap_or_default(),
    }
    .into()
}

fn ext_of(p: &Path) -> String {
    p.extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default()
}

fn item(ctx: &AppContext, p: &Path) -> Result<Item, waxlab_fs::FsError> {
    let meta = ctx.fs.metadata(p)?;
    let dir = meta.is_dir();
    let ext = if dir { String::new() } else { ext_of(p) };
    Ok(Item {
        path: p.to_path_buf(),
        name: p
            .file_name()
            .map_or_else(|| p.to_string_lossy(), |n| n.to_string_lossy())
            .to_string(),
        dir,
        format: (!dir)
            .then(|| waxlab_media::formats::by_extension(&ext))
            .flatten()
            .map(|f| f.id.to_string()),
        ext,
        modified_sec: meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        readonly: meta.permissions().readonly(),
    })
}

/// An audio file's sound (ffmpeg) and tags; what cannot be read stays empty
fn audio(ctx: &AppContext, p: &Path) -> Audio {
    let probe = ctx.media.probe(p).ok();
    let len = ctx.fs.metadata(p).map(|m| m.len()).unwrap_or(0);
    let duration_ms = probe.and_then(|x| x.duration_ms).filter(|ms| *ms > 0);
    // A lossy file is decoded to floats whatever it was made from: its depth means nothing
    let lossless = waxlab_media::formats::by_path(p).is_some_and(|f| f.lossless);
    let depth = probe.and_then(|x| x.depth).filter(|_| lossless);
    let mut info = Audio {
        duration_ms,
        sample_rate: probe.and_then(|x| x.sample_rate),
        channels: probe.and_then(|x| x.channels),
        bit_depth: match depth {
            Some(waxlab_media::SampleDepth::Int(b)) => Some(b),
            _ => None,
        },
        float: matches!(depth, Some(waxlab_media::SampleDepth::Float)),
        // bits per millisecond = kilobits per second
        bitrate_kbps: duration_ms.map(|ms| (len.saturating_mul(8) / ms) as u32),
        ..Audio::default()
    };
    if waxlab_media::formats::is_taggable(&ext_of(p)) {
        if let Ok(tag) = Tag::load_file(p, false) {
            let t = tag.tag();
            let first = |f: Field| {
                t.get_field(f)
                    .and_then(|v| v.into_iter().find(|s| !s.trim().is_empty()))
            };
            info.title = first(Field::Title);
            info.artist = first(Field::Artist);
            info.bpm = first(Field::BPM);
            info.key = first(Field::Key);
        }
    }
    info
}

#[derive(Default)]
struct Sum {
    totals: Totals,
    formats: BTreeMap<&'static str, (u64, u64)>,
}

impl Sum {
    fn add(&mut self, v: Visit<'_>) {
        let t = &mut self.totals;
        match v {
            Visit::File { path, len } => {
                t.files += 1;
                t.bytes += len;
                if let Some(f) = waxlab_media::formats::by_path(path) {
                    t.audio_files += 1;
                    let e = self.formats.entry(f.id).or_default();
                    e.0 += 1;
                    e.1 += len;
                }
            }
            Visit::Dir(_) => t.dirs += 1,
            Visit::Unreadable { .. } => t.unreadable += 1,
        }
    }

    fn totals(&self) -> Totals {
        let mut formats: Vec<FormatShare> = self
            .formats
            .iter()
            .map(|(id, (files, bytes))| FormatShare {
                format: id.to_string(),
                files: *files,
                bytes: *bytes,
            })
            .collect();
        formats.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.format.cmp(&b.format)));
        Totals {
            formats,
            ..self.totals.clone()
        }
    }
}
