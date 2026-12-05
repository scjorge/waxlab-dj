//! Renamer use case: rename job events, library updates, Stop, preview, unsafe templates.
//! Naming rules themselves are tested in `waxlab-renamer`.

use std::fs;
use waxlab_app::renamer;
use waxlab_app::testing::TestApp;
use waxlab_renamer::RenamerConfig;
use waxlab_test_support::{list_names, Fixture, Format, TestDir};

fn tagged(d: &TestDir, name: &str, artist: &str, title: &str) -> Option<std::path::PathBuf> {
    Fixture::new(Format::Flac)
        .name(name)
        .tag("artist", artist)
        .tag("title", title)
        .write(d.path())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn renames_from_tags_and_tells_the_library() {
    let d = TestDir::new("app_ren");
    let Some(_) = tagged(&d, "x1.flac", "Artist A", "Song One") else {
        return;
    };
    tagged(&d, "x2.flac", "Artist B", "Song Two");
    let app = TestApp::new();
    let config = RenamerConfig::default_with_paths(d.path(), "%artist% - %title%");
    renamer::start(&app.ctx, config, None).await.unwrap();

    assert_eq!(
        list_names(d.path()),
        ["Artist A - Song One.flac", "Artist B - Song Two.flac"]
    );
    let actions = app.events.actions();
    assert!(actions.contains(&"renamerStart".to_string()), "{actions:?}");
    let done = &app.events.of("renamerDone")[0];
    assert_eq!(done["stopped"], false);
    assert_eq!(done["results"].as_array().unwrap().len(), 2);
    let calls = app.library.calls();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|c| c.ends_with("keep=false")), "{calls:?}");
}

// One thread: the spawned job can't run (and finish) before `stop`, so the Stop really comes first
#[tokio::test(flavor = "current_thread")]
async fn stop_before_start_renames_nothing() {
    let d = TestDir::new("app_ren_stop");
    let Some(_) = tagged(&d, "x1.flac", "A", "B") else {
        return;
    };
    let app = TestApp::new();
    let h = renamer::start(
        &app.ctx,
        RenamerConfig::default_with_paths(d.path(), "%artist% - %title%"),
        None,
    );
    renamer::stop(&app.ctx);
    h.await.unwrap();
    assert_eq!(list_names(d.path()), ["x1.flac"]);
    assert_eq!(app.events.of("renamerDone")[0]["stopped"], true);
    assert!(app.library.calls().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_template_without_tags_fails_instead_of_renaming() {
    // R-007: missing tags must not turn "x1.flac" into " - .flac"
    let d = TestDir::new("app_ren_empty");
    let Some(f) = Fixture::new(Format::Flac).name("x1.flac").write(d.path()) else {
        return;
    };
    let app = TestApp::new();
    renamer::start(
        &app.ctx,
        RenamerConfig::default_with_paths(d.path(), "%artist% - %title%"),
        None,
    )
    .await
    .unwrap();
    assert!(f.exists());
    let results = app.events.of("renamerDone")[0]["results"].clone();
    assert_eq!(results[0]["state"], "failed", "{results}");
    assert!(app.library.calls().is_empty());
}

#[test]
fn preview_shows_at_most_three_names_and_changes_nothing() {
    let d = TestDir::new("app_ren_preview");
    for i in 1..=4 {
        if tagged(&d, &format!("x{i}.flac"), "A", &format!("T{i}")).is_none() {
            return;
        }
    }
    let before = list_names(d.path());
    let names = renamer::preview(&RenamerConfig::default_with_paths(d.path(), "%artist% - %title%"), None);
    assert_eq!(names.len(), 3);
    assert!(names.iter().all(|(_, to)| to.to_string_lossy().contains("A - T")));
    assert_eq!(list_names(d.path()), before);
    let _ = fs::metadata(d.path());
}

#[test]
fn syntax_help_answers_for_any_template() {
    assert!(renamer::highlight("%artist% - %title%").contains("artist"));
    let ac = renamer::autocomplete("%ar");
    assert!(ac["suggestions"].as_array().is_some_and(|s| !s.is_empty()), "{ac}");
    assert!(ac["offset"].is_number());
    renamer::highlight("");
    renamer::autocomplete("%%{{");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r030_plan_preview_and_rename_follow_an_m3u_playlist_or_a_file_list() {
    let d = TestDir::new("app_ren_m3u");
    let Some(a) = tagged(&d, "a.flac", "A", "One") else {
        return;
    };
    let b = tagged(&d, "b.flac", "B", "Two").unwrap();
    tagged(&d, "c.flac", "C", "Three").unwrap();
    let list = d.join("set.m3u");
    fs::write(&list, "#EXTM3U\na.flac\nb.flac\n").unwrap();
    let before = list_names(d.path());

    // The CLI preview: every file of the folder, or of the playlist, renamed nowhere
    let folder = renamer::plan(&RenamerConfig::default_with_paths(d.path(), "%artist% - %title%")).unwrap();
    assert_eq!(folder.len(), 3);
    let playlist = renamer::plan(&RenamerConfig::default_with_paths(&list, "%artist% - %title%")).unwrap();
    let mut to: Vec<_> = playlist
        .iter()
        .map(|(_, t)| t.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    to.sort();
    assert_eq!(to, ["A - One.flac", "B - Two.flac"]);
    assert!(
        playlist.iter().all(|(from, to)| from.parent() == to.parent()),
        "{playlist:?}"
    );
    let picked = renamer::preview(
        &RenamerConfig::default_with_paths(d.path(), "%title%"),
        Some(vec![b.clone()]),
    );
    assert_eq!(picked.len(), 1);
    assert_eq!(picked[0].0, b);
    let from_m3u = renamer::preview(&RenamerConfig::default_with_paths(&list, "%title%"), None);
    assert_eq!(from_m3u.len(), 2);
    assert_eq!(list_names(d.path()), before, "plan and preview change nothing");

    // A rename over the playlist renames only its files, each in its own folder (R-030: the
    // new names were inside the playlist file, "set.m3u/A - One.flac", and nothing was renamed)
    let app = TestApp::new();
    renamer::start(
        &app.ctx,
        RenamerConfig::default_with_paths(&list, "%artist% - %title%"),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        list_names(d.path()),
        ["A - One.flac", "B - Two.flac", "c.flac", "set.m3u"],
        "{:?}",
        app.events.events()
    );
    assert!(!a.exists());
}
