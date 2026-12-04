//! Characterization tests of the Explorer file operations (`waxlab_ui::browser::ExplorerOps`).
//!
//! They freeze the current behavior before the move to `waxlab-fs` (refactor phase 1). Known bugs
//! are written as tests of the CORRECT behavior and marked `#[ignore = "<id> — Fase 1"]`; phase 1
//! removes the ignore when it fixes them (docs/refactor/regressoes.md).
//!
//! Deleting to the trash is not exercised here: it would move files into the real user trash.

use std::fs;
use std::path::{Path, PathBuf};
use waxlab_test_support::TestDir;
use waxlab_ui::browser::ExplorerOps;

fn write(p: &Path, content: &str) -> PathBuf {
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, content).unwrap();
    p.to_path_buf()
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("reading {p:?}: {e}"))
}

/// True when the temp volume ignores letter case (macOS/Windows defaults)
fn case_insensitive(dir: &Path) -> bool {
    let probe = write(&dir.join("case_probe"), "x");
    let insensitive = dir.join("CASE_PROBE").exists();
    fs::remove_file(probe).unwrap();
    insensitive
}

// ---------- copy ----------

#[test]
fn copy_file_keeps_source_and_uses_same_name() {
    let d = TestDir::new("exp_copy");
    let src = write(&d.join("a/song.mp3"), "audio");
    fs::create_dir_all(d.join("b")).unwrap();
    let pairs = ExplorerOps::copy_entries(&[src.clone()], &d.join("b"), false).unwrap();
    assert_eq!(pairs.len(), 1);
    assert_eq!(read(&src), "audio");
    assert_eq!(read(&d.join("b/song.mp3")), "audio");
}

#[test]
fn copy_conflict_without_overwrite_creates_numbered_copies() {
    let d = TestDir::new("exp_copy_conflict");
    let src = write(&d.join("a/song.mp3"), "new");
    write(&d.join("b/song.mp3"), "old");
    ExplorerOps::copy_entries(&[src.clone()], &d.join("b"), false).unwrap();
    ExplorerOps::copy_entries(&[src.clone()], &d.join("b"), false).unwrap();
    assert_eq!(read(&d.join("b/song.mp3")), "old");
    assert_eq!(read(&d.join("b/song (copy).mp3")), "new");
    assert_eq!(read(&d.join("b/song (copy 2).mp3")), "new");
}

#[test]
fn copy_with_overwrite_replaces_destination_content() {
    let d = TestDir::new("exp_copy_over");
    let src = write(&d.join("a/song.mp3"), "new");
    write(&d.join("b/song.mp3"), "old");
    ExplorerOps::copy_entries(&[src], &d.join("b"), true).unwrap();
    assert_eq!(read(&d.join("b/song.mp3")), "new");
}

#[test]
fn copy_folder_is_recursive() {
    let d = TestDir::new("exp_copy_dir");
    write(&d.join("src/Album/01.mp3"), "1");
    write(&d.join("src/Album/CD2/02.mp3"), "2");
    fs::create_dir_all(d.join("dst")).unwrap();
    ExplorerOps::copy_entries(&[d.join("src/Album")], &d.join("dst"), false).unwrap();
    assert_eq!(read(&d.join("dst/Album/01.mp3")), "1");
    assert_eq!(read(&d.join("dst/Album/CD2/02.mp3")), "2");
    assert!(d.join("src/Album/01.mp3").exists());
}

#[test]
fn copy_folder_into_itself_is_refused() {
    let d = TestDir::new("exp_copy_self");
    write(&d.join("Album/01.mp3"), "1");
    let err = ExplorerOps::copy_entries(&[d.join("Album")], &d.join("Album"), false);
    assert!(err.is_err());
}

#[test]
fn copy_to_missing_destination_is_refused() {
    let d = TestDir::new("exp_copy_missing");
    let src = write(&d.join("a.mp3"), "x");
    assert!(ExplorerOps::copy_entries(&[src], &d.join("nope"), false).is_err());
}

// ---------- move ----------

#[test]
fn move_file_on_same_volume() {
    let d = TestDir::new("exp_move");
    let src = write(&d.join("a/song.mp3"), "audio");
    fs::create_dir_all(d.join("b")).unwrap();
    ExplorerOps::move_entries(&[src.clone()], &d.join("b"), false).unwrap();
    assert!(!src.exists());
    assert_eq!(read(&d.join("b/song.mp3")), "audio");
}

#[test]
fn move_conflict_without_overwrite_keeps_both() {
    let d = TestDir::new("exp_move_conflict");
    let src = write(&d.join("a/song.mp3"), "new");
    write(&d.join("b/song.mp3"), "old");
    ExplorerOps::move_entries(&[src.clone()], &d.join("b"), false).unwrap();
    assert!(!src.exists());
    assert_eq!(read(&d.join("b/song.mp3")), "old");
    assert_eq!(read(&d.join("b/song (copy).mp3")), "new");
}

#[test]
fn move_file_with_overwrite_replaces_destination() {
    let d = TestDir::new("exp_move_over");
    let src = write(&d.join("a/song.mp3"), "new");
    write(&d.join("b/song.mp3"), "old");
    ExplorerOps::move_entries(&[src.clone()], &d.join("b"), true).unwrap();
    assert!(!src.exists());
    assert_eq!(read(&d.join("b/song.mp3")), "new");
}

#[test]
fn move_folder_into_itself_is_refused() {
    let d = TestDir::new("exp_move_self");
    write(&d.join("Album/01.mp3"), "1");
    assert!(ExplorerOps::move_entries(&[d.join("Album")], &d.join("Album/sub"), false).is_err());
    assert!(d.join("Album/01.mp3").exists());
}

// ---------- delete / rename / mkdir / duplicate ----------

#[test]
fn permanent_delete_removes_files_and_folders() {
    let d = TestDir::new("exp_delete");
    let f = write(&d.join("a.mp3"), "x");
    write(&d.join("dir/b.mp3"), "y");
    let deleted = ExplorerOps::delete_entries(&[f.clone(), d.join("dir"), d.join("missing")], true).unwrap();
    assert_eq!(deleted.len(), 2, "missing paths are ignored");
    assert!(!f.exists() && !d.join("dir").exists());
}

#[test]
fn rename_validates_name_and_conflicts() {
    let d = TestDir::new("exp_rename");
    let f = write(&d.join("a.mp3"), "x");
    write(&d.join("taken.mp3"), "y");
    assert!(ExplorerOps::rename_entry(&f, "").is_err());
    assert!(ExplorerOps::rename_entry(&f, "sub/b.mp3").is_err());
    assert!(ExplorerOps::rename_entry(&f, "sub\\b.mp3").is_err());
    assert!(ExplorerOps::rename_entry(&f, "taken.mp3").is_err());
    assert_eq!(read(&d.join("taken.mp3")), "y");
    ExplorerOps::rename_entry(&f, "  b.mp3  ").unwrap();
    assert_eq!(read(&d.join("b.mp3")), "x");
}

#[test]
fn rename_case_only_changes_the_name() {
    let d = TestDir::new("exp_rename_case");
    let f = write(&d.join("song.mp3"), "x");
    ExplorerOps::rename_entry(&f, "Song.mp3").unwrap();
    assert_eq!(d.names(), vec!["Song.mp3".to_string()]);
    assert_eq!(read(&d.join("Song.mp3")), "x");
}

#[test]
fn create_dir_refuses_existing_and_invalid() {
    let d = TestDir::new("exp_mkdir");
    let p = ExplorerOps::create_dir(d.path(), "New").unwrap();
    assert!(p.is_dir());
    assert!(ExplorerOps::create_dir(d.path(), "New").is_err());
    assert!(ExplorerOps::create_dir(d.path(), "a/b").is_err());
}

#[test]
fn duplicate_creates_copy_suffix_next_to_source() {
    let d = TestDir::new("exp_dup");
    let f = write(&d.join("song.mp3"), "x");
    ExplorerOps::duplicate_entries(&[f.clone()]).unwrap();
    ExplorerOps::duplicate_entries(&[f]).unwrap();
    assert_eq!(d.names(), vec!["song (copy 2).mp3", "song (copy).mp3", "song.mp3"]);
}

// ---------- known bugs (correct behavior; fixed in phase 1) ----------

/// A1: moving a folder with "overwrite" deletes the whole existing destination folder first,
/// losing files that only existed there. Folders must be merged.
#[test]
#[ignore = "A1 — Fase 1"]
fn a1_move_folder_with_overwrite_merges_instead_of_deleting_destination() {
    let d = TestDir::new("exp_a1");
    write(&d.join("src/Album/01.mp3"), "new 01");
    write(&d.join("dst/Album/01.mp3"), "old 01");
    write(&d.join("dst/Album/02.mp3"), "only in destination");
    ExplorerOps::move_entries(&[d.join("src/Album")], &d.join("dst"), true).unwrap();
    assert_eq!(read(&d.join("dst/Album/01.mp3")), "new 01");
    assert_eq!(read(&d.join("dst/Album/02.mp3")), "only in destination");
}

/// A2: the copy used by Explorer (and by move across drives) silently skips symlinks; a move
/// across drives then deletes them with the source.
#[cfg(unix)]
#[test]
#[ignore = "A2 — Fase 1"]
fn a2_copying_a_folder_keeps_symlinks() {
    let d = TestDir::new("exp_a2");
    write(&d.join("src/Album/01.mp3"), "1");
    std::os::unix::fs::symlink("01.mp3", d.join("src/Album/link.mp3")).unwrap();
    fs::create_dir_all(d.join("dst")).unwrap();
    ExplorerOps::copy_entries(&[d.join("src/Album")], &d.join("dst"), false).unwrap();
    let link = d.join("dst/Album/link.mp3");
    assert!(fs::symlink_metadata(&link)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false));
}

/// A4 (copy): the same file spelled with another case is treated as a different destination, and
/// copying a file over itself with "overwrite" truncates it.
#[test]
#[ignore = "A4 — Fase 1"]
fn a4_copy_onto_itself_through_other_case_keeps_content() {
    let d = TestDir::new("exp_a4_copy");
    if !case_insensitive(d.path()) {
        return; // only reachable on case-insensitive volumes
    }
    let src = write(&d.join("Dir/song.mp3"), "precious audio");
    let _ = ExplorerOps::copy_entries(&[src.clone()], &d.join("DIR"), true);
    assert_eq!(read(&src), "precious audio");
}

/// A4 (move): moving a file onto itself through another spelling with "overwrite" deletes the
/// "destination" — which is the source — before renaming.
#[test]
#[ignore = "A4 — Fase 1"]
fn a4_move_onto_itself_through_other_case_keeps_the_file() {
    let d = TestDir::new("exp_a4_move");
    if !case_insensitive(d.path()) {
        return;
    }
    let src = write(&d.join("Dir/song.mp3"), "precious audio");
    let _ = ExplorerOps::move_entries(&[src.clone()], &d.join("DIR"), true);
    assert_eq!(read(&d.join("Dir/song.mp3")), "precious audio");
}
