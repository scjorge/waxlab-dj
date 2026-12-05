//! Dates coming from tags or platforms are not always valid calendar dates.
use std::path::PathBuf;
use std::process::Command;
use waxlab_tag::{Tag, TagDate};

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wl_tag_dates_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// R-033: writing a date whose day does not exist (2023-02-31, as read from an existing tag)
/// panicked in the M4A writer (`NaiveDate::from_ymd_opt(..).unwrap()`), taking the tag save down
#[test]
fn r033_an_impossible_date_never_panics_and_keeps_the_year() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("r033_an_impossible_date_never_panics_and_keeps_the_year") else {
        return;
    };
    let dir = tmpdir("r033");
    let cases: &[(&str, &[&str])] = &[
        ("m4a", &["-c:a", "aac", "-b:a", "128k"]),
        ("mp3", &["-c:a", "libmp3lame", "-b:a", "128k"]),
        ("flac", &["-c:a", "flac"]),
    ];
    for (ext, codec) in cases {
        let p = dir.join(format!("track.{ext}"));
        let st = Command::new(ff)
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1",
            ])
            .args(*codec)
            .arg(&p)
            .status()
            .unwrap();
        if !st.success() {
            eprintln!("encoder for {ext} unavailable, skipping");
            continue;
        }
        let mut tag = Tag::load_file(&p, true).unwrap();
        let date = TagDate {
            year: 2023,
            month: Some(2),
            day: Some(31),
        };
        tag.tag_mut().set_date(&date, true);
        tag.tag_mut().save_file(&p).unwrap();
        let back = Tag::load_file(&p, false).unwrap();
        let read = back
            .tag()
            .get_date()
            .unwrap_or_else(|| panic!("{ext}: no date written"));
        assert_eq!(read.year, 2023, "{ext}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
