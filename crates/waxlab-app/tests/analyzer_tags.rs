//! Analyzer tag writing against the installed ffmpeg. A9: with "overwrite BPM" off, a BPM the file
//! already had stays, and a file whose tags would not change is not rewritten.

use std::path::{Path, PathBuf};
use waxlab_app::analyzer::{analyze_file, AnalyzerConfig};
use waxlab_tag::{Field, Tag};
use waxlab_test_support::TestDir;

/// 20 s of a kick on every half second (120 BPM), tagged BPM 100
fn kick_loop_tagged_100(dir: &Path) -> PathBuf {
    let p = dir.join("loop.mp3");
    let ok = std::process::Command::new(waxlab_media::ffmpeg().expect("ffmpeg"))
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg("aevalsrc=0.9*sin(2*PI*55*t)*exp(-30*mod(t\\,0.5)):s=44100:d=20")
        .arg(&p)
        .status()
        .expect("ffmpeg runs")
        .success();
    assert!(ok);
    let mut tag = Tag::load_file(&p, true).expect("tag");
    tag.tag_mut().set_field(Field::BPM, vec!["100".to_string()], true);
    tag.tag_mut().save_file(&p).expect("save");
    p
}

fn config(path: &Path) -> AnalyzerConfig {
    serde_json::from_value(serde_json::json!({
        "path": path,
        "analyzeBpm": true,
        "analyzeKey": false,
        "overwriteBpm": false,
        "analyzeSimilarity": false,
        "useDiscogsEffnet": false,
    }))
    .expect("config")
}

#[test]
fn a9_existing_bpm_is_kept_and_the_file_is_not_rewritten() {
    if waxlab_media::ffmpeg_for_test("a9_existing_bpm_is_kept_and_the_file_is_not_rewritten").is_none() {
        return;
    }
    let data = TestDir::new("wl-a9-data");
    std::env::set_var("WAXLAB_DATA_DIR", data.path());
    let dir = TestDir::new("wl-a9");
    let file = kick_loop_tagged_100(dir.path());
    let before = std::fs::read(&file).expect("read");

    let res = analyze_file(&file, &config(&file));

    assert_eq!(res.error, None);
    assert_eq!(res.bpm, Some(120.0), "the loop is detected");
    assert_eq!(res.state, "analyzed", "nothing was written");
    assert_eq!(std::fs::read(&file).expect("read"), before, "the file is untouched");
    let tag = Tag::load_file(&file, false).expect("tag");
    assert_eq!(tag.tag().get_field(Field::BPM), Some(vec!["100".to_string()]));
}
