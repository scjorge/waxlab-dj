//! Changing the volume of the audio itself rewrites the user's file: every layout of every format
//! is changed by the gain asked for and stays playable, a file the code can't handle is left
//! byte for byte as it was, and the job keeps a backup of the original. Audio is generated with
//! ffmpeg.
use std::path::{Path, PathBuf};
use std::process::Command;
use waxlab_loudness::apply::{apply_gain, is_supported, MP3_STEP_DB};
use waxlab_loudness::{ApplyMode, GainMode, Loudness, LoudnessConfig, TrackLoudness, TrackState, BACKUP_FOLDER};
use waxlab_tag::StopToken;

/// A folder of its own for one test, removed at the end
struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("wl_loudness_{}_{name}", std::process::id()));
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

fn ffmpeg(ff: &str, args: &[&str], out: &Path) {
    let st = Command::new(ff)
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(out)
        .status()
        .unwrap();
    assert!(st.success(), "ffmpeg failed for {out:?}");
}

/// Three seconds of a 1 kHz sine at -18 dBFS (loud enough for 8 bits)
fn audio(ff: &str, path: &Path, codec: &[&str]) {
    let mut args = vec!["-f", "lavfi", "-i", "sine=frequency=1000:duration=3"];
    args.extend_from_slice(codec);
    ffmpeg(ff, &args, path);
}

fn decodes(ff: &str, path: &Path) -> bool {
    let out = Command::new(ff)
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-f", "null", "-"])
        .output()
        .unwrap();
    out.status.success() && out.stderr.is_empty()
}

/// Every track the job reports, after it finished
fn run(config: LoudnessConfig, files: Vec<PathBuf>) -> Vec<TrackLoudness> {
    let (rx, _) = Loudness::start_files_with_stop(config, files, StopToken::never());
    rx.iter().map(|s| s.track).collect()
}

/// Integrated loudness in LUFS, from a dry run of the job
fn loudness(path: &Path) -> f64 {
    let config = LoudnessConfig {
        dry_run: true,
        mode: GainMode::Track,
        ..Default::default()
    };
    let tracks = run(config, vec![path.to_path_buf()]);
    tracks
        .iter()
        .find_map(|t| t.loudness)
        .unwrap_or_else(|| panic!("not measured: {tracks:?}"))
}

/// Every PCM layout, every MP3 kind, FLAC and Opus: the loudness changes by the applied gain
#[test]
fn the_volume_changes_by_the_gain_in_every_layout() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("the_volume_changes_by_the_gain_in_every_layout") else {
        return;
    };
    let dir = Dir::new("layouts");
    let cases: &[(&str, &[&str])] = &[
        ("u8.wav", &["-c:a", "pcm_u8"]),
        ("s16.wav", &["-c:a", "pcm_s16le"]),
        ("s24.wav", &["-c:a", "pcm_s24le"]),
        ("s32.wav", &["-c:a", "pcm_s32le"]),
        ("f32.wav", &["-c:a", "pcm_f32le"]),
        ("f64.wav", &["-c:a", "pcm_f64le"]),
        // More than two channels: WAVE_FORMAT_EXTENSIBLE
        ("ext.wav", &["-c:a", "pcm_s16le", "-ac", "6"]),
        ("s16.aiff", &["-c:a", "pcm_s16be"]),
        ("s24.aif", &["-c:a", "pcm_s24be"]),
        // AIFC: little-endian ("sowt") and float ("fl32")
        ("sowt.aiff", &["-c:a", "pcm_s16le"]),
        ("fl32.aiff", &["-c:a", "pcm_f32be"]),
        (
            "stereo.mp3",
            &["-c:a", "libmp3lame", "-b:a", "192k", "-ar", "44100", "-ac", "2"],
        ),
        (
            "mono.mp3",
            &["-c:a", "libmp3lame", "-b:a", "96k", "-ar", "48000", "-ac", "1"],
        ),
        // MPEG-2 (one granule per frame), with and without the Xing frame
        (
            "mpeg2.mp3",
            &["-c:a", "libmp3lame", "-b:a", "64k", "-ar", "22050", "-ac", "2"],
        ),
        (
            "mpeg2mono.mp3",
            &[
                "-c:a",
                "libmp3lame",
                "-b:a",
                "32k",
                "-ar",
                "16000",
                "-ac",
                "1",
                "-write_xing",
                "0",
            ],
        ),
        ("s16.flac", &["-c:a", "flac"]),
        (
            "s24.flac",
            &["-c:a", "flac", "-sample_fmt", "s32", "-bits_per_raw_sample", "24"],
        ),
        ("track.opus", &["-c:a", "libopus", "-b:a", "128k"]),
    ];
    let mut failures = vec![];
    for (name, codec) in cases {
        let p = dir.0.join(name);
        audio(ff, &p, codec);
        assert!(is_supported(&p), "{name}");
        let before = loudness(&p);
        let applied = match apply_gain(&p, -6.0, None) {
            Ok(a) => a,
            Err(e) => {
                failures.push(format!("{name}: {e}"));
                continue;
            }
        };
        let expected = if name.ends_with(".mp3") {
            -4.0 * MP3_STEP_DB
        } else {
            -6.0
        };
        if (applied - expected).abs() > 0.01 {
            failures.push(format!("{name}: applied {applied}, expected {expected}"));
        }
        let after = loudness(&p);
        // The lossy codecs measure a little apart; at 8 bits rounding the samples themselves
        // costs ~0.35 dB of a -6 dB change (an amplitude of 16 steps halved)
        let tolerance = if name.starts_with("u8") { 0.5 } else { 0.3 };
        if (after - before - applied).abs() > tolerance {
            failures.push(format!("{name}: {before:.2} -> {after:.2} LUFS, applied {applied}"));
        }
        if !decodes(ff, &p) {
            failures.push(format!("{name}: no longer decodes"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// MP3 can only change in 1.5 dB steps: with a peak limit it rounds down, never over 0 dBTP
#[test]
fn an_mp3_never_gets_a_step_that_would_clip() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("an_mp3_never_gets_a_step_that_would_clip") else {
        return;
    };
    let dir = Dir::new("mp3clip");
    let p = dir.0.join("t.mp3");
    audio(ff, &p, &["-c:a", "libmp3lame", "-b:a", "128k"]);
    let original = std::fs::read(&p).unwrap();
    assert_eq!(apply_gain(&p, 0.5, None).unwrap(), 0.0, "under half a step: nothing");
    assert_eq!(apply_gain(&p, 6.0, Some(0.0)).unwrap(), 0.0, "already at 0 dBTP");
    assert_eq!(std::fs::read(&p).unwrap(), original, "left untouched");
    assert_eq!(
        apply_gain(&p, 6.0, Some(-2.0)).unwrap(),
        MP3_STEP_DB,
        "one step fits under -2 dBTP"
    );
}

/// The ID3v2 tag in front and the ID3v1 / APE tags after the audio are kept, not taken for audio
#[test]
fn an_mp3_keeps_its_tags_before_and_after_the_audio() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("an_mp3_keeps_its_tags_before_and_after_the_audio") else {
        return;
    };
    let dir = Dir::new("mp3tags");
    let p = dir.0.join("t.mp3");
    audio(ff, &p, &["-c:a", "libmp3lame", "-b:a", "128k"]);
    let mut tag = waxlab_tag::Tag::load_file(&p, true).unwrap();
    tag.tag_mut()
        .set_field(waxlab_tag::Field::Title, vec!["Kept".into()], true);
    tag.tag_mut().save_file(&p).unwrap();
    let mut bytes = std::fs::read(&p).unwrap();
    let mut v1 = b"TAG".to_vec();
    v1.resize(128, b' ');
    bytes.extend_from_slice(&v1);
    std::fs::write(&p, &bytes).unwrap();

    let before = loudness(&p);
    assert_eq!(apply_gain(&p, 3.0, None).unwrap(), 2.0 * MP3_STEP_DB);
    let after = std::fs::read(&p).unwrap();
    assert_eq!(after.len(), bytes.len(), "only gains change, nothing is added or cut");
    assert!(after.ends_with(&v1), "ID3v1 tag kept");
    assert!((loudness(&p) - before - 2.0 * MP3_STEP_DB).abs() < 0.3);
    let title = waxlab_tag::Tag::load_file(&p, false)
        .unwrap()
        .tag()
        .get_field(waxlab_tag::Field::Title);
    assert_eq!(title, Some(vec!["Kept".to_string()]));
}

/// A file the code can't change is reported and left byte for byte as it was
#[test]
fn a_file_that_cannot_be_changed_is_left_as_it_was() {
    let dir = Dir::new("broken");
    let riff = |fmt: &[u8], data: bool| {
        let mut b = b"RIFF\0\0\0\0WAVE".to_vec();
        if !fmt.is_empty() {
            b.extend_from_slice(b"fmt ");
            b.extend_from_slice(&(fmt.len() as u32).to_le_bytes());
            b.extend_from_slice(fmt);
        }
        if data {
            b.extend_from_slice(b"data\x04\0\0\0\x01\x02\x03\x04");
        }
        b
    };
    // fmt: format tag, channels, rate, byte rate, block align, bits
    let fmt = |tag: u16, bits: u16| {
        let mut f = tag.to_le_bytes().to_vec();
        f.extend_from_slice(&[2, 0, 0x80, 0xBB, 0, 0, 0, 0, 0, 0, 4, 0]);
        f.extend_from_slice(&bits.to_le_bytes());
        f
    };
    let aiff = |kind: &[u8], comm: &[u8], ssnd: bool| {
        let mut b = b"FORM\0\0\0\0".to_vec();
        b.extend_from_slice(kind);
        if !comm.is_empty() {
            b.extend_from_slice(b"COMM");
            b.extend_from_slice(&(comm.len() as u32).to_be_bytes());
            b.extend_from_slice(comm);
        }
        if ssnd {
            b.extend_from_slice(b"SSND\0\0\0\x08\0\0\0\x10\0\0\0\0");
        }
        b
    };
    let mut comm = vec![0, 2, 0, 0, 0, 1, 0, 16];
    comm.resize(18, 0);
    let mut aifc_ima = comm.clone();
    aifc_ima.extend_from_slice(b"ima4");
    let mut bad_float = fmt(3, 24);
    bad_float.resize(16, 0);
    let mut mp3_junk = vec![0u8; 2000];
    mp3_junk[100] = 0xFF;

    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("short.wav", b"RIFF".to_vec()),
        ("notwave.wav", b"RIFF\0\0\0\0AVI LIST".to_vec()),
        ("nofmt.wav", riff(&[], true)),
        ("shortfmt.wav", riff(&[1, 0, 2, 0], true)),
        ("adpcm.wav", riff(&fmt(2, 4), true)),
        ("nodata.wav", riff(&fmt(1, 16), false)),
        ("float24.wav", riff(&bad_float, true)),
        ("bits40.wav", riff(&fmt(1, 40), true)),
        ("notaiff.aiff", b"FORM\0\0\0\0WAVE".to_vec()),
        ("nocomm.aiff", aiff(b"AIFF", &[], true)),
        ("shortcomm.aiff", aiff(b"AIFF", &[0, 2], true)),
        ("ima4.aiff", aiff(b"AIFC", &aifc_ima, true)),
        ("nossnd.aiff", aiff(b"AIFF", &comm, false)),
        ("badssnd.aiff", aiff(b"AIFF", &comm, true)),
        ("garbage.flac", b"fLaC\x00\x00".to_vec()),
        ("notflac.flac", b"OggS".to_vec()),
        ("notogg.opus", b"RIFF0000000000000000000000000000".to_vec()),
        ("nohead.opus", {
            let mut b = b"OggS".to_vec();
            b.resize(26, 0);
            b.extend_from_slice(&[1, 8]);
            b.extend_from_slice(b"OpusTags");
            b
        }),
        ("noframes.mp3", mp3_junk),
        ("song.ogg", b"OggS".to_vec()),
    ];
    for (name, bytes) in &cases {
        let p = dir.0.join(name);
        std::fs::write(&p, bytes).unwrap();
        assert!(apply_gain(&p, 3.0, None).is_err(), "{name} was accepted");
        assert_eq!(&std::fs::read(&p).unwrap(), bytes, "{name} was changed");
    }
    assert!(!is_supported(Path::new("a.ogg")) && !is_supported(Path::new("noext")));
    assert!(is_supported(Path::new("A.MP3")));
    let left = std::fs::read_dir(&dir.0).unwrap().count();
    assert_eq!(left, cases.len(), "no temporary file left behind");
}

/// A symlinked file: the link stays a link and the real file gets the new volume
#[cfg(unix)]
#[test]
fn a_linked_file_changes_its_target_and_stays_a_link() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("a_linked_file_changes_its_target_and_stays_a_link") else {
        return;
    };
    let dir = Dir::new("link");
    let real = dir.0.join("real.wav");
    audio(ff, &real, &["-c:a", "pcm_s16le"]);
    let link = dir.0.join("link.wav");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let before = std::fs::read(&real).unwrap();
    apply_gain(&link, -6.0, None).unwrap();
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_ne!(std::fs::read(&real).unwrap(), before);
}

/// The whole job with the volume changed: a backup of the original first, the gain applied, the
/// tags describing the audio after the change, and the files it can't change reported
#[test]
fn the_job_backs_up_then_changes_the_volume_and_reports_the_rest() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("the_job_backs_up_then_changes_the_volume_and_reports_the_rest")
    else {
        return;
    };
    let dir = Dir::new("job");
    let album = dir.0.join("Album");
    std::fs::create_dir_all(&album).unwrap();
    let wav = album.join("a.wav");
    audio(ff, &wav, &["-c:a", "pcm_s16le"]);
    let m4a = album.join("b.m4a");
    audio(ff, &m4a, &["-c:a", "aac", "-b:a", "128k"]);
    let broken = album.join("c.mp3");
    std::fs::write(&broken, b"not audio").unwrap();
    let original = std::fs::read(&wav).unwrap();

    let config = LoudnessConfig {
        path: dir.0.clone(),
        target: -14.0,
        mode: GainMode::Track,
        apply: ApplyMode::Track,
        threads: 2,
        ..Default::default()
    };
    let files = Loudness::get_file_list(&dir.0, true);
    assert_eq!(files.len(), 3);
    let tracks = run(config.clone(), files);
    let last = |p: &Path| tracks.iter().rev().find(|t| t.path == p).unwrap().clone();

    let a = last(&wav);
    assert_eq!(a.state, TrackState::Written, "{a:?}");
    let applied = a.applied_gain.unwrap();
    assert!(applied > 0.0 && applied <= -a.true_peak.unwrap() + 0.01, "{a:?}");
    let backup = dir.0.join(BACKUP_FOLDER).join("Album/a.wav");
    assert_eq!(std::fs::read(&backup).unwrap(), original, "the original is kept");
    let tag = waxlab_tag::Tag::load_file(&wav, false).unwrap();
    assert_eq!(
        tag.tag().get_raw("REPLAYGAIN_TRACK_GAIN"),
        Some(vec![format!("{:+.2} dB", a.track_gain.unwrap() - applied)]),
        "the tag describes the audio after the change"
    );

    let b = last(&m4a);
    assert_eq!(b.state, TrackState::Written);
    assert!(
        b.error.unwrap().contains("not supported"),
        "only tags for a format it can't change"
    );
    assert_eq!(last(&broken).state, TrackState::Failed);
    assert_eq!(std::fs::read(&broken).unwrap(), b"not audio");

    // The backup folder is never processed, and a second run keeps the first original
    let files = Loudness::get_file_list(&dir.0, true);
    assert_eq!(files.len(), 3, "{files:?}");
    run(config, files);
    assert_eq!(std::fs::read(&backup).unwrap(), original);
    assert_eq!(Loudness::get_file_list(&dir.0, false).len(), 0, "no files at the top");
}

/// Album mode: the folder changes as a whole, every track by the same gain, and its tags are
/// skipped on the next run
#[test]
fn an_album_changes_as_a_whole_and_is_skipped_once_tagged() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("an_album_changes_as_a_whole_and_is_skipped_once_tagged") else {
        return;
    };
    let dir = Dir::new("albummode");
    let quiet = dir.0.join("quiet.flac");
    let loud = dir.0.join("loud.flac");
    audio(ff, &quiet, &["-c:a", "flac", "-af", "volume=-6dB"]);
    audio(ff, &loud, &["-c:a", "flac"]);
    let config = LoudnessConfig {
        path: dir.0.clone(),
        apply: ApplyMode::Album,
        backup: false,
        prevent_clipping: false,
        target: -23.0,
        ..Default::default()
    };
    let files = vec![quiet.clone(), loud.clone()];
    let before = (loudness(&quiet), loudness(&loud));
    let tracks = run(config.clone(), files.clone());
    let written: Vec<_> = tracks.iter().filter(|t| t.state == TrackState::Written).collect();
    assert_eq!(written.len(), 2, "{tracks:?}");
    assert_eq!(
        written[0].applied_gain, written[1].applied_gain,
        "one gain for the album"
    );
    let after = (loudness(&quiet), loudness(&loud));
    assert!(
        ((after.1 - after.0) - (before.1 - before.0)).abs() < 0.1,
        "relative levels kept"
    );
    assert!(!dir.0.join(BACKUP_FOLDER).exists(), "no backup when turned off");

    // Dry run sends the album values too, and touches nothing
    let snapshot = std::fs::read(&loud).unwrap();
    let dry = run(
        LoudnessConfig {
            dry_run: true,
            ..config.clone()
        },
        files.clone(),
    );
    assert!(dry.iter().any(|t| t.album_gain.is_some()));
    assert_eq!(std::fs::read(&loud).unwrap(), snapshot);

    let skip = LoudnessConfig {
        skip_tagged: true,
        apply: ApplyMode::None,
        ..config
    };
    let again = run(skip.clone(), files.clone());
    assert!(again.iter().all(|t| t.state == TrackState::Skipped), "{again:?}");
    // Track mode skips file by file
    let track = run(
        LoudnessConfig {
            mode: GainMode::Track,
            ..skip
        },
        files,
    );
    assert!(track.iter().all(|t| t.state == TrackState::Skipped), "{track:?}");
}

/// A stopped job writes nothing
#[test]
fn a_stopped_job_changes_nothing() {
    let Some(ff) = waxlab_media::ffmpeg_for_test("a_stopped_job_changes_nothing") else {
        return;
    };
    let dir = Dir::new("stopped");
    let p = dir.0.join("t.wav");
    audio(ff, &p, &["-c:a", "pcm_s16le"]);
    let before = std::fs::read(&p).unwrap();
    let stop = StopToken::never();
    stop.stop();
    let config = LoudnessConfig {
        apply: ApplyMode::Track,
        ..Default::default()
    };
    let (rx, total) = Loudness::start_files_with_stop(config, vec![p.clone()], stop);
    assert_eq!(total, 1);
    assert!(rx.iter().all(|s| s.track.state != TrackState::Written));
    assert_eq!(std::fs::read(&p).unwrap(), before);
}
