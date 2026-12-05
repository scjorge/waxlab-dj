//! Writing a matched track's tags, cover art and styles into the audio file.

use super::*;

pub trait TrackImpl {
    fn write_to_file(&self, path: impl AsRef<Path>, config: &TaggerConfig) -> Result<(), Error>;
    fn download_art(&self, url: &str) -> Result<Option<Vec<u8>>, Error>;
    fn merge_styles(self, option: &StylesOptions) -> Self;
}

impl TrackImpl for Track {
    // Write tags to file
    fn write_to_file(&self, path: impl AsRef<Path>, config: &TaggerConfig) -> Result<(), Error> {
        // Get tag
        let mut tag_wrap = Tag::load_file(&path, true)?;
        tag_wrap.set_separators(&config.separators);
        let format = tag_wrap.format();

        // Configure format specific
        if let Tag::ID3(t) = &mut tag_wrap {
            t.set_id3v24(config.id3v24);
            if let Some(lang) = config.id3_comm_lang.as_ref() {
                if !lang.is_empty() {
                    t.set_comm_lang(lang.to_string());
                }
            }
        }
        // MP4 Album art override
        if let Tag::MP4(mp4) = &mut tag_wrap {
            // Has art
            if (config.overwrite_tag(SupportedTag::AlbumArt) || mp4.get_art().is_empty())
                && self.art.is_some()
                && config.tag_enabled(SupportedTag::AlbumArt)
            {
                mp4.remove_all_artworks();
            }
        }

        let tag = tag_wrap.tag_mut();
        // Set tags
        if config.tag_enabled(SupportedTag::Title) {
            match config.short_title {
                true => tag.set_field(
                    Field::Title,
                    vec![self.title.to_string()],
                    config.overwrite_tag(SupportedTag::Title),
                ),
                false => tag.set_field(
                    Field::Title,
                    vec![self.full_title()],
                    config.overwrite_tag(SupportedTag::Title),
                ),
            }
        }
        // Version
        if let Some(version) = self
            .version
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::Version))
        {
            tag.set_field(
                Field::Version,
                vec![version.to_string()],
                config.overwrite_tag(SupportedTag::Version),
            );
        }
        if config.tag_enabled(SupportedTag::Artist) {
            tag.set_field(
                Field::Artist,
                self.artists.clone(),
                config.overwrite_tag(SupportedTag::Artist),
            );
        }
        if config.tag_enabled(SupportedTag::AlbumArtist) && !self.album_artists.is_empty() {
            tag.set_field(
                Field::AlbumArtist,
                self.album_artists.clone(),
                config.overwrite_tag(SupportedTag::AlbumArtist),
            );
        }
        if let Some(album) = self.album.as_ref().filter(|_| config.tag_enabled(SupportedTag::Album)) {
            tag.set_field(
                Field::Album,
                vec![album.to_string()],
                config.overwrite_tag(SupportedTag::Album),
            );
        }
        if let Some(key) = self.key.as_ref().filter(|_| config.tag_enabled(SupportedTag::Key)) {
            let mut value = key.to_string();
            // Convert to camelot
            if config.camelot {
                value = waxlab_tagger::to_camelot(&value).to_owned();
            }
            tag.set_field(Field::Key, vec![value], config.overwrite_tag(SupportedTag::Key));
        }
        if let Some(bpm) = self.bpm.as_ref().filter(|_| config.tag_enabled(SupportedTag::BPM)) {
            tag.set_field(
                Field::BPM,
                vec![bpm.to_string()],
                config.overwrite_tag(SupportedTag::BPM),
            );
        }
        if let Some(label) = self.label.as_ref().filter(|_| config.tag_enabled(SupportedTag::Label)) {
            tag.set_field(
                Field::Label,
                vec![label.to_string()],
                config.overwrite_tag(SupportedTag::Label),
            );
        }
        if config.tag_enabled(SupportedTag::Genre) && !self.genres.is_empty() {
            let mut genres = if config.merge_genres {
                // Merge with existing ones
                let mut current: Vec<String> = tag
                    .get_field(Field::Genre)
                    .unwrap_or(vec![])
                    .into_iter()
                    .filter(|i| !i.trim().is_empty())
                    .collect::<Vec<_>>();
                let mut genres = self
                    .genres
                    .clone()
                    .into_iter()
                    .filter(|g| !current.iter().any(|i| i.to_lowercase() == g.to_lowercase()))
                    .collect();
                current.append(&mut genres);
                current
            } else {
                self.genres.clone()
            };

            // Capitalize genres
            if config.capitalize_genres {
                genres = genres.into_iter().map(|g| waxlab_shared::capitalize(&g)).collect();
            }

            tag.set_field(Field::Genre, genres, config.overwrite_tag(SupportedTag::Genre));
        }
        if config.tag_enabled(SupportedTag::Style) && !self.styles.is_empty() {
            if let Some(ui_tag) = config
                .styles_custom_tag
                .as_ref()
                .filter(|_| config.styles_options == StylesOptions::CustomTag)
            {
                // Custom style tag
                tag.set_raw(
                    &ui_tag.by_format(&format),
                    self.styles.clone(),
                    config.overwrite_tag(SupportedTag::Style),
                );
            } else if config.merge_genres {
                // Merge with existing ones
                let mut current: Vec<String> = tag
                    .get_field(Field::Style)
                    .unwrap_or(vec![])
                    .into_iter()
                    .filter(|i| !i.trim().is_empty())
                    .collect::<Vec<_>>();
                let mut styles = self
                    .styles
                    .clone()
                    .into_iter()
                    .filter(|s| !current.iter().any(|i| i.to_lowercase() == s.to_lowercase()))
                    .collect();
                current.append(&mut styles);
                tag.set_field(Field::Style, current, config.overwrite_tag(SupportedTag::Style));
            } else {
                // Default write to style
                tag.set_field(
                    Field::Style,
                    self.styles.clone(),
                    config.overwrite_tag(SupportedTag::Style),
                );
            }
        }
        // Release dates
        if config.tag_enabled(SupportedTag::ReleaseDate) {
            if let Some(date) = self.release_date {
                tag.set_date(
                    &TagDate {
                        year: date.year() as i32,
                        month: match config.only_year {
                            true => None,
                            false => Some(date.month() as u8),
                        },
                        day: match config.only_year {
                            true => None,
                            false => Some(date.day() as u8),
                        },
                    },
                    config.overwrite_tag(SupportedTag::ReleaseDate),
                );
            } else if let Some(year) = self.release_year {
                tag.set_date(
                    &TagDate {
                        year: year as i32,
                        month: None,
                        day: None,
                    },
                    config.overwrite_tag(SupportedTag::ReleaseDate),
                );
            }
        }
        // Publish date
        if config.tag_enabled(SupportedTag::PublishDate) {
            if let Some(date) = self.publish_date {
                tag.set_publish_date(
                    &TagDate {
                        year: date.year() as i32,
                        month: match config.only_year {
                            true => None,
                            false => Some(date.month() as u8),
                        },
                        day: match config.only_year {
                            true => None,
                            false => Some(date.day() as u8),
                        },
                    },
                    config.overwrite_tag(SupportedTag::PublishDate),
                );
            } else if let Some(year) = self.publish_year {
                tag.set_publish_date(
                    &TagDate {
                        year: year as i32,
                        month: None,
                        day: None,
                    },
                    config.overwrite_tag(SupportedTag::PublishDate),
                );
            }
        }
        // URL
        if config.tag_enabled(SupportedTag::URL) {
            tag.set_raw(
                "WWWAUDIOFILE",
                vec![self.url.to_string()],
                config.overwrite_tag(SupportedTag::URL),
            );
        }
        // Other tags
        if config.tag_enabled(SupportedTag::OtherTags) {
            for (t, value) in &self.other {
                tag.set_raw(
                    &t.by_format(&format),
                    value.to_owned(),
                    config.overwrite_tag(SupportedTag::OtherTags),
                );
            }
        }
        // IDs
        if let Some(track_id) = self
            .track_id
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::TrackId))
        {
            let t = format!("{}_TRACK_ID", platform_tag_prefix(&self.platform));
            tag.set_raw(
                &t,
                vec![track_id.to_string()],
                config.overwrite_tag(SupportedTag::TrackId),
            );
        }
        if let Some(release_id) = self
            .release_id
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::ReleaseId))
        {
            let t = format!("{}_RELEASE_ID", platform_tag_prefix(&self.platform));
            tag.set_raw(
                &t,
                vec![release_id.to_string()],
                config.overwrite_tag(SupportedTag::ReleaseId),
            );
        }
        // Catalog number
        if let Some(catalog_number) = self
            .catalog_number
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::CatalogNumber))
        {
            tag.set_field(
                Field::CatalogNumber,
                vec![catalog_number.to_string()],
                config.overwrite_tag(SupportedTag::CatalogNumber),
            );
        }
        // Duration
        if config.tag_enabled(SupportedTag::Duration) && self.duration.as_secs() > 0 {
            tag.set_field(
                Field::Duration,
                vec![self.duration.as_secs().to_string()],
                config.overwrite_tag(SupportedTag::Duration),
            );
        }
        // Remixers
        if config.tag_enabled(SupportedTag::Remixer) && !self.remixers.is_empty() {
            tag.set_field(
                Field::Remixer,
                self.remixers.clone(),
                config.overwrite_tag(SupportedTag::Remixer),
            );
        }
        // ISRC
        if let Some(isrc) = self.isrc.as_ref().filter(|_| config.tag_enabled(SupportedTag::ISRC)) {
            tag.set_field(
                Field::ISRC,
                vec![isrc.clone()],
                config.overwrite_tag(SupportedTag::ISRC),
            );
        }
        // Mood
        if let Some(mood) = self.mood.as_ref().filter(|_| config.tag_enabled(SupportedTag::Mood)) {
            tag.set_field(
                Field::Mood,
                vec![mood.clone()],
                config.overwrite_tag(SupportedTag::Mood),
            );
        }
        // Disc number
        if let Some(disc_number) = self
            .disc_number
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::DiscNumber))
        {
            tag.set_field(
                Field::DiscNumber,
                vec![disc_number.clone().to_string()],
                config.overwrite_tag(SupportedTag::DiscNumber),
            );
        }
        // Track number
        if let Some(track_number) = self
            .track_number
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::TrackNumber))
        {
            let total = match config.tag_enabled(SupportedTag::TrackTotal) {
                true => self.track_total.clone(),
                false => None,
            };
            tag.set_track_number(
                &track_number.to_string_with_zeroes(config.track_number_leading_zeroes),
                total,
                config.overwrite_tag(SupportedTag::TrackNumber),
            );
        }
        // Lyrics
        if let Some(lyrics) = self
            .lyrics
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::SyncedLyrics))
        {
            tag.set_lyrics(lyrics, true, config.overwrite_tag(SupportedTag::SyncedLyrics));
        }
        if let Some(lyrics) = self
            .lyrics
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::UnsyncedLyrics))
        {
            tag.set_lyrics(lyrics, false, config.overwrite_tag(SupportedTag::UnsyncedLyrics));
        }
        // Explicit
        if let Some(explicit) = self
            .explicit
            .as_ref()
            .filter(|_| config.tag_enabled(SupportedTag::Explicit))
        {
            tag.set_explicit(*explicit);
        }

        // Album art
        let mut cover_data = None;
        let wants_art = (config.overwrite_tag(SupportedTag::AlbumArt) || tag.get_art().is_empty())
            && config.tag_enabled(SupportedTag::AlbumArt);
        if let Some(art) = self.art.as_ref().filter(|_| wants_art) {
            info!("Downloading art: {:?}", art);
            match self.download_art(art) {
                Ok(data) => {
                    match data {
                        Some(data) => {
                            // Remove covers
                            if config.remove_all_covers {
                                for t in CoverType::types() {
                                    tag.remove_art(t);
                                }
                            }

                            tag.set_art(CoverType::CoverFront, "image/jpeg", Some("Cover"), data.clone());
                            cover_data = Some(data);
                        }
                        None => warn!("Invalid album art!"),
                    }
                }
                Err(e) => warn!("Error downloading album art! {}", e),
            }
        }

        // Meta tags (date / success)
        if config.tag_enabled(SupportedTag::MetaTags) {
            let time = Local::now();
            tag.set_raw(
                "1T_TAGGEDDATE",
                vec![format!("{}_AT", time.format("%Y-%m-%d %H:%M:%S"))],
                true,
            );
        }

        // LRC
        if let Some(lyrics) = self.lyrics.as_ref().filter(|_| config.write_lrc) {
            let path = path.as_ref().with_extension("lrc");
            if !path.exists() {
                if let Some(lrc) = lyrics.generate_lrc(Some(&self), config.enhanced_lrc) {
                    info!("Writing LRC");
                    match waxlab_fs::write_atomic(waxlab_fs::real(), &path, lrc.as_bytes()) {
                        Ok(_) => {}
                        Err(e) => warn!("Failed writing .LRC file to {:?} {}", path, e),
                    }
                }
            }
        }

        // Save
        tag.save_file(&path.as_ref())?;

        // Cover file
        if let Some(cover_data) = cover_data {
            match AudioFileInfo::load_file(&path, None, None) {
                Ok(info) => {
                    let cover_path = get_cover_path(&info, path.as_ref().parent().unwrap_or(Path::new(".")), config);
                    match waxlab_fs::write_atomic(waxlab_fs::real(), &cover_path, &cover_data) {
                        Ok(_) => debug!("Cover written to: {}", cover_path.display()),
                        Err(e) => error!("Failed to write cover file: {e}"),
                    }
                }
                Err(e) => {
                    error!("Failed generating cover path: {e}");
                }
            }
        }

        Ok(())
    }

    // Download album art, None if invalid album art
    fn download_art(&self, url: &str) -> Result<Option<Vec<u8>>, Error> {
        let response = waxlab_shared::http::blocking().build()?.get(url).send()?;
        if response.status() != StatusCode::OK {
            return Ok(None);
        }
        // Too small, most likely a text response
        if let Some(cl) = response.content_length() {
            if cl < 4096 {
                return Ok(None);
            }
        }

        Ok(Some(response.bytes()?.to_vec()))
    }

    /// Merge styles by config
    fn merge_styles(mut self, option: &StylesOptions) -> Self {
        let genres = self.genres.clone();
        let styles = self.styles.clone();
        match option {
            StylesOptions::OnlyGenres => self.styles = vec![],
            StylesOptions::OnlyStyles => self.genres = vec![],
            StylesOptions::MergeToGenres => {
                self.genres.extend(styles);
                self.styles = vec![];
            }
            StylesOptions::MergeToStyles => {
                self.styles.extend(genres);
                self.genres = vec![];
            }
            StylesOptions::StylesToGenre => {
                self.genres = styles;
                self.styles = vec![];
            }
            StylesOptions::GenresToStyle => {
                self.styles = genres;
                self.genres = vec![];
            }
            StylesOptions::Default => {}
            // Is written separately
            StylesOptions::CustomTag => {}
        }
        self
    }
}

/// Get path to cover file
fn get_cover_path(info: &AudioFileInfo, folder: impl AsRef<Path>, config: &TaggerConfig) -> PathBuf {
    let mut path = folder.as_ref().join("cover.jpg");

    if let Some(template) = config.cover_filename.as_ref() {
        if !template.trim().is_empty() {
            // Generate new filename
            let renamer_config = RenamerConfig::default_with_paths(&folder, template);
            let mut renamer = Renamer::new(TemplateParser::parse(template));
            let new_path = renamer.generate_name(folder.as_ref(), info, &renamer_config);
            path = new_path.with_extension("jpg");
        }
    }

    path
}
