//! The Auto Tag run: tagging files one by one, in batches or by album, with progress statuses.

use super::*;
use crate::album::AlbumTagContext;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum TaggingState {
    Ok,
    Error,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TaggingStatus {
    pub status: TaggingState,
    pub path: PathBuf,
    pub message: Option<String>,
    pub accuracy: Option<f64>,
    pub used_shazam: bool,
    pub release_id: Option<String>,
    pub reason: Option<MatchReason>,
}

// Wrap for sending into UI
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TaggingStatusWrap {
    pub status: TaggingStatus,
    pub platform: String,
    pub progress: f64,
}
impl TaggingStatusWrap {
    // pi = platform index, pl = platforms length, p = processed, total = total tracks in this platform
    pub fn wrap(
        platform: &str,
        status: &TaggingStatus,
        pi: usize,
        pl: usize,
        p: i64,
        total: usize,
    ) -> TaggingStatusWrap {
        TaggingStatusWrap {
            platform: platform.to_string(),
            status: status.to_owned(),
            progress: (pi as f64 / pl as f64) + ((p as f64 / total as f64) / pl as f64),
        }
    }
}

pub struct Tagger {}
impl Tagger {
    // Returtns progress receiver, and file count
    /// `stop`: this run's stop token (the caller's `StopSignal::begin`)
    pub fn tag_files(
        cfg: &TaggerConfig,
        mut files: Vec<PathBuf>,
        finished: Arc<Mutex<Option<TaggerFinishedData>>>,
        stop: waxlab_tag::StopToken,
    ) -> Receiver<TaggingStatusWrap> {
        // Shuffle so album tag is more "efficient"
        if cfg.album_tagging {
            let mut rng = rand::rng();
            files.shuffle(&mut rng);
        }

        // let original_files = files.clone();
        let mut succesful_files = vec![];
        let mut failed_files = vec![];
        let total_files = files.len();
        info!("Starting tagger with: {} files!", total_files);

        // Create thread
        let (tx, rx) = unbounded();
        let config = cfg.clone();
        std::thread::spawn(move || {
            // Tag
            for (platform_index, platform) in config.platforms.iter().enumerate() {
                // For progress
                let mut processed = 0;
                let total = files.len();
                // No more files
                if files.is_empty() {
                    info!("All tagged succesfully!");
                    break;
                }

                // Stop
                if stop.is_stopped() {
                    break;
                }

                // Get tagger
                let mut autotagger_platforms = AUTOTAGGER_PLATFORMS
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                let tagger = match autotagger_platforms.get_builder(platform) {
                    Some(tagger) => tagger,
                    None => {
                        error!("Invalid platform: {platform}");
                        continue;
                    }
                };
                let platform_info = tagger.info();
                let mut threads = config.threads;
                if platform_info.max_threads > 0 && platform_info.max_threads < config.threads {
                    threads = platform_info.max_threads;
                }
                let rx = match Tagger::tag_batch(&files, tagger, &config, threads, &stop) {
                    Some(t) => t,
                    None => {
                        error!("Failed creating platform: {platform:?}, skipping...");
                        continue;
                    }
                };
                // Start tagging
                info!("Starting {platform}");
                loop {
                    if stop.is_stopped() {
                        info!("Tagging stopped by user.");
                        break;
                    }
                    let status = match rx.recv_timeout(Duration::from_millis(150)) {
                        Ok(s) => s,
                        Err(crossbeam_channel::RecvTimeoutError::Timeout) => continue,
                        Err(crossbeam_channel::RecvTimeoutError::Disconnected) => break,
                    };
                    info!(
                        "[{platform}] State: {:?}, Accuracy: {:?}, Path: {:?}",
                        status.status, status.accuracy, status.path
                    );
                    processed += 1;
                    // Send to UI
                    tx.send(TaggingStatusWrap::wrap(
                        &platform_info.name,
                        &status,
                        platform_index,
                        config.platforms.len(),
                        processed,
                        total,
                    ))
                    .ok();

                    if status.status == TaggingState::Ok {
                        // Save good files
                        if !succesful_files.contains(&status.path) {
                            succesful_files.push(status.path.to_owned());
                        }
                        // Fallback
                        if !config.multiplatform {
                            if let Some(index) = files.iter().position(|f| f == &status.path) {
                                files.remove(index);
                            }
                        }
                        // Remove from failed
                        if let Some(i) = failed_files.iter().position(|i| i == &status.path) {
                            failed_files.remove(i);
                        }
                    }
                    // Log failed
                    if status.status == TaggingState::Error && !succesful_files.contains(&status.path) {
                        failed_files.push(status.path.to_owned());
                    }
                }
            }

            // Move files
            let mut successful_paths = vec![];
            for file in &succesful_files {
                if let Some(dir) = config.move_success_path.as_ref().filter(|_| config.move_success) {
                    match Self::move_file(file, dir) {
                        Ok(p) => successful_paths.push(p),
                        Err(e) => warn!("Failed moving file: {file:?} {e}"),
                    }
                } else {
                    successful_paths.push(PathBuf::from(file));
                }
            }
            let mut failed_paths = vec![];
            for file in &failed_files {
                if let Some(dir) = config.move_failed_path.as_ref().filter(|_| config.move_failed) {
                    match Self::move_file(file, dir) {
                        Ok(p) => failed_paths.push(p),
                        Err(e) => warn!("Failed moving file: {file:?} {e}"),
                    }
                } else {
                    failed_paths.push(PathBuf::from(file))
                }
            }
            std::mem::drop(succesful_files);
            std::mem::drop(failed_files);
            std::mem::drop(files);

            // Tagging ended, save lists of files
            match Self::write_results(successful_paths, failed_paths, &config) {
                Ok((failed, success)) => {
                    info!("Written failed songs to: {}, successful to: {}", failed, success);
                    *finished.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(TaggerFinishedData {
                        failed_file: failed,
                        success_file: success,
                    });
                }
                Err(e) => warn!("Failed writing failed songs to file! {}", e),
            };
        });

        rx
    }

    /// Write playlists & execute command
    fn write_results(
        successful_paths: Vec<PathBuf>,
        failed_paths: Vec<PathBuf>,
        config: &TaggerConfig,
    ) -> Result<(String, String), Error> {
        let time = timestamp!();
        let folder = Settings::get_runs_folder()?;
        waxlab_shared::cleanup_old_files(&folder, waxlab_shared::LOG_RETENTION_DAYS);
        let failed_file = folder.join(format!("failed-{}.m3u", time));
        let success_file = folder.join(format!("success-{}.m3u", time));
        let m3u = |paths: &[PathBuf]| {
            paths
                .iter()
                .filter_map(|f| dunce::canonicalize(f).ok().map(|p| p.to_string_lossy().to_string()))
                .collect::<Vec<_>>()
                .join("\r\n")
        };
        waxlab_fs::write_atomic(waxlab_fs::real(), &failed_file, m3u(&failed_paths).as_bytes())?;
        waxlab_fs::write_atomic(waxlab_fs::real(), &success_file, m3u(&successful_paths).as_bytes())?;

        // Run command
        let (failed_file, success_file) = (
            failed_file.to_string_lossy().to_string(),
            success_file.to_string_lossy().to_string(),
        );
        if let Some(command) = &config.post_command {
            if !command.trim().is_empty() {
                let command = command
                    .replace("$failed", &failed_file)
                    .replace("$success", &success_file);
                std::thread::spawn(|| {
                    info!("Executing command: {}", command);
                    let mut command = execute::shell(command);
                    let result = command.execute().ok().flatten();
                    info!("Command finished with: {:?}", result);
                });
            }
        }

        Ok((failed_file, success_file))
    }

    /// Load track, shazam, prepare output
    pub fn load_track(path: impl AsRef<Path>, config: &TaggerConfig) -> (Option<AudioFileInfo>, TaggingStatus) {
        let (info, _, out) = Self::load_track_with_shazam(path, config);
        (info, out)
    }

    /// Load track, shazam (preserving Shazam TrackMatch if recognized), prepare output
    pub fn load_track_with_shazam(
        path: impl AsRef<Path>,
        config: &TaggerConfig,
    ) -> (Option<AudioFileInfo>, Option<TrackMatch>, TaggingStatus) {
        // Output
        let mut out = TaggingStatus {
            status: TaggingState::Error,
            path: path.as_ref().to_owned(),
            accuracy: None,
            message: None,
            used_shazam: false,
            release_id: None,
            reason: None,
        };

        // Filename template
        let mut template = None;
        if config.parse_filename {
            if let Some(t) = &config.filename_template {
                template = AudioFileInfo::parse_template(&t);
            }
        }

        // Title cleanup regex
        let title_regex = config.title_regex.as_ref().map(|r| Regex::new(&r).ok()).flatten();
        let mut shazam_match: Option<TrackMatch> = None;

        // Load audio file info by shazam or tags (always fallback to tags/filename if Shazam fails)
        let mut info = if config.enable_shazam && config.force_shazam {
            match AudioFileInfo::shazam_with_match(&path) {
                Ok((i, m)) => {
                    out.used_shazam = true;
                    shazam_match = Some(m);
                    i
                }
                Err(shazam_err) => {
                    warn!(
                        "Shazam failed ({shazam_err}), falling back to file tags/filename: {:?}",
                        path.as_ref()
                    );
                    match AudioFileInfo::load_file(&path, template, title_regex) {
                        Ok(info) => info,
                        Err(_) => {
                            out.status = TaggingState::Skipped;
                            out.message = Some(format!("Error Shazaming file: {}", shazam_err));
                            return (None, None, out);
                        }
                    }
                }
            }
        } else {
            match AudioFileInfo::load_file(&path, template, title_regex) {
                Ok(info) => info,
                Err(e) => {
                    // Try shazam if enabled
                    if config.enable_shazam {
                        match AudioFileInfo::shazam_with_match(&path) {
                            Ok((info, m)) => {
                                out.used_shazam = true;
                                shazam_match = Some(m);
                                info
                            }
                            // Mark as failed
                            Err(e) => {
                                out.status = TaggingState::Skipped;
                                out.message = Some(format!("Error loading file: {}", e));
                                return (None, None, out);
                            }
                        }
                    } else {
                        out.status = TaggingState::Skipped;
                        warn!("Error loading file: {}", e);
                        out.message = Some(format!("Error loading file: {}", e));
                        return (None, None, out);
                    }
                }
            }
        };

        // Skip tagged
        if config.skip_tagged && info.tagged.at() {
            info!("Skipping (already tagged): {:?}", path.as_ref());
            out.status = TaggingState::Skipped;
            out.message = Some("Already tagged".to_string());
            return (None, None, out);
        }

        // Load duration for matching
        if config.match_duration {
            info.load_duration();
        }

        (Some(info), shazam_match, out)
    }

    /// Tag single track
    pub fn tag_track<T>(path: impl AsRef<Path>, tagger: &mut Box<T>, config: &TaggerConfig) -> TaggingStatus
    where
        T: AutotaggerSource + ?Sized,
    {
        Self::tag_track_for_platform(path, tagger, config, false)
    }

    fn tag_track_for_platform<T>(
        path: impl AsRef<Path>,
        tagger: &mut Box<T>,
        config: &TaggerConfig,
        is_shazam_platform: bool,
    ) -> TaggingStatus
    where
        T: AutotaggerSource + ?Sized,
    {
        info!("Tagging: {:?}", path.as_ref());
        // Load track (for the Shazam platform itself, allow untagged files directly without double-Shazaming)
        let (info, shazam_match, mut out) = if is_shazam_platform {
            let mut st = TaggingStatus {
                status: TaggingState::Error,
                path: path.as_ref().to_owned(),
                accuracy: None,
                message: None,
                release_id: None,
                reason: None,
                used_shazam: false,
            };
            let ext = path
                .as_ref()
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            match AudioFileInfo::load_file(&path, None, None) {
                Ok(i) => {
                    if config.skip_tagged && i.tagged.at() {
                        st.status = TaggingState::Skipped;
                        st.message = Some("Already tagged".to_string());
                        (None, None, st)
                    } else {
                        (Some(i), None, st)
                    }
                }
                Err(_) => match AudioFileFormat::from_extension(&ext) {
                    Some(format) => {
                        let i = AudioFileInfo {
                            title: None,
                            artists: vec![],
                            format,
                            path: path.as_ref().to_owned(),
                            isrc: None,
                            duration: None,
                            track_number: None,
                            tagged: FileTaggedStatus::Untagged,
                            tags: Default::default(),
                        };
                        (Some(i), None, st)
                    }
                    None => {
                        st.status = TaggingState::Skipped;
                        st.message = Some("Unsupported audio format".to_string());
                        (None, None, st)
                    }
                },
            }
        } else {
            Self::load_track_with_shazam(&path, config)
        };
        let info = match info {
            Some(info) => info,
            None => return out,
        };

        // Match track
        let result = tagger.match_track(&info, &config);
        let mut tracks = match result {
            Ok(o) => {
                if o.is_empty() {
                    if let Some(sm) = shazam_match {
                        vec![sm]
                    } else {
                        out.message = Some("No match!".to_owned());
                        return out;
                    }
                } else {
                    o
                }
            }
            // Failed matching track
            Err(e) => {
                if let Some(sm) = shazam_match {
                    warn!(
                        "Platform match failed ({}), falling back to Shazam metadata: {:?}",
                        e,
                        path.as_ref()
                    );
                    vec![sm]
                } else {
                    error!("Matching error: {} ({:?})", e, path.as_ref());
                    out.message = Some(format!("Error matching track: {}", e));
                    return out;
                }
            }
        };

        // Get & extend track
        MatchingUtils::sort_tracks(&mut tracks, config);
        let mut track = tracks.remove(0);
        drop(tracks);
        if is_shazam_platform || track.track.platform == "shazam" {
            out.used_shazam = true;
        } else {
            match tagger.extend_track(&mut track.track, config) {
                Ok(_) => {}
                Err(e) => warn!("Failed extending track: {e}"),
            }
        }

        // Save
        out.release_id = track.track.release_id.clone();
        out.reason = Some(track.reason);
        match track
            .track
            .merge_styles(&config.styles_options)
            .write_to_file(&info.path, &config)
        {
            Ok(_) => {
                out.accuracy = Some(track.accuracy);
                out.status = TaggingState::Ok;
            }
            Err(e) => {
                error!("Failed writing tags to file: {e}");
                out.message = Some(format!("Failed writing tags to file: {}", e));
            }
        }

        out
    }

    // Tag all files with threads specified in config
    pub fn tag_batch(
        files: &Vec<PathBuf>,
        tagger: &mut Box<dyn AutotaggerSourceBuilder + Send + Sync>,
        config: &TaggerConfig,
        threads: u16,
        stop: &waxlab_tag::StopToken,
    ) -> Option<Receiver<TaggingStatus>> {
        info!("Starting tagging: {} files, {} threads!", files.len(), threads);
        let (tx, rx) = unbounded();
        let (file_tx, file_rx): (Sender<PathBuf>, Receiver<PathBuf>) = unbounded();
        let (finished_tx, finished_rx) = unbounded();

        // Album tagging
        let album_tagging = Arc::new(Mutex::new(AlbumTagContext::new()));
        if config.album_tagging {
            album_tagging
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .init(files);
        }

        let is_shazam_platform = tagger.info().id == "shazam";
        let mut ok_sources = 0;
        for _ in 0..threads {
            let tx = tx.clone();
            let file_rx = file_rx.clone();
            let config = config.clone();
            let finished_tx = finished_tx.clone();
            let album_tagging = album_tagging.clone();
            let stop = stop.clone();
            let mut source = match tagger.get_source(&config) {
                Ok(s) => s,
                Err(e) => {
                    warn!("Failed creating AT source! {e}");
                    continue;
                }
            };
            ok_sources += 1;
            std::thread::spawn(move || {
                while let Ok(f) = file_rx.recv() {
                    // Stop tagging
                    if stop.is_stopped() {
                        break;
                    }

                    // Check if not marked for album tagging
                    if album_tagging
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .is_marked(&f)
                    {
                        continue;
                    }

                    // Tag
                    let res = Tagger::tag_track_for_platform(&f, &mut source, &config, is_shazam_platform);
                    if config.album_tagging {
                        album_tagging
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .process(&res, &config);
                    }
                    tx.send(res).ok();
                }
                finished_tx.send(0u8).ok();
            });
        }

        // Spawn album tag thread
        if config.album_tagging {
            let config = config.clone();
            match tagger.get_source(&config) {
                Ok(mut source) => {
                    std::thread::spawn(move || {
                        // Wait for all threads to finish
                        for _ in finished_rx.into_iter() {}

                        // Check all album statuses
                        let album_tagging = album_tagging.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        for (path, stats) in &album_tagging.folders {
                            if !stats.marked {
                                continue;
                            }

                            // Tag
                            let Some(album_id) = stats.get_album_id() else {
                                continue;
                            };
                            match Self::tag_album(path, &album_id, &mut source, &config) {
                                Ok(statuses) => {
                                    for status in statuses {
                                        tx.send(status).ok();
                                    }
                                }
                                Err(e) => error!("Album tagging failed: {e}, path: {}", path.display()),
                            }
                        }
                    });
                }
                Err(e) => error!("Failed to get source for album tagging, album tagging will be disabled! {e}"),
            }
        }

        if ok_sources == 0 {
            error!("All AT sources failed to create!");
            return None;
        }
        // Send files
        for f in files {
            file_tx.send(f.to_owned()).ok();
        }
        Some(rx)
    }

    /// Tag an album by ID
    pub fn tag_album(
        path: impl AsRef<Path>,
        release_id: &str,
        source: &mut Box<dyn AutotaggerSource>,
        config: &TaggerConfig,
    ) -> Result<Vec<TaggingStatus>, Error> {
        info!("Album tagging release: {release_id} in {}", path.as_ref().display());

        // Change strictness since we're working in context of album, and just care about most likely match
        let mut config = config.clone();
        config.strictness = 0.0;
        config.match_duration = false;
        config.match_by_id = true;
        config.enable_shazam = false;
        config.force_shazam = false;

        // Get album
        let album = source
            .get_album(&release_id, &config)?
            .ok_or(anyhow!("Album with id: {release_id} not found"))?;
        if album.tracks.is_empty() {
            return Err(anyhow!("Album {release_id} has no tracks!"));
        }

        let mut statuses = vec![];

        // Load files
        let files = std::fs::read_dir(&path)?
            .filter_map(|e| e.ok())
            .map(|f| f.path())
            .collect::<Vec<_>>();
        for file in files {
            let (info, mut status) = Self::load_track(&file, &config);
            let info = match info {
                Some(i) => i,
                None => {
                    warn!("Failed to load track info for file: {}", file.display());
                    continue;
                }
            };

            // Find closest match
            let mut tracks = MatchingUtils::match_track(&info, &album.tracks, &config, false);
            MatchingUtils::sort_tracks(&mut tracks, &config);
            let track = tracks.remove(0);

            // TODO: Extend track if needed (?)
            if let Err(e) = track
                .track
                .merge_styles(&config.styles_options)
                .write_to_file(&info.path, &config)
            {
                status.status = TaggingState::Error;
                error!("Album tag writing tags failed: {e} ({})", file.display());
            } else {
                status.status = TaggingState::Ok;
            }

            // Save status
            status.accuracy = Some(1.0);
            status.reason = Some(MatchReason::Album);
            statuses.push(status);
        }

        Ok(statuses)
    }

    /// Move file to target dir if enabled
    fn move_file(source: impl AsRef<Path>, target: impl AsRef<Path>) -> Result<PathBuf, Error> {
        // Generate path
        let target_dir = Path::new(target.as_ref());
        let filename = Path::new(source.as_ref())
            .file_name()
            .ok_or(anyhow!("No file name: {:?}", source.as_ref()))?;
        waxlab_fs::create_dir_all(waxlab_fs::real(), target_dir).ok();
        let target = Path::new(&target_dir).join(filename);
        // Existing target: left alone (unchanged behavior). Otherwise rename, or across drives
        // copy -> verify -> flush -> remove the source last (waxlab-fs)
        waxlab_fs::move_(waxlab_fs::real(), source.as_ref(), &target, waxlab_fs::Conflict::Skip)?;
        Ok(target)
    }
}

/// When AT finishes this will contain some extra data
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TaggerFinishedData {
    pub failed_file: String,
    pub success_file: String,
}
