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
use serde_json::{json, Value};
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
/// `<stem> (edit).<ext>`, `<stem> (edit 2).<ext>`… (a taken name is kept unless overwrite)
fn export_target(ctx: &AppContext, path: &Path, ext: &str, src_ext: &str, overwrite: bool) -> Result<PathBuf, Error> {
    let parent = path.parent().ok_or_else(|| anyhow!("Invalid file path"))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("Invalid file name"))?;
    if overwrite && src_ext == ext {
        return Ok(path.to_path_buf());
    }
    let exists = |p: &Path| ctx.fs.symlink_metadata(p).is_ok();
    let mut out = parent.join(format!("{stem} (edit).{ext}"));
    if exists(&out) && !overwrite {
        for i in 2..1000 {
            let cand = parent.join(format!("{stem} (edit {i}).{ext}"));
            if !exists(&cand) {
                out = cand;
                break;
            }
        }
    }
    Ok(out)
}

fn export_clip(ctx: &AppContext, req: &ExportRequest) -> Result<PathBuf, Error> {
    let path = &req.path;
    let src_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("wav")
        .to_lowercase();
    let enc = ctx.media.resolve_for(&req.format, path)?;
    let final_out = export_target(ctx, path, &enc.ext, &src_ext, req.overwrite)?;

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
        filters.push("loudnorm=I=-14:TP=-1.0:LRA=11".to_string());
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
    job = job.args(enc.args.iter());
    ctx.media
        .transcode_with(&job, &final_out, &Control::default(), &|write_target| {
            if let Err(e) = crate::converter::copy_tags_and_art(path, write_target) {
                warn!("Failed copying tags/art on edit export: {e}");
            }
            Ok(())
        })?;
    Ok(final_out)
}

/// Mix the timeline down to one file
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct MixdownRequest {
    pub clips: Vec<MixdownClip>,
    pub format: String,
    pub normalize: bool,
    #[serde(default)]
    pub output_dir: Option<String>,
    #[serde(default)]
    pub output_name: Option<String>,
}

/// Mixdown: `editMixdownDone`. Never overwrites an existing file (R-018): a taken name gets
/// " (copy)", " (copy 2)"…
pub fn mixdown(ctx: &AppContext, req: &MixdownRequest) -> Value {
    EditEvent::EditMixdownDone(mixdown_file(ctx, req).into()).into()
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

/// A file name without path separators or characters Windows refuses
fn clean_stem(raw: Option<&str>, ext: &str) -> String {
    let raw = raw.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("mixdown");
    let clean: String = raw
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim_end_matches(&format!(".{ext}")).trim();
    if clean.is_empty() {
        "mixdown".to_string()
    } else {
        clean.to_string()
    }
}

fn mixdown_file(ctx: &AppContext, req: &MixdownRequest) -> Result<PathBuf, Error> {
    if req.clips.is_empty() {
        return Err(anyhow!("No active clips to export"));
    }
    // Unknown ids keep the old behaviour: WAV
    let id = if waxlab_media::presets::preset(&req.format).is_some() {
        req.format.as_str()
    } else {
        "wav"
    };
    let enc = ctx.media.resolve(id, "wav", None)?;
    let dir = mixdown_dir(req.output_dir.as_deref(), &req.clips);
    waxlab_fs::create_dir_all(ctx.fs.as_ref(), &dir).map_err(|e| anyhow!("Failed to create output directory: {e}"))?;
    let stem = clean_stem(req.output_name.as_deref(), &enc.ext);
    let out_path = waxlab_fs::unique_dest_path(ctx.fs.as_ref(), &dir, &format!("{stem}.{}", enc.ext), false);
    let job = mixdown_job(&req.clips, req.normalize, &enc.args);
    ctx.media.transcode(&job, &out_path, &Control::default())?;
    Ok(out_path)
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

/// The ffmpeg graph of a mixdown: each clip trimmed, stretched, filtered, delayed to its timeline
/// position, then mixed
fn mixdown_job(clips: &[MixdownClip], normalize: bool, codec_args: &[&str]) -> FfmpegJob {
    let mut job = waxlab_media::FfmpegJob::new();

    let mut filter_parts = Vec::new();
    let mut mix_inputs = String::new();

    for (i, c) in clips.iter().enumerate() {
        job = job.input(&c.path);
        let ratio = c.tempo_ratio.clamp(0.25, 4.0);
        let dur = ((c.trim_end - c.trim_start) / ratio).max(0.05);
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
                ",aresample=44100,asetrate=44100*{rate_mult:.6},aresample=44100"
            ));
            append_atempo_chain(&mut chain, tempo_comp);
        } else if (ratio - 1.0).abs() > 0.002 {
            if c.preserve_pitch {
                append_atempo_chain(&mut chain, ratio);
            } else {
                chain.push_str(&format!(",aresample=44100,asetrate=44100*{ratio:.5},aresample=44100"));
            }
        }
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
            chain.push_str(&format!(",loudnorm=I={target_i:.1}:TP=-1.0:LRA=11"));
        }
        if c.gain_db.abs() > 0.05 {
            chain.push_str(&format!(",volume={:.2}dB", c.gain_db));
        }
        if c.pan.abs() > 0.02 {
            let p = c.pan.clamp(-1.0, 1.0);
            let l = ((1.0 - p) * 0.5).clamp(0.0, 1.0) * 2.0_f64.min(2.0);
            let r = ((1.0 + p) * 0.5).clamp(0.0, 1.0) * 2.0_f64.min(2.0);
            chain.push_str(&format!(",pan=stereo|c0={l:.3}*c0|c1={r:.3}*c1"));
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
        filter_parts.push(chain);
        mix_inputs.push_str(&format!("[c{i}]"));
    }

    let mut mix_chain = if clips.len() == 1 {
        if normalize {
            "[c0]loudnorm=I=-14:TP=-1.0:LRA=11[out]".to_string()
        } else {
            "[c0]anull[out]".to_string()
        }
    } else {
        let mut m = format!("{mix_inputs}amix=inputs={}:duration=longest:normalize=0", clips.len());
        if normalize {
            m.push_str(",loudnorm=I=-14:TP=-1.0:LRA=11");
        }
        m.push_str("[out]");
        m
    };
    filter_parts.push(std::mem::take(&mut mix_chain));

    job = job
        .arg("-filter_complex")
        .arg(filter_parts.join(";"))
        .args(["-map", "[out]"])
        .args(codec_args.iter());
    job
}

// ---- Projects ----

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The multitrack projects: one folder per project (`project.json`, optional `audio/` with copies
/// of the imported files) and an index database for the list
pub struct Projects<'a> {
    ctx: &'a AppContext,
    root: PathBuf,
}

impl<'a> Projects<'a> {
    /// The projects of the app data folder
    pub fn new(ctx: &'a AppContext) -> Result<Projects<'a>, Error> {
        Projects::at(ctx, waxlab_shared::Settings::get_folder()?.join("edit_projects"))
    }

    pub fn at(ctx: &'a AppContext, root: PathBuf) -> Result<Projects<'a>, Error> {
        waxlab_fs::create_dir_all(ctx.fs.as_ref(), &root)?;
        Ok(Projects { ctx, root })
    }

    fn dir(&self, id: &str) -> Result<PathBuf, Error> {
        // An id is one folder name: never a path out of the projects folder
        if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\', ':']) {
            return Err(anyhow!("Invalid project id"));
        }
        Ok(self.root.join(id))
    }

    fn index(&self) -> Result<rusqlite::Connection, Error> {
        let conn = rusqlite::Connection::open(self.root.join("index.db"))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS edit_projects_index (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 copy_audio INTEGER NOT NULL,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL,
                 track_count INTEGER NOT NULL,
                 clip_count INTEGER NOT NULL
             );",
        )?;
        Ok(conn)
    }

    fn index_upsert(&self, v: &Value) -> Result<(), Error> {
        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or_default();
        if id.is_empty() {
            return Ok(());
        }
        let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("Untitled");
        let copy_audio = i64::from(v.get("copyAudio").and_then(|x| x.as_bool()).unwrap_or(true));
        let created_at = v.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(0);
        let updated_at = v.get("updatedAt").and_then(|x| x.as_i64()).unwrap_or(0);
        let count = |k: &str| v.get(k).and_then(|x| x.as_array()).map(|a| a.len() as i64).unwrap_or(0);
        self.index()?.execute(
            "INSERT INTO edit_projects_index (id, name, copy_audio, created_at, updated_at, track_count, clip_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 copy_audio = excluded.copy_audio,
                 created_at = excluded.created_at,
                 updated_at = excluded.updated_at,
                 track_count = excluded.track_count,
                 clip_count = excluded.clip_count",
            rusqlite::params![
                id,
                name,
                copy_audio,
                created_at,
                updated_at,
                count("tracks"),
                count("clips")
            ],
        )?;
        Ok(())
    }

    /// `editProjectsList {projects}`, most recent first. The index follows the folders: projects
    /// missing from it are added, deleted folders are dropped.
    pub fn list(&self) -> Result<Value, Error> {
        let conn = self.index()?;
        let mut disk_ids = std::collections::HashSet::new();
        for path in self.ctx.fs.read_dir(&self.root)? {
            let is_project = self.ctx.fs.metadata(&path).is_ok_and(|m| m.is_dir())
                && self.ctx.fs.metadata(&path.join("project.json")).is_ok();
            if is_project {
                if let Some(id) = path.file_name().and_then(|n| n.to_str()) {
                    disk_ids.insert(id.to_string());
                }
            }
        }
        let mut indexed_ids = std::collections::HashSet::new();
        {
            let mut stmt = conn.prepare("SELECT id FROM edit_projects_index")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            for id in rows.flatten() {
                indexed_ids.insert(id);
            }
        }
        for id in disk_ids.difference(&indexed_ids) {
            if let Ok(v) = self.read(id) {
                let _ = self.index_upsert(&v);
            }
        }
        for id in indexed_ids.difference(&disk_ids) {
            let _ = conn.execute("DELETE FROM edit_projects_index WHERE id = ?1", rusqlite::params![id]);
        }
        let mut stmt = conn.prepare(
            "SELECT id, name, copy_audio, created_at, updated_at, track_count, clip_count
             FROM edit_projects_index
             ORDER BY updated_at DESC",
        )?;
        let projects: Vec<EditProjectSummary> = stmt
            .query_map([], |row| {
                Ok(EditProjectSummary {
                    id: row.get::<_, String>(0)?,
                    name: row.get::<_, String>(1)?,
                    copy_audio: row.get::<_, i64>(2)? != 0,
                    created_at: row.get::<_, i64>(3)? as u64,
                    updated_at: row.get::<_, i64>(4)? as u64,
                    track_count: row.get::<_, i64>(5)? as usize,
                    clip_count: row.get::<_, i64>(6)? as usize,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(EditEvent::EditProjectsList { projects }.into())
    }

    fn read(&self, id: &str) -> Result<Value, Error> {
        let raw = std::fs::read_to_string(self.dir(id)?.join("project.json"))?;
        Ok(serde_json::from_str(&raw)?)
    }

    fn write(&self, dir: &Path, project: &Value) -> Result<(), Error> {
        waxlab_fs::create_dir_all(self.ctx.fs.as_ref(), dir)?;
        let json = serde_json::to_string_pretty(project)?;
        waxlab_fs::write_atomic(self.ctx.fs.as_ref(), &dir.join("project.json"), json.as_bytes())?;
        let _ = self.index_upsert(project);
        Ok(())
    }

    /// A new project with two empty tracks: `editProjectLoaded {project}`
    pub fn create(&self, name: &str, copy_audio: bool) -> Result<Value, Error> {
        let now = now_ms();
        let slug: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect::<String>()
            .trim_matches('_')
            .to_string();
        let id = if slug.is_empty() {
            format!("project_{now}")
        } else {
            format!("{}_{now}", &slug[..slug.len().min(28)])
        };
        let dir = self.dir(&id)?;
        waxlab_fs::create_dir_all(self.ctx.fs.as_ref(), &dir)?;
        if copy_audio {
            waxlab_fs::create_dir_all(self.ctx.fs.as_ref(), &dir.join("audio"))?;
        }
        let project = json!({
            "id": id,
            "name": if name.trim().is_empty() { "Untitled Project" } else { name.trim() },
            "copyAudio": copy_audio,
            "createdAt": now,
            "updatedAt": now,
            "bpm": 120,
            "gridDiv": 1,
            "snapToGrid": true,
            "loopEnabled": false,
            "tracks": [
                { "id": format!("tr_{now}_1"), "name": "Audio 1", "color": "#ff9d00", "muted": false, "solo": false, "volumeDb": 0, "pan": 0 },
                { "id": format!("tr_{now}_2"), "name": "Audio 2", "color": "#00d2ff", "muted": false, "solo": false, "volumeDb": 0, "pan": 0 }
            ],
            "clips": []
        });
        self.write(&dir, &project)?;
        Ok(EditEvent::EditProjectLoaded { project }.into())
    }

    /// `editProjectLoaded {project}`
    pub fn load(&self, id: &str) -> Result<Value, Error> {
        Ok(EditEvent::EditProjectLoaded {
            project: self.read(id)?,
        }
        .into())
    }

    /// Save (atomically): `editProjectSaved {id, updatedAt}`
    pub fn save(&self, mut project: Value) -> Result<Value, Error> {
        let id = project
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing project id"))?
            .to_string();
        let now = now_ms();
        if let Some(obj) = project.as_object_mut() {
            obj.insert("updatedAt".to_string(), json!(now));
        }
        self.write(&self.dir(&id)?, &project)?;
        Ok(EditEvent::EditProjectSaved { id, updated_at: now }.into())
    }

    /// Rename (a blank name changes nothing): the new list
    pub fn rename(&self, id: &str, name: &str) -> Result<Value, Error> {
        let clean = name.trim();
        let dir = self.dir(id)?;
        if !clean.is_empty() && self.ctx.fs.metadata(&dir.join("project.json")).is_ok() {
            let mut project = self.read(id)?;
            if let Some(obj) = project.as_object_mut() {
                obj.insert("name".to_string(), json!(clean));
                obj.insert("updatedAt".to_string(), json!(now_ms()));
            }
            self.write(&dir, &project)?;
        }
        self.list()
    }

    /// Delete the project folder (with its copied audio, never the originals): the new list
    pub fn delete(&self, id: &str) -> Result<Value, Error> {
        let dir = self.dir(id)?;
        if self.ctx.fs.symlink_metadata(&dir).is_ok() {
            waxlab_fs::delete_permanently(self.ctx.fs.as_ref(), &dir)?;
        }
        if let Ok(conn) = self.index() {
            let _ = conn.execute("DELETE FROM edit_projects_index WHERE id = ?1", rusqlite::params![id]);
        }
        self.list()
    }

    /// Add a file to a project: with `copy_audio` a copy goes to the project's `audio/` (the same
    /// file already there is reused, a different one with the same name gets `_1`, `_2`…).
    /// `editAudioImported {originalPath, path}`
    pub fn import_audio(&self, id: &str, path: &Path, copy_audio: bool) -> Result<Value, Error> {
        let original = path.to_string_lossy().to_string();
        let final_path = if copy_audio {
            let audio_dir = self.dir(id)?.join("audio");
            waxlab_fs::create_dir_all(self.ctx.fs.as_ref(), &audio_dir)?;
            if path.starts_with(&audio_dir) {
                path.to_path_buf()
            } else {
                self.copy_into(path, &audio_dir)?
            }
        } else {
            path.to_path_buf()
        };
        Ok(EditEvent::EditAudioImported {
            original_path: original,
            path: final_path,
        }
        .into())
    }

    fn copy_into(&self, path: &Path, audio_dir: &Path) -> Result<PathBuf, Error> {
        let fs = self.ctx.fs.as_ref();
        let exists = |p: &Path| fs.symlink_metadata(p).is_ok();
        let len = |p: &Path| fs.metadata(p).map(|m| m.len()).ok();
        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("audio");
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("audio");
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let mut dest = audio_dir.join(fname);
        if exists(&dest) && len(path) != len(&dest) {
            let mut idx = 1usize;
            loop {
                let candidate = if ext.is_empty() {
                    format!("{stem}_{idx}")
                } else {
                    format!("{stem}_{idx}.{ext}")
                };
                dest = audio_dir.join(candidate);
                if !exists(&dest) {
                    break;
                }
                idx += 1;
            }
        }
        if !exists(&dest) {
            waxlab_fs::copy(fs, path, &dest, waxlab_fs::Conflict::Skip)?;
        }
        Ok(dest)
    }
}

/// A saved project, as the project list shows it
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct EditProjectSummary {
    pub id: String,
    pub name: String,
    pub copy_audio: bool,
    pub created_at: u64,
    pub updated_at: u64,
    pub track_count: usize,
    pub clip_count: usize,
}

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
