use id3::TagLike;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RepairFileResult {
    pub path: PathBuf,
    #[ts(type = "\"ok\" | \"needs_fix\" | \"fixed\" | \"failed\"")]
    pub state: String,
    pub issues: Vec<String>,
    pub actions: Vec<String>,
    pub error: Option<String>,
}

fn is_valid_iso8601_id3_timestamp(s: &str) -> bool {
    let s = s.trim();
    if s.is_empty() {
        return false;
    }
    // Acceptable prefixes: YYYY, YYYY-MM, YYYY-MM-DD, YYYY-MM-DDTHH:MM, YYYY-MM-DDTHH:MM:SS
    let bytes = s.as_bytes();
    if bytes.len() < 4 || !bytes[0..4].iter().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let year: u32 = match s[0..4].parse() {
        Ok(y) => y,
        Err(_) => return false,
    };
    if year == 0 {
        return false;
    }
    if bytes.len() == 4 {
        return true;
    }
    if bytes.len() == 7 && bytes[4] == b'-' {
        let m: u32 = s[5..7].parse().unwrap_or(0);
        return (1..=12).contains(&m);
    }
    if bytes.len() >= 10 && bytes[4] == b'-' && bytes[7] == b'-' {
        let m: u32 = s[5..7].parse().unwrap_or(0);
        let d: u32 = s[8..10].parse().unwrap_or(0);
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return false;
        }
        if bytes.len() == 10 {
            return true;
        }
        // Time part after T or space (strict ISO uses T)
        if bytes[10] != b'T' {
            return false;
        }
        let rest = &s[11..];
        if rest.len() == 2 && rest.bytes().all(|b| b.is_ascii_digit()) {
            return true;
        }
        if rest.len() == 5 && rest.as_bytes()[2] == b':' {
            let hh: u32 = rest[0..2].parse().unwrap_or(99);
            let mm: u32 = rest[3..5].parse().unwrap_or(99);
            return hh <= 23 && mm <= 59;
        }
        if rest.len() == 8 && rest.as_bytes()[2] == b':' && rest.as_bytes()[5] == b':' {
            let hh: u32 = rest[0..2].parse().unwrap_or(99);
            let mm: u32 = rest[3..5].parse().unwrap_or(99);
            let ss: u32 = rest[6..8].parse().unwrap_or(99);
            return hh <= 23 && mm <= 59 && ss <= 59;
        }
        return false;
    }
    false
}

/// Try to normalize a mildly malformed date string into ISO-8601 (`YYYY` or `YYYY-MM-DD`).
/// Returns `None` if it is unsalvageable (e.g. `"1-01-01"` or `"0000"`).
fn salvage_iso8601_date(raw: &str) -> Option<String> {
    let cleaned: String = raw.chars().filter(|&c| c != '\0' && !c.is_control()).collect();
    let trimmed = cleaned.trim().replace('/', "-").replace('.', "-");
    if is_valid_iso8601_id3_timestamp(&trimmed) {
        return Some(trimmed);
    }
    // Check YYYY-MM-DD with single-digit month/day or trailing space
    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() == 3 && parts[0].len() == 4 && parts[0].bytes().all(|b| b.is_ascii_digit()) {
        let y: u32 = parts[0].parse().ok()?;
        let m: u32 = parts[1].parse().ok()?;
        let d: u32 = parts[2]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .ok()?;
        if y >= 1000 && (1..=12).contains(&m) && (1..=31).contains(&d) {
            return Some(format!("{y:04}-{m:02}-{d:02}"));
        }
    }
    // Leading 4-digit year?
    if trimmed.len() >= 4 && trimmed.as_bytes()[0..4].iter().all(|b| b.is_ascii_digit()) {
        let y: u32 = trimmed[0..4].parse().ok()?;
        if y >= 1000 {
            return Some(format!("{y:04}"));
        }
    }
    None
}

fn clean_text_str(s: &str) -> Option<String> {
    let cleaned: String = s
        .chars()
        .filter(|&c| c != '\0' && (!c.is_control() || c == '\n' || c == '\r' || c == '\t'))
        .collect();
    let trimmed = cleaned.trim().to_string();
    if trimmed != s {
        Some(trimmed)
    } else {
        None
    }
}

fn strict_lofty_probe(path: &Path) -> Result<(), String> {
    let opts = lofty::config::ParseOptions::new().read_properties(false);
    match lofty::probe::Probe::open(path) {
        Ok(p) => match p.options(opts).read() {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("lofty: {e}")),
        },
        Err(e) => Err(format!("open: {e}")),
    }
}

fn remux_with_ffmpeg(path: &Path, ffmpeg: &Path) -> Result<(), String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("mp3").to_string();
    // ffmpeg writes a new file next to the original; waxlab-fs flushes and swaps it in atomically
    let mut job = waxlab_media::FfmpegJob::new()
        .input(path)
        .args(["-c", "copy", "-map_metadata", "0"]);
    if ext.eq_ignore_ascii_case("mp3") {
        job = job.args(["-id3v2_version", "4"]);
    }
    let transcoder = waxlab_media::FfmpegTranscoder {
        ffmpeg: Some(ffmpeg.to_path_buf()),
    };
    use waxlab_media::Transcoder;
    transcoder
        .transcode_with(&job, path, &waxlab_media::Control::default(), &|tmp| {
            let len = std::fs::metadata(tmp).map(|m| m.len()).unwrap_or(0);
            if len < 128 {
                return Err(waxlab_media::MediaError::Ffmpeg {
                    detail: "output unexpectedly small".into(),
                });
            }
            Ok(())
        })
        .map_err(|e| e.to_string())
}

/// The result of one file
fn finish(
    path: &Path,
    state: &str,
    issues: Vec<String>,
    actions: Vec<String>,
    error: Option<String>,
) -> RepairFileResult {
    RepairFileResult {
        path: path.to_path_buf(),
        state: state.to_string(),
        issues,
        actions,
        error,
    }
}

/// Rebuild the container with ffmpeg and probe it again: "fixed", or "failed" with the reason
/// (`no_ffmpeg` when there is no ffmpeg to rebuild with)
fn remux_and_verify(
    path: &Path,
    ffmpeg_path: Option<&Path>,
    issues: Vec<String>,
    mut actions: Vec<String>,
    done: &str,
    no_ffmpeg: String,
) -> RepairFileResult {
    let Some(ff) = ffmpeg_path else {
        return finish(path, "failed", issues, actions, Some(no_ffmpeg));
    };
    if let Err(fe) = remux_with_ffmpeg(path, ff) {
        return finish(path, "failed", issues, actions, Some(fe));
    }
    actions.push(done.to_string());
    match strict_lofty_probe(path) {
        Err(e3) => finish(path, "failed", issues, actions, Some(e3)),
        Ok(()) => finish(path, "fixed", issues, actions, None),
    }
}

pub fn probe_and_repair_file(path: &Path, fix: bool, ffmpeg_path: Option<&Path>) -> RepairFileResult {
    let mut issues: Vec<String> = Vec::new();
    let mut actions: Vec<String> = Vec::new();

    let strict_err = strict_lofty_probe(path).err();
    if let Some(ref err) = strict_err {
        issues.push(err.clone());
    }

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let is_id3 = ext == "mp3" || ext == "aif" || ext == "aiff";

    if is_id3 {
        match id3::Tag::read_from_path(path) {
            Ok(mut tag) => {
                let ts_frames = ["TDRC", "TDRL", "TDEN", "TDOR", "TDTG", "TYER", "TDAT", "TIME", "TORY"];
                let mut frames_to_remove: Vec<String> = Vec::new();
                let mut frames_to_update: Vec<(String, String)> = Vec::new();

                for fid in ts_frames {
                    if let Some(frame) = tag.get(fid) {
                        if let Some(txt) = frame.content().text() {
                            let valid = if fid == "TYER" || fid == "TORY" {
                                let t = txt.trim();
                                t.len() == 4 && t.bytes().all(|b| b.is_ascii_digit()) && t != "0000"
                            } else if fid == "TDAT" || fid == "TIME" {
                                let t = txt.trim();
                                t.len() == 4 && t.bytes().all(|b| b.is_ascii_digit())
                            } else {
                                is_valid_iso8601_id3_timestamp(txt)
                            };
                            if !valid {
                                issues.push(format!("Frame {fid} inválido: \"{txt}\""));
                                if let Some(salvaged) = salvage_iso8601_date(txt) {
                                    frames_to_update.push((fid.to_string(), salvaged));
                                } else {
                                    frames_to_remove.push(fid.to_string());
                                }
                            }
                        }
                    }
                }

                // Check null/control chars in common text frames
                let text_frames = ["TIT2", "TPE1", "TALB", "TCON", "TBPM", "TKEY"];
                for fid in text_frames {
                    if let Some(frame) = tag.get(fid) {
                        if let Some(txt) = frame.content().text() {
                            if txt.contains('\0') {
                                issues.push(format!("Frame {fid} contém bytes nulos"));
                                if let Some(cleaned) = clean_text_str(txt) {
                                    frames_to_update.push((fid.to_string(), cleaned));
                                }
                            }
                        }
                    }
                }

                // Deduplicate issues
                issues.sort();
                issues.dedup();

                if issues.is_empty() {
                    return finish(path, "ok", issues, actions, None);
                }

                if !fix {
                    return finish(path, "needs_fix", issues, actions, None);
                }

                // Apply ID3 fixes
                let mut modified = false;
                for fid in &frames_to_remove {
                    tag.remove(fid);
                    actions.push(format!("Removido frame {fid} inválido"));
                    modified = true;
                }
                for (fid, val) in &frames_to_update {
                    tag.set_text(fid, val);
                    actions.push(format!("Corrigido {fid} -> \"{val}\""));
                    modified = true;
                }

                if modified {
                    let ver = tag.version();
                    if let Err(e) = crate::safe_rewrite(path, |tmp| {
                        tag.write_to_path(tmp, ver)?;
                        Ok(())
                    }) {
                        return finish(
                            path,
                            "failed",
                            issues,
                            actions,
                            Some(format!("Falha ao gravar ID3: {e}")),
                        );
                    }
                }

                // Re-verify with strict lofty probe; if still failing, try ffmpeg remux
                if let Err(e2) = strict_lofty_probe(path) {
                    if let Some(ff) = ffmpeg_path {
                        match remux_with_ffmpeg(path, ff) {
                            Ok(()) => {
                                actions.push("Cabeçalho ID3 reconstruído via ffmpeg".to_string());
                            }
                            Err(fe) => {
                                return finish(path, "failed", issues, actions, Some(format!("{e2} | ffmpeg: {fe}")));
                            }
                        }
                    } else {
                        return finish(path, "failed", issues, actions, Some(e2));
                    }
                }

                if let Err(e3) = strict_lofty_probe(path) {
                    return finish(path, "failed", issues, actions, Some(e3));
                }

                finish(path, "fixed", issues, actions, None)
            }
            Err(e) => {
                issues.push(format!("id3: {e}"));
                if !fix {
                    return finish(path, "needs_fix", issues, actions, None);
                }
                remux_and_verify(
                    path,
                    ffmpeg_path,
                    issues,
                    actions,
                    "Tag ID3 reconstruída via ffmpeg",
                    format!("id3: {e} (ffmpeg não encontrado)"),
                )
            }
        }
    } else {
        // Non-ID3 format (FLAC, M4A, OGG, WAV, etc.)
        if issues.is_empty() {
            return finish(path, "ok", issues, actions, None);
        }
        if !fix {
            return finish(path, "needs_fix", issues, actions, None);
        }
        remux_and_verify(
            path,
            ffmpeg_path,
            issues,
            actions,
            "Metadados reconstruídos via ffmpeg",
            "ffmpeg não encontrado para reconstruir container".to_string(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remux_rewrites_through_a_temporary_and_keeps_the_audio() {
        let Some(ff) = waxlab_media::ffmpeg_for_test("remux_rewrites_through_a_temporary") else {
            return;
        };
        let d = std::env::temp_dir().join(format!("wl_remux_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        waxlab_fs::create_dir_all(waxlab_fs::real(), &d).unwrap();
        let mp3 = d.join("a.mp3");
        let enc = waxlab_media::presets::preset("mp3_192").unwrap().resolve().unwrap();
        use waxlab_media::Transcoder;
        let t = waxlab_media::FfmpegTranscoder::default();
        let job = waxlab_media::FfmpegJob::new()
            .input_with(["-f", "lavfi"], "sine=frequency=440:duration=1")
            .encoding(&enc);
        t.transcode(&job, &mp3, &waxlab_media::Control::default()).unwrap();
        remux_with_ffmpeg(&mp3, Path::new(ff)).unwrap();
        let p = t.probe(&mp3).unwrap();
        assert!((p.duration_ms.unwrap() as i64 - 1000).abs() < 80, "{p:?}");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "no temporary left");
        // A broken input fails and stays as it was
        let bad = d.join("bad.mp3");
        waxlab_fs::write_atomic(waxlab_fs::real(), &bad, b"garbage").unwrap();
        assert!(remux_with_ffmpeg(&bad, Path::new(ff)).is_err());
        assert_eq!(std::fs::read(&bad).unwrap(), b"garbage");
        waxlab_fs::delete_permanently(waxlab_fs::real(), &d).unwrap();
    }

    #[test]
    fn id3_timestamps_follow_the_iso_shapes() {
        for ok in [
            "2020",
            "2020-05",
            "2020-05-03",
            "2020-05-03T10",
            "2020-05-03T10:20",
            "2020-05-03T10:20:30",
        ] {
            assert!(is_valid_iso8601_id3_timestamp(ok), "{ok}");
        }
        for bad in [
            "",
            "20",
            "abcd",
            "0000",
            "2020-13",
            "2020-00-10",
            "2020-05-32",
            "2020-05-03 10:20",
            "2020-05-03T25:00",
            "2020-05-03T10:61",
            "2020-05-03T10:20:61",
            "2020-05-03T1",
            "2020/05",
        ] {
            assert!(!is_valid_iso8601_id3_timestamp(bad), "{bad}");
        }
    }

    #[test]
    fn a_mildly_broken_date_is_salvaged_and_a_hopeless_one_is_not() {
        let cases = [
            ("2020/05/03", Some("2020-05-03")),
            ("2020.5.3", Some("2020-05-03")),
            ("2020-5-3x", Some("2020-05-03")),
            ("2020\0", Some("2020")),
            ("1999 remaster", Some("1999")),
            ("2020-13-40", Some("2020")),
            ("0000", None),
            ("1-01-01", None),
            ("unknown", None),
        ];
        for (raw, want) in cases {
            let raw = raw.replace("\\0", "\0");
            assert_eq!(salvage_iso8601_date(&raw).as_deref(), want, "{raw:?}");
        }
    }

    #[test]
    fn text_is_cleaned_only_when_it_changes() {
        assert_eq!(clean_text_str("Song\0").as_deref(), Some("Song"));
        assert_eq!(clean_text_str(" Song ").as_deref(), Some("Song"));
        assert_eq!(clean_text_str("Line\nbreak"), None);
        assert_eq!(clean_text_str("Song"), None);
    }

    /// A folder of its own for one test, removed at the end
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let d = std::env::temp_dir().join(format!("wl_repair_{}_{name}", std::process::id()));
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

    /// One second of a sine as `name` (MP3 with an ID3 tag, FLAC...)
    fn audio(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        let job = waxlab_media::FfmpegJob::new()
            .input_with(["-f", "lavfi"], "sine=frequency=440:duration=1")
            .args(["-v", "error"]);
        use waxlab_media::Transcoder;
        waxlab_media::FfmpegTranscoder::default()
            .transcode(&job, &p, &waxlab_media::Control::default())
            .unwrap();
        p
    }

    fn with_frames(p: &Path, frames: &[(&str, &str)]) {
        let mut tag = id3::Tag::read_from_path(p).unwrap_or_default();
        for (id, text) in frames {
            tag.set_text(*id, *text);
        }
        tag.write_to_path(p, id3::Version::Id3v24).unwrap();
    }

    #[test]
    fn bad_dates_and_null_bytes_are_reported_then_fixed_in_place() {
        let Some(ff) = waxlab_media::ffmpeg_for_test("bad_dates_and_null_bytes_are_reported_then_fixed_in_place")
        else {
            return;
        };
        let d = Dir::new("fix");
        let p = audio(&d.0, "a.mp3");
        assert_eq!(probe_and_repair_file(&p, false, Some(Path::new(ff))).state, "ok");
        with_frames(
            &p,
            &[
                ("TDRC", "2020/05/03"),
                ("TYER", "0000"),
                ("TDAT", "12"),
                ("TIT2", "So\0ng"),
            ],
        );
        let before = std::fs::read(&p).unwrap();

        // Probing reports and writes nothing
        let r = probe_and_repair_file(&p, false, Some(Path::new(ff)));
        assert_eq!(r.state, "needs_fix", "{r:?}");
        for fid in ["TDRC", "TYER", "TDAT", "TIT2"] {
            assert!(r.issues.iter().any(|i| i.contains(fid)), "{fid}: {r:?}");
        }
        assert_eq!(std::fs::read(&p).unwrap(), before);

        // Fixing: the date salvaged, the hopeless frames removed, the title cleaned
        let r = probe_and_repair_file(&p, true, Some(Path::new(ff)));
        assert_eq!(r.state, "fixed", "{r:?}");
        let tag = id3::Tag::read_from_path(&p).unwrap();
        assert_eq!(tag.get("TDRC").and_then(|f| f.content().text()), Some("2020-05-03"));
        assert!(tag.get("TYER").is_none() && tag.get("TDAT").is_none());
        assert_eq!(tag.title(), Some("Song"));
        assert_eq!(probe_and_repair_file(&p, false, None).state, "ok");
        let files: Vec<_> = std::fs::read_dir(&d.0).unwrap().flatten().collect();
        assert_eq!(files.len(), 1, "no temporary left");
    }

    #[test]
    fn a_file_that_cannot_be_fixed_is_left_exactly_as_it_was() {
        let Some(ff) = waxlab_media::ffmpeg_for_test("a_file_that_cannot_be_fixed_is_left_exactly_as_it_was") else {
            return;
        };
        let d = Dir::new("broken");
        for name in ["bad.mp3", "bad.flac"] {
            let p = d.0.join(name);
            std::fs::write(&p, b"not audio at all, only bytes").unwrap();
            let r = probe_and_repair_file(&p, false, Some(Path::new(ff)));
            assert_eq!(r.state, "needs_fix", "{name}: {r:?}");
            // No ffmpeg to rebuild with: says so, touches nothing
            let r = probe_and_repair_file(&p, true, None);
            assert_eq!(r.state, "failed", "{name}: {r:?}");
            assert!(
                r.error.as_deref().is_some_and(|e| e.contains("ffmpeg")),
                "{name}: {r:?}"
            );
            // ffmpeg cannot read it either: the rebuild fails, the file stays
            let r = probe_and_repair_file(&p, true, Some(Path::new(ff)));
            assert_eq!(r.state, "failed", "{name}: {r:?}");
            assert_eq!(std::fs::read(&p).unwrap(), b"not audio at all, only bytes", "{name}");
        }
        assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), 2, "no temporary left");
    }

    #[test]
    fn a_healthy_flac_is_ok() {
        if waxlab_media::ffmpeg_for_test("a_healthy_flac_is_ok").is_none() {
            return;
        }
        let d = Dir::new("flac");
        let p = audio(&d.0, "a.flac");
        let r = probe_and_repair_file(&p, true, None);
        assert_eq!((r.state.as_str(), r.issues.len()), ("ok", 0), "{r:?}");
    }
}
