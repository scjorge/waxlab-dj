//! The CLI runs the same use cases as the GUI (task 3.21): renamer preview / rename and a loudness
//! dry run over generated audio. HOME and the app data folder are temporary; skipped without
//! ffmpeg (the fixtures need it).

use std::path::Path;
use std::process::{Command, Output};
use waxlab_test_support::{list_names, Fixture, Format, TestDir};

fn cli(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_waxlab-dj-cli"))
        .args(args)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("WAXLAB_DATA_DIR", home.join("data"))
        .output()
        .expect("run the CLI")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn renamer_preview_changes_nothing_then_rename_moves_the_files() {
    let d = TestDir::new("cli_renamer");
    let music = d.join("music");
    std::fs::create_dir(&music).unwrap();
    let Some(_) = Fixture::new(Format::Mp3).name("a.mp3").write(&music) else {
        return;
    };
    Fixture::new(Format::Mp3).name("b.mp3").write(&music).unwrap();
    let path = music.to_string_lossy().to_string();

    let o = cli(d.path(), &["renamer", "-p", &path, "-t", "%filename% (x)", "--preview"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("a (x).mp3"), "{}", text(&o));
    assert_eq!(list_names(&music), ["a.mp3", "b.mp3"], "preview renames nothing");

    let o = cli(d.path(), &["renamer", "-p", &path, "-t", "%filename% (x)"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        text(&o).contains("Renamed 2 files (0 skipped, 0 failed)"),
        "{}",
        text(&o)
    );
    assert_eq!(list_names(&music), ["a (x).mp3", "b (x).mp3"]);
}

#[test]
fn loudness_dry_run_reports_and_writes_nothing() {
    let d = TestDir::new("cli_loudness");
    let music = d.join("music");
    std::fs::create_dir(&music).unwrap();
    let Some(f) = Fixture::new(Format::Flac).seconds(2.0).write(&music) else {
        return;
    };
    let before = std::fs::read(&f).unwrap();
    let o = cli(d.path(), &["loudness", "-p", &music.to_string_lossy(), "--dry-run"]);
    assert!(o.status.success(), "{}", text(&o));
    let out = text(&o);
    assert!(out.contains("Analyzing loudness of 1 files"), "{out}");
    assert!(out.contains("LUFS"), "{out}");
    assert_eq!(std::fs::read(&f).unwrap(), before, "a dry run never writes");
}
