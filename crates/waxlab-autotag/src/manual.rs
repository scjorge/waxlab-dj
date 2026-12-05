//! Manual tagging mode: every platform's matches for one file, and applying the chosen one.

use super::*;

/// Result of starting manual tagging mode
pub struct ManualTagResult {
    pub info: AudioFileInfo,
    pub used_shazam: bool,
    pub shazam_match: Option<TrackMatch>,
    pub shazam_error: Option<String>,
    pub receiver: Receiver<(String, Result<Vec<TrackMatch>, Error>)>,
}

/// Start manual tagging mode
/// Return: ManualTagResult with resolved track info, shazam flag, and receiver for every platform
pub fn manual_tagger(path: impl AsRef<Path>, config: &TaggerConfig) -> Result<ManualTagResult, Error> {
    // Get filename template
    let filename_template = config
        .filename_template
        .as_ref()
        .map(|template| match AudioFileInfo::parse_template(template) {
            Some(template) => Some(template),
            None => {
                warn!("Failed parsing filename template");
                None
            }
        })
        .flatten();

    // Title regex
    let title_regex = config
        .title_regex
        .as_ref()
        .map(|re| match Regex::new(re) {
            Ok(r) => Some(r),
            Err(e) => {
                warn!("Failed parsing title regex: \"{re}\": {e}");
                None
            }
        })
        .flatten();

    // Load file (using Shazam when forced or as fallback when tags are missing; always fallback to file tags if Shazam fails)
    let mut used_shazam = false;
    let mut shazam_match = None;
    let mut shazam_error = None;
    let file = if config.enable_shazam && config.force_shazam {
        match AudioFileInfo::shazam_with_match(&path) {
            Ok((info, m)) => {
                used_shazam = true;
                shazam_match = Some(m);
                info
            }
            Err(e) => {
                warn!(
                    "Manual Tag Shazam failed ({e}), falling back to file tags/filename: {:?}",
                    path.as_ref()
                );
                shazam_error = Some(e.to_string());
                AudioFileInfo::load_file(&path, filename_template, title_regex)?
            }
        }
    } else {
        match AudioFileInfo::load_file(&path, filename_template, title_regex) {
            Ok(info) => info,
            Err(e) => {
                if config.enable_shazam {
                    match AudioFileInfo::shazam_with_match(&path) {
                        Ok((info, m)) => {
                            used_shazam = true;
                            shazam_match = Some(m);
                            info
                        }
                        Err(se) => {
                            return Err(anyhow!("File tags missing ({e}) and Shazam failed ({se})"));
                        }
                    }
                } else {
                    return Err(e);
                }
            }
        }
    };
    let (tx, rx) = unbounded();

    // Setup platforms
    let mut platforms = vec![];
    for platform in &config.platforms {
        let mut autotagger_platforms = AUTOTAGGER_PLATFORMS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let p = match autotagger_platforms.get_builder(platform) {
            Some(p) => p,
            None => {
                warn!("Invalid platform: {platform}");
                continue;
            }
        };

        // Get platform
        let mut s = match p.get_source(&config) {
            Ok(s) => s,
            Err(e) => {
                error!("Failed creating platform source for platform: {platform}. {e}");
                continue;
            }
        };

        // Spawn thread to match track
        let mut config = config.clone();
        config.fetch_all_results = true;
        let info = file.clone();
        let tx = tx.clone();
        let platform = platform.to_string();
        platforms.push(std::thread::spawn(move || {
            // Match
            let r = s.match_track(&info, &config).map(|mut m| {
                m.dedup();
                m
            });
            tx.send((platform, r)).ok();
        }));
    }

    Ok(ManualTagResult {
        info: file,
        used_shazam,
        shazam_match,
        shazam_error,
        receiver: rx,
    })
}

/// Apply manual tag results
pub fn manual_tagger_apply(
    mut matches: Vec<TrackMatch>,
    path: impl AsRef<Path>,
    config: &TaggerConfig,
) -> Result<(), Error> {
    if matches.is_empty() {
        return Ok(());
    }

    // Extend each match
    for m in matches.iter_mut() {
        // Shazam matches already contain all available metadata
        if m.track.platform == "shazam" {
            continue;
        }
        // Get platform
        let mut autotagger_platforms = AUTOTAGGER_PLATFORMS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let p = match autotagger_platforms.get_builder(&m.track.platform) {
            Some(p) => p,
            None => {
                warn!("Invalid platform: {}", m.track.platform);
                continue;
            }
        };
        let mut s = match p.get_source(config) {
            Ok(s) => s,
            Err(e) => {
                error!(
                    "Failed creating platform source for platform: {}. {e}",
                    m.track.platform
                );
                continue;
            }
        };
        // Extend
        debug!("Extending track on: {}", m.track.platform);
        match s.extend_track(&mut m.track, config) {
            Ok(_) => {}
            Err(e) => warn!("Failed extending track using: {}. {e}", m.track.platform),
        }
    }

    // Merge
    let mut track = matches.remove(0).track;
    for t in matches {
        track = track.merge(t.track);
    }

    // Save
    track
        .merge_styles(&config.styles_options)
        .write_to_file(&path, &config)?;
    Ok(())
}
