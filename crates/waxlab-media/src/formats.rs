//! The one registry of audio formats the app works with (task 2.2, ADR 005).
//!
//! Every list of extensions in the app is a view of [`FORMATS`]; nothing else hard-codes them.

/// How a format stores its tags (decides which tag reader/writer handles it)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TagFamily {
    /// ID3v2 (MP3)
    Id3,
    /// FLAC Vorbis comments + pictures
    Flac,
    /// ID3 chunk inside AIFF
    Aiff,
    /// ID3 / RIFF INFO inside WAV
    Wav,
    /// MP4 atoms (M4A, AAC or ALAC inside)
    Mp4,
    /// Vorbis comments inside an OGG container (Vorbis, Opus, Speex)
    Ogg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// Stable id, also the default output extension
    pub id: &'static str,
    /// Lower-case extensions, the preferred one first
    pub extensions: &'static [&'static str],
    /// MIME type the interface asks the webview about (`canPlayType`) before playing the file
    /// natively, and the `Content-Type` it is served with. Carries the codec when the container
    /// alone does not say it: a webview may play Ogg Vorbis but not Ogg Opus (task 6.8, A7)
    pub mime: &'static str,
    /// None: the app can play/convert/analyze it, but not read or write its tags
    pub tag_family: Option<TagFamily>,
    /// Always lossless (M4A can hold ALAC, but is usually AAC: counted as lossy)
    pub lossless: bool,
    /// The player decodes it without ffmpeg (ffmpeg is still the fallback)
    pub native_decode: bool,
}

/// Every supported format. Order is the display order.
pub const FORMATS: &[AudioFormat] = &[
    AudioFormat {
        id: "mp3",
        extensions: &["mp3"],
        mime: "audio/mpeg",
        tag_family: Some(TagFamily::Id3),
        lossless: false,
        native_decode: true,
    },
    AudioFormat {
        id: "flac",
        extensions: &["flac"],
        mime: "audio/flac",
        tag_family: Some(TagFamily::Flac),
        lossless: true,
        native_decode: true,
    },
    AudioFormat {
        id: "wav",
        extensions: &["wav"],
        mime: "audio/wav",
        tag_family: Some(TagFamily::Wav),
        lossless: true,
        native_decode: true,
    },
    AudioFormat {
        id: "aiff",
        extensions: &["aiff", "aif"],
        mime: "audio/aiff",
        tag_family: Some(TagFamily::Aiff),
        lossless: true,
        native_decode: true,
    },
    AudioFormat {
        id: "m4a",
        extensions: &["m4a", "mp4"],
        mime: "audio/mp4",
        tag_family: Some(TagFamily::Mp4),
        lossless: false,
        native_decode: true,
    },
    AudioFormat {
        id: "ogg",
        extensions: &["ogg", "oga"],
        mime: "audio/ogg",
        tag_family: Some(TagFamily::Ogg),
        lossless: false,
        native_decode: true,
    },
    AudioFormat {
        id: "opus",
        extensions: &["opus"],
        mime: "audio/ogg; codecs=\"opus\"",
        tag_family: Some(TagFamily::Ogg),
        lossless: false,
        native_decode: false,
    },
    AudioFormat {
        id: "spx",
        extensions: &["spx"],
        mime: "audio/ogg; codecs=\"speex\"",
        tag_family: Some(TagFamily::Ogg),
        lossless: false,
        native_decode: false,
    },
    AudioFormat {
        id: "aac",
        extensions: &["aac"],
        mime: "audio/aac",
        tag_family: None,
        lossless: false,
        native_decode: false,
    },
    AudioFormat {
        id: "wma",
        extensions: &["wma"],
        mime: "audio/x-ms-wma",
        tag_family: None,
        lossless: false,
        native_decode: false,
    },
];

/// The format of an extension (with or without the dot, any case)
pub fn by_extension(ext: &str) -> Option<&'static AudioFormat> {
    let ext = ext.strip_prefix('.').unwrap_or(ext);
    FORMATS
        .iter()
        .find(|f| f.extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)))
}

/// The format of a path, from its extension
pub fn by_path(path: impl AsRef<std::path::Path>) -> Option<&'static AudioFormat> {
    by_extension(path.as_ref().extension()?.to_str()?)
}

pub fn by_id(id: &str) -> Option<&'static AudioFormat> {
    FORMATS.iter().find(|f| f.id == id)
}

/// Played, converted, analyzed and listed by the app
pub fn is_supported(ext: &str) -> bool {
    by_extension(ext).is_some()
}

/// Tags can be read and written
pub fn is_taggable(ext: &str) -> bool {
    by_extension(ext).is_some_and(|f| f.tag_family.is_some())
}

/// Every supported extension
pub fn supported_extensions() -> impl Iterator<Item = &'static str> {
    FORMATS.iter().flat_map(|f| f.extensions.iter().copied())
}

/// Extensions whose tags the app can read and write
pub fn taggable_extensions() -> impl Iterator<Item = &'static str> {
    FORMATS
        .iter()
        .filter(|f| f.tag_family.is_some())
        .flat_map(|f| f.extensions.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn extensions_are_unique_lower_case_and_without_dots() {
        let mut seen = HashSet::new();
        for e in supported_extensions() {
            assert!(seen.insert(e), "duplicate extension {e}");
            assert_eq!(e, e.to_ascii_lowercase());
            assert!(!e.contains('.') && !e.is_empty());
        }
        let ids: HashSet<_> = FORMATS.iter().map(|f| f.id).collect();
        assert_eq!(ids.len(), FORMATS.len(), "unique ids");
    }

    #[test]
    fn id_is_the_preferred_extension() {
        for f in FORMATS {
            assert_eq!(f.extensions[0], f.id);
        }
    }

    #[test]
    fn lookup_ignores_case_and_dot() {
        assert_eq!(by_extension("MP3").unwrap().id, "mp3");
        assert_eq!(by_extension(".Aif").unwrap().id, "aiff");
        assert_eq!(by_path("/x/Track.OPUS").unwrap().id, "opus");
        assert!(by_extension("txt").is_none());
        assert!(by_path("/x/noext").is_none());
        assert!(by_extension("").is_none());
    }

    #[test]
    fn decisions_of_adr_005() {
        // Listed and playable but tags unsupported
        assert!(is_supported("aac") && !is_taggable("aac"));
        assert!(is_supported("wma") && !is_taggable("wma"));
        // Taggable through the OGG family
        for e in ["ogg", "oga", "opus", "spx"] {
            assert_eq!(by_extension(e).unwrap().tag_family, Some(TagFamily::Ogg), "{e}");
        }
        // "alac" is a codec, not an extension: ALAC lives in .m4a
        assert!(!is_supported("alac"));
        assert!(by_extension("flac").unwrap().lossless && !by_extension("m4a").unwrap().lossless);
    }

    #[test]
    fn a7_ogg_codecs_are_named_for_the_webview() {
        // `audio/ogg` alone makes a webview that only plays Vorbis try an Opus file and fail
        assert_eq!(by_extension("opus").unwrap().mime, "audio/ogg; codecs=\"opus\"");
        assert_eq!(by_extension("spx").unwrap().mime, "audio/ogg; codecs=\"speex\"");
        // .ogg may hold Vorbis or Opus: the container only, the player falls back on error
        assert_eq!(by_extension("ogg").unwrap().mime, "audio/ogg");
        for f in FORMATS {
            assert!(f.mime.starts_with("audio/"), "{}", f.id);
            // Also a `Content-Type` header value: printable ASCII only
            assert!(f.mime.bytes().all(|b| b.is_ascii_graphic() || b == b' '), "{}", f.id);
        }
    }
}
