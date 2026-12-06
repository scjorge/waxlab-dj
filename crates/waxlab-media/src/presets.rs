//! Encoding presets (task 2.3): the one table used by the Converter, ConvertAudio and the Edit
//! export. Each preset lists the encoders it can use, best first; the first one this ffmpeg build
//! has wins (A8: Homebrew's ffmpeg has no `libvorbis`, so OGG falls back to the native `vorbis`).

use crate::error::{MediaError, MediaResult};
use crate::transcode::SampleDepth;
use std::collections::HashSet;
use std::sync::OnceLock;

/// One way of producing a preset: an encoder and the arguments that follow `-c:a <encoder>`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderOption {
    pub encoder: &'static str,
    pub args: &'static [&'static str],
    /// The only sample rates the encoder takes; empty: any
    pub rates: &'static [u32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    /// Output format id (`formats::FORMATS`), also the output extension
    pub format: &'static str,
    /// Encoders in order of preference
    pub options: &'static [EncoderOption],
}

const fn opt(encoder: &'static str, args: &'static [&'static str]) -> EncoderOption {
    EncoderOption {
        encoder,
        args,
        rates: &[],
    }
}

const fn opt_rates(encoder: &'static str, args: &'static [&'static str], rates: &'static [u32]) -> EncoderOption {
    EncoderOption { encoder, args, rates }
}

/// MPEG-1/2/2.5 layer III: nothing above 48 kHz
const MP3_RATES: &[u32] = &[8_000, 11_025, 12_000, 16_000, 22_050, 24_000, 32_000, 44_100, 48_000];
const OPUS_RATES: &[u32] = &[8_000, 12_000, 16_000, 24_000, 48_000];

const MP3_TAGS: &str = "3";

/// 16-bit WAV: lossless and always encodable, the fallback of `same_as_source`
const WAV: Preset = Preset {
    id: "wav",
    format: "wav",
    options: &[opt("pcm_s16le", &[])],
};

pub const PRESETS: &[Preset] = &[
    Preset {
        id: "mp3_320",
        format: "mp3",
        options: &[opt_rates(
            "libmp3lame",
            &["-b:a", "320k", "-id3v2_version", MP3_TAGS],
            MP3_RATES,
        )],
    },
    Preset {
        id: "mp3_256",
        format: "mp3",
        options: &[opt_rates(
            "libmp3lame",
            &["-b:a", "256k", "-id3v2_version", MP3_TAGS],
            MP3_RATES,
        )],
    },
    Preset {
        id: "mp3_192",
        format: "mp3",
        options: &[opt_rates(
            "libmp3lame",
            &["-b:a", "192k", "-id3v2_version", MP3_TAGS],
            MP3_RATES,
        )],
    },
    Preset {
        id: "mp3_v0",
        format: "mp3",
        options: &[opt_rates(
            "libmp3lame",
            &["-q:a", "0", "-id3v2_version", MP3_TAGS],
            MP3_RATES,
        )],
    },
    Preset {
        id: "flac",
        format: "flac",
        options: &[opt("flac", &[])],
    },
    WAV,
    Preset {
        id: "wav_24",
        format: "wav",
        options: &[opt("pcm_s24le", &[])],
    },
    Preset {
        id: "wav_f32",
        format: "wav",
        options: &[opt("pcm_f32le", &[])],
    },
    Preset {
        id: "aiff",
        format: "aiff",
        options: &[opt("pcm_s16be", &[])],
    },
    Preset {
        id: "aiff_24",
        format: "aiff",
        options: &[opt("pcm_s24be", &[])],
    },
    Preset {
        id: "m4a_256",
        format: "m4a",
        options: &[opt("aac", &["-b:a", "256k"])],
    },
    Preset {
        id: "m4a_320",
        format: "m4a",
        options: &[opt("aac", &["-b:a", "320k"])],
    },
    Preset {
        id: "ogg",
        format: "ogg",
        options: &[
            opt("libvorbis", &["-q:a", "8"]),
            // Native encoder: experimental, stereo only, ignores the quality setting
            opt("vorbis", &["-strict", "-2", "-ac", "2"]),
        ],
    },
    Preset {
        id: "opus",
        format: "opus",
        options: &[
            opt_rates("libopus", &["-b:a", "192k"], OPUS_RATES),
            // Native encoder: experimental, 48 kHz only
            opt_rates("opus", &["-strict", "-2", "-ar", "48000", "-b:a", "192k"], OPUS_RATES),
        ],
    },
];

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// The preset that keeps a file in its own format ("same as source"). Formats the app cannot
/// encode back (aac, wma, spx) become WAV: lossless, so no second generation loss. A lossless
/// source keeps its resolution (C1): 24-bit stays 24-bit, a float WAV stays float (a float AIFF
/// becomes 24-bit, without dither). FLAC keeps its depth on its own.
pub fn same_as_source(src_ext: &str, depth: Option<SampleDepth>) -> &'static Preset {
    let format = crate::formats::by_extension(src_ext);
    let depth = if format.is_some_and(|f| f.lossless) {
        depth
    } else {
        None
    };
    let deep = matches!(depth, Some(SampleDepth::Float)) || matches!(depth, Some(SampleDepth::Int(b)) if b > 16);
    let id = match format.map(|f| f.id) {
        Some("mp3") => "mp3_320",
        Some("flac") => "flac",
        Some("aiff") if deep => "aiff_24",
        Some("aiff") => "aiff",
        Some("m4a") => "m4a_256",
        Some("ogg") => "ogg",
        Some("opus") => "opus",
        _ if depth == Some(SampleDepth::Float) => "wav_f32",
        _ if deep => "wav_24",
        _ => "wav",
    };
    // Every id above is in the table (tested); WAV is the safe fallback
    preset(id).unwrap_or(&WAV)
}

/// A preset made concrete for one ffmpeg build
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoding {
    pub preset: &'static str,
    /// Output extension
    pub ext: &'static str,
    pub encoder: &'static str,
    /// Output arguments: `-vn -c:a <encoder> <options…>`
    pub args: Vec<&'static str>,
    /// The only sample rates the encoder takes; empty: any
    pub rates: &'static [u32],
}

impl Encoding {
    /// `-ar`/`-ac` for the sample rate and channels the user picked, made to fit the encoder
    /// (C4/C5): a rate or channel count the preset fixes is left alone, and a rate the encoder
    /// can't take becomes the next one up it can (Opus 44.1 kHz -> 48 kHz, MP3 96 kHz -> 48 kHz).
    pub fn rate_and_channel_args(&self, sample_rate: Option<u32>, channels: Option<u8>) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(sr) = sample_rate.filter(|_| !self.args.contains(&"-ar")) {
            out.extend(["-ar".to_string(), fit_rate(sr, self.rates).to_string()]);
        }
        if let Some(ch) = channels.filter(|_| !self.args.contains(&"-ac")) {
            out.extend(["-ac".to_string(), ch.to_string()]);
        }
        out
    }
}

impl Encoding {
    /// The rate actually written for `sr`: the encoder may not take it (MP3 at 96 kHz -> 48 kHz).
    /// A preset that fixes `-ar` (native Opus) writes that rate.
    pub fn fit_rate(&self, sr: u32) -> u32 {
        let fixed = self
            .args
            .iter()
            .position(|a| *a == "-ar")
            .and_then(|i| self.args.get(i + 1))
            .and_then(|r| r.parse().ok());
        fixed.unwrap_or_else(|| fit_rate(sr, self.rates))
    }

    /// The output arguments with the encoding the user tuned (Edit export options). Each setting
    /// applies only to the encoders that have it, clamped to its range; the rest keep the preset's.
    pub fn tuned_args(&self, q: &Quality) -> Vec<String> {
        let mut args: Vec<String> = self.args.iter().map(|a| a.to_string()).collect();
        match self.encoder {
            "libmp3lame" => match (q.vbr, q.bitrate_kbps) {
                (Some(v), _) => {
                    remove_flag(&mut args, "-b:a");
                    set_flag(&mut args, "-q:a", v.min(9).to_string());
                }
                (None, Some(kbps)) => {
                    remove_flag(&mut args, "-q:a");
                    set_flag(&mut args, "-b:a", format!("{}k", kbps.clamp(128, 320)));
                }
                (None, None) => {}
            },
            "aac" => {
                if let Some(kbps) = q.bitrate_kbps {
                    set_flag(&mut args, "-b:a", format!("{}k", kbps.clamp(128, 320)));
                }
            }
            "libopus" | "opus" => {
                if let Some(kbps) = q.bitrate_kbps {
                    set_flag(&mut args, "-b:a", format!("{}k", kbps.clamp(64, 256)));
                }
            }
            "libvorbis" => {
                if let Some(v) = q.vorbis_quality {
                    set_flag(&mut args, "-q:a", v.min(10).to_string());
                }
            }
            "flac" => {
                if let Some(c) = q.compression {
                    set_flag(&mut args, "-compression_level", c.min(8).to_string());
                }
                match q.flac_bits {
                    Some(24) => {
                        set_flag(&mut args, "-sample_fmt", "s32".to_string());
                        set_flag(&mut args, "-bits_per_raw_sample", "24".to_string());
                    }
                    Some(_) => set_flag(&mut args, "-sample_fmt", "s16".to_string()),
                    None => {}
                }
            }
            _ => {}
        }
        args
    }
}

/// Encoder settings chosen in the Edit export dialog; `None` keeps the preset's value
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Quality {
    /// CBR bitrate: MP3 (128–320), AAC (128–320), Opus (64–256)
    pub bitrate_kbps: Option<u32>,
    /// MP3 VBR level 0–9 (wins over the bitrate)
    pub vbr: Option<u8>,
    /// FLAC compression 0–8
    pub compression: Option<u8>,
    /// Vorbis quality 0–10 (`libvorbis` only: the native encoder ignores it)
    pub vorbis_quality: Option<u8>,
    /// FLAC sample depth: 16 or 24
    pub flac_bits: Option<u8>,
}

fn set_flag(args: &mut Vec<String>, flag: &str, value: String) {
    match args.iter().position(|a| a == flag) {
        Some(i) if i + 1 < args.len() => args[i + 1] = value,
        _ => args.extend([flag.to_string(), value]),
    }
}

fn remove_flag(args: &mut Vec<String>, flag: &str) {
    if let Some(i) = args.iter().position(|a| a == flag) {
        args.drain(i..(i + 2).min(args.len()));
    }
}

fn fit_rate(sr: u32, rates: &[u32]) -> u32 {
    if rates.is_empty() || rates.contains(&sr) {
        return sr;
    }
    let max = rates.iter().copied().max().unwrap_or(sr);
    rates.iter().copied().filter(|&r| r >= sr).min().unwrap_or(max)
}

impl Preset {
    /// Pick the first encoder `has` reports as available
    pub fn resolve_with(&self, has: impl Fn(&str) -> bool) -> MediaResult<Encoding> {
        let chosen = self
            .options
            .iter()
            .find(|o| has(o.encoder))
            .ok_or_else(|| MediaError::EncoderMissing {
                preset: self.id.to_string(),
                tried: self.options.iter().map(|o| o.encoder).collect::<Vec<_>>().join(", "),
            })?;
        let mut args = vec!["-vn", "-c:a", chosen.encoder];
        args.extend_from_slice(chosen.args);
        Ok(Encoding {
            preset: self.id,
            ext: self.format,
            encoder: chosen.encoder,
            args,
            rates: chosen.rates,
        })
    }

    /// Resolve against the encoders of the installed ffmpeg
    pub fn resolve(&self) -> MediaResult<Encoding> {
        let ffmpeg = crate::ffmpeg().ok_or(MediaError::FfmpegMissing)?;
        match available_encoders(ffmpeg) {
            Some(set) => self.resolve_with(|e| set.contains(e)),
            // Could not list them (very old build?): try the preferred one and let ffmpeg tell
            None => self.resolve_with(|_| true),
        }
    }
}

/// The preset an id names, `"same"` meaning the source's own format at its `depth`
pub fn preset_for(id: &str, src_ext: &str, depth: Option<SampleDepth>) -> MediaResult<&'static Preset> {
    if id == "same" {
        Ok(same_as_source(src_ext, depth))
    } else {
        preset(id).ok_or_else(|| MediaError::UnknownPreset(id.to_string()))
    }
}

/// Resolve a preset id against the installed ffmpeg, `"same"` meaning the source's own format
pub fn resolve(id: &str, src_ext: &str, depth: Option<SampleDepth>) -> MediaResult<Encoding> {
    preset_for(id, src_ext, depth)?.resolve()
}

/// Encoder names of an ffmpeg build (`ffmpeg -encoders`), listed once per process
pub fn available_encoders(ffmpeg: &str) -> Option<&'static HashSet<String>> {
    static CACHE: OnceLock<Option<HashSet<String>>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let out = crate::output_with_timeout(
                crate::command(ffmpeg).args(["-hide_banner", "-encoders"]),
                crate::HELPER_TIMEOUT,
            )
            .ok()?;
            let set = parse_encoders(&String::from_utf8_lossy(&out.stdout));
            (!set.is_empty()).then_some(set)
        })
        .as_ref()
}

/// Lines look like ` A....D libmp3lame           libmp3lame MP3 ...`, after a `------` rule
fn parse_encoders(text: &str) -> HashSet<String> {
    text.lines()
        .skip_while(|l| !l.trim_start().starts_with("---"))
        .skip(1)
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            let flags = parts.next()?;
            let name = parts.next()?;
            (flags.len() == 6).then(|| name.to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_writes_a_known_format_and_has_an_encoder() {
        for p in PRESETS {
            assert!(crate::formats::by_id(p.format).is_some(), "{}", p.id);
            assert!(!p.options.is_empty(), "{}", p.id);
        }
        let ids: HashSet<_> = PRESETS.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), PRESETS.len(), "unique ids");
    }

    #[test]
    fn a8_ogg_falls_back_to_the_native_vorbis_encoder() {
        let e = preset("ogg").unwrap().resolve_with(|e| e != "libvorbis").unwrap();
        assert_eq!(e.encoder, "vorbis");
        assert_eq!(e.ext, "ogg");
        assert_eq!(e.args, ["-vn", "-c:a", "vorbis", "-strict", "-2", "-ac", "2"]);
        let best = preset("ogg").unwrap().resolve_with(|_| true).unwrap();
        assert_eq!(best.encoder, "libvorbis");
    }

    #[test]
    fn missing_encoder_is_a_clear_error() {
        let err = preset("mp3_320").unwrap().resolve_with(|_| false).unwrap_err();
        assert!(matches!(err, MediaError::EncoderMissing { .. }));
        assert!(err.to_string().contains("libmp3lame"), "{err}");
    }

    #[test]
    fn same_as_source_keeps_the_format_or_goes_lossless() {
        assert_eq!(same_as_source("MP3", None).id, "mp3_320");
        assert_eq!(same_as_source("aif", None).id, "aiff");
        assert_eq!(same_as_source("mp4", None).id, "m4a_256");
        assert_eq!(same_as_source("oga", None).id, "ogg");
        assert_eq!(same_as_source("wma", None).id, "wav");
        assert_eq!(same_as_source("xyz", None).id, "wav");
    }

    #[test]
    fn c1_same_as_source_keeps_the_resolution_of_lossless_files() {
        use SampleDepth::{Float, Int};
        assert_eq!(same_as_source("wav", Some(Int(16))).id, "wav");
        assert_eq!(same_as_source("wav", Some(Int(24))).id, "wav_24");
        assert_eq!(same_as_source("wav", Some(Int(32))).id, "wav_24");
        assert_eq!(same_as_source("wav", Some(Float)).id, "wav_f32");
        assert_eq!(same_as_source("aif", Some(Int(24))).id, "aiff_24");
        assert_eq!(same_as_source("flac", Some(Int(24))).id, "flac");
        // A lossy decode is float but has no resolution to keep: 16-bit WAV
        assert_eq!(same_as_source("wma", Some(Float)).id, "wav");
    }

    #[test]
    fn c4_c5_rate_and_channels_fit_the_encoder() {
        let res = |id: &str, has: &dyn Fn(&str) -> bool| preset(id).unwrap().resolve_with(has).unwrap();
        let libopus = res("opus", &|_| true);
        assert_eq!(
            libopus.rate_and_channel_args(Some(44_100), Some(1)),
            ["-ar", "48000", "-ac", "1"]
        );
        assert_eq!(libopus.rate_and_channel_args(Some(16_000), None), ["-ar", "16000"]);
        // The native encoders fix the rate (Opus) or the channels (Vorbis): the user's choice goes
        let native_opus = res("opus", &|e| e != "libopus");
        assert_eq!(native_opus.rate_and_channel_args(Some(44_100), Some(2)), ["-ac", "2"]);
        let native_vorbis = res("ogg", &|e| e != "libvorbis");
        assert_eq!(
            native_vorbis.rate_and_channel_args(Some(44_100), Some(1)),
            ["-ar", "44100"]
        );
        let mp3 = res("mp3_320", &|_| true);
        assert_eq!(mp3.rate_and_channel_args(Some(96_000), None), ["-ar", "48000"]);
        assert_eq!(mp3.rate_and_channel_args(Some(44_100), None), ["-ar", "44100"]);
        let wav = res("wav_24", &|_| true);
        assert_eq!(wav.rate_and_channel_args(Some(96_000), None), ["-ar", "96000"]);
        assert!(wav.rate_and_channel_args(None, None).is_empty());
    }

    #[test]
    fn tuned_args_apply_only_to_the_encoders_that_have_them() {
        let res = |id: &str| preset(id).unwrap().resolve_with(|_| true).unwrap();
        let vbr = Quality {
            vbr: Some(2),
            bitrate_kbps: Some(192),
            ..Quality::default()
        };
        assert_eq!(
            res("mp3_320").tuned_args(&vbr),
            ["-vn", "-c:a", "libmp3lame", "-id3v2_version", "3", "-q:a", "2"]
        );
        let cbr = Quality {
            bitrate_kbps: Some(999),
            ..Quality::default()
        };
        assert_eq!(
            res("mp3_v0").tuned_args(&cbr),
            ["-vn", "-c:a", "libmp3lame", "-id3v2_version", "3", "-b:a", "320k"]
        );
        assert_eq!(res("opus").tuned_args(&cbr), ["-vn", "-c:a", "libopus", "-b:a", "256k"]);
        let flac = Quality {
            compression: Some(12),
            flac_bits: Some(24),
            ..Quality::default()
        };
        assert_eq!(
            res("flac").tuned_args(&flac),
            [
                "-vn",
                "-c:a",
                "flac",
                "-compression_level",
                "8",
                "-sample_fmt",
                "s32",
                "-bits_per_raw_sample",
                "24"
            ]
        );
        let vorbis = Quality {
            vorbis_quality: Some(4),
            ..Quality::default()
        };
        assert_eq!(
            res("ogg").tuned_args(&vorbis),
            ["-vn", "-c:a", "libvorbis", "-q:a", "4"]
        );
        // Settings of other encoders change nothing
        assert_eq!(res("wav_24").tuned_args(&flac), ["-vn", "-c:a", "pcm_s24le"]);
    }

    #[test]
    fn the_written_rate_is_fitted_or_fixed_by_the_encoder() {
        let res = |id: &str, has: &dyn Fn(&str) -> bool| preset(id).unwrap().resolve_with(has).unwrap();
        assert_eq!(res("mp3_320", &|_| true).fit_rate(96_000), 48_000);
        assert_eq!(res("opus", &|_| true).fit_rate(44_100), 48_000);
        assert_eq!(res("opus", &|e| e != "libopus").fit_rate(16_000), 48_000);
        assert_eq!(res("wav", &|_| true).fit_rate(192_000), 192_000);
    }

    #[test]
    fn parses_the_encoder_listing() {
        let text = "Encoders:\n V..... = Video\n ------\n V....D a64multi  Multicolor\n A....D libmp3lame  libmp3lame MP3\n A..X.D vorbis   Vorbis\n";
        let set = parse_encoders(text);
        assert!(set.contains("libmp3lame") && set.contains("vorbis") && set.contains("a64multi"));
        assert!(!set.contains("="));
    }
}
