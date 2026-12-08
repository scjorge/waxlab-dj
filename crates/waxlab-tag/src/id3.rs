use crate::{CoverType, Field, TagDate, TagImpl};
use anyhow::Error;
use id3::frame::{
    Comment, ExtendedText, Lyrics, Picture, PictureType, Popularimeter, SynchronisedLyrics, SynchronisedLyricsType,
    TimestampFormat,
};
use id3::{Content, Encoder, Encoding, Frame, Tag, TagLike, Timestamp, Version};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

const COVER_TYPES: [(PictureType, CoverType); 21] = crate::cover_types!(PictureType);

#[derive(Debug, Clone, PartialEq)]
pub enum ID3AudioFormat {
    MP3,
    AIFF,
    WAV,
}

pub struct ID3Tag {
    tag: Tag,
    pub format: ID3AudioFormat,
    pub id3_separator: String,
    pub id3v24: bool,
    pub comm_lang: String,
}

impl ID3Tag {
    // Read from file
    pub fn load_file(path: impl AsRef<Path>) -> Result<ID3Tag, Error> {
        let ext = path.as_ref().extension().unwrap_or_default().to_ascii_lowercase();
        // MP3
        if ext == "mp3" {
            let tag = Tag::read_from_path(path)?;
            let version = tag.version();
            return Ok(ID3Tag {
                tag,
                format: ID3AudioFormat::MP3,
                id3_separator: String::from(", "),
                id3v24: match version {
                    Version::Id3v24 => true,
                    _ => false,
                },
                comm_lang: "eng".to_string(),
            }
            .into());
        }
        // AIFF
        if ext == "aif" || ext == "aiff" {
            let tag = Tag::read_from_path(path)?;
            let version = tag.version();
            return Ok(ID3Tag {
                tag,
                format: ID3AudioFormat::AIFF,
                id3_separator: String::from(", "),
                id3v24: match version {
                    Version::Id3v24 => true,
                    _ => false,
                },
                comm_lang: "eng".to_string(),
            }
            .into());
        }
        // WAV
        if ext == "wav" {
            let tag = crate::wav::read_wav(path)?;
            let version = tag.version();
            return Ok(ID3Tag {
                tag,
                format: ID3AudioFormat::WAV,
                id3_separator: String::from(", "),
                id3v24: match version {
                    Version::Id3v24 => true,
                    _ => false,
                },
                comm_lang: "eng".to_string(),
            }
            .into());
        }

        // Unsupported
        Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Unsupported format!").into())
    }

    // Load tag from file or create new
    pub fn load_or_new(path: impl AsRef<Path>) -> ID3Tag {
        let ext = path.as_ref().extension().unwrap_or_default().to_ascii_lowercase();
        let format = if ext == "mp3" {
            ID3AudioFormat::MP3
        } else if ext == "wav" {
            ID3AudioFormat::WAV
        } else {
            ID3AudioFormat::AIFF
        };

        match ID3Tag::load_file(&path) {
            Ok(tag) => tag,
            Err(e) => {
                warn!("Failed loading: {:?}, creating new tag. {:?}", path.as_ref(), e);
                ID3Tag {
                    tag: Tag::new(),
                    format,
                    id3_separator: String::from(", "),
                    id3v24: true,
                    comm_lang: "eng".to_string(),
                }
            }
        }
    }

    // ID3 Settings
    pub fn set_id3v24(&mut self, id3v24: bool) {
        self.id3v24 = id3v24;
    }

    /// Set COMM frame language
    pub fn set_comm_lang(&mut self, lang: String) {
        self.comm_lang = lang;
    }

    // Read and write all comments
    pub fn get_comments(&self) -> Vec<ID3Comment> {
        self.tag.comments().map(|c| c.clone().into()).collect()
    }

    pub fn set_comments(&mut self, comments: &Vec<ID3Comment>) {
        self.tag.remove("COMM");
        for c in comments {
            let comment: Comment = c.clone().into();
            self.tag.add_frame(comment);
        }
    }

    // Read write all unsynchronized lyrics
    pub fn get_unsync_lyrics(&self) -> Vec<ID3Comment> {
        self.tag.lyrics().map(|l| l.clone().into()).collect()
    }

    pub fn set_unsync_lyrics(&mut self, lyrics: &Vec<ID3Comment>) {
        self.tag.remove("USLT");
        for l in lyrics {
            let lyric: Lyrics = l.clone().into();
            self.tag.add_frame(lyric);
        }
    }

    // POPM
    pub fn get_popularimeter(&self) -> Option<ID3Popularimeter> {
        let tag = self.tag.get("POPM")?;
        if let Content::Popularimeter(popm) = tag.content() {
            return Some(popm.clone().into());
        }
        None
    }

    pub fn set_popularimeter(&mut self, popm: &ID3Popularimeter) {
        self.tag.remove("POPM");
        let popularimeter: Popularimeter = popm.clone().into();
        self.tag.add_frame(popularimeter);
    }

    // Convert between different cover/picture types
    fn picture_type(&self, cover_type: &CoverType) -> PictureType {
        COVER_TYPES
            .iter()
            .find(|(_, c)| c == cover_type)
            .map_or(PictureType::Other, |(p, _)| *p)
    }
    fn cover_type(&self, picture_type: &PictureType) -> CoverType {
        COVER_TYPES
            .iter()
            .find(|(p, _)| p == picture_type)
            .unwrap_or(&(PictureType::Undefined(20u8), CoverType::Undefined))
            .1
            .clone()
    }
}

impl TagImpl for ID3Tag {
    // Write tag to file
    fn save_file(&mut self, path: &Path) -> Result<(), Error> {
        let version = match self.id3v24 {
            true => Version::Id3v24,
            false => Version::Id3v23,
        };

        // Fix art for serato
        if !self.id3v24 {
            let pictures = self.tag.pictures().map(|p| p.clone()).collect::<Vec<_>>();
            self.tag.remove_all_pictures();
            for picture in pictures {
                self.tag.add_frame(
                    Frame::with_content("APIC", Content::Picture(picture)).set_encoding(Some(Encoding::Latin1)),
                );
            }
        }

        // Fix TRCK when converting ID3v2.3 to v2.4
        // Caused by rust-id3 library replacing \0 with / on v2.3
        // get_raw has abstraction over it so should be fine
        if self.id3v24 {
            self.set_raw("TRCK", self.get_raw("TRCK").unwrap_or(vec![]), true);
            self.set_raw("TPOS", self.get_raw("TPOS").unwrap_or(vec![]), true);
        }

        // Write
        let format = self.format.clone();
        let tag = &self.tag;
        crate::safe_rewrite(path, |tmp| {
            match format {
                ID3AudioFormat::MP3 => {
                    Encoder::new().version(version).padding(2048).write_to_path(tag, tmp)?;
                }
                ID3AudioFormat::AIFF => tag.write_to_path(tmp, version)?,
                ID3AudioFormat::WAV => crate::wav::write_wav(tmp, tag.clone(), version)?,
            }
            Ok(())
        })?;

        Ok(())
    }

    fn set_separator(&mut self, separator: &str) {
        self.id3_separator = separator.replace("\\0", "\0");
    }

    // Get all tags
    fn all_tags(&self) -> HashMap<String, Vec<String>> {
        let mut tags = HashMap::new();
        for frame in self.tag.frames() {
            if let Some(v) = self.get_raw(frame.id()) {
                tags.insert(frame.id().to_owned(), v);
            }
        }
        // Add TXXX
        for extended in self.tag.extended_texts() {
            tags.insert(
                extended.description.to_string(),
                extended.value.split(&self.id3_separator).map(String::from).collect(),
            );
        }
        tags
    }

    // Set date to tag
    fn set_date(&mut self, date: &TagDate, overwrite: bool) {
        // ID3 v2.3
        if !self.id3v24 {
            // Year
            if overwrite || self.tag.get("TYER").is_none() {
                // Remove v2.4
                self.tag.remove_date_recorded();
                self.tag.set_text("TYER", date.year.to_string());
            }
            // Date
            if let (Some(month), Some(day)) = (date.month, date.day) {
                if overwrite || self.tag.get("TDAT").is_none() {
                    self.tag.remove_date_recorded();
                    self.tag.set_text("TDAT", &format!("{day:02}{month:02}"));
                }
            }
            return;
        }
        // ID3 v2.4
        if overwrite || self.tag.date_recorded().is_none() {
            let ts = Timestamp {
                year: date.year,
                month: date.month,
                day: date.day,
                hour: None,
                minute: None,
                second: None,
            };
            self.tag.set_date_recorded(ts);
        }
    }

    // Set publish date
    fn set_publish_date(&mut self, date: &TagDate, overwrite: bool) {
        if overwrite || self.tag.date_released().is_none() {
            let ts = Timestamp {
                year: date.year,
                month: date.month,
                day: date.day,
                hour: None,
                minute: None,
                second: None,
            };
            self.tag.set_date_released(ts);
        }
    }

    // Rating
    fn get_rating(&self) -> Option<u8> {
        let tag = self.tag.get("POPM")?;
        if let Content::Popularimeter(popm) = tag.content() {
            // 0 is "unrated" (a POPM frame that only counts plays)
            if popm.rating == 0 {
                return None;
            }
            return Some((popm.rating as f32 / 51.0).ceil() as u8);
        }
        None
    }

    fn set_rating(&mut self, rating: u8, overwrite: bool) {
        let rating = rating.min(5);
        let frame: Popularimeter = ID3Popularimeter::new("no@email", rating * 51, 0).into();
        if overwrite || self.tag.get("POPM").is_none() {
            self.tag.remove("POPM");
            if rating > 0 {
                self.tag.add_frame(frame);
            }
        }
        // Rating WMP
        if overwrite || self.tag.get("RATING WMP").is_none() {
            self.tag.remove("RATING WMP");
            if rating > 0 {
                let value = match rating {
                    1 => 1,
                    5 => 255,
                    i => (i - 1) * 64,
                };
                self.set_raw("RATING WMP", vec![value.to_string()], overwrite);
            }
        }
    }

    // Set album art
    fn set_art(&mut self, kind: CoverType, mime: &str, description: Option<&str>, data: Vec<u8>) {
        let picture_type = self.picture_type(&kind);
        self.tag.remove_picture_by_type(picture_type);
        self.tag.add_frame(Picture {
            mime_type: mime.to_string(),
            picture_type,
            description: description.unwrap_or("Cover").to_owned(),
            data,
        });
    }
    // Get album art by type
    fn get_art(&self) -> Vec<crate::Picture> {
        self.tag
            .pictures()
            .map(|p| crate::Picture {
                kind: self.cover_type(&p.picture_type),
                description: p.description.to_string(),
                data: p.data.clone(),
                mime: p.mime_type.to_string(),
            })
            .collect()
    }
    // Check if has album art
    fn has_art(&self) -> bool {
        self.tag.pictures().next().is_some()
    }
    fn remove_art(&mut self, kind: CoverType) {
        // Remove all undefined kinds
        if kind == CoverType::Undefined {
            self.tag
                .pictures()
                .filter(|p| matches!(p.picture_type, PictureType::Undefined(_)))
                .map(|p| p.picture_type)
                .collect::<Vec<_>>()
                .into_iter()
                .for_each(|t| self.tag.remove_picture_by_type(t));
            return;
        }
        self.tag.remove_picture_by_type(self.picture_type(&kind));
    }

    // Set/Get named field
    fn set_field(&mut self, field: Field, mut value: Vec<String>, overwrite: bool) {
        // Modify duration from seconds to milliseconds
        if field == Field::Duration {
            if let Some(secs) = value.first_mut() {
                *secs = format!("{secs}000");
            }
        }
        self.set_raw(field.id3(), value, overwrite);
    }
    fn get_field(&self, field: Field) -> Option<Vec<String>> {
        // Overrides
        if field == Field::TrackNumber {
            return self.tag.track().map(|v| vec![v.to_string()]);
        }
        if field == Field::TrackTotal {
            return self.tag.total_tracks().map(|v| vec![v.to_string()]);
        }
        if field == Field::DiscNumber {
            return self.tag.disc().map(|v| vec![v.to_string()]);
        }
        if field == Field::Genre {
            // Old taggers store ID3v1 genre indices ("(15)", "(7)Hip-Hop", "17"): show names
            return self
                .get_raw(field.id3())
                .map(|vals| vals.into_iter().map(|v| resolve_id3v1_genre(&v)).collect());
        }

        self.get_raw(field.id3())
    }

    // Set/Get by tag
    fn set_raw(&mut self, tag: &str, value: Vec<String>, overwrite: bool) {
        // TXXX
        if tag.len() != 4 {
            if overwrite || self.get_raw(tag).is_none() {
                // Remove if empty
                if value.is_empty() {
                    self.tag.remove_extended_text(Some(tag), None);
                    return;
                }
                self.tag.add_frame(ExtendedText {
                    description: tag.to_string(),
                    value: value.join(&self.id3_separator),
                });
            }
            return;
        }

        // COMM tag override for compatibility with DJ apps
        if tag.to_uppercase() == "COMM" {
            if overwrite || self.tag.comments().next().is_none() {
                let mut comment = match self.tag.comments().cloned().next() {
                    Some(comment) => comment.to_owned(),
                    None => Comment {
                        lang: self.comm_lang.to_string(),
                        description: String::new(),
                        text: String::new(),
                    },
                };
                comment.lang = self.comm_lang.to_owned();
                // Add value
                self.tag.remove("COMM");
                if !value.is_empty() {
                    comment.text = value.join(&self.id3_separator);
                    self.tag.add_frame(comment);
                }
            }
            return;
        }

        // USLT override so can be used as normal tag
        if tag.to_uppercase() == "USLT" {
            if overwrite || self.tag.lyrics().next().is_none() {
                self.tag.remove_all_lyrics();
                self.tag.add_frame(Lyrics {
                    lang: "eng".to_string(),
                    description: String::new(),
                    text: value.join(&self.id3_separator),
                });
            }
            return;
        }

        // Normal
        if overwrite || self.tag.get(tag).is_none() {
            // Remove if empty
            if value.is_empty() {
                self.tag.remove(tag);
                return;
            }
            self.tag.set_text(tag, value.join(&self.id3_separator));
        }
    }

    // Get raw TEXT field
    fn get_raw(&self, tag: &str) -> Option<Vec<String>> {
        // Custom tag (TXXX)
        if tag.len() != 4 {
            if let Some(t) = self.tag.extended_texts().find(|t| t.description == tag) {
                return Some(vec![t.value.to_string()]);
            }
            return None;
        }

        // COMM tag override for compatibility with DJ apps
        if tag.to_uppercase() == "COMM" {
            return match self.tag.comments().next() {
                Some(comment) => Some(comment.text.split(&self.id3_separator).map(String::from).collect()),
                None => None,
            };
        }

        // USLT override
        if tag.to_uppercase() == "USLT" {
            return match self.tag.lyrics().next() {
                Some(lyrics) => Some(lyrics.text.split(&self.id3_separator).map(String::from).collect()),
                None => None,
            };
        }

        // Get tag
        if let Some(t) = self.tag.get(tag) {
            if let Some(content) = t.content().text() {
                // In ID3v2.2/3 strings are NULL terminated, so they can't contain null bytes.
                // Because of that the ID3 library replaces \0 with / and then back
                if (self.tag.version() == Version::Id3v22 || self.tag.version() == Version::Id3v23)
                    && content.contains("\0")
                {
                    return Some(
                        content
                            .replace("\0", "/")
                            .split(&self.id3_separator)
                            .map(String::from)
                            .collect(),
                    );
                }
                Some(content.split(&self.id3_separator).map(String::from).collect())
            } else {
                None
            }
        } else {
            None
        }
    }

    fn remove_raw(&mut self, tag: &str) {
        // TXXX
        if tag.len() != 4 {
            self.tag.remove_extended_text(Some(tag), None);
            return;
        }

        self.tag.remove(tag);
    }

    fn get_date(&self) -> Option<TagDate> {
        if let Some(date) = self.tag.date_recorded() {
            return Some(TagDate {
                year: date.year,
                month: date.month,
                day: date.day,
            });
        }
        // ID3v2.3
        if let Some(tag) = self.get_raw("TYER") {
            return Some(TagDate {
                year: tag[0].parse().ok()?,
                month: None,
                day: None,
            });
        }
        None
    }

    fn set_track_number(&mut self, track_number: &str, track_total: Option<u16>, overwrite: bool) {
        let mut value = format!("{track_number}");
        if let Some(total) = track_total {
            value = format!("{value}/{total}");
        }
        self.set_raw("TRCK", vec![value], overwrite);
    }

    fn set_lyrics(&mut self, lyrics: &crate::Lyrics, synced: bool, overwrite: bool) {
        // Add synced
        if synced {
            if !lyrics.synced() || (!overwrite && self.tag.synchronised_lyrics().next().is_some()) {
                return;
            }
            self.tag.remove_all_synchronised_lyrics();
            self.tag.add_frame(SynchronisedLyrics {
                lang: lyrics.language.to_string(),
                timestamp_format: TimestampFormat::Ms,
                content_type: SynchronisedLyricsType::Lyrics,
                description: "Lyrics".to_string(),
                content: lyrics
                    .iter_lines()
                    .filter_map(|l| match l.start {
                        Some(start) => Some((start.as_millis() as u32, l.text.to_string())),
                        None => None,
                    })
                    .collect(),
            });
        }
        // Add unsynced
        if !overwrite && self.tag.lyrics().next().is_some() {
            return;
        }
        self.tag.remove_all_lyrics();
        self.tag.add_frame(Lyrics {
            lang: lyrics.language.to_string(),
            description: "Lyrics".to_string(),
            text: lyrics.text(),
        });
    }

    fn set_explicit(&mut self, explicit: bool) {
        self.set_raw(
            "ITUNESADVISORY",
            vec![match explicit {
                true => "1",
                false => "2",
            }
            .to_string()],
            true,
        )
    }

    fn get_separator(&self) -> Option<String> {
        Some(self.id3_separator.clone())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
pub struct ID3Popularimeter {
    pub email: String,
    pub rating: u8,
    pub counter: u64,
}

impl ID3Popularimeter {
    pub fn new(email: &str, rating: u8, counter: u64) -> ID3Popularimeter {
        ID3Popularimeter {
            email: email.to_string(),
            rating,
            counter,
        }
    }
}

impl Into<Popularimeter> for ID3Popularimeter {
    fn into(self) -> Popularimeter {
        Popularimeter {
            user: self.email,
            rating: self.rating,
            counter: self.counter,
        }
    }
}

impl From<Popularimeter> for ID3Popularimeter {
    fn from(p: Popularimeter) -> Self {
        ID3Popularimeter {
            email: p.user,
            rating: p.rating,
            counter: p.counter,
        }
    }
}

// Reimplementations of rust-id3 for serialization
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
pub struct ID3Comment {
    pub lang: String,
    pub description: String,
    pub text: String,
}

impl From<Comment> for ID3Comment {
    fn from(c: Comment) -> Self {
        Self {
            lang: c.lang,
            description: c.description,
            text: c.text.replace("\0", ""),
        }
    }
}

impl From<ID3Comment> for Comment {
    fn from(c: ID3Comment) -> Self {
        Self {
            lang: c.lang,
            description: c.description,
            text: c.text,
        }
    }
}

// Unsynchronized lyrics have exactly same schema as comment
impl From<Lyrics> for ID3Comment {
    fn from(l: Lyrics) -> Self {
        Self {
            lang: l.lang,
            description: l.description,
            text: l.text.replace("\0", ""),
        }
    }
}

impl From<ID3Comment> for Lyrics {
    fn from(c: ID3Comment) -> Self {
        Self {
            lang: c.lang,
            description: c.description,
            text: c.text,
        }
    }
}

/// Resolve ID3v1 numeric genre references to names, leaving plain genres untouched.
/// Read-side only: the file keeps whatever it stores.
pub fn resolve_id3v1_genre(value: &str) -> String {
    let v = value.trim();
    let candidate = if !v.is_empty() && v.len() <= 3 && v.chars().all(|c| c.is_ascii_digit()) {
        format!("({v})")
    } else if v.starts_with('(') && !v.starts_with("((") {
        // "(7)Hip-Hop": the text after the index is the refinement, prefer it
        if let Some(close) = v.find(')') {
            let rest = v[close + 1..].trim();
            if !rest.is_empty() && !rest.starts_with('(') && v[1..close].chars().all(|c| c.is_ascii_digit()) {
                return rest.to_string();
            }
        }
        v.to_string()
    } else {
        return value.to_string();
    };
    let mut t = id3::Tag::new();
    t.set_genre(candidate.clone());
    match t.genre_parsed() {
        // parse_tcon leaves unknown indices as "(N)": keep the original then
        Some(parsed) if parsed != candidate && !parsed.trim().is_empty() => parsed.trim().to_string(),
        _ => value.to_string(),
    }
}

#[cfg(test)]
mod genre_tests {
    use super::resolve_id3v1_genre as r;
    #[test]
    fn id3v1_genres() {
        assert_eq!(r("(15)"), "Rap");
        assert_eq!(r("(7)"), "Hip-Hop");
        assert_eq!(r("17"), "Rock");
        assert_eq!(r("(7)Hip-Hop"), "Hip-Hop");
        assert_eq!(r("Funk"), "Funk");
        assert_eq!(r("2010"), "2010");
        assert_eq!(r("(999)"), "(999)");
        assert_eq!(r("(Live)"), "(Live)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Lyrics as TagLyrics;
    use crate::LyricsLine;
    use std::time::Duration;

    fn tag(id3v24: bool) -> ID3Tag {
        ID3Tag {
            tag: Tag::new(),
            format: ID3AudioFormat::MP3,
            id3_separator: ", ".into(),
            id3v24,
            comm_lang: "eng".into(),
        }
    }

    /// A tiny MP3 (one silent frame) in a folder of its own
    fn mp3(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("wl_id3_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.mp3");
        let mut bytes = vec![0xff, 0xfb, 0x90, 0x00];
        bytes.resize(417, 0);
        std::fs::write(&p, bytes).unwrap();
        p
    }

    fn date(year: i32, month: Option<u8>, day: Option<u8>) -> TagDate {
        TagDate { year, month, day }
    }

    #[test]
    fn an_empty_duration_is_ignored_not_a_crash() {
        // The tag writer would panic on `value[0]` and take the whole tagging job down
        let mut t = tag(true);
        t.set_field(Field::Duration, vec![], true);
        assert!(t.get_raw(Field::Duration.id3()).is_none());
        t.set_field(Field::Duration, vec!["90".into()], true);
        assert_eq!(t.get_raw(Field::Duration.id3()), Some(vec!["90000".into()]));
    }

    #[test]
    fn rating_goes_to_popm_and_wmp_and_zero_clears_it() {
        let mut t = tag(true);
        assert_eq!(t.get_rating(), None);
        for (stars, wmp) in [(1, "1"), (2, "64"), (3, "128"), (4, "192"), (5, "255")] {
            t.set_rating(stars, true);
            assert_eq!(t.get_rating(), Some(stars));
            assert_eq!(t.get_raw("RATING WMP"), Some(vec![wmp.to_string()]));
        }
        t.set_rating(2, false);
        assert_eq!(t.get_rating(), Some(5), "an existing rating is kept unless overwriting");
        t.set_rating(9, true);
        assert_eq!(t.get_rating(), Some(5), "capped at five stars");
        t.set_rating(0, true);
        assert_eq!(t.get_rating(), None);

        t.set_popularimeter(&ID3Popularimeter::new("dj@x", 0, 12));
        assert_eq!(t.get_rating(), None, "a POPM that only counts plays is unrated");
        let p = t.get_popularimeter().unwrap();
        assert_eq!((p.email.as_str(), p.counter), ("dj@x", 12));
    }

    #[test]
    fn comments_and_lyrics_are_read_and_written_whole_or_as_text() {
        let mut t = tag(true);
        assert!(t.get_raw("COMM").is_none() && t.get_raw("USLT").is_none());
        t.set_comm_lang("por".into());
        t.set_raw("COMM", vec!["one".into(), "two".into()], true);
        assert_eq!(t.get_raw("comm"), Some(vec!["one".into(), "two".into()]));
        assert_eq!(t.get_comments()[0].lang, "por");
        t.set_raw("COMM", vec!["kept".into()], false);
        assert_eq!(t.get_raw("COMM"), Some(vec!["one".into(), "two".into()]));
        t.set_raw("COMM", vec![], true);
        assert!(t.get_comments().is_empty());

        t.set_comments(&vec![ID3Comment {
            lang: "eng".into(),
            description: "d".into(),
            text: "a\0b".into(),
        }]);
        assert_eq!(t.get_comments()[0].text, "ab", "nulls are dropped when shown");

        t.set_raw("USLT", vec!["la la".into()], true);
        assert_eq!(t.get_raw("USLT"), Some(vec!["la la".into()]));
        t.set_unsync_lyrics(&vec![ID3Comment {
            lang: "eng".into(),
            description: String::new(),
            text: "words".into(),
        }]);
        assert_eq!(t.get_unsync_lyrics()[0].text, "words");
    }

    #[test]
    fn synced_and_plain_lyrics_respect_overwrite() {
        let mut t = tag(true);
        let lyrics = TagLyrics {
            language: "eng".into(),
            paragraphs: vec![vec![LyricsLine {
                text: "hello".into(),
                start: Some(Duration::from_millis(1500)),
                end: None,
                parts: vec![],
            }]],
        };
        t.set_lyrics(&lyrics, true, true);
        let synced: Vec<_> = t.tag.synchronised_lyrics().flat_map(|s| s.content.clone()).collect();
        assert_eq!(synced, vec![(1500, "hello".to_string())]);
        assert_eq!(t.get_unsync_lyrics()[0].text, lyrics.text());

        let other = TagLyrics {
            language: "eng".into(),
            paragraphs: vec![vec![LyricsLine {
                text: "other".into(),
                start: None,
                end: None,
                parts: vec![],
            }]],
        };
        t.set_lyrics(&other, true, true); // not synced: nothing to write as synced, nothing changes
        assert_eq!(t.tag.synchronised_lyrics().count(), 1);
        t.set_lyrics(&other, false, false);
        assert_eq!(t.get_unsync_lyrics()[0].text, "hello", "kept unless overwriting");
        t.set_lyrics(&other, false, true);
        assert_eq!(t.get_unsync_lyrics()[0].text, "other");
    }

    #[test]
    fn custom_fields_track_disc_and_explicit() {
        let mut t = tag(true);
        t.set_raw("MY FIELD", vec!["a".into(), "b".into()], true);
        assert_eq!(t.get_raw("MY FIELD"), Some(vec!["a, b".into()]));
        t.set_raw("MY FIELD", vec!["c".into()], false);
        assert_eq!(t.get_raw("MY FIELD"), Some(vec!["a, b".into()]));
        assert_eq!(
            t.all_tags().get("MY FIELD"),
            Some(&vec!["a".to_string(), "b".to_string()])
        );
        t.set_raw("MY FIELD", vec![], true);
        assert!(t.get_raw("MY FIELD").is_none());
        t.set_raw("OTHER", vec!["x".into()], true);
        t.remove_raw("OTHER");
        assert!(t.get_raw("OTHER").is_none());

        t.set_raw("TIT2", vec!["Title".into()], true);
        t.set_raw("TIT2", vec![], true);
        assert!(t.get_raw("TIT2").is_none());
        t.set_raw("TIT2", vec!["Title".into()], true);
        t.remove_raw("TIT2");
        assert!(t.get_raw("TIT2").is_none());

        t.set_track_number("3", Some(12), true);
        t.set_raw("TPOS", vec!["2".into()], true);
        assert_eq!(t.get_field(Field::TrackNumber), Some(vec!["3".into()]));
        assert_eq!(t.get_field(Field::TrackTotal), Some(vec!["12".into()]));
        assert_eq!(t.get_field(Field::DiscNumber), Some(vec!["2".into()]));
        t.set_raw("TCON", vec!["(7)".into()], true);
        assert_eq!(t.get_field(Field::Genre), Some(vec!["Hip-Hop".into()]));

        t.set_explicit(true);
        assert_eq!(t.get_raw("ITUNESADVISORY"), Some(vec!["1".into()]));
        t.set_explicit(false);
        assert_eq!(t.get_raw("ITUNESADVISORY"), Some(vec!["2".into()]));
        t.set_separator("\\0");
        assert_eq!(t.get_separator().as_deref(), Some("\0"));
    }

    #[test]
    fn dates_in_v23_and_v24() {
        let mut t = tag(false);
        t.set_date(&date(2019, Some(3), Some(7)), true);
        assert_eq!(t.get_raw("TYER"), Some(vec!["2019".into()]));
        assert_eq!(t.get_raw("TDAT"), Some(vec!["0703".into()]));
        assert_eq!(t.get_date().map(|d| d.year), Some(2019));
        t.set_date(&date(2000, Some(1), Some(1)), false);
        assert_eq!(t.get_raw("TYER"), Some(vec!["2019".into()]), "kept unless overwriting");

        let mut t = tag(true);
        assert!(t.get_date().is_none());
        t.set_date(&date(2021, Some(6), None), true);
        t.set_date(&date(1999, None, None), false);
        let d = t.get_date().unwrap();
        assert_eq!((d.year, d.month, d.day), (2021, Some(6), None));
        t.set_publish_date(&date(2022, Some(1), Some(2)), true);
        t.set_publish_date(&date(1990, None, None), false);
        assert_eq!(t.tag.date_released().map(|d| d.year), Some(2022));
    }

    #[test]
    fn covers_of_any_kind_and_undefined_ones_removed_together() {
        let mut t = tag(true);
        assert!(!t.has_art());
        t.set_art(CoverType::CoverFront, "image/png", None, vec![1, 2]);
        t.set_art(CoverType::CoverBack, "image/png", Some("back"), vec![3]);
        t.tag.add_frame(Picture {
            mime_type: "image/png".into(),
            picture_type: PictureType::Undefined(99),
            description: "odd".into(),
            data: vec![4],
        });
        assert_eq!(t.get_art().len(), 3);
        assert_eq!(t.get_art()[0].description, "Cover");
        t.remove_art(CoverType::Undefined);
        assert_eq!(t.get_art().len(), 2);
        t.remove_art(CoverType::CoverBack);
        let art = t.get_art();
        assert_eq!((art.len(), art[0].kind.clone()), (1, CoverType::CoverFront));
    }

    #[test]
    fn a_v23_file_keeps_its_cover_track_and_slash_values() {
        let p = mp3("v23");
        let mut t = ID3Tag::load_or_new(&p);
        assert!(t.tag.frames().next().is_none(), "no tag yet: a new one");
        t.set_id3v24(false);
        t.set_art(CoverType::CoverFront, "image/png", None, vec![9; 16]);
        t.set_track_number("4", Some(10), true);
        t.set_raw("TPE1", vec!["AC\0DC".into()], true);
        t.save_file(&p).unwrap();

        let mut back = ID3Tag::load_file(&p).unwrap();
        assert!(!back.id3v24);
        assert_eq!(back.get_art()[0].data, vec![9; 16]);
        assert_eq!(back.get_field(Field::TrackNumber), Some(vec!["4".into()]));
        assert_eq!(back.get_raw("TPE1"), Some(vec!["AC/DC".into()]));

        // Converting to v2.4 keeps the track and the disc
        back.set_id3v24(true);
        back.set_raw("TPOS", vec!["1/2".into()], true);
        back.save_file(&p).unwrap();
        let v24 = ID3Tag::load_file(&p).unwrap();
        assert!(v24.id3v24);
        assert_eq!(v24.get_field(Field::TrackTotal), Some(vec!["10".into()]));
        assert_eq!(v24.get_field(Field::DiscNumber), Some(vec!["1".into()]));
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    #[test]
    fn an_unknown_or_broken_file_is_an_error_or_a_new_tag() {
        let p = mp3("broken");
        let ogg = p.with_extension("ogg");
        std::fs::write(&ogg, b"x").unwrap();
        assert!(ID3Tag::load_file(&ogg).is_err());
        let aiff = p.with_extension("aiff");
        std::fs::write(&aiff, b"not an aiff").unwrap();
        assert!(ID3Tag::load_file(&aiff).is_err());
        let fresh = ID3Tag::load_or_new(&aiff);
        assert_eq!(fresh.format, ID3AudioFormat::AIFF);
        let wav = p.with_extension("wav");
        std::fs::write(&wav, b"not a wav").unwrap();
        assert_eq!(ID3Tag::load_or_new(&wav).format, ID3AudioFormat::WAV);
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }
}
