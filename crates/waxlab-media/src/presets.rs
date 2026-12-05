//! Encoding presets (task 2.3): the one table used by the Converter, ConvertAudio and the Edit
//! export. Each preset lists the encoders it can use, best first; the first one this ffmpeg build
//! has wins (A8: Homebrew's ffmpeg has no `libvorbis`, so OGG falls back to the native `vorbis`).

use crate::error::{MediaError, MediaResult};
use std::collections::HashSet;
use std::sync::OnceLock;

/// One way of producing a preset: an encoder and the arguments that follow `-c:a <encoder>`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderOption {
    pub encoder: &'static str,
    pub args: &'static [&'static str],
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
    EncoderOption { encoder, args }
}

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
        options: &[opt("libmp3lame", &["-b:a", "320k", "-id3v2_version", MP3_TAGS])],
    },
    Preset {
        id: "mp3_256",
        format: "mp3",
        options: &[opt("libmp3lame", &["-b:a", "256k", "-id3v2_version", MP3_TAGS])],
    },
    Preset {
        id: "mp3_192",
        format: "mp3",
        options: &[opt("libmp3lame", &["-b:a", "192k", "-id3v2_version", MP3_TAGS])],
    },
    Preset {
        id: "mp3_v0",
        format: "mp3",
        options: &[opt("libmp3lame", &["-q:a", "0", "-id3v2_version", MP3_TAGS])],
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
            opt("libopus", &["-b:a", "192k"]),
            // Native encoder: experimental, 48 kHz only
            opt("opus", &["-strict", "-2", "-ar", "48000", "-b:a", "192k"]),
        ],
    },
];

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// The preset that keeps a file in its own format ("same as source"). Formats the app cannot
/// encode back (aac, wma, spx) become WAV: lossless, so no second generation loss.
pub fn same_as_source(src_ext: &str) -> &'static Preset {
    let id = match crate::formats::by_extension(src_ext).map(|f| f.id) {
        Some("mp3") => "mp3_320",
        Some("flac") => "flac",
        Some("aiff") => "aiff",
        Some("m4a") => "m4a_256",
        Some("ogg") => "ogg",
        Some("opus") => "opus",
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

/// The preset an id names, `"same"` meaning the source's own format
pub fn preset_for(id: &str, src_ext: &str) -> MediaResult<&'static Preset> {
    if id == "same" {
        Ok(same_as_source(src_ext))
    } else {
        preset(id).ok_or_else(|| MediaError::UnknownPreset(id.to_string()))
    }
}

/// Resolve a preset id against the installed ffmpeg, `"same"` meaning the source's own format
pub fn resolve(id: &str, src_ext: &str) -> MediaResult<Encoding> {
    preset_for(id, src_ext)?.resolve()
}

/// Encoder names of an ffmpeg build (`ffmpeg -encoders`), listed once per process
pub fn available_encoders(ffmpeg: &str) -> Option<&'static HashSet<String>> {
    static CACHE: OnceLock<Option<HashSet<String>>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let out = crate::command(ffmpeg)
                .args(["-hide_banner", "-encoders"])
                .stdin(std::process::Stdio::null())
                .output()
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
        assert_eq!(same_as_source("MP3").id, "mp3_320");
        assert_eq!(same_as_source("aif").id, "aiff");
        assert_eq!(same_as_source("mp4").id, "m4a_256");
        assert_eq!(same_as_source("oga").id, "ogg");
        assert_eq!(same_as_source("wma").id, "wav");
        assert_eq!(same_as_source("xyz").id, "wav");
    }

    #[test]
    fn parses_the_encoder_listing() {
        let text = "Encoders:\n V..... = Video\n ------\n V....D a64multi  Multicolor\n A....D libmp3lame  libmp3lame MP3\n A..X.D vorbis   Vorbis\n";
        let set = parse_encoders(text);
        assert!(set.contains("libmp3lame") && set.contains("vorbis") && set.contains("a64multi"));
        assert!(!set.contains("="));
    }
}
