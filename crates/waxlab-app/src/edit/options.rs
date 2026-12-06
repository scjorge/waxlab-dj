//! The export options of the Edit screen (spec `docs/specs/edit-export-options.md`): format and
//! encoding, sample rate, channels, dither, normalization and tags, shared by the clip export and
//! the mixdown.

use serde::{Deserialize, Serialize};
use std::path::Path;
use waxlab_media::presets::{Encoding, Quality};
use waxlab_media::Level;

/// What the export dialog chose
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct ExportOptions {
    /// `wav`, `aiff`, `flac`, `mp3`, `m4a`, `ogg` or `opus` (an encoding preset id also works)
    pub format: String,
    /// `"16"`, `"24"` or `"f32"` (WAV, AIFF, FLAC; AIFF and FLAC have no float)
    #[serde(default)]
    pub bit_depth: Option<String>,
    /// CBR bitrate: MP3, AAC, Opus
    #[serde(default)]
    pub bitrate_kbps: Option<u32>,
    /// MP3 VBR level 0–9 (wins over the bitrate)
    #[serde(default)]
    pub vbr_quality: Option<u8>,
    /// FLAC compression 0–8
    #[serde(default)]
    pub compression: Option<u8>,
    /// Vorbis quality 0–10
    #[serde(default)]
    pub vorbis_quality: Option<u8>,
    /// None: the source's rate (the highest among the clips)
    #[serde(default)]
    pub sample_rate: Option<u32>,
    #[serde(default)]
    pub mono: bool,
    /// Triangular dither when the result is 16-bit
    #[serde(default)]
    pub dither: bool,
    #[serde(default)]
    pub normalize: Normalize,
    #[serde(default)]
    pub tags: ExportTags,
}

impl Default for ExportOptions {
    /// 16-bit WAV at the source's rate, stereo, not normalized
    fn default() -> ExportOptions {
        ExportOptions {
            format: "wav".to_string(),
            bit_depth: None,
            bitrate_kbps: None,
            vbr_quality: None,
            compression: None,
            vorbis_quality: None,
            sample_rate: None,
            mono: false,
            dither: false,
            normalize: Normalize::Off,
            tags: ExportTags::default(),
        }
    }
}

impl ExportOptions {
    /// The encoding preset these options start from
    pub fn preset_id(&self) -> String {
        let depth = self.bit_depth.as_deref().unwrap_or("16");
        match (self.format.as_str(), depth) {
            ("wav", "24") => "wav_24",
            ("wav", "f32") => "wav_f32",
            ("aiff", "24" | "f32") => "aiff_24",
            ("mp3", _) => "mp3_320",
            ("m4a", _) => "m4a_256",
            (other, _) => other,
        }
        .to_string()
    }

    pub fn quality(&self) -> Quality {
        let flac_bits = match (self.format.as_str(), self.bit_depth.as_deref()) {
            ("flac", Some("24" | "f32")) => Some(24),
            ("flac", Some(_)) => Some(16),
            _ => None,
        };
        Quality {
            bitrate_kbps: self.bitrate_kbps,
            vbr: self.vbr_quality,
            compression: self.compression,
            vorbis_quality: self.vorbis_quality,
            flac_bits,
        }
    }

    /// The output is 16-bit integer PCM (dither applies)
    fn is_16_bit(&self, enc: &Encoding) -> bool {
        match enc.encoder {
            "pcm_s16le" | "pcm_s16be" => true,
            "flac" => self.quality().flac_bits == Some(16),
            _ => false,
        }
    }
}

/// How the result is leveled. Applied as a gain on the finished render (measured first), so the
/// mix keeps its dynamics; loudness adds a limiter only when the gain would cross the ceiling.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ts_rs::TS, PartialEq, Default)]
#[serde(tag = "mode", rename_all = "camelCase")]
pub enum Normalize {
    #[default]
    Off,
    /// Integrated loudness `lufs`, true peak at most `ceiling` dBTP
    Loudness { lufs: f64, ceiling: f64 },
    /// Highest sample at `db` dBFS
    Peak { db: f64 },
}

/// Tags written to the exported file (blank: left out)
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct ExportTags {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub artist: Option<String>,
    #[serde(default)]
    pub album: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub bpm: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
}

impl ExportTags {
    /// The tags of one track file of a mixdown: the title names the track
    pub fn for_track(&self, track: &str) -> ExportTags {
        let title = match self.title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            Some(t) => format!("{t} ({track})"),
            None => track.to_string(),
        };
        ExportTags {
            title: Some(title),
            ..self.clone()
        }
    }
}

/// The gain (dB) and the limiter ceiling (dBTP) that bring `level` to `mode`. Silence: nothing.
pub fn normalize_gain(mode: Normalize, level: &Level) -> (Option<f64>, Option<f64>) {
    match mode {
        Normalize::Off => (None, None),
        Normalize::Loudness { lufs, ceiling } => {
            let Some(measured) = level.integrated_lufs else {
                return (None, None);
            };
            let ceiling = ceiling.clamp(-6.0, 0.0);
            let gain = lufs.clamp(-40.0, 0.0) - measured;
            let peak = level.true_peak_db.or(level.sample_peak_db).unwrap_or(0.0);
            (Some(gain), (peak + gain > ceiling).then_some(ceiling))
        }
        Normalize::Peak { db } => match level.sample_peak_db {
            Some(peak) => (Some(db.min(0.0) - peak), None),
            None => (None, None),
        },
    }
}

/// The filters after the mix: gain, a 4× oversampled limiter (so inter-sample peaks stay under
/// the ceiling too), and the dither of a 16-bit result
pub fn tail_filters(gain_db: Option<f64>, limit_db: Option<f64>, rate: u32, dither: bool) -> String {
    let mut parts = Vec::new();
    if let Some(g) = gain_db.filter(|g| g.abs() > 0.005) {
        parts.push(format!("volume={g:.3}dB"));
    }
    if let Some(ceiling) = limit_db {
        // A little under the ceiling: resampling back can add a few hundredths of a dB
        let lin = 10f64.powf((ceiling - 0.3) / 20.0).clamp(0.0625, 1.0);
        parts.push(format!(
            "aresample={},alimiter=limit={lin:.5}:level=false:attack=1:release=50,aresample={rate}",
            rate * 4
        ));
    }
    if dither {
        parts.push("aresample=osf=s16:dither_method=triangular".to_string());
    }
    if parts.is_empty() {
        "anull".to_string()
    } else {
        parts.join(",")
    }
}

/// Output arguments: the tuned encoder, the rate (fitted to the encoder) and mono
pub fn output_args(opts: &ExportOptions, enc: &Encoding, rate: u32) -> Vec<String> {
    let mut args = enc.tuned_args(&opts.quality());
    args.extend(enc.rate_and_channel_args(Some(rate), opts.mono.then_some(1)));
    args
}

/// Whether the tail dithers (16-bit integer result, dither asked)
pub fn dithers(opts: &ExportOptions, enc: &Encoding) -> bool {
    opts.dither && opts.is_16_bit(enc)
}

/// Write the chosen tags on a finished (temporary) export
pub fn write_tags(path: &Path, tags: &ExportTags) -> anyhow::Result<()> {
    use waxlab_tag::{Field, Tag};
    let fields = [
        (Field::Title, &tags.title),
        (Field::Artist, &tags.artist),
        (Field::Album, &tags.album),
        (Field::Genre, &tags.genre),
        (Field::BPM, &tags.bpm),
        (Field::Key, &tags.key),
    ];
    let chosen: Vec<_> = fields
        .into_iter()
        .filter_map(|(f, v)| v.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(|v| (f, v)))
        .collect();
    if chosen.is_empty() || !waxlab_media::formats::is_taggable(&path.extension().unwrap_or_default().to_string_lossy())
    {
        return Ok(());
    }
    let mut wrap = Tag::load_file(path, true)?;
    let tag = wrap.tag_mut();
    for (field, value) in chosen {
        tag.set_field(field, vec![value.to_string()], true);
    }
    tag.save_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(i: f64, tp: f64, sp: f64) -> Level {
        Level {
            integrated_lufs: Some(i),
            true_peak_db: Some(tp),
            sample_peak_db: Some(sp),
        }
    }

    #[test]
    fn loudness_is_a_gain_with_a_limiter_only_past_the_ceiling() {
        let quiet = level(-20.0, -10.0, -10.5);
        let mode = Normalize::Loudness {
            lufs: -14.0,
            ceiling: -1.0,
        };
        assert_eq!(normalize_gain(mode, &quiet), (Some(6.0), None));
        let peaky = level(-20.0, -3.0, -3.2);
        assert_eq!(normalize_gain(mode, &peaky), (Some(6.0), Some(-1.0)));
        assert_eq!(normalize_gain(Normalize::Peak { db: -0.5 }, &peaky), (Some(2.7), None));
        assert_eq!(normalize_gain(mode, &Level::default()), (None, None));
        assert_eq!(normalize_gain(Normalize::Off, &peaky), (None, None));
    }

    #[test]
    fn the_tail_chains_gain_limiter_and_dither() {
        assert_eq!(tail_filters(None, None, 48_000, false), "anull");
        let tail = tail_filters(Some(6.0), Some(-1.0), 48_000, true);
        assert!(
            tail.starts_with("volume=6.000dB,aresample=192000,alimiter=limit=0.86099"),
            "{tail}"
        );
        assert!(
            tail.ends_with("aresample=48000,aresample=osf=s16:dither_method=triangular"),
            "{tail}"
        );
    }

    #[test]
    fn formats_and_depths_pick_their_preset() {
        let o = |f: &str, d: Option<&str>| ExportOptions {
            format: f.to_string(),
            bit_depth: d.map(String::from),
            ..ExportOptions::default()
        };
        assert_eq!(o("wav", Some("24")).preset_id(), "wav_24");
        assert_eq!(o("wav", Some("f32")).preset_id(), "wav_f32");
        assert_eq!(o("aiff", None).preset_id(), "aiff");
        assert_eq!(o("mp3", None).preset_id(), "mp3_320");
        assert_eq!(o("mp3_v0", None).preset_id(), "mp3_v0");
        assert_eq!(o("flac", Some("24")).quality().flac_bits, Some(24));
    }
}
