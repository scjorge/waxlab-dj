//! Reading what is known of an audio file before tagging: tags, filename template, Shazam, and
//! the list of files to tag.

use super::*;

pub trait AudioFileInfoImpl {
    /// Load audio file info from path
    fn load_file(
        path: impl AsRef<Path>,
        filename_template: Option<Regex>,
        title_regex: Option<Regex>,
    ) -> Result<AudioFileInfo, Error>;
    /// Load duration from file
    fn load_duration(&mut self);
    /// Parse the filename template
    fn parse_template(template: &str) -> Option<Regex>;
    /// Load using shazam
    fn shazam(path: impl AsRef<Path>) -> Result<AudioFileInfo, Error>;
    /// Load using shazam and also return a TrackMatch built from Shazam metadata
    fn shazam_with_match(path: impl AsRef<Path>) -> Result<(AudioFileInfo, TrackMatch), Error>;
    /// Get list of all files in with supported extensions
    fn get_file_list(path: impl AsRef<Path>, subfolders: bool) -> Vec<PathBuf>;
    /// Get iterator of all audio files in path
    fn load_files_iter(
        path: impl AsRef<Path>,
        subfolders: bool,
        filename_template: Option<Regex>,
        title_regex: Option<Regex>,
    ) -> impl Iterator<Item = Result<AudioFileInfo, Error>>;
}

impl AudioFileInfoImpl for AudioFileInfo {
    fn load_file(
        path: impl AsRef<Path>,
        filename_template: Option<Regex>,
        title_regex: Option<Regex>,
    ) -> Result<AudioFileInfo, Error> {
        let tag_wrap = Tag::load_file(&path, true)?;
        let tag = tag_wrap.tag();
        let separator = tag.get_separator().unwrap_or(" ".to_string());
        // Get title artist from tag
        let mut title = tag
            .get_field(Field::Title)
            .map(|t| match t.is_empty() {
                true => None,
                false => Some(t.join(&separator)),
            })
            .flatten();
        let mut artists = tag
            .get_field(Field::Artist)
            .map(|a| AudioFileInfo::parse_artist_tag(a.iter().map(|a| a.as_str()).collect()));

        // Parse filename
        if let Some(template) = filename_template
            .as_ref()
            .filter(|_| title.is_none() || artists.is_none())
        {
            let filename = path
                .as_ref()
                .file_name()
                .ok_or(anyhow!("Missing filename!"))?
                .to_str()
                .ok_or(anyhow!("Missing filename"))?;
            if let Some(captures) = template.captures(filename) {
                // Title
                if title.is_none() {
                    if let Some(m) = captures.name("title") {
                        title = Some(m.as_str().trim().to_string());
                    }
                }
                // Artists
                if artists.is_none() {
                    if let Some(m) = captures.name("artists") {
                        artists = Some(AudioFileInfo::parse_artist_tag(vec![m.as_str().trim()]));
                    }
                }
            }
        }

        // Get tagging status
        let tagged = match tag
            .get_raw("1T_TAGGEDDATE")
            .map(|t| t.first().map(String::from))
            .flatten()
        {
            Some(val) => {
                if val.ends_with("_AT") {
                    FileTaggedStatus::AutoTagger
                } else if val.ends_with("_AF") {
                    FileTaggedStatus::AudioFeatures
                } else {
                    FileTaggedStatus::Tagged
                }
            }
            None => FileTaggedStatus::Untagged,
        };

        // Clean title
        if let Some(re) = title_regex {
            title = title.map(|t| re.replace_all(&t, "").to_string());
        }

        // Track number
        let track_number = tag.get_field(Field::TrackNumber).unwrap_or(vec![String::new()])[0]
            .parse()
            .ok();
        Ok(AudioFileInfo {
            format: tag_wrap.format(),
            title,
            artists: artists.unwrap_or_default(),
            path: path.as_ref().to_owned(),
            isrc: tag.get_field(Field::ISRC).unwrap_or(vec![]).first().map(String::from),
            duration: None,
            track_number,
            tagged,
            tags: tag.all_tags(),
        })
    }

    fn load_duration(&mut self) {
        // Mark as loaded
        self.duration = Some(Duration::ZERO.into());
        if let Ok(source) = AudioSources::from_path(&self.path) {
            self.duration = Some(Duration::from_millis(source.duration() as u64).into())
        } else {
            warn!("Failed loading duration from file! {:?}", self.path);
        }
    }

    // Convert template into a regex
    fn parse_template(template: &str) -> Option<Regex> {
        // Regex reserved (skip ? because can be used)
        let reserved = ".+*$^()[]/|";
        let mut template = template.to_string();
        for c in reserved.chars() {
            template = template.replace(c, &format!("\\{}", c));
        }
        // Replace variables
        template = template
            .replace("%title%", "(?P<title>.+?)")
            .replace("%artist%", "(?P<artists>.+?)")
            .replace("%artists%", "(?P<artists>.+?)");
        // Remove all remaining variables
        let re = waxlab_shared::literal_regex("%[a-zA-Z0-9 ]+%");
        template = re.replace_all(&template, "(.+)").to_string();
        // Extension
        template = format!("{}\\.[a-zA-Z0-9]{{2,4}}$", template).trim().to_string();
        debug!("Filename template regex: `{template}`");
        // Final regex
        Regex::new(&template).ok()
    }

    // Recognize on Shazam
    fn shazam(path: impl AsRef<Path>) -> Result<AudioFileInfo, Error> {
        Self::shazam_with_match(path).map(|(info, _)| info)
    }

    // Recognize on Shazam and build a TrackMatch from its metadata
    fn shazam_with_match(path: impl AsRef<Path>) -> Result<(AudioFileInfo, TrackMatch), Error> {
        info!("Recognizing on Shazam: {:?}", path.as_ref());
        match Shazam::recognize_from_file(&path) {
            Ok((shazam_track, duration)) => {
                info!(
                    "Recognized on Shazam: {:?}: {} - {}",
                    path.as_ref(),
                    shazam_track.title,
                    shazam_track.subtitle
                );
                let artists = AudioFileInfo::parse_artist_tag(vec![&shazam_track.subtitle]);
                let dur = Duration::from_millis(duration as u64);

                let mut album = None;
                let mut label = None;
                let mut release_year = None;
                for section in &shazam_track.sections {
                    if let crate::shazam::ShazamSection::MetaSection { metadata } = section {
                        for item in metadata {
                            match item.title.to_lowercase().as_str() {
                                "album" if !item.text.trim().is_empty() => album = Some(item.text.trim().to_string()),
                                "label" if !item.text.trim().is_empty() => label = Some(item.text.trim().to_string()),
                                "released" => {
                                    if let Ok(y) = item.text.trim().parse::<i16>() {
                                        release_year = Some(y);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }

                let genres = shazam_track
                    .genres
                    .as_ref()
                    .and_then(|g| g.primary.as_ref())
                    .map(|g| vec![g.clone()])
                    .unwrap_or_default();
                let art = shazam_track.images.as_ref().and_then(|i| {
                    if !i.coverarthq.is_empty() {
                        Some(i.coverarthq.clone())
                    } else if !i.coverart.is_empty() {
                        Some(i.coverart.clone())
                    } else {
                        None
                    }
                });
                let thumbnail = shazam_track.images.as_ref().and_then(|i| {
                    if !i.coverart.is_empty() {
                        Some(i.coverart.clone())
                    } else if !i.coverarthq.is_empty() {
                        Some(i.coverarthq.clone())
                    } else {
                        None
                    }
                });

                let preview_url = shazam_track.preview_url();
                let mut custom = std::collections::HashMap::new();
                if let Some(preview) = preview_url {
                    custom.insert("preview_url".to_string(), preview);
                }

                let track_match = TrackMatch::new(
                    1.0,
                    Track {
                        platform: "shazam".to_string(),
                        title: shazam_track.title.clone(),
                        artists: artists.clone(),
                        album,
                        genres,
                        art,
                        thumbnail,
                        url: shazam_track.url,
                        label,
                        track_id: Some(shazam_track.key),
                        duration: dur.into(),
                        isrc: shazam_track.isrc.clone(),
                        release_year,
                        custom,
                        ..Default::default()
                    },
                );

                let info = AudioFileInfo {
                    title: Some(shazam_track.title),
                    artists,
                    format: AudioFileFormat::from_extension(
                        &path.as_ref().extension().unwrap_or_default().to_string_lossy(),
                    )
                    .ok_or(anyhow!("Unsupported file format"))?,
                    path: path.as_ref().to_owned(),
                    isrc: shazam_track.isrc,
                    duration: Some(dur.into()),
                    track_number: None,
                    tagged: FileTaggedStatus::Untagged,
                    tags: Default::default(),
                };
                Ok((info, track_match))
            }
            // Mark as failed
            Err(e) => {
                warn!("Shazam failed: {}", e);
                Err(e)
            }
        }
    }

    // Get list of all files in with supported extensions
    fn get_file_list(path: impl AsRef<Path>, subfolders: bool) -> Vec<PathBuf> {
        if path.as_ref().to_string_lossy() == "" {
            return vec![];
        }

        if subfolders {
            WalkDir::new(path)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| waxlab_tag::is_supported_audio_path(e.path()))
                .map(|e| e.into_path())
                .collect()
        } else {
            // No subfolders
            match std::fs::read_dir(path) {
                Ok(readdir) => readdir
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .filter(|p| waxlab_tag::is_supported_audio_path(&p.path()))
                    .map(|e| e.path())
                    .collect(),
                Err(e) => {
                    warn!("Failed loading folder: {e}");
                    vec![]
                }
            }
        }
    }

    fn load_files_iter(
        path: impl AsRef<Path>,
        subfolders: bool,
        filename_template: Option<Regex>,
        title_regex: Option<Regex>,
    ) -> impl Iterator<Item = Result<AudioFileInfo, Error>> {
        let files = Self::get_file_list(path, subfolders);
        files
            .into_iter()
            .map(move |f| Self::load_file(&f, filename_template.clone(), title_regex.clone()))
    }
}
