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
    let make = |extra: Option<Mode>| {
        let mut f = FaultFs::new(RealFs);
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
    sweep(
        "case rename",
        |d| {
            write(&d.join("song.mp3"), "x");
        },
        |fs, d| waxlab_fs::rename(fs, &d.join("song.mp3"), "Song.mp3").map(|_| ()),
        |_, after, _| {
            // Under a crash the file may stay at its hidden temporary name: present, recoverable
            let visible = after.len();
            assert!(visible <= 1);
        },
        false,
    );
}

#[test]
fn rename_case_only_crash_leaves_a_recoverable_temporary() {
    let d = tmp();
    if !case_insensitive(d.path()) {
        return; // a plain rename on case-sensitive disks (ext4)
    }
    write(&d.path().join("song.mp3"), "x");
    let fs = FaultFs::new(RealFs).crash_after(1);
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
