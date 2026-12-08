//! Fault sweeps: each safe operation is run once to count its steps, then again failing at every
//! step (error with cleanup) and crashing after every step (no cleanup possible). The invariant
//! "the original is intact **or** the complete result exists" is checked after each run.

mod common;

use common::*;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;
use waxlab_fs::{Conflict, FaultFs, FileSystem, FsResult, Op, RealFs};

type Files = BTreeMap<String, String>;

#[derive(Clone, Copy, Debug)]
enum Mode {
    Fail(usize),
    Crash(usize),
}

/// Run `op` under every fault; `check(before, after, failed)` asserts the invariant.
/// `cross_device` makes the first rename report another drive (copy + remove path).
fn sweep(
    name: &str,
    setup: impl Fn(&Path),
    op: impl Fn(&dyn FileSystem, &Path) -> FsResult<()>,
    check: impl Fn(&Files, &Files, bool),
    cross_device: bool,
) {
    sweep_on(name, || FaultFs::new(RealFs), setup, op, check, cross_device);
}

/// [`sweep`] on another disk (`FaultFs::ignore_case` for the case-only paths on every system)
fn sweep_on(
    name: &str,
    disk: impl Fn() -> FaultFs<RealFs>,
    setup: impl Fn(&Path),
    op: impl Fn(&dyn FileSystem, &Path) -> FsResult<()>,
    check: impl Fn(&Files, &Files, bool),
    cross_device: bool,
) {
    let make = |extra: Option<Mode>| {
        let mut f = disk();
        if cross_device {
            f = f.fail_on(Op::Rename, 1, ErrorKind::CrossesDevices);
        }
        match extra {
            Some(Mode::Fail(n)) => f.fail_step(n, ErrorKind::Other),
            Some(Mode::Crash(n)) => f.crash_after(n),
            None => f,
        }
    };
    // Dry run: count the steps
    let d = tmp();
    setup(d.path());
    let before = snapshot(d.path()).0;
    let fs = make(None);
    op(&fs, d.path()).unwrap_or_else(|e| panic!("{name}: clean run failed: {e}"));
    let steps = fs.steps();
    let (after, temps) = snapshot(d.path());
    assert!(temps.is_empty(), "{name}: temporaries left by a clean run: {temps:?}");
    check(&before, &after, false);
    assert!(steps > 1, "{name}: expected several steps");

    let modes = (1..=steps).map(Mode::Fail).chain((0..steps).map(Mode::Crash));
    for mode in modes {
        let d = tmp();
        setup(d.path());
        let before = snapshot(d.path()).0;
        let fs = make(Some(mode));
        let failed = op(&fs, d.path()).is_err();
        let (after, temps) = snapshot(d.path());
        if let Mode::Fail(_) = mode {
            assert!(temps.is_empty(), "{name} {mode:?}: temporaries not cleaned: {temps:?}");
        }
        // A step that only syncs a folder may fail without failing the operation: still checked
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(&before, &after, failed)))
            .unwrap_or_else(|_| panic!("{name}: invariant broken under {mode:?} (failed={failed})\n{after:#?}"));
    }
}

fn get<'a>(m: &'a Files, k: &str) -> Option<&'a str> {
    m.get(k).map(|s| s.as_str())
}

#[test]
fn write_atomic_is_all_or_nothing() {
    sweep(
        "write_atomic",
        |d| {
            write(&d.join("settings.json"), "old");
        },
        |fs, d| waxlab_fs::write_atomic(fs, &d.join("settings.json"), b"new"),
        |_, after, _| {
            let v = get(after, "settings.json");
            assert!(v == Some("old") || v == Some("new"), "got {v:?}");
        },
        false,
    );
}

#[test]
fn a3_copy_replace_never_leaves_a_truncated_file() {
    sweep(
        "copy file replace",
        |d| {
            write(&d.join("a/song.mp3"), "new content");
            write(&d.join("b/song.mp3"), "old content");
        },
        |fs, d| waxlab_fs::copy(fs, &d.join("a/song.mp3"), &d.join("b/song.mp3"), Conflict::Replace).map(|_| ()),
        |_, after, _| {
            assert_eq!(get(after, "a/song.mp3"), Some("new content"), "source intact");
            let v = get(after, "b/song.mp3");
            assert!(
                v == Some("old content") || v == Some("new content"),
                "destination: {v:?}"
            );
        },
        false,
    );
}

#[test]
fn copy_file_replacing_verified_is_all_or_nothing() {
    sweep(
        "copy_file_replacing verified",
        |d| {
            write(&d.join("ref/song.mp3"), "new content");
            write(&d.join("copy/song.mp3"), "old content");
        },
        |fs, d| waxlab_fs::copy_file_replacing(fs, &d.join("ref/song.mp3"), &d.join("copy/song.mp3"), true).map(|_| ()),
        |_, after, _| {
            assert_eq!(get(after, "ref/song.mp3"), Some("new content"), "source intact");
            let v = get(after, "copy/song.mp3");
            assert!(v == Some("old content") || v == Some("new content"), "copy: {v:?}");
        },
        false,
    );
}

/// A copy that a failing drive corrupts is caught when read back: the old file stays, no
/// temporary is left, and the error says the copy differed
#[test]
fn a_corrupt_copy_is_caught_and_the_old_file_kept() {
    let d = tmp();
    let (from, to) = (d.path().join("ref/song.mp3"), d.path().join("copy/song.mp3"));
    write(&from, "new content");
    write(&to, "old content");
    let fs = FaultFs::new(RealFs).corrupt_copy(1);
    let err = waxlab_fs::copy_file_replacing(&fs, &from, &to, true).unwrap_err();
    assert!(matches!(err, waxlab_fs::FsError::Mismatch(_)), "{err:?}");
    assert_eq!(read(&to), "old content");
    assert!(snapshot(d.path()).1.is_empty(), "no temporary left");
    // Without verify the same corruption goes unseen: that is what the option is for
    let fs = FaultFs::new(RealFs).corrupt_copy(1);
    waxlab_fs::copy_file_replacing(&fs, &from, &to, false).unwrap();
    assert_ne!(std::fs::read(&to).unwrap(), b"new content");
}

#[test]
fn copy_folder_merge_keeps_everything() {
    sweep(
        "copy folder merge",
        |d| {
            write(&d.join("src/A/01.mp3"), "new 01");
            write(&d.join("src/A/sub/03.mp3"), "new 03");
            write(&d.join("dst/A/01.mp3"), "old 01");
            write(&d.join("dst/A/02.mp3"), "dest only");
        },
        |fs, d| waxlab_fs::copy(fs, &d.join("src/A"), &d.join("dst/A"), Conflict::Replace).map(|_| ()),
        |before, after, failed| {
            for (k, v) in before.iter().filter(|(k, _)| k.starts_with("src/")) {
                assert_eq!(get(after, k), Some(v.as_str()), "source {k} intact");
            }
            assert_eq!(get(after, "dst/A/02.mp3"), Some("dest only"));
            let v = get(after, "dst/A/01.mp3");
            assert!(v == Some("old 01") || v == Some("new 01"));
            let v3 = get(after, "dst/A/sub/03.mp3");
            assert!(v3.is_none() || v3 == Some("new 03"));
            if !failed {
                assert_eq!(v, Some("new 01"));
                assert_eq!(v3, Some("new 03"));
            }
        },
        false,
    );
}

/// Moving: every file's content must exist somewhere (source or destination) at all times
fn assert_nothing_lost(before: &Files, after: &Files, src_prefix: &str, dst_prefix: &str) {
    for (k, v) in before {
        if let Some(rel) = k.strip_prefix(src_prefix) {
            let at_src = get(after, k) == Some(v.as_str());
            let at_dst = get(after, &format!("{dst_prefix}{rel}")) == Some(v.as_str());
            assert!(
                at_src || at_dst,
                "{k} lost: neither at the source nor at the destination"
            );
        }
    }
}

#[test]
fn move_file_replace_same_drive() {
    sweep(
        "move file same drive",
        |d| {
            write(&d.join("a/song.mp3"), "new");
            write(&d.join("b/song.mp3"), "old");
        },
        |fs, d| waxlab_fs::move_(fs, &d.join("a/song.mp3"), &d.join("b/song.mp3"), Conflict::Replace).map(|_| ()),
        |before, after, _| {
            assert_nothing_lost(before, after, "a/", "b/");
            let dst = get(after, "b/song.mp3");
            assert!(dst == Some("old") || dst == Some("new"));
            if get(after, "a/song.mp3").is_none() {
                assert_eq!(dst, Some("new"));
            }
        },
        false,
    );
}

#[test]
fn move_file_across_drives_removes_source_last() {
    sweep(
        "move file cross drive",
        |d| {
            write(&d.join("a/song.mp3"), "new");
            write(&d.join("b/song.mp3"), "old");
        },
        |fs, d| waxlab_fs::move_(fs, &d.join("a/song.mp3"), &d.join("b/song.mp3"), Conflict::Replace).map(|_| ()),
        |before, after, failed| {
            assert_nothing_lost(before, after, "a/", "b/");
            if !failed {
                assert_eq!(get(after, "b/song.mp3"), Some("new"));
                assert_eq!(get(after, "a/song.mp3"), None);
            }
        },
        true,
    );
}

#[test]
fn a1_move_folder_merge_same_drive() {
    sweep(
        "move folder merge",
        |d| {
            write(&d.join("src/A/01.mp3"), "new 01");
            write(&d.join("src/A/sub/03.mp3"), "new 03");
            write(&d.join("dst/A/01.mp3"), "old 01");
            write(&d.join("dst/A/02.mp3"), "dest only");
        },
        |fs, d| waxlab_fs::move_(fs, &d.join("src/A"), &d.join("dst/A"), Conflict::Replace).map(|_| ()),
        |before, after, _| {
            assert_nothing_lost(before, after, "src/A/", "dst/A/");
            assert_eq!(
                get(after, "dst/A/02.mp3"),
                Some("dest only"),
                "A1: destination-only file kept"
            );
        },
        false,
    );
}

#[test]
fn move_folder_across_drives() {
    sweep(
        "move folder cross drive",
        |d| {
            write(&d.join("src/A/01.mp3"), "new 01");
            write(&d.join("src/A/sub/03.mp3"), "new 03");
            write(&d.join("src/A/sub/04.mp3"), "new 04");
            std::fs::create_dir(d.join("dst")).unwrap();
        },
        |fs, d| waxlab_fs::move_(fs, &d.join("src/A"), &d.join("dst/A"), Conflict::Replace).map(|_| ()),
        |before, after, failed| {
            assert_nothing_lost(before, after, "src/A/", "dst/A/");
            if !failed {
                assert!(after.keys().all(|k| !k.starts_with("src/")));
            }
        },
        true,
    );
}

#[test]
fn rename_case_only_never_loses_the_file() {
    sweep_on(
        "case rename",
        || FaultFs::new(RealFs).ignore_case(),
        |d| {
            write(&d.join("song.mp3"), "x");
        },
        |fs, d| waxlab_fs::rename(fs, &d.join("song.mp3"), "Song.mp3").map(|_| ()),
        |_, after, failed| {
            // Renamed, or still under its old name; under a crash it may stay at its hidden
            // intermediate name instead (present and recoverable, never a disposable temporary)
            let names: Vec<_> = after.keys().map(String::as_str).collect();
            match names.as_slice() {
                ["Song.mp3"] => {}
                ["song.mp3"] => assert!(failed, "not renamed and no error"),
                [one] => assert!(one.contains(".wlcase-") && !waxlab_fs::is_leftover_temp(one), "{one}"),
                other => panic!("{other:?}"),
            }
            assert!(after.values().all(|v| v == "x"));
        },
        false,
    );
}

#[test]
fn rename_case_only_crash_leaves_a_recoverable_temporary() {
    let d = tmp();
    write(&d.path().join("song.mp3"), "x");
    let fs = FaultFs::new(RealFs).ignore_case().crash_after(1);
    assert!(waxlab_fs::rename(&fs, &d.path().join("song.mp3"), "Song.mp3").is_err());
    // The file now lives only under the intermediate name: it must exist and must NOT look like
    // a disposable temporary, or the library scan would delete it (R-019)
    let names = common::all_names(d.path());
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].contains(".wlcase-"), "{names:?}");
    assert!(!waxlab_fs::is_leftover_temp(&names[0]));
    assert!(!waxlab_fs::remove_temp_file(&RealFs, &d.path().join(&names[0])).unwrap());
    assert!(d.path().join(&names[0]).exists());
}

#[test]
fn rewrite_in_place_is_all_or_nothing() {
    sweep(
        "rewrite_in_place",
        |d| {
            write(&d.join("song.mp3"), "audio old tags");
        },
        |fs, d| {
            waxlab_fs::rewrite_in_place::<waxlab_fs::FsError>(fs, &d.join("song.mp3"), |tmp| {
                std::fs::write(tmp, "audio new tags").unwrap();
                Ok(())
            })
        },
        |_, after, _| {
            let v = get(after, "song.mp3");
            assert!(v == Some("audio old tags") || v == Some("audio new tags"), "got {v:?}");
        },
        false,
    );
}

// ---- 1.7: cancellation between files, progress per file ----

fn cancel_after_two(op: &str) {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let d = common::tmp();
    let src = d.path().join("src");
    let mut rng = common::Lcg(7);
    let total = common::random_tree(&src, &mut rng, 2);
    common::write(&src.join("extra1.mp3"), "e1");
    common::write(&src.join("extra2.mp3"), "e2");
    common::write(&src.join("extra3.mp3"), "e3");
    let (before, _) = common::snapshot(&src);
    let dst = d.path().join("dst");
    // Force the per-file path for the move: a cross-drive rename
    let fs = FaultFs::new(RealFs);
    let fs = if op == "move" {
        fs.fail_on(Op::Rename, 1, ErrorKind::CrossesDevices)
    } else {
        fs
    };
    let cancel = AtomicBool::new(false);
    let seen = AtomicUsize::new(0);
    let progress = |p: &std::path::Path, _bytes: u64| {
        assert!(p.exists(), "reported file exists: {p:?}");
        if seen.fetch_add(1, Ordering::SeqCst) + 1 == 2 {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let ctl = waxlab_fs::Control {
        cancel: Some(&cancel),
        progress: Some(&progress),
    };
    let r = if op == "copy" {
        waxlab_fs::copy_with(&fs, &src, &dst, waxlab_fs::Conflict::Replace, &ctl)
    } else {
        waxlab_fs::move_with(&fs, &src, &dst, waxlab_fs::Conflict::Replace, &ctl)
    };
    assert!(matches!(r, Err(waxlab_fs::FsError::Cancelled)), "{op}: {r:?}");
    assert_eq!(seen.load(Ordering::SeqCst), 2, "{op}: stopped right after the 2nd file");
    let (copied, temps_dst) = common::snapshot(&dst);
    let (left, temps_src) = common::snapshot(&src);
    assert!(temps_dst.is_empty() && temps_src.is_empty(), "{op}: no temporaries");
    assert_eq!(copied.len(), 2, "{op}: exactly two files done");
    // Every file is complete at the destination or still at the source (or both, for copy)
    for (rel, content) in &before {
        let at_dst = copied.get(rel);
        let at_src = left.get(rel);
        assert!(at_dst.is_some() || at_src.is_some(), "{op}: {rel} lost");
        for got in [at_dst, at_src].into_iter().flatten() {
            assert_eq!(got, content, "{op}: {rel} intact");
        }
    }
    assert!(total > 0);
}

#[test]
fn copy_with_cancels_between_files() {
    cancel_after_two("copy");
}

#[test]
fn move_with_cancels_between_files_across_drives() {
    cancel_after_two("move");
}

#[test]
fn a_failed_case_rename_puts_the_old_name_back() {
    // The second rename (intermediate → new name) fails: the file returns to its old name, the
    // only copy never stays hidden under the intermediate one
    let d = tmp();
    write(&d.path().join("song.mp3"), "x");
    let fs = FaultFs::new(RealFs)
        .ignore_case()
        .fail_on(Op::Rename, 2, ErrorKind::Other);
    assert!(waxlab_fs::rename(&fs, &d.path().join("song.mp3"), "Song.mp3").is_err());
    assert_eq!(common::all_names(d.path()), ["song.mp3"]);
    assert_eq!(read(&d.path().join("song.mp3")), "x");
}

#[test]
fn a_case_only_move_renames_and_the_same_name_is_left_alone() {
    let d = tmp();
    let src = write(&d.path().join("song.mp3"), "x");
    let fs = FaultFs::new(RealFs).ignore_case();
    let t = waxlab_fs::move_(&fs, &src, &d.path().join("SONG.mp3"), Conflict::Skip).unwrap();
    assert_eq!((t.files, t.skipped), (1, 0));
    assert_eq!(common::all_names(d.path()), ["SONG.mp3"]);
    let t = waxlab_fs::move_(
        &fs,
        &d.path().join("song.mp3"),
        &d.path().join("song.mp3"),
        Conflict::Skip,
    )
    .unwrap();
    assert_eq!((t.files, t.skipped), (0, 1));
    assert_eq!(read(&d.path().join("SONG.mp3")), "x");
}

#[test]
fn a_new_file_spelled_like_an_existing_one_is_not_written_over_it() {
    // On a disk that ignores case, "Song.mp3" is the existing "song.mp3": copying over it is a
    // conflict, never a silent overwrite
    let d = tmp();
    write(&d.path().join("song.mp3"), "mine");
    let other = write(&d.path().join("in/Song.mp3"), "other");
    let fs = FaultFs::new(RealFs).ignore_case();
    let t = waxlab_fs::copy(&fs, &other, &d.path().join("Song.mp3"), Conflict::Skip).unwrap();
    assert_eq!(t.skipped, 1);
    assert_eq!(read(&d.path().join("song.mp3")), "mine");
    let t = waxlab_fs::copy(&fs, &other, &d.path().join("Song.mp3"), Conflict::KeepBoth).unwrap();
    assert_eq!(t.files, 1);
    assert_eq!(read(&d.path().join("song.mp3")), "mine");
}

#[cfg(unix)]
#[test]
fn renaming_onto_a_link_to_the_same_file_is_refused() {
    // `same_file` follows links: "link.mp3" and "song.mp3" are the same file, but not the same
    // entry, so it is not a case-only rename (which would replace the link)
    let d = tmp();
    write(&d.path().join("song.mp3"), "x");
    std::os::unix::fs::symlink("song.mp3", d.path().join("link.mp3")).unwrap();
    let r = waxlab_fs::rename(&RealFs, &d.path().join("song.mp3"), "link.mp3");
    assert!(matches!(r, Err(waxlab_fs::FsError::AlreadyExists(_))), "{r:?}");
    assert_eq!(read(&d.path().join("song.mp3")), "x");
    assert!(std::fs::symlink_metadata(d.path().join("link.mp3"))
        .unwrap()
        .file_type()
        .is_symlink());
}

#[cfg(unix)]
#[test]
fn a_link_copy_that_fails_leaves_no_temporary() {
    let d = tmp();
    write(&d.path().join("src/song.mp3"), "x");
    std::os::unix::fs::symlink("song.mp3", d.path().join("src/link.mp3")).unwrap();
    std::fs::create_dir(d.path().join("dst")).unwrap();
    let fs = FaultFs::new(RealFs).fail_on(Op::Rename, 1, ErrorKind::Other);
    let r = waxlab_fs::copy(
        &fs,
        &d.path().join("src/link.mp3"),
        &d.path().join("dst/link.mp3"),
        Conflict::Skip,
    );
    assert!(r.is_err());
    assert!(common::all_names(&d.path().join("dst")).is_empty());
}

#[test]
fn temporaries_inside_a_copied_folder_are_left_behind() {
    // A half-written temporary of an interrupted write is not the user's file: never copied
    let d = tmp();
    write(&d.path().join("src/song.mp3"), "x");
    write(&d.path().join("src/.song.mp3.wltmp-1-2"), "half");
    waxlab_fs::copy(&RealFs, &d.path().join("src"), &d.path().join("dst"), Conflict::Skip).unwrap();
    assert_eq!(common::all_names(&d.path().join("dst")), ["song.mp3"]);
}

#[test]
fn the_fault_disk_fails_trash_and_links_and_corrupts_an_empty_copy() {
    let d = tmp();
    let f = write(&d.path().join("a.mp3"), "");
    // Trash refused before the real trash is touched
    let fs = FaultFs::new(RealFs).fail_on(Op::Trash, 1, ErrorKind::Other);
    assert!(fs.trash(std::slice::from_ref(&f)).is_err());
    assert!(f.exists());
    let fs = FaultFs::new(RealFs).fail_on(Op::Symlink, 1, ErrorKind::Other);
    assert!(fs.symlink(&f, &d.path().join("l"), false).is_err());
    // An empty file copied "corrupt" gets a byte: the copy differs from the source
    let fs = FaultFs::new(RealFs).corrupt_copy(1);
    fs.copy_file_new(&f, &d.path().join("b.mp3")).unwrap();
    assert_eq!(read(&d.path().join("b.mp3")), "!");
}
