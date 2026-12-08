//! Autotag use case (task 3.15): the run's events, library notifications for tagged files, and the
//! platform list / repository replies. A real run writes its result playlists to the app data
//! folder: tests use a temporary one (`WAXLAB_DATA_DIR`) and take a lock (the stop signal is
//! process-wide).

use crossbeam_channel::unbounded;
use serde_json::json;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use waxlab_app::autotag::{self, TaggerConfigs};
use waxlab_app::testing::TestApp;
use waxlab_app::tooljobs::{ItemQuery, JobLog, ToolJobStatus, ToolJobs, ToolKind};
use waxlab_autotag::{TaggerFinishedData, TaggingState, TaggingStatus, TaggingStatusWrap};
use waxlab_tag::StopToken;
use waxlab_tagger::TaggerConfig;
use waxlab_test_support::TestDir;

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("autotag_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn status(path: &str, state: TaggingState) -> TaggingStatusWrap {
    TaggingStatusWrap {
        status: TaggingStatus {
            status: state,
            path: PathBuf::from(path),
            message: None,
            accuracy: None,
            used_shazam: false,
            release_id: None,
            reason: None,
        },
        platform: "Test".into(),
        progress: 0.5,
    }
}

#[test]
fn report_forwards_progress_and_tells_the_library_only_about_tagged_files() {
    let d = TestDir::new("autotag_report");
    let mut app = TestApp::new();
    app.ctx.tool_jobs = Arc::new(ToolJobs::at(d.path()));
    let (tx, rx) = unbounded();
    let finished = Arc::new(Mutex::new(Some(TaggerFinishedData {
        failed_file: "f.m3u".into(),
        success_file: "s.m3u".into(),
    })));
    let log = JobLog::begin(&app.ctx.tool_jobs, ToolKind::Autotag, &());
    let job_id = log.job_id().unwrap().to_string();
    let run = autotag::report(
        &app.ctx,
        ("autoTagger", 3),
        Some("/music".into()),
        rx,
        finished,
        (log, StopToken::default()),
    );
    tx.send(status("/music/a.mp3", TaggingState::Ok)).unwrap();
    tx.send(status("/music/b.mp3", TaggingState::Error)).unwrap();
    tx.send(status("/music/c.mp3", TaggingState::Skipped)).unwrap();
    drop(tx);
    run.join().unwrap();

    assert_eq!(
        app.events.actions(),
        [
            "startTagging",
            "taggingProgress",
            "taggingProgress",
            "taggingProgress",
            "taggingDone"
        ]
    );
    let ev = app.events.events();
    assert_eq!(
        ev[0],
        json!({ "action": "startTagging", "files": 3, "type": "autoTagger" })
    );
    assert_eq!(ev[1]["status"]["status"]["path"], "/music/a.mp3");
    assert_eq!(ev[4]["path"], "/music");
    assert_eq!(ev[4]["data"]["successFile"], "s.m3u");
    let a = PathBuf::from("/music/a.mp3");
    assert_eq!(app.library.calls(), [format!("tags {}", a.display())]);

    // The job log: one row per status; b.mp3 does not exist, so it is "not found"
    let job = app.ctx.tool_jobs.with(|s| s.job(&job_id)).flatten().unwrap();
    assert_eq!(job.status, ToolJobStatus::CompletedWithErrors);
    assert_eq!((job.done, job.missing, job.skipped), (1, 1, 1));
    let rows = app
        .ctx
        .tool_jobs
        .with(|s| {
            s.items_page(
                &job_id,
                &ItemQuery {
                    limit: 10,
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(rows[0].message.as_deref(), Some("Test"), "the platform tried");
}

#[test]
fn autotagger_run_over_a_folder_starts_and_finishes() {
    let _g = isolated();
    let d = TestDir::new("autotag_run");
    let song = d.join("a.mp3");
    std::fs::write(&song, b"not really audio").unwrap();
    let app = TestApp::new();
    let mut config = TaggerConfig::default();
    config.platforms = vec![];
    config.path = Some(d.path().to_path_buf());
    let run = autotag::start(&app.ctx, TaggerConfigs::AutoTagger(config), None).unwrap();
    run.join().unwrap();

    let ev = app.events.events();
    assert_eq!(
        ev[0],
        json!({ "action": "startTagging", "files": 1, "type": "autoTagger" })
    );
    let done = app.events.of("taggingDone");
    assert_eq!(done.len(), 1);
    assert_eq!(done[0]["path"], json!(d.path()));
    assert_eq!(
        std::fs::read(&song).unwrap(),
        b"not really audio",
        "no platform: file untouched"
    );
    assert!(app.library.calls().is_empty());
}

#[test]
fn the_removed_audio_features_tagger_is_refused() {
    // Spotify shut its Audio Features API down and the tagger went away: an old request is a
    // clear parse error, never a run
    let cfg = json!({ "type": "audioFeatures", "path": "/music" });
    assert!(serde_json::from_value::<TaggerConfigs>(cfg).is_err());
}

#[test]
fn tagger_configs_parse_by_type() {
    let mut cfg = serde_json::to_value(TaggerConfig::default()).unwrap();
    cfg["type"] = json!("autoTagger");
    assert!(matches!(
        serde_json::from_value::<TaggerConfigs>(cfg).unwrap(),
        TaggerConfigs::AutoTagger(_)
    ));
}

#[test]
fn platforms_config_callback_and_install() {
    let _g = isolated();
    let p = autotag::platforms();
    assert_eq!(p["action"], "loadPlatforms");
    assert!(!p["platforms"].as_array().unwrap().is_empty());
    assert!(autotag::config_callback("no-such-platform", "x", json!({})).is_none());
    // Custom platforms are disabled in this build: an error reply, nothing installed
    let i = autotag::install_platform("x", "1.0", false);
    assert_eq!(i["action"], "installPlatform");
    assert_eq!(i["status"], "error");
    assert_eq!(autotag::spotify_authorized_reply(false)["value"], false);
}

/// Bug: with overwrite on, a platform that had no title, artist or URL wrote them anyway, so an
/// empty artist list erased the file's artist and an empty URL left a blank `WWWAUDIOFILE`. A
/// field is written only when the platform has a value for it, on every tag family.
#[test]
fn a_field_the_platform_lacks_keeps_the_files_value() {
    use waxlab_autotag::TrackImpl;
    use waxlab_tag::{Field, Tag};
    use waxlab_tagger::{SupportedTag, Track};
    use waxlab_test_support::{Fixture, Format};

    let d = TestDir::new("autotag_empty_fields");
    let config = TaggerConfig {
        overwrite: true,
        tags: vec![
            SupportedTag::Title,
            SupportedTag::Artist,
            SupportedTag::URL,
            SupportedTag::Genre,
        ],
        ..Default::default()
    };
    // Only a genre: no title, artist or URL
    let track = Track {
        platform: "test".into(),
        genres: vec!["House".into()],
        ..Default::default()
    };
    for format in [Format::Mp3, Format::Flac, Format::M4a, Format::Ogg] {
        let Some(path) = Fixture::new(format)
            .tag("title", "Kept Title")
            .tag("artist", "Kept Artist")
            .write(d.path())
        else {
            return;
        };
        track.write_to_file(&path, &config).unwrap();
        let tag = Tag::load_file(&path, false).unwrap();
        let tag = tag.tag();
        assert_eq!(
            tag.get_field(Field::Title),
            Some(vec!["Kept Title".to_string()]),
            "{format:?}"
        );
        assert_eq!(
            tag.get_field(Field::Artist),
            Some(vec!["Kept Artist".to_string()]),
            "{format:?}"
        );
        assert_eq!(
            tag.get_field(Field::Genre),
            Some(vec!["House".to_string()]),
            "{format:?}"
        );
        assert!(tag.get_raw("WWWAUDIOFILE").is_none(), "{format:?}");
        std::fs::remove_file(&path).unwrap();
    }
}
