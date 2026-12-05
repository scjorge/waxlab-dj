// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
// TODO: Use log & anyhow somewhere
#[cfg(feature = "tag")]
#[macro_use]
extern crate log;
#[cfg(feature = "tag")]
#[macro_use]
extern crate anyhow;

use anyhow::Error;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

#[cfg(feature = "tag")]
use std::collections::HashMap;
#[cfg(feature = "tag")]
use std::path::Path;

#[cfg(feature = "tag")]
pub mod flac;
#[cfg(feature = "tag")]
pub mod id3;
#[cfg(feature = "tag")]
pub mod mp4;
#[cfg(feature = "tag")]
pub mod repair;
#[cfg(feature = "tag")]
pub mod serato;
#[cfg(feature = "tag")]
pub mod vorbis;
#[cfg(feature = "tag")]
mod wav;

/// macOS stores extended attributes of files on exFAT/FAT/SMB drives in hidden `._<name>`
/// "AppleDouble" companions. They carry the audio extension but contain no audio.
pub fn is_appledouble(path: &std::path::Path) -> bool {
    path.file_name()
        .map_or(false, |n| n.to_string_lossy().starts_with("._"))
}

/// Audio file whose tags can be read and written (`waxlab_media::formats`), and not an
/// AppleDouble companion file
pub fn is_supported_audio_path(path: &std::path::Path) -> bool {
    !is_appledouble(path)
        && path
            .extension()
            .is_some_and(|e| waxlab_media::formats::is_taggable(&e.to_string_lossy()))
}

#[cfg(feature = "tag")]
pub enum Tag {
    FLAC(flac::FLACTag),
    ID3(id3::ID3Tag),
    MP4(mp4::MP4Tag),
    Vorbis(vorbis::VorbisTag),
}

#[cfg(feature = "tag")]
impl Tag {
    pub fn load_file(path: impl AsRef<Path>, allow_new: bool) -> Result<Tag, Error> {
        let ext = path
            .as_ref()
            .extension()
            .ok_or(anyhow!("Missing extension"))?
            .to_ascii_lowercase();
        // FLAC
        if ext == "flac" {
            return Ok(Tag::FLAC(flac::FLACTag::load_file(path)?));
        }
        // MP4
        if ext == "m4a" || ext == "mp4" {
            return Ok(Tag::MP4(mp4::MP4Tag::load_file(path)?));
        }

        // Vorbis
        if ext == "ogg" || ext == "opus" || ext == "oga" || ext == "spx" {
            return Ok(Tag::Vorbis(vorbis::VorbisTag::load_file(path)?));
        }

        // ID3
        let tag = if allow_new {
            id3::ID3Tag::load_or_new(path)
        } else {
            id3::ID3Tag::load_file(path)?
        };
        Ok(Tag::ID3(tag))
    }

    // Set proper separators for every format
    pub fn set_separators(&mut self, separators: &TagSeparators) {
        match self {
            Tag::FLAC(tag) => tag.set_separator(separators.vorbis.as_ref().unwrap_or(&String::new())),
            Tag::ID3(tag) => tag.set_separator(&separators.id3),
            Tag::MP4(tag) => tag.set_separator(&separators.mp4),
            Tag::Vorbis(tag) => tag.set_separator(separators.vorbis.as_ref().unwrap_or(&String::new())),
        }
    }

    // Get generic
    pub fn tag(&self) -> Box<&dyn TagImpl> {
        match self {
            Tag::FLAC(tag) => Box::new(tag),
            Tag::ID3(tag) => Box::new(tag),
            Tag::MP4(tag) => Box::new(tag),
            Tag::Vorbis(tag) => Box::new(tag),
        }
    }
    pub fn tag_mut(&mut self) -> Box<&mut dyn TagImpl> {
        match self {
            Tag::FLAC(tag) => Box::new(tag),
            Tag::ID3(tag) => Box::new(tag),
            Tag::MP4(tag) => Box::new(tag),
            Tag::Vorbis(tag) => Box::new(tag),
        }
    }

    // Get format
    pub fn format(&self) -> AudioFileFormat {
        match self {
            Tag::FLAC(_) => AudioFileFormat::FLAC,
            Tag::MP4(_) => AudioFileFormat::MP4,
            Tag::ID3(id3) => match id3.format {
                id3::ID3AudioFormat::MP3 => AudioFileFormat::MP3,
                id3::ID3AudioFormat::AIFF => AudioFileFormat::AIFF,
                id3::ID3AudioFormat::WAV => AudioFileFormat::WAV,
            },
            Tag::Vorbis(_) => AudioFileFormat::OGG,
        }
    }
}

/// Crash/power-loss safe in-place rewrite of an audio file: `write` edits a hidden clone that
/// is then flushed and renamed over the original, so the path always holds the complete old or
/// the complete new file. Implemented by `waxlab_fs::rewrite_in_place` (refactor 1.6 / 1.14).
#[cfg(feature = "tag")]
pub fn safe_rewrite<F>(path: &Path, write: F) -> Result<(), Error>
where
    F: FnOnce(&Path) -> Result<(), Error>,
{
    waxlab_fs::rewrite_in_place(waxlab_fs::real(), path, write)
}

/// Stop switch for a long running job. Every run gets its own [`StopToken`] from [`StopSignal::begin`],
/// which also stops whatever run was still going: a Stop followed quickly by a new Start can never
/// revive the old run (a single shared flag reset on Start would).
#[derive(Default)]
pub struct StopSignal(std::sync::Mutex<Option<StopToken>>);

impl StopSignal {
    pub const fn new() -> Self {
        Self(std::sync::Mutex::new(None))
    }

    /// Start a new run: stops the previous one (if still running) and returns the new run's token
    pub fn begin(&self) -> StopToken {
        let mut cur = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = cur.take() {
            old.stop();
        }
        let token = StopToken::default();
        *cur = Some(token.clone());
        token
    }

    /// Stop the current run
    pub fn stop(&self) {
        if let Some(t) = self.0.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            t.stop();
        }
    }
}

/// Per run stop flag, see [`StopSignal`]
#[derive(Debug, Clone, Default)]
pub struct StopToken(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl StopToken {
    /// Token that is never stopped by anyone else
    pub fn never() -> Self {
        Self::default()
    }
    pub fn stop(&self) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    pub fn is_stopped(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
    /// Raw flag, for helpers that poll an `AtomicBool`
    pub fn flag(&self) -> &std::sync::atomic::AtomicBool {
        &self.0
    }
}

/// True for leftover temp files written by WaxLab next to a file that stays intact until
/// the temp is renamed over it (tag writes, loudness, repair remux, converter output).
/// Safe to ignore in scanners and to delete once stale.
pub fn is_safe_rewrite_temp(name: &str) -> bool {
    waxlab_fs::is_leftover_temp(name)
}

#[cfg(feature = "tag")]
pub trait TagImpl {
    /// Write file to path, using Path because of object safety
    fn save_file(&mut self, path: &Path) -> Result<(), Error>;

    /// Since all formats right now support separators
    fn set_separator(&mut self, separator: &str);
    /// Get the separator
    fn get_separator(&self) -> Option<String>;

    /// Get all string tags
    fn all_tags(&self) -> HashMap<String, Vec<String>>;

    /// Set/Get dates
    fn get_date(&self) -> Option<TagDate>;
    fn set_date(&mut self, date: &TagDate, overwrite: bool);
    fn set_publish_date(&mut self, date: &TagDate, overwrite: bool);

    /// Get/Set rating as 1 - 5 stars value
    fn get_rating(&self) -> Option<u8>;
    fn set_rating(&mut self, rating: u8, overwrite: bool);

    /// Set/Get album art
    fn set_art(&mut self, kind: CoverType, mime: &str, description: Option<&str>, data: Vec<u8>);
    /// To not load all album arts
    fn has_art(&self) -> bool;
    fn get_art(&self) -> Vec<Picture>;
    fn remove_art(&mut self, kind: CoverType);

    /// Set/Get named field
    fn set_field(&mut self, field: Field, value: Vec<String>, overwrite: bool);
    fn get_field(&self, field: Field) -> Option<Vec<String>>;

    /// Set/Get by tag field name
    fn set_raw(&mut self, tag: &str, value: Vec<String>, overwrite: bool);
    fn get_raw(&self, tag: &str) -> Option<Vec<String>>;
    fn remove_raw(&mut self, tag: &str);

    /// Set lyrics
    fn set_lyrics(&mut self, lyrics: &Lyrics, synced: bool, overwrite: bool);

    /// Set track number (because formats like MP3 and M4A use custom format)
    /// Track number is string because of platforms like discogs
    fn set_track_number(&mut self, track_number: &str, track_total: Option<u16>, overwrite: bool);

    /// Set whether the track is explicit
    fn set_explicit(&mut self, explicit: bool);
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[ts(optional_fields = nullable)]
pub struct TagSeparators {
    pub id3: String,
    pub vorbis: Option<String>,
    pub mp4: String,
}

impl Default for TagSeparators {
    fn default() -> Self {
        TagSeparators {
            id3: ", ".to_string(),
            vorbis: None,
            mp4: ", ".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum AudioFileFormat {
    FLAC,
    AIFF,
    MP3,
    MP4,
    WAV,
    OGG,
}

impl AudioFileFormat {
    // Recognize format from extension
    pub fn from_extension(ext: &str) -> Option<AudioFileFormat> {
        use waxlab_media::formats::TagFamily;
        Some(match waxlab_media::formats::by_extension(ext)?.tag_family? {
            TagFamily::Flac => AudioFileFormat::FLAC,
            TagFamily::Aiff => AudioFileFormat::AIFF,
            TagFamily::Id3 => AudioFileFormat::MP3,
            TagFamily::Mp4 => AudioFileFormat::MP4,
            TagFamily::Wav => AudioFileFormat::WAV,
            TagFamily::Ogg => AudioFileFormat::OGG,
        })
    }
}

/// Tag fields from UI
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub struct FrameName {
    pub id3: String,
    pub vorbis: String,
    pub mp4: String,
}

impl FrameName {
    /// All formats the same Frame name
    pub fn same(name: &str) -> FrameName {
        FrameName {
            id3: name.to_string(),
            vorbis: name.to_string(),
            mp4: name.to_string(),
        }
    }

    /// Shorthand for creating
    pub fn new(id3: &str, vorbis: &str, mp4: &str) -> FrameName {
        FrameName {
            id3: id3.to_string(),
            vorbis: vorbis.to_string(),
            mp4: mp4.to_string(),
        }
    }

    /// Get raw value by format
    pub fn by_format(&self, format: &AudioFileFormat) -> String {
        match format.to_owned() {
            AudioFileFormat::AIFF => self.id3.to_string(),
            AudioFileFormat::MP3 => self.id3.to_string(),
            AudioFileFormat::WAV => self.id3.to_string(),
            AudioFileFormat::FLAC => self.vorbis.to_string(),
            AudioFileFormat::MP4 => self.mp4.to_string(),
            AudioFileFormat::OGG => self.vorbis.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub kind: CoverType,
    pub data: Vec<u8>,
    pub description: String,
    pub mime: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, ts_rs::TS)]
pub enum CoverType {
    CoverFront,
    CoverBack,
    Other,
    Artist,
    Icon,
    OtherIcon,
    Leaflet,
    Media,
    LeadArtist,
    Conductor,
    Band,
    Composer,
    Lyricist,
    RecordingLocation,
    DuringRecording,
    DuringPerformance,
    ScreenCapture,
    BrightFish,
    Illustration,
    BandLogo,
    PublisherLogo,
    Undefined,
}

impl CoverType {
    // Get all the types
    pub fn types() -> [CoverType; 22] {
        [
            CoverType::CoverFront,
            CoverType::CoverBack,
            CoverType::Other,
            CoverType::Artist,
            CoverType::Icon,
            CoverType::OtherIcon,
            CoverType::Leaflet,
            CoverType::Media,
            CoverType::LeadArtist,
            CoverType::Conductor,
            CoverType::Band,
            CoverType::Composer,
            CoverType::Lyricist,
            CoverType::RecordingLocation,
            CoverType::DuringRecording,
            CoverType::DuringPerformance,
            CoverType::ScreenCapture,
            CoverType::BrightFish,
            CoverType::Illustration,
            CoverType::BandLogo,
            CoverType::PublisherLogo,
            CoverType::Undefined,
        ]
    }
}

/// The table between a tag library's picture types and `CoverType`. Each library (`id3`,
/// `metaflac`, `lofty`) has its own `PictureType` with the same variants; not a HashMap, because
/// they do not implement `Hash`
macro_rules! cover_types {
    ($pt:ident) => {
        [
            ($pt::Other, CoverType::Other),
            ($pt::Icon, CoverType::Icon),
            ($pt::OtherIcon, CoverType::OtherIcon),
            ($pt::CoverFront, CoverType::CoverFront),
            ($pt::CoverBack, CoverType::CoverBack),
            ($pt::Leaflet, CoverType::Leaflet),
            ($pt::Media, CoverType::Media),
            ($pt::LeadArtist, CoverType::LeadArtist),
            ($pt::Artist, CoverType::Artist),
            ($pt::Conductor, CoverType::Conductor),
            ($pt::Band, CoverType::Band),
            ($pt::Composer, CoverType::Composer),
            ($pt::Lyricist, CoverType::Lyricist),
            ($pt::RecordingLocation, CoverType::RecordingLocation),
            ($pt::DuringRecording, CoverType::DuringRecording),
            ($pt::DuringPerformance, CoverType::DuringPerformance),
            ($pt::ScreenCapture, CoverType::ScreenCapture),
            ($pt::BrightFish, CoverType::BrightFish),
            ($pt::Illustration, CoverType::Illustration),
            ($pt::BandLogo, CoverType::BandLogo),
            ($pt::PublisherLogo, CoverType::PublisherLogo),
        ]
    };
}
pub(crate) use cover_types;

/// A Vorbis comment date: `YYYY-MM-DD` or `YYYY`
pub(crate) fn vorbis_date(data: &str) -> Option<TagDate> {
    if data.len() >= 10 {
        return Some(TagDate {
            year: data[0..4].parse().ok()?,
            month: data[5..7].parse().ok(),
            day: data[8..10].parse().ok(),
        });
    }
    if data.len() >= 4 {
        return Some(TagDate {
            year: data.parse().ok()?,
            month: None,
            day: None,
        });
    }
    None
}

/// A rating saved as 20, 40, 60, 80, 100 (Vorbis comments): 1 to 5
pub(crate) fn rating_from_percent(raw: &str) -> Option<u8> {
    let rating = raw.parse::<i32>().ok()? / 20;
    if rating <= 5 {
        if rating == 0 {
            return Some(1);
        }
        return Some(rating as u8);
    }
    None
}

/// Save a rating as 20 to 100 under `key` (0 removes it), and as Windows Media Player's
/// (1, 64, 128, 192, 255) under "RATING WMP"
pub(crate) fn set_percent_rating<T: TagImpl + ?Sized>(tag: &mut T, key: &str, rating: u8, overwrite: bool) {
    if rating > 0 {
        tag.set_raw(key, vec![(rating * 20).to_string()], overwrite);
    } else {
        tag.remove_raw(key);
    }
    if overwrite || tag.get_raw("RATING WMP").is_none() {
        tag.remove_raw("RATING WMP");
        if rating > 0 {
            let value = match rating {
                1 => 1,
                5 => 255,
                i => (i - 1) * 64,
            };
            tag.set_raw("RATING WMP", vec![value.to_string()], overwrite);
        }
    }
}

#[derive(Debug, Clone)]
pub struct TagDate {
    pub year: i32,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

impl TagDate {
    // If has day and month
    pub fn has_md(&self) -> bool {
        return self.month.is_some() && self.day.is_some();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field {
    Title,
    Artist,
    Album,
    AlbumArtist,
    Key,
    BPM,
    Genre,
    Style,
    Label,
    ISRC,
    CatalogNumber,
    Version,
    TrackNumber,
    Duration,
    Remixer,
    Mood,
    TrackTotal,
    DiscNumber,
}

impl Field {
    /// Get tag name by format
    pub fn by_format(&self, format: &AudioFileFormat) -> &'static str {
        match format {
            AudioFileFormat::FLAC => self.vorbis(),
            AudioFileFormat::AIFF => self.id3(),
            AudioFileFormat::WAV => self.id3(),
            AudioFileFormat::MP3 => self.id3(),
            AudioFileFormat::MP4 => self.mp4(),
            AudioFileFormat::OGG => self.vorbis(),
        }
    }

    /// Convert to ID3 frame name
    pub fn id3(&self) -> &'static str {
        match self {
            Field::Title => "TIT2",
            Field::Artist => "TPE1",
            Field::AlbumArtist => "TPE2",
            Field::Album => "TALB",
            Field::Key => "TKEY",
            Field::BPM => "TBPM",
            Field::Genre => "TCON",
            Field::Label => "TPUB",
            Field::Style => "STYLE",
            Field::ISRC => "TSRC",
            Field::CatalogNumber => "CATALOGNUMBER",
            Field::Version => "TIT3",
            Field::TrackNumber => "TRCK",
            Field::Duration => "TLEN",
            Field::Remixer => "TPE4",
            Field::Mood => "TMOO",
            Field::TrackTotal => "TRCK",
            Field::DiscNumber => "TPOS",
        }
    }

    /// Convert to VORBIS frame name
    pub fn vorbis(&self) -> &'static str {
        match self {
            Field::Title => "TITLE",
            Field::Artist => "ARTIST",
            Field::AlbumArtist => "ALBUMARTIST",
            Field::Album => "ALBUM",
            Field::Key => "INITIALKEY",
            Field::BPM => "BPM",
            Field::Genre => "GENRE",
            Field::Label => "PUBLISHER",
            Field::Style => "STYLE",
            Field::ISRC => "ISRC",
            Field::CatalogNumber => "CATALOGNUMBER",
            Field::Version => "SUBTITLE",
            Field::TrackNumber => "TRACKNUMBER",
            Field::Duration => "LENGTH",
            Field::Remixer => "REMIXER",
            Field::Mood => "MOOD",
            Field::TrackTotal => "TRACKTOTAL",
            Field::DiscNumber => "DISCNUMBER",
        }
    }

    /// Convert to MP4 frame name
    pub fn mp4(&self) -> &'static str {
        match self {
            Field::Title => "©nam",
            Field::Artist => "©ART",
            Field::AlbumArtist => "aART",
            Field::Album => "©alb",
            Field::BPM => "tmpo",
            Field::Genre => "©gen",
            Field::Label => "com.apple.iTunes:LABEL",
            Field::ISRC => "com.apple.iTunes:ISRC",
            Field::CatalogNumber => "com.apple.iTunes:CATALOGNUMBER",
            Field::Version => "desc",
            Field::TrackNumber => "trkn",
            Field::Remixer => "com.apple.iTunes:REMIXER",
            Field::Key => "com.apple.iTunes:initialkey",
            Field::Style => "com.apple.iTunes:STYLE",
            Field::Duration => "com.apple.iTunes:LENGTH",
            Field::Mood => "com.apple.iTunes:MOOD",
            Field::TrackTotal => "trkn",
            Field::DiscNumber => "disk",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum TagChange {
    Raw {
        tag: String,
        value: Vec<String>,
    },
    Rating {
        value: u8,
    },
    Genre {
        value: Vec<String>,
    },
    Remove {
        tag: String,
    },
    RemovePicture {
        kind: CoverType,
    },

    // For adding from UI
    #[cfg(feature = "tag")]
    AddPictureBase64 {
        kind: CoverType,
        description: String,
        data: String,
        mime: String,
    },

    #[cfg(feature = "tag")]
    #[serde(rename = "id3Comments")]
    ID3Comments {
        comments: Vec<id3::ID3Comment>,
    },

    #[cfg(feature = "tag")]
    #[serde(rename = "id3UnsynchronizedLyrics")]
    ID3UnsynchronizedLyrics {
        lyrics: Vec<id3::ID3Comment>,
    },

    #[cfg(feature = "tag")]
    #[serde(rename = "id3Popularimeter")]
    ID3Popularimeter {
        popm: id3::ID3Popularimeter,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct TagChanges {
    changes: Vec<TagChange>,
    pub path: PathBuf,
    separators: TagSeparators,
    id3v24: bool,
    id3_comm_lang: Option<String>,
}

#[cfg(feature = "tag")]
impl TagChanges {
    // Save all changes to file
    pub fn commit(&self) -> Result<Tag, Error> {
        use base64::Engine;

        // Allow saving into files without any tag yet
        let mut tag_wrap = Tag::load_file(&self.path, true)?;
        tag_wrap.set_separators(&self.separators);

        // Format specific changes
        if let Tag::ID3(id3) = &mut tag_wrap {
            id3.set_id3v24(self.id3v24);
            if let Some(lang) = self.id3_comm_lang.as_ref() {
                if !lang.is_empty() {
                    id3.set_comm_lang(lang.to_string());
                }
            }

            for change in self.changes.clone() {
                match change {
                    TagChange::ID3Comments { comments } => id3.set_comments(&comments),
                    TagChange::ID3UnsynchronizedLyrics { lyrics } => id3.set_unsync_lyrics(&lyrics),
                    TagChange::ID3Popularimeter { popm } => id3.set_popularimeter(&popm),
                    _ => {}
                }
            }
        }

        // MP4 doesn't have any way to distinguish between artwork types so abstraction to do that
        // Not very efficient, but rarely used and should work
        if let Tag::MP4(mp4) = &mut tag_wrap {
            // Get album art indexes
            let mut indicies: Vec<usize> = self
                .changes
                .iter()
                .filter_map(|c| match c {
                    TagChange::RemovePicture { kind } => CoverType::types().iter().position(|k| k == kind),
                    _ => None,
                })
                .collect();
            // Last to first
            indicies.sort();
            indicies.reverse();
            let types = CoverType::types();
            for i in indicies {
                mp4.remove_art(types[i].to_owned());
            }
        }

        let format = tag_wrap.format();
        let tag = tag_wrap.tag_mut();
        // Match changes
        for change in self.changes.clone() {
            match change {
                TagChange::Raw { tag: t, value } => tag.set_raw(&t, value, true),
                TagChange::Rating { value } => tag.set_rating(value, true),
                TagChange::Genre { value } => tag.set_field(Field::Genre, value, true),
                TagChange::Remove { tag: t } => tag.remove_raw(&t),
                TagChange::RemovePicture { kind } => {
                    if format != AudioFileFormat::MP4 {
                        tag.remove_art(kind)
                    }
                }
                TagChange::AddPictureBase64 {
                    kind,
                    description,
                    data,
                    mime,
                } => tag.set_art(
                    kind,
                    &mime,
                    Some(&description),
                    base64::engine::general_purpose::STANDARD.decode(&data)?,
                ),
                _ => {}
            }
        }
        // Save
        tag.save_file(self.path.as_path())?;

        Ok(tag_wrap)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub struct Lyrics {
    /// Double vec for paragraph separation
    pub paragraphs: Vec<Vec<LyricsLine>>,
    pub language: String,
}

impl Lyrics {
    /// Join into text
    pub fn text(&self) -> String {
        self.paragraphs
            .iter()
            .map(|p| p.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n"))
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// Parse MM:SS.ms (optionally just SS.ms)
    pub fn parse_lrc_timestamp(input: &str) -> Result<Duration, Error> {
        let mut minutes = 0;
        let parts = input.split(":").collect::<Vec<_>>();
        let seconds = if parts.len() == 2 {
            minutes = parts[0].parse::<u32>()?;
            parts[1].parse::<f32>()?
        } else {
            parts[0].parse()?
        };
        return Ok(Duration::from_secs_f32(seconds + minutes as f32 * 60.0));
    }

    /// Are the lyrics synced?
    pub fn synced(&self) -> bool {
        self.paragraphs
            .first()
            .map(|p| p.first().map(|l| l.start.is_some()))
            .flatten()
            .unwrap_or(false)
    }

    /// Iterate over lines
    pub fn iter_lines(&self) -> impl Iterator<Item = &LyricsLine> {
        self.paragraphs.iter().flatten()
    }

    /// Iterate over lines (owned)
    pub fn into_iter_lines(self) -> impl Iterator<Item = LyricsLine> {
        self.paragraphs.into_iter().flatten()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub struct LyricsLine {
    pub text: String,
    #[ts(type = "{ secs: number, nanos: number } | null")]
    pub start: Option<Duration>,
    #[ts(type = "{ secs: number, nanos: number } | null")]
    pub end: Option<Duration>,
    /// Optional
    pub parts: Vec<LyricsLinePart>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub struct LyricsLinePart {
    pub text: String,
    #[ts(type = "{ secs: number, nanos: number } | null")]
    pub start: Option<Duration>,
    #[ts(type = "{ secs: number, nanos: number } | null")]
    pub end: Option<Duration>,
}

/// Technical audio properties read from file headers
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioProperties {
    pub duration_ms: Option<u64>,
    pub bitrate: Option<u32>,
    pub sample_rate: Option<u32>,
    pub bit_depth: Option<u8>,
    pub channels: Option<u8>,
    pub file_size: Option<u64>,
    pub modified_at: Option<u64>,
}

/// Read technical audio properties (`duration_ms`, `bitrate`, `sample_rate`, `bit_depth`, `channels`, `file_size`, `modified_at`)
#[cfg(feature = "tag")]
pub fn read_audio_properties(path: impl AsRef<Path>) -> AudioProperties {
    use lofty::prelude::AudioFile;
    let meta = std::fs::metadata(path.as_ref()).ok();
    let file_size = meta.as_ref().map(|m| m.len());
    let modified_at = meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let opts = lofty::config::ParseOptions::new()
        .read_tags(false)
        .parsing_mode(lofty::config::ParsingMode::Relaxed);
    let tagged = lofty::probe::Probe::open(path.as_ref())
        .ok()
        .and_then(|p| p.options(opts).read().ok());
    let Some(tagged) = tagged else {
        return AudioProperties {
            file_size,
            modified_at,
            ..Default::default()
        };
    };
    let props = tagged.properties();
    let duration_ms = match props.duration() {
        d if !d.is_zero() => Some(d.as_millis() as u64),
        _ => None,
    };
    // Some MP4/M4A files (e.g. YouTube DASH) report bogus tiny esds bitrates like 5 kbps; fall back to size/duration
    let estimated_bitrate = match (file_size, duration_ms) {
        (Some(sz), Some(ms)) if ms > 0 => Some(((sz * 8) / ms) as u32),
        _ => None,
    };
    let bitrate = props
        .audio_bitrate()
        .filter(|&b| b >= 32)
        .or_else(|| props.overall_bitrate().filter(|&b| b >= 32))
        .or(estimated_bitrate)
        .or_else(|| props.audio_bitrate());

    AudioProperties {
        duration_ms,
        bitrate,
        sample_rate: props.sample_rate(),
        bit_depth: props.bit_depth(),
        channels: props.channels(),
        file_size,
        modified_at,
    }
}

#[cfg(test)]
mod stop_signal_tests {
    use super::StopSignal;

    #[test]
    fn new_run_does_not_revive_stopped_one() {
        let sig = StopSignal::new();
        let first = sig.begin();
        sig.stop();
        assert!(first.is_stopped());
        // Start again quickly: the old run must stay stopped, the new one runs
        let second = sig.begin();
        assert!(first.is_stopped());
        assert!(!second.is_stopped());
    }

    #[test]
    fn begin_stops_previous_run() {
        let sig = StopSignal::new();
        let first = sig.begin();
        let second = sig.begin();
        assert!(first.is_stopped());
        assert!(!second.is_stopped());
        sig.stop();
        assert!(second.is_stopped());
    }
}

#[cfg(test)]
mod shared_value_tests {
    use super::*;

    #[test]
    fn vorbis_dates_with_and_without_month_and_day() {
        let d = vorbis_date("2024-03-09").unwrap();
        assert_eq!((d.year, d.month, d.day), (2024, Some(3), Some(9)));
        let d = vorbis_date("1999").unwrap();
        assert_eq!((d.year, d.month, d.day), (1999, None, None));
        assert!(vorbis_date("99").is_none());
        assert!(vorbis_date("abcd").is_none());
    }

    #[test]
    fn percent_ratings_read_as_1_to_5() {
        assert_eq!(rating_from_percent("100"), Some(5));
        assert_eq!(rating_from_percent("60"), Some(3));
        assert_eq!(rating_from_percent("10"), Some(1));
        assert_eq!(rating_from_percent("200"), None);
        assert_eq!(rating_from_percent("x"), None);
    }

    #[test]
    fn the_cover_table_covers_every_defined_type_both_ways() {
        let table: [(CoverType, CoverType); 21] = cover_types!(CoverType);
        for (a, b) in &table {
            assert_eq!(a, b);
        }
        let kinds: Vec<_> = table.iter().map(|(_, c)| c.clone()).collect();
        for c in CoverType::types() {
            assert!(c == CoverType::Undefined || kinds.contains(&c), "{c:?}");
        }
    }
}
