use anyhow::Error;
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::ogg::{OggPictureStorage, VorbisComments};
use lofty::picture::{MimeType, PictureType};
use lofty::tag::TagType;
use std::collections::HashMap;
use std::path::Path;

use crate::{CoverType, Field, TagDate, TagImpl};
use crate::{Lyrics, Picture};

const COVER_TYPES: [(PictureType, CoverType); 21] = crate::cover_types!(PictureType);

pub struct VorbisTag {
    tag: VorbisComments,
    separator: Option<String>,
}

impl VorbisTag {
    /// Load from path
    pub fn load_file(path: impl AsRef<Path>) -> Result<VorbisTag, Error> {
        let file = lofty::read_from_path(path)?;
        let tag = file.tag(TagType::VorbisComments).ok_or(anyhow!("Missing vorbis tag"))?;
        let vorbis: VorbisComments = tag.to_owned().into();
        Ok(VorbisTag {
            tag: vorbis,
            separator: None,
        })
    }

    /// Set date in vorbis to tag
    fn set_date_inner(&mut self, tag: &str, date: &TagDate, overwrite: bool) {
        if overwrite || self.get_raw(tag).is_none() {
            let v = match (date.month, date.day) {
                (Some(month), Some(day)) => format!("{}-{:02}-{:02}", date.year, month, day),
                _ => date.year.to_string(),
            };
            self.tag.insert(tag.to_string(), v);
        }
    }

    /// CoverType -> PictureType
    fn picture_type(&self, cover_type: &CoverType) -> PictureType {
        COVER_TYPES
            .iter()
            .find(|(_, c)| c == cover_type)
            .map(|i| i.0)
            .unwrap_or(PictureType::Other)
    }
    /// PictureType -> CoverType
    fn cover_type(&self, picture_type: &PictureType) -> CoverType {
        COVER_TYPES
            .iter()
            .find(|(p, _)| p == picture_type)
            .map(|i| i.1.clone())
            .unwrap_or(CoverType::Other)
    }
}

impl TagImpl for VorbisTag {
    fn save_file(&mut self, path: &Path) -> Result<(), Error> {
        let new_tag = self.tag.clone();
        crate::safe_rewrite(path, |tmp| {
            let mut file = lofty::read_from_path(tmp)?;
            file.remove(TagType::VorbisComments);
            file.insert_tag(new_tag.into());
            file.save_to_path(tmp, WriteOptions::default())?;
            Ok(())
        })
    }

    fn set_separator(&mut self, separator: &str) {
        if separator.is_empty() {
            self.separator = None;
        } else {
            self.separator = Some(separator.replace("\\0", "\0"))
        }
    }

    fn all_tags(&self) -> HashMap<String, Vec<String>> {
        let mut out = HashMap::new();
        for (key, _) in self.tag.items() {
            if out.contains_key(key) {
                continue;
            }
            if let Some(values) = self.get_raw(key) {
                out.insert(key.to_string(), values);
            }
        }
        out
    }

    fn get_date(&self) -> Option<TagDate> {
        crate::vorbis_date(&self.get_raw("DATE")?[0])
    }

    fn set_date(&mut self, date: &TagDate, overwrite: bool) {
        self.set_date_inner("DATE", date, overwrite);
    }

    fn set_publish_date(&mut self, date: &TagDate, overwrite: bool) {
        self.set_date_inner("ORIGINALDATE", date, overwrite);
    }

    fn get_rating(&self) -> Option<u8> {
        crate::rating_from_percent(self.get_raw("RATING")?.first()?)
    }

    fn set_rating(&mut self, rating: u8, overwrite: bool) {
        crate::set_percent_rating(self, "RATING", rating, overwrite);
    }

    fn set_art(&mut self, kind: CoverType, mime: &str, description: Option<&str>, data: Vec<u8>) {
        self.tag.remove_picture_type(self.picture_type(&kind));
        match self.tag.insert_picture(
            lofty::picture::Picture::new_unchecked(
                self.picture_type(&kind),
                Some(MimeType::from_str(&mime.trim().to_lowercase())),
                description.map(String::from),
                data,
            ),
            None,
        ) {
            Ok(_) => {}
            Err(e) => error!("Error adding picture to Vorbis tag: {e}"),
        }
    }

    fn has_art(&self) -> bool {
        // Was inverted (true without a picture): tests/formats.rs checks it in every format
        !self.tag.pictures().is_empty()
    }

    fn get_art(&self) -> Vec<Picture> {
        self.tag
            .pictures()
            .iter()
            .map(|(p, _)| crate::Picture {
                kind: self.cover_type(&p.pic_type()),
                description: p.description().map(String::from).unwrap_or(String::new()),
                data: p.data().to_vec(),
                mime: p.mime_type().unwrap_or(&MimeType::Jpeg).to_string(),
            })
            .collect()
    }

    fn remove_art(&mut self, kind: CoverType) {
        self.tag.remove_picture_type(self.picture_type(&kind));
    }

    fn set_field(&mut self, field: Field, value: Vec<String>, overwrite: bool) {
        self.set_raw(field.vorbis(), value, overwrite);
    }

    fn get_field(&self, field: Field) -> Option<Vec<String>> {
        self.get_raw(field.vorbis())
    }

    fn set_raw(&mut self, tag: &str, value: Vec<String>, overwrite: bool) {
        if overwrite || self.tag.get(&tag).is_none() || self.tag.get_all(tag).next().is_none() {
            self.tag.remove(tag).for_each(|_| {});

            // Separator override
            if let Some(separator) = &self.separator {
                self.tag.push(tag.to_string(), value.join(separator));
                return;
            }

            for value in value {
                self.tag.push(tag.to_string(), value);
            }
        }
    }

    fn get_raw(&self, tag: &str) -> Option<Vec<String>> {
        let mut values = self.tag.get_all(tag).collect::<Vec<_>>();
        if values.is_empty() {
            return None;
        }

        // Separator override
        if let (1, Some(separator)) = (values.len(), self.separator.as_ref()) {
            values = values[0].split(separator).collect();
        }

        Some(values.into_iter().map(|v| v.to_string()).collect())
    }

    fn remove_raw(&mut self, tag: &str) {
        self.tag.remove(tag).for_each(|i| drop(i));
    }

    fn set_lyrics(&mut self, lyrics: &Lyrics, synced: bool, overwrite: bool) {
        if synced {
            warn!("Vorbis doesn't support synchronized lyrics!");
            return;
        }
        if !overwrite || self.get_raw("LYRICS").is_some() {
            return;
        }
        self.tag.insert("LYRICS".to_string(), lyrics.text());
    }

    fn set_track_number(&mut self, track_number: &str, track_total: Option<u16>, overwrite: bool) {
        self.set_field(Field::TrackNumber, vec![track_number.to_string()], overwrite);
        if let Some(total) = track_total {
            self.set_field(Field::TrackTotal, vec![total.to_string()], overwrite);
        }
    }

    fn set_explicit(&mut self, explicit: bool) {
        let mut comments: Vec<_> = self
            .get_raw("COMMENT")
            .unwrap_or(vec![])
            .into_iter()
            .filter(|i| i != "Explicit")
            .collect();
        if explicit {
            comments.push("Explicit".to_string());
        }
        self.set_raw("COMMENT", comments, true);
    }

    fn get_separator(&self) -> Option<String> {
        self.separator.clone()
    }
}
