// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;

use anyhow::Error;
use chrono::NaiveDate;
use regex::Regex;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::ops::Deref;
use std::path::PathBuf;
use std::time::Duration;

pub mod custom;
mod keys;
pub use keys::{from_camelot, parse_key, to_camelot, CAMELOT_NOTES};
mod matching;

pub use matching::MatchingUtils;

// Re-export
pub use waxlab_tag::{AudioFileFormat, Field, FrameName, Lyrics, LyricsLine, LyricsLinePart, TagSeparators};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct TaggerConfig {
    // Global
    pub platforms: Vec<String>,
    pub path: Option<PathBuf>,

    pub tags: Vec<SupportedTag>,

    /// Advanced
    pub separators: TagSeparators,
    pub id3v24: bool,

    /// Overwrite all tags
    pub overwrite: bool,
    /// Which tags to overwrite
    pub overwrite_tags: Vec<SupportedTag>,

    pub threads: u16,
    /// From 0 to 1
    pub strictness: f64,
    pub merge_genres: bool,
    pub album_art_file: bool,
    pub camelot: bool,
    pub parse_filename: bool,
    pub filename_template: Option<String>,
    pub short_title: bool,
    pub match_duration: bool,
    /// In seconds
    pub max_duration_difference: u64,
    pub match_by_id: bool,
    pub multiple_matches: MultipleMatchesSort,
    pub post_command: Option<String>,
    pub styles_options: StylesOptions,
    // Option to prevent update errors
    pub styles_custom_tag: Option<FrameName>,
    pub track_number_leading_zeroes: usize,
    pub enable_shazam: bool,
    pub force_shazam: bool,
    pub skip_tagged: bool,
    pub include_subfolders: bool,
    pub only_year: bool,
    pub title_regex: Option<String>,
    pub move_success: bool,
    pub move_success_path: Option<String>,
    pub move_failed: bool,
    pub move_failed_path: Option<String>,
    pub write_lrc: bool,
    pub enhanced_lrc: bool,
    pub capitalize_genres: bool,
    pub id3_comm_lang: Option<String>,
    pub remove_all_covers: bool,
    /// Tag the same track on multiple platforms
    pub multiplatform: bool,
    /// Fetch all results instead of the most likely ones (used for (future) manual tag)
    pub fetch_all_results: bool,

    pub album_tagging: bool,
    /// % of tracks that have to be from one album to be considered as the correct
    pub album_tagging_ratio: f32,
    /// Renamer template
    pub cover_filename: Option<String>,

    /// Platform specific. Format: `{ platform: { custom_option: value }}`
    pub custom: PlatformTaggerConfig,
    pub spotify: Option<SpotifyConfig>,
}

impl TaggerConfig {
    /// Get platform's custom config
    pub fn get_custom<T: DeserializeOwned>(&self, platform_id: &str) -> Result<T, Error> {
        let config = self
            .custom
            .get(platform_id)
            .ok_or(anyhow!("Missing {platform_id} custom config!"))?;
        Ok(serde_json::from_value(config.to_owned())?)
    }

    /// Is tag enabled
    pub fn tag_enabled(&self, tag: SupportedTag) -> bool {
        self.tags.contains(&tag)
    }

    /// Is any of the following tags enabled
    pub fn any_tag_enabled(&self, tags: &[SupportedTag]) -> bool {
        tags.iter().any(|t| self.tags.contains(t))
    }

    /// Should this track be overwritten
    pub fn overwrite_tag(&self, tag: SupportedTag) -> bool {
        if self.overwrite {
            return true;
        }
        self.overwrite_tags.contains(&tag)
    }
}

impl Default for TaggerConfig {
    fn default() -> Self {
        Self {
            platforms: vec!["beatport".to_string()],
            threads: 16,
            strictness: 0.7,
            path: None,
            tags: vec![
                SupportedTag::Genre,
                SupportedTag::BPM,
                SupportedTag::Style,
                SupportedTag::Label,
                SupportedTag::ReleaseDate,
            ],
            separators: TagSeparators::default(),
            id3v24: true,
            only_year: false,
            overwrite: true,
            overwrite_tags: vec![],
            merge_genres: false,
            album_art_file: false,
            camelot: false,
            styles_options: StylesOptions::Default,
            parse_filename: false,
            filename_template: Some("%artists% - %title%".to_string()),
            short_title: false,
            match_duration: false,
            multiplatform: false,
            max_duration_difference: 30,
            match_by_id: false,
            multiple_matches: MultipleMatchesSort::Default,
            title_regex: None,
            post_command: None,
            styles_custom_tag: Some(FrameName::same("STYLE")),
            spotify: None,
            custom: Default::default(),
            include_subfolders: true,
            track_number_leading_zeroes: 0,
            enable_shazam: false,
            force_shazam: false,
            skip_tagged: false,
            move_success: false,
            move_success_path: None,
            move_failed: false,
            move_failed_path: None,
            write_lrc: false,
            enhanced_lrc: false,
            capitalize_genres: false,
            remove_all_covers: false,
            id3_comm_lang: None,
            fetch_all_results: false,
            album_tagging: false,
            album_tagging_ratio: 0.5,
            cover_filename: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, ts_rs::TS)]
/// `{ platform: { option: value } }`
#[ts(type = "Record<string, Record<string, JsonValue>>")]
#[repr(transparent)]
pub struct PlatformTaggerConfig(pub HashMap<String, Value>);

impl Deref for PlatformTaggerConfig {
    type Target = HashMap<String, Value>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<HashMap<String, Value>> for PlatformTaggerConfig {
    fn from(value: HashMap<String, Value>) -> Self {
        Self(value)
    }
}

impl Into<HashMap<String, Value>> for PlatformTaggerConfig {
    fn into(self) -> HashMap<String, Value> {
        self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct SpotifyConfig {
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub enum MultipleMatchesSort {
    Default,
    Oldest,
    Newest,
}

impl Default for MultipleMatchesSort {
    fn default() -> Self {
        Self::Default
    }
}

impl From<String> for MultipleMatchesSort {
    fn from(value: String) -> Self {
        match value.as_str() {
            "default" => MultipleMatchesSort::Default,
            "oldest" => MultipleMatchesSort::Oldest,
            "newest" => MultipleMatchesSort::Newest,
            _ => MultipleMatchesSort::Default,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, ts_rs::TS)]
#[repr(C)]
#[ts(optional_fields = nullable)]
pub struct Track {
    /// Use platform id
    pub platform: String,
    /// Short title
    pub title: String,
    pub version: Option<String>,
    pub artists: Vec<String>,
    pub album_artists: Vec<String>,
    pub album: Option<String>,
    pub key: Option<String>,
    pub bpm: Option<i64>,
    pub genres: Vec<String>,
    pub styles: Vec<String>,
    pub art: Option<String>,
    pub url: String,
    pub label: Option<String>,
    pub catalog_number: Option<String>,
    /// Tag name, Value
    pub other: Vec<(FrameName, Vec<String>)>,
    pub track_id: Option<String>,
    pub release_id: Option<String>,
    #[ts(type = "{ secs: number, nanos: number }")]
    pub duration: Duration,
    pub remixers: Vec<String>,
    pub track_number: Option<TrackNumber>,
    pub track_total: Option<u16>,
    pub disc_number: Option<u16>,
    pub isrc: Option<String>,
    pub mood: Option<String>,
    /// None = unknown
    pub explicit: Option<bool>,

    pub lyrics: Option<Lyrics>,

    // Only year OR date should be available
    pub release_year: Option<i16>,
    #[ts(type = "string | null")]
    pub release_date: Option<NaiveDate>,
    pub publish_year: Option<i16>,
    #[ts(type = "string | null")]
    pub publish_date: Option<NaiveDate>,

    /// URL to cover thumbnail
    pub thumbnail: Option<String>,

    /// Custom fields for passing into extend_track
    pub custom: HashMap<String, String>,
}

impl Track {
    /// Get title with version
    pub fn full_title(&self) -> String {
        if let Some(v) = self.version.as_ref() {
            if v.trim().is_empty() {
                self.title.to_string()
            } else {
                let v = v.trim();
                if v.starts_with("(") || v.starts_with("[") || v.starts_with("{") {
                    format!("{} {}", self.title, v)
                } else {
                    format!("{} ({})", self.title, v)
                }
            }
        } else {
            self.title.to_string()
        }
    }
}

impl Track {
    /// Merge with other track
    pub fn merge(mut self, other: Track) -> Track {
        /// Merge 2 arrays
        fn merge_array<T: PartialEq>(a: &mut Vec<T>, b: Vec<T>) {
            let x = b.into_iter().filter(|i| !a.contains(i)).collect::<Vec<_>>();
            a.extend(x);
        }

        // Generate self.value = self.value.or(other.value)
        macro_rules! gen_track_merge_option {
            ($($a: ident),*) => {
                $( self.$a = self.$a.or(other.$a); )*
            }
        }
        gen_track_merge_option!(
            version,
            album,
            key,
            bpm,
            art,
            label,
            catalog_number,
            track_number,
            track_total,
            disc_number,
            isrc,
            mood,
            explicit,
            lyrics,
            release_date,
            release_year,
            publish_date,
            publish_year,
            thumbnail
        );

        // Generate merge_array(&mut self.value, other.value)
        macro_rules! gen_track_merge_array {
            ($($a: ident),*) => {
                $( merge_array(&mut self.$a, other.$a); )*
            }
        }
        gen_track_merge_array!(artists, album_artists, genres, styles, other, remixers);

        self
    }
}

/// Matched track
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[repr(C)]
pub struct TrackMatch {
    pub accuracy: f64,
    pub track: Track,
    pub reason: MatchReason,
}

impl TrackMatch {
    /// Create new instance
    pub fn new(accuracy: f64, track: Track) -> TrackMatch {
        TrackMatch {
            accuracy,
            track,
            reason: MatchReason::Fuzzy,
        }
    }

    /// Create new ISRC matched match
    pub fn new_isrc(track: Track) -> TrackMatch {
        TrackMatch {
            accuracy: 1.0,
            track,
            reason: MatchReason::ISRC,
        }
    }

    /// Create new ID matched match
    pub fn new_id(track: Track) -> TrackMatch {
        TrackMatch {
            accuracy: 1.0,
            track,
            reason: MatchReason::ID,
        }
    }
}

impl PartialOrd for TrackMatch {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.accuracy.partial_cmp(&other.accuracy)
    }
}

/// Why was this track matched
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd, Copy, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum MatchReason {
    Fuzzy,
    #[serde(rename = "isrc")]
    ISRC,
    #[serde(rename = "id")]
    ID,
    Album,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[repr(C)]
#[serde(untagged)]
pub enum TrackNumber {
    Number(i32),
    /// Custom format (Discogs)
    Custom(String),
}

impl TrackNumber {
    pub fn to_string_with_zeroes(&self, leading_zeroes: usize) -> String {
        match self {
            TrackNumber::Number(n) => format!("{n:00$}", leading_zeroes),
            TrackNumber::Custom(c) => c.to_owned(),
        }
    }
}

impl From<i32> for TrackNumber {
    fn from(i: i32) -> Self {
        TrackNumber::Number(i)
    }
}

impl ToString for TrackNumber {
    fn to_string(&self) -> String {
        match self {
            TrackNumber::Number(n) => n.to_string(),
            TrackNumber::Custom(c) => c.to_string(),
        }
    }
}

/// For Discogs & Beatport
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub enum StylesOptions {
    Default,
    OnlyGenres,
    OnlyStyles,
    MergeToGenres,
    MergeToStyles,
    StylesToGenre,
    GenresToStyle,
    CustomTag,
}

impl Default for StylesOptions {
    fn default() -> Self {
        Self::Default
    }
}

impl From<String> for StylesOptions {
    fn from(value: String) -> Self {
        match value.as_str() {
            "default" => StylesOptions::Default,
            "onlyGenres" => StylesOptions::OnlyGenres,
            "onlyStyles" => StylesOptions::OnlyStyles,
            "mergeToGenres" => StylesOptions::MergeToGenres,
            "mergeToStyles" => StylesOptions::MergeToStyles,
            "stylesToGenre" => StylesOptions::StylesToGenre,
            "genresToStyle" => StylesOptions::GenresToStyle,
            "customTag" => StylesOptions::CustomTag,
            _ => StylesOptions::Default,
        }
    }
}

pub trait LyricsExt {
    /// Generate LRC data
    /// If meta is present, will be written
    /// None if are unsynced
    fn generate_lrc(&self, meta: Option<&Track>, enhanced: bool) -> Option<String>;
}

/// Format LRC timestamp
fn format_lrc_ts(ts: Duration) -> String {
    format!(
        "{:02}:{}{:.2}",
        ts.as_secs() / 60,
        if (ts.as_secs() % 60) < 10 { "0" } else { "" },
        ts.as_secs_f32() % 60.0
    )
}

impl LyricsExt for Lyrics {
    fn generate_lrc(&self, meta: Option<&Track>, enhanced: bool) -> Option<String> {
        let mut output = String::new();
        // Add meta
        if let Some(track) = meta {
            if !track.title.trim().is_empty() {
                output.push_str(&format!("[ti:{}]\n", track.title));
                if let Some(album) = track.album.as_ref() {
                    output.push_str(&format!("[al:{album}]\n"));
                }
                if let Some(artist) = track.artists.first() {
                    output.push_str(&format!("[ar:{artist}]\n"));
                }
                if track.duration != Duration::ZERO {
                    output.push_str(&format!(
                        "[length: {}:{:02}]\n",
                        track.duration.as_secs() / 60,
                        track.duration.as_secs() % 60
                    ));
                }
                output.push('\n');
            }
        }
        // Write lines
        let mut written = false;
        for line in self.iter_lines() {
            if let Some(start) = line.start {
                // Write normal
                if !enhanced || line.parts.is_empty() {
                    output.push_str(&format!("[{}]{}\n", format_lrc_ts(start), line.text));
                } else {
                    // Write enhanced
                    output.push_str(&format!("[{}]", format_lrc_ts(start)));
                    for part in &line.parts {
                        if let Some(start) = part.start {
                            output.push_str(&format!(" <{}> {}", format_lrc_ts(start), part.text));
                        } else {
                            output.push_str(&format!(" {}", part.text));
                        }
                    }
                    output.push('\n');
                }
                written = true;
            }
        }

        // No lyrics if aren't synced
        match written {
            true => Some(output),
            false => None,
        }
    }
}

/// Representation of an Album / Release.
/// Very slim, since `Track` should have all the relevant information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[repr(C)]
pub struct Album {
    pub id: String,
    pub name: String,

    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[repr(C)]
pub struct AudioFileInfo {
    pub title: Option<String>,
    pub artists: Vec<String>,
    pub format: AudioFileFormat,
    pub path: PathBuf,
    pub isrc: Option<String>,
    pub duration: Option<Duration>,
    pub track_number: Option<u16>,
    pub tagged: FileTaggedStatus,
    pub tags: HashMap<String, Vec<String>>,
}

impl AudioFileInfo {
    /// Get title (or error shorthand)
    pub fn title(&self) -> Result<&str, Error> {
        let Some(title) = self.title.as_ref() else {
            error!("Track is missing title tag. {:?}", self.path);
            return Err(anyhow!("Missing title tag!"));
        };
        Ok(title.as_str())
    }

    /// Get first artist (or error shorthand)
    pub fn artist(&self) -> Result<&str, Error> {
        let Some(artist) = self.artists.first() else {
            error!("Track is missing artist tag. {:?}", self.path);
            return Err(anyhow!("Missing artist tag!"));
        };
        Ok(artist.as_str())
    }
}

impl AudioFileInfo {
    // Try to split artist string with common separators
    pub fn parse_artist_tag(input: Vec<&str>) -> Vec<String> {
        // Already an array
        if input.len() > 1 {
            return input.into_iter().map(|v| v.to_owned()).collect();
        }
        let Some(src) = input.first() else {
            return vec![];
        };
        if src.contains(';') {
            return src
                .split(';')
                .collect::<Vec<&str>>()
                .into_iter()
                .map(|v| v.to_owned())
                .collect();
        }
        if src.contains(',') {
            return src
                .split(',')
                .collect::<Vec<&str>>()
                .into_iter()
                .map(|v| v.to_owned())
                .collect();
        }
        if src.contains('/') {
            return src
                .split('/')
                .collect::<Vec<&str>>()
                .into_iter()
                .map(|v| v.to_owned())
                .collect();
        }
        vec![src.to_owned().to_owned()]
    }
}

/// If the file was already tagged with OneTagger
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub enum FileTaggedStatus {
    /// Not tagged with 1T
    Untagged,
    /// Tagged using 1T AudioFeatures
    AudioFeatures,
    /// Tagged using 1T AutoTagger
    AutoTagger,
    /// Tagged using older version of 1T (can be either AT or AF)
    Tagged,
}

impl FileTaggedStatus {
    /// Was tagged with AutoTagger
    pub fn at(&self) -> bool {
        self == &FileTaggedStatus::AutoTagger || self == &FileTaggedStatus::Tagged
    }

    /// Was tagged with AudioFeatures
    pub fn af(&self) -> bool {
        self == &FileTaggedStatus::AudioFeatures || self == &FileTaggedStatus::Tagged
    }
}

/// For generating `AutotaggerSource`
pub trait AutotaggerSourceBuilder: Any + Send + Sync {
    /// Constructor so creation can be generalized
    fn new() -> Self
    where
        Self: Sized;

    /// Get AutotaggerSource for tagging
    fn get_source(&mut self, config: &TaggerConfig) -> Result<Box<dyn AutotaggerSource>, Error>;

    /// Get info about this platform
    fn info(&self) -> PlatformInfo;

    /// Callback from config
    /// Use Value as data type for the sake of object safety, FFI, simplicity, and it's used in JS anyway
    fn config_callback(&mut self, _name: &str, _config: Value) -> ConfigCallbackResponse {
        ConfigCallbackResponse::Empty
    }
}

/// For all the platforms
pub trait AutotaggerSource: Any + Send + Sync {
    /// Returns (accuracy, track)
    fn match_track(&mut self, info: &AudioFileInfo, config: &TaggerConfig) -> Result<Vec<TrackMatch>, Error>;

    /// Extend track with extra metadata (match track should be as fast as possible)
    fn extend_track(&mut self, track: &mut Track, config: &TaggerConfig) -> Result<(), Error>;

    /// Get an album by ID (used for album tagging)
    #[allow(unused_variables)]
    fn get_album(&mut self, id: &str, config: &TaggerConfig) -> Result<Option<Album>, Error> {
        warn!("Album tagging not supported on this platform!");
        Ok(None)
    }
}

/// Response from Config callback
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", tag = "type")]
#[repr(C)]
pub enum ConfigCallbackResponse {
    UpdateConfig { config: Value },
    Error { error: String },
    Empty,
}

/// Platform info for GUI platform selector
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub struct PlatformInfo {
    /// Should be unique
    pub id: String,
    /// Shown in UI
    pub name: String,
    /// Shown only in UI, can use HTML
    pub description: String,
    /// Version of this platform (use SemVer)
    pub version: String,
    /// Image bytes, use 1:1 aspect ratio, PNG for transparency recommended
    #[serde(skip)]
    pub icon: &'static [u8],
    /// Max amounts of threads this tagger can use (use 0 for any user defined amount)
    pub max_threads: u16,
    /// For showing custom options in UI
    pub custom_options: PlatformCustomOptions,
    /// Which fields does this platform support
    pub supported_tags: Vec<SupportedTag>,
    /// Does this platform require authentication
    pub requires_auth: bool,
}

/// All the different tags a platform can support
#[derive(Debug, Clone, Serialize, Deserialize, Copy, PartialEq, Eq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub enum SupportedTag {
    Title,
    Artist,
    Album,
    Key,
    Genre,
    Style,
    ReleaseDate,
    PublishDate,
    AlbumArt,
    OtherTags,
    CatalogNumber,
    TrackId,
    ReleaseId,
    Version,
    Duration,
    AlbumArtist,
    Remixer,
    TrackNumber,
    TrackTotal,
    DiscNumber,
    Mood,
    SyncedLyrics,
    UnsyncedLyrics,
    Label,
    Explicit,
    MetaTags,
    #[serde(rename = "bpm")]
    BPM,
    #[serde(rename = "url")]
    URL,
    #[serde(rename = "isrc")]
    ISRC,
}

/// Generate supported tags list quickly
/// Use: `supported_tags!(Title, Artist, Album...)`
#[macro_export]
macro_rules! supported_tags {
    ($($a:tt),*) => {
        vec![$(::waxlab_tagger::SupportedTag::$a, )*]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "type")]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub enum PlatformCustomOptionValue {
    /// Switch
    Boolean { value: bool },
    /// Slider
    Number { min: i32, max: i32, step: i32, value: i32 },
    /// Input field
    String { value: String, hidden: Option<bool> },
    /// Custom tag picker
    Tag { value: FrameName },
    /// Select / dropdown
    Option { values: Vec<String>, value: String },
    /// Callback button
    Button,
}

impl PlatformCustomOptionValue {
    /// Get JSON value
    pub fn json_value(&self) -> Value {
        match self {
            PlatformCustomOptionValue::Boolean { value } => Value::from(*value),
            PlatformCustomOptionValue::Number { value, .. } => Value::from(*value),
            PlatformCustomOptionValue::String { value, .. } => Value::from(value.clone()),
            PlatformCustomOptionValue::Tag { value } => serde_json::to_value(value).unwrap_or(Value::Null),
            PlatformCustomOptionValue::Option { value, .. } => Value::from(value.to_string()),
            PlatformCustomOptionValue::Button => Value::Null,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub struct PlatformCustomOption {
    pub id: String,
    pub label: String,
    pub tooltip: Option<String>,
    pub value: PlatformCustomOptionValue,
}

impl PlatformCustomOption {
    /// Create new custom option
    pub fn new(id: &str, label: &str, value: PlatformCustomOptionValue) -> PlatformCustomOption {
        PlatformCustomOption {
            id: id.to_string(),
            label: label.to_string(),
            tooltip: None,
            value,
        }
    }

    /// Add tooltip
    pub fn tooltip(mut self, tooltip: &str) -> PlatformCustomOption {
        self.tooltip = Some(tooltip.to_string());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, ts_rs::TS)]
#[repr(C)]
pub struct PlatformCustomOptions {
    pub options: Vec<PlatformCustomOption>,
}

impl PlatformCustomOptions {
    /// Create new empty instance
    pub fn new() -> PlatformCustomOptions {
        PlatformCustomOptions { options: vec![] }
    }

    /// Add new option
    pub fn add(mut self, id: &str, label: &str, value: PlatformCustomOptionValue) -> PlatformCustomOptions {
        self.options.push(PlatformCustomOption::new(id, label, value));
        self
    }

    /// Add new option with tooltip
    pub fn add_tooltip(
        mut self,
        id: &str,
        label: &str,
        tooltip: &str,
        value: PlatformCustomOptionValue,
    ) -> PlatformCustomOptions {
        self.options
            .push(PlatformCustomOption::new(id, label, value).tooltip(tooltip));
        self
    }

    /// Get the default config values
    pub fn get_defaults(&self) -> Value {
        let mut out = HashMap::new();
        for option in &self.options {
            out.insert(option.id.to_owned(), option.value.json_value());
        }
        serde_json::to_value(&out).unwrap_or(Value::Null)
    }
}

/// A regex written in the code: the tests run every one, so it can't fail at runtime
#[allow(clippy::expect_used)]
fn literal_regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("literal regex")
}
