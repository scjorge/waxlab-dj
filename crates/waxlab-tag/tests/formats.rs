//! Every tag the app writes, in every format: written, read back, and the audio left playable.
//! Tag writes go into the user's own music files, so a field lost, mixed up with another or a
//! file left unreadable is a lost file for the user. Audio is generated with ffmpeg.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use waxlab_tag::{CoverType, Field, Lyrics, LyricsLine, Tag, TagChanges, TagDate};

/// A folder of its own for one test, removed at the end
struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("wl_tag_formats_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Every format the tag editor writes, with an encoder for one second of audio
const FORMATS: &[(&str, &[&str])] = &[
    ("mp3", &["-c:a", "libmp3lame", "-b:a", "128k"]),
    ("m4a", &["-c:a", "aac", "-b:a", "128k"]),
    ("flac", &["-c:a", "flac"]),
    // ffmpeg's own encoders (every build has them; libvorbis is not always there)
    ("ogg", &["-c:a", "vorbis", "-strict", "-2", "-ac", "2"]),
    ("opus", &["-c:a", "opus", "-strict", "-2", "-ar", "48000", "-ac", "2"]),
    ("aiff", &["-c:a", "pcm_s16be"]),
    ("wav", &["-c:a", "pcm_s16le"]),
];

fn ffmpeg(ff: &str, args: &[&str], out: &Path) {
    let st = Command::new(ff)
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(out)
        .status()
        .unwrap();
    assert!(st.success(), "ffmpeg failed for {out:?}");
}

fn audio(ff: &str, dir: &Path, ext: &str, codec: &[&str]) -> PathBuf {
    let p = dir.join(format!("track.{ext}"));
    let mut args = vec!["-f", "lavfi", "-i", "sine=frequency=440:duration=1"];
    args.extend_from_slice(codec);
    ffmpeg(ff, &args, &p);
    p
}

fn cover(ff: &str, dir: &Path) -> Vec<u8> {
    let p = dir.join("cover.png");
    ffmpeg(ff, &["-f", "lavfi", "-i", "color=red:s=8x8", "-frames:v", "1"], &p);
    std::fs::read(&p).unwrap()
}

fn line(text: &str, secs: u64) -> LyricsLine {
    LyricsLine {
        text: text.into(),
        start: Some(Duration::from_secs(secs)),
        end: None,
        parts: vec![],
    }
}

const FIELDS: &[(Field, &str)] = &[
    (Field::Title, "A Title"),
    (Field::Album, "An Album"),
    (Field::AlbumArtist, "An Album Artist"),
    (Field::Key, "8A"),
    (Field::BPM, "128"),
    (Field::Style, "Deep House"),
    (Field::Label, "A Label"),
    (Field::ISRC, "USRC17607839"),
    (Field::CatalogNumber, "CAT-001"),
    (Field::Version, "Extended Mix"),
    (Field::Remixer, "A Remixer"),
    (Field::Mood, "Happy"),
];

#[test]
fn every_tag_is_written_read_back_and_the_audio_stays_playable() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("every_tag_is_written_read_back_and_the_audio_stays_playable") else {
        return;
    };
    let d = Dir::new("all");
    let art = cover(ff, &d.0);
    let mut problems = vec![];
    for (ext, codec) in FORMATS {
        let p = audio(ff, &d.0, ext, codec);
        let before = waxlab_tag::read_audio_properties(&p);

        let mut tag = Tag::load_file(&p, true).unwrap();
        let t = tag.tag_mut();
        t.set_separator(", ");
        for (field, value) in FIELDS {
            t.set_field(field.clone(), vec![value.to_string()], true);
        }
        t.set_field(Field::Artist, vec!["One".into(), "Two".into()], true);
        t.set_field(Field::Genre, vec!["House".into()], true);
        t.set_date(
            &TagDate {
                year: 2021,
                month: Some(6),
                day: Some(15),
            },
            true,
        );
        t.set_publish_date(
            &TagDate {
                year: 2022,
                month: None,
                day: None,
            },
            true,
        );
        t.set_rating(4, true);
        t.set_track_number("3", Some(12), true);
        t.set_art(CoverType::CoverFront, "image/png", Some("front"), art.clone());
        t.set_raw("WAXLAB_TEST", vec!["custom".into()], true);
        t.set_explicit(true);
        let lyrics = Lyrics {
            paragraphs: vec![vec![line("first line", 1), line("second line", 2)]],
            language: "eng".into(),
        };
        t.set_lyrics(&lyrics, false, true);
        t.set_lyrics(&lyrics, true, true);
        t.save_file(&p).unwrap_or_else(|e| panic!("{ext}: save failed: {e}"));

        let back = Tag::load_file(&p, false).unwrap_or_else(|e| panic!("{ext}: reload failed: {e}"));
        let t = back.tag();
        let mut check = |what: &str, ok: bool, got: String| {
            if !ok {
                problems.push(format!("{ext}: {what} read back as {got}"));
            }
        };
        for (field, value) in FIELDS {
            let got = t.get_field(field.clone()).unwrap_or_default().join("|");
            check(&format!("{field:?}"), got.contains(value), got.clone());
        }
        let artists = t.get_field(Field::Artist).unwrap_or_default().join("|");
        check(
            "Artist",
            artists.contains("One") && artists.contains("Two"),
            artists.clone(),
        );
        let date = t.get_date();
        check(
            "date",
            date.as_ref().is_some_and(|d| d.year == 2021),
            format!("{:?}", date.map(|d| (d.year, d.month, d.day))),
        );
        check("rating", t.get_rating() == Some(4), format!("{:?}", t.get_rating()));
        let pics = t.get_art();
        check(
            "cover",
            t.has_art() && pics.iter().any(|p| p.data == art),
            format!("{} pictures", pics.len()),
        );
        let raw = t.get_raw("WAXLAB_TEST").unwrap_or_default().join("|");
        check("raw field", raw == "custom", raw);
        check("all tags", !t.all_tags().is_empty(), "nothing".into());

        // The audio is the same length and still decodes
        let after = waxlab_tag::read_audio_properties(&p);
        check(
            "duration",
            after.duration_ms.is_some() && after.duration_ms == before.duration_ms,
            format!("{:?} (was {:?})", after.duration_ms, before.duration_ms),
        );
        let decoded = Command::new(ff)
            .args(["-v", "error", "-i"])
            .arg(&p)
            .args(["-f", "null", "-"])
            .output()
            .unwrap();
        check(
            "decoding",
            decoded.status.success() && decoded.stderr.is_empty(),
            String::from_utf8_lossy(&decoded.stderr).into_owned(),
        );

        // Removing: the cover and the custom field go, the rest stays
        let mut tag = Tag::load_file(&p, false).unwrap();
        tag.tag_mut().remove_art(CoverType::CoverFront);
        tag.tag_mut().remove_raw("WAXLAB_TEST");
        tag.tag_mut().save_file(&p).unwrap();
        let back = Tag::load_file(&p, false).unwrap();
        check("cover removed", !back.tag().has_art(), "still there".into());
        check(
            "raw removed",
            back.tag().get_raw("WAXLAB_TEST").is_none(),
            "still there".into(),
        );
        let title = back.tag().get_field(Field::Title).unwrap_or_default().join("|");
        check("title kept", title == "A Title", title);
    }
    let left: Vec<_> = std::fs::read_dir(&d.0)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with("track.") && n != "cover.png")
        .collect();
    assert!(left.is_empty(), "temporaries left: {left:?}");
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn the_tag_editor_changes_are_committed_in_every_format() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("the_tag_editor_changes_are_committed_in_every_format") else {
        return;
    };
    let d = Dir::new("commit");
    let art = cover(ff, &d.0);
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(&art);
    for (ext, codec) in FORMATS {
        let p = audio(ff, &d.0, ext, codec);
        let changes = |list: serde_json::Value| -> TagChanges {
            serde_json::from_value(serde_json::json!({
                "changes": list,
                "path": p,
                "separators": { "id3": ", ", "vorbis": null, "mp4": ", " },
                "id3v24": true,
                "id3CommLang": "eng",
            }))
            .unwrap()
        };
        let title = Field::Title
            .by_format(&Tag::load_file(&p, true).unwrap().format())
            .to_string();
        changes(serde_json::json!([
            { "type": "raw", "tag": title, "value": ["Edited"] },
            { "type": "rating", "value": 5 },
            { "type": "genre", "value": ["Techno"] },
            { "type": "addPictureBase64", "kind": "CoverFront", "description": "", "data": data, "mime": "image/png" },
        ]))
        .commit()
        .unwrap_or_else(|e| panic!("{ext}: {e}"));
        let back = Tag::load_file(&p, false).unwrap();
        assert_eq!(
            back.tag().get_field(Field::Title),
            Some(vec!["Edited".to_string()]),
            "{ext}"
        );
        assert_eq!(back.tag().get_rating(), Some(5), "{ext}");
        assert!(back.tag().has_art(), "{ext}");

        changes(serde_json::json!([
            { "type": "removePicture", "kind": "CoverFront" },
            { "type": "remove", "tag": title },
        ]))
        .commit()
        .unwrap_or_else(|e| panic!("{ext}: {e}"));
        let back = Tag::load_file(&p, false).unwrap();
        assert!(!back.tag().has_art(), "{ext}: cover not removed");
        assert_eq!(back.tag().get_field(Field::Title), None, "{ext}: title not removed");
        assert_eq!(
            back.tag().get_field(Field::Genre),
            Some(vec!["Techno".to_string()]),
            "{ext}"
        );
    }
}

/// A WAV keeps some tags twice, in its ID3 chunk and in the RIFF INFO chunk other apps read.
/// A removed field came back from the old INFO chunk at the next read; and a WAV tagged only in
/// INFO (by another app) must keep those tags when something else is edited.
#[test]
fn a_wav_keeps_its_info_tags_and_a_removed_one_stays_removed() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("a_wav_keeps_its_info_tags_and_a_removed_one_stays_removed") else {
        return;
    };
    let d = Dir::new("wav_info");
    let p = d.0.join("info.wav");
    ffmpeg(
        ff,
        &[
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=1",
            "-c:a",
            "pcm_s16le",
            "-metadata",
            "title=Old Title",
            "-metadata",
            "artist=Old Artist",
        ],
        &p,
    );
    let title = |t: &Tag| t.tag().get_field(Field::Title).unwrap_or_default().join("|");
    assert_eq!(title(&Tag::load_file(&p, false).unwrap()), "Old Title");

    // Another field edited: the INFO tags are all still there
    let mut tag = Tag::load_file(&p, false).unwrap();
    tag.tag_mut().set_field(Field::Genre, vec!["House".into()], true);
    tag.tag_mut().save_file(&p).unwrap();
    let back = Tag::load_file(&p, false).unwrap();
    assert_eq!(title(&back), "Old Title");
    assert_eq!(
        back.tag().get_field(Field::Artist),
        Some(vec!["Old Artist".to_string()])
    );

    // The title removed: gone for good, the artist kept
    let mut tag = Tag::load_file(&p, false).unwrap();
    tag.tag_mut().remove_raw("TIT2");
    tag.tag_mut().save_file(&p).unwrap();
    let back = Tag::load_file(&p, false).unwrap();
    assert_eq!(title(&back), "");
    assert_eq!(
        back.tag().get_field(Field::Artist),
        Some(vec!["Old Artist".to_string()])
    );
    assert_eq!(back.tag().get_field(Field::Genre), Some(vec!["House".to_string()]));
}

/// Serato cues, loops, colour, beatgrid and autotags (the DJ's prepared track) in every format:
/// written, partly rewritten without losing the rest, read back, the other tags kept and the
/// audio still decoding.
#[test]
fn serato_cues_survive_every_format() {
    use waxlab_tag::serato::*;
    let Some(ff) = waxlab_media::ffmpeg_for_test("serato_cues_survive_every_format") else {
        return;
    };
    let dir = Dir::new("serato");
    let cue = |index, position_ms, name: &str| HotCuePoint {
        index,
        position_ms,
        color: "#ef4444".into(),
        name: name.into(),
    };
    let full = TrackCueData {
        main_cue_ms: Some(15_432),
        hot_cues: vec![cue(0, 3_210, "Intro"), cue(3, 30_000, "Drop")],
        saved_loops: Some(vec![SavedLoopPoint {
            index: 1,
            start_ms: 20_000,
            end_ms: 24_000,
            color: "#3b82f6".into(),
            locked: true,
            name: "Build".into(),
        }]),
        track_color: Some("#00d2bf".into()),
        bpm_lock: Some(true),
        beatgrid: Some(SeratoBeatGrid {
            non_terminal: vec![BeatGridNonTerminalMarker {
                position_sec: 0.1,
                beats_till_next: 16,
            }],
            terminal: BeatGridTerminalMarker {
                position_sec: 7.5,
                bpm: 124.0,
            },
        }),
        autotags: Some(SeratoAutotags {
            bpm: Some(124.0),
            auto_gain_db: Some(-2.1),
            gain_db: Some(0.5),
        }),
        ..Default::default()
    };
    let mut failures = vec![];
    for (ext, codec) in FORMATS {
        let p = audio(&ff, &dir.0, ext, codec);
        let mut tag = Tag::load_file(&p, true).unwrap();
        tag.tag_mut().set_field(Field::Title, vec!["Kept".into()], false);
        tag.tag_mut().save_file(&p).unwrap();
        let mut check = |what: &str, ok: bool, got: String| {
            if !ok {
                failures.push(format!("{ext} {what}: {got}"));
            }
        };

        let empty = read_track_cues(&p).unwrap();
        check(
            "no cues at first",
            empty.hot_cues.is_empty() && !empty.has_cue_tags,
            format!("{empty:?}"),
        );

        write_track_cues(&p, &full).unwrap();
        let r = read_track_cues(&p).unwrap();
        check(
            "main cue",
            r.main_cue_ms == Some(15_432),
            format!("{:?}", r.main_cue_ms),
        );
        let cues: Vec<_> = r
            .hot_cues
            .iter()
            .map(|c| (c.index, c.position_ms, c.name.as_str()))
            .collect();
        check(
            "hot cues",
            cues == [(0, 3_210, "Intro"), (3, 30_000, "Drop")],
            format!("{cues:?}"),
        );
        let loops: Vec<_> = r
            .saved_loops
            .iter()
            .flatten()
            .map(|l| (l.index, l.start_ms, l.end_ms, l.locked))
            .collect();
        check("loops", loops == [(1, 20_000, 24_000, true)], format!("{loops:?}"));
        check(
            "colour",
            r.track_color.as_deref() == Some("#00d2bf"),
            format!("{:?}", r.track_color),
        );
        check("bpm lock", r.bpm_lock == Some(true), format!("{:?}", r.bpm_lock));
        let grid = r.beatgrid.as_ref().map(|g| (g.non_terminal.len(), g.terminal.bpm));
        check("beatgrid", grid == Some((1, 124.0)), format!("{grid:?}"));
        let gain = r.autotags.as_ref().and_then(|a| a.auto_gain_db);
        check("autotags", gain == Some(-2.1), format!("{gain:?}"));

        // Only the cues change: the loops, colour and grid already there stay
        write_track_cues(
            &p,
            &TrackCueData {
                main_cue_ms: Some(16_000),
                hot_cues: vec![cue(2, 50_000, "Outro")],
                ..Default::default()
            },
        )
        .unwrap();
        let r = read_track_cues(&p).unwrap();
        check(
            "main cue rewritten",
            r.main_cue_ms == Some(16_000),
            format!("{:?}", r.main_cue_ms),
        );
        let cues: Vec<_> = r.hot_cues.iter().map(|c| (c.index, c.name.as_str())).collect();
        check("hot cues rewritten", cues == [(2, "Outro")], format!("{cues:?}"));
        check(
            "loops kept",
            r.saved_loops.as_ref().map(Vec::len) == Some(1),
            format!("{:?}", r.saved_loops),
        );
        check(
            "colour kept",
            r.track_color.as_deref() == Some("#00d2bf"),
            format!("{:?}", r.track_color),
        );
        check("beatgrid kept", r.beatgrid.is_some(), "gone".into());

        let title = Tag::load_file(&p, false)
            .unwrap()
            .tag()
            .get_field(Field::Title)
            .unwrap_or_default()
            .join("|");
        check("title kept", title == "Kept", title);
        let decoded = Command::new(&ff)
            .args(["-v", "error", "-i"])
            .arg(&p)
            .args(["-f", "null", "-"])
            .output()
            .unwrap();
        check(
            "decoding",
            decoded.status.success() && decoded.stderr.is_empty(),
            String::from_utf8_lossy(&decoded.stderr).into_owned(),
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(read_track_cues(dir.0.join("x.txt")).is_err());
    assert!(write_track_cues(dir.0.join("x.txt"), &full).is_err());
}
