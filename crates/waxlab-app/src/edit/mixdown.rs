//! The timeline mixdown: one ffmpeg graph mixing every clip with its effects

use super::{EditEvent, MixdownClip};
use crate::context::AppContext;
use anyhow::Error;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use waxlab_media::{Control, FfmpegJob};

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
    let rate = super::source_rate(ctx, req.clips.iter().map(|c| c.path.as_path()));
    let mut job = mixdown_job(&req.clips, req.normalize, &enc.args, rate.unwrap_or(44_100));
    job = job.args(enc.rate_and_channel_args(rate, None));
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
/// position, then mixed
fn mixdown_job(clips: &[MixdownClip], normalize: bool, codec_args: &[&str], rate: u32) -> FfmpegJob {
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
        filter_parts.push(chain);
        mix_inputs.push_str(&format!("[c{i}]"));
    }

    let mut mix_chain = if clips.len() == 1 {
        if normalize {
            format!("[c0]{}[out]", super::loudnorm(-14.0))
        } else {
            "[c0]anull[out]".to_string()
        }
    } else {
        let mut m = format!("{mix_inputs}amix=inputs={}:duration=longest:normalize=0", clips.len());
        if normalize {
            m.push_str(&format!(",{}", super::loudnorm(-14.0)));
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
