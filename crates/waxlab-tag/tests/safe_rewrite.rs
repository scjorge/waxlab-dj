//! Tag writes must never leave a half-written file and must not alter the audio stream.
use std::path::{Path, PathBuf};
use std::process::Command;
use waxlab_tag::{Field, Tag};

fn ffmpeg(test: &str) -> Option<&'static str> {
    waxlab_shared::sys::ffmpeg_for_test(test)
}

fn pcm_md5(ff: &str, p: &Path) -> String {
    let out = Command::new(ff)
        .args(["-v", "error", "-i"])
        .arg(p)
        .args(["-map", "0:a", "-f", "md5", "-"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "ffmpeg decode failed for {p:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wl_safe_rewrite_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn tag_save_is_atomic_and_preserves_audio() {
    let Some(ff) = ffmpeg("tag_save_is_atomic_and_preserves_audio") else {
        return;
    };
    let dir = tmpdir("main");
    let cases: &[(&str, &[&str])] = &[
        ("mp3", &["-c:a", "libmp3lame", "-b:a", "128k"]),
        ("flac", &["-c:a", "flac"]),
        ("m4a", &["-c:a", "aac", "-b:a", "128k"]),
        ("wav", &["-c:a", "pcm_s16le"]),
        ("aiff", &["-c:a", "pcm_s16be"]),
        ("opus", &["-c:a", "libopus"]),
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
                "sine=frequency=440:duration=5",
            ])
            .args(*codec)
            .arg(&p)
            .status()
            .unwrap();
        if !st.success() {
            eprintln!("encoder for {ext} unavailable, skipping");
            continue;
        }
        let before = pcm_md5(ff, &p);

        // A symlink pointing at the file must keep being a symlink
        let link = dir.join(format!("link.{ext}"));
        #[cfg(unix)]
        std::os::unix::fs::symlink(&p, &link).unwrap();

        for round in 0..3 {
            let title = format!("Título {ext} {round} ✓");
            let target = if cfg!(unix) && round == 1 { &link } else { &p };
            let mut tag = Tag::load_file(target, true).unwrap();
            tag.tag_mut().set_field(Field::Title, vec![title.clone()], true);
            tag.tag_mut().set_rating(4, true);
            tag.tag_mut().save_file(target).unwrap();

            let t2 = Tag::load_file(&p, false).unwrap();
            assert_eq!(
                t2.tag().get_field(Field::Title).unwrap_or_default().first().cloned(),
                Some(title),
                "{ext}"
            );
            assert_eq!(pcm_md5(ff, &p), before, "audio changed for {ext}");
        }
        #[cfg(unix)]
        assert!(
            std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(),
            "{ext} symlink replaced"
        );
    }
    let leftovers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .filter(|e| waxlab_tag::is_safe_rewrite_temp(&e.file_name().to_string_lossy()))
        .collect();
    assert!(leftovers.is_empty(), "temp files left behind: {leftovers:?}");

    // Serato/WaxLab cue writer goes through the same path
    let mp3 = dir.join("track.mp3");
    let before = pcm_md5(ff, &mp3);
    let cues = waxlab_tag::serato::read_track_cues(&mp3).unwrap_or_default();
    waxlab_tag::serato::write_track_cues(&mp3, &cues).unwrap();
    assert_eq!(pcm_md5(ff, &mp3), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn failed_write_leaves_original_untouched() {
    let dir = tmpdir("fail");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("x.mp3");
    std::fs::write(&p, b"ORIGINAL-CONTENT").unwrap();
    let r = waxlab_tag::safe_rewrite(&p, |tmp| {
        std::fs::write(tmp, b"HALF")?; // simulate a crash mid-write
        Err(anyhow::anyhow!("boom"))
    });
    assert!(r.is_err());
    assert_eq!(std::fs::read(&p).unwrap(), b"ORIGINAL-CONTENT");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "temp file not cleaned");
    let _ = std::fs::remove_dir_all(&dir);
}
