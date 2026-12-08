//! Contract of the safe operations. Every test runs against `RealFs` and against `FaultFs` with no
//! faults scripted (the decorator must be transparent).

mod common;

use common::*;
use std::fs;
use waxlab_fs::{Conflict, FaultFs, FileSystem, FsError, RealFs};

macro_rules! contract {
    ($($name:ident => $body:expr;)*) => {
        mod real {
            use super::*;
            $( #[test] fn $name() { ($body)(&RealFs as &dyn FileSystem) } )*
        }
        mod fault_transparent {
            use super::*;
            $( #[test] fn $name() { ($body)(&FaultFs::new(RealFs) as &dyn FileSystem) } )*
        }
    };
}

contract! {
    write_atomic_creates_and_replaces => |fs: &dyn FileSystem| {
        let d = tmp();
        let p = d.path().join("settings.json");
        waxlab_fs::write_atomic(fs, &p, b"one").unwrap();
        waxlab_fs::write_atomic(fs, &p, b"two").unwrap();
        assert_eq!(read(&p), "two");
        assert_eq!(snapshot(d.path()).1, Vec::<String>::new(), "no temporaries left");
    };

    copy_file_to_new_path => |fs: &dyn FileSystem| {
        let d = tmp();
        let src = write(&d.path().join("a/song.mp3"), "audio");
        fs::create_dir(d.path().join("b")).unwrap();
        let t = waxlab_fs::copy(fs, &src, &d.path().join("b/song.mp3"), Conflict::Replace).unwrap();
        assert_eq!((t.files, t.replaced, t.bytes), (1, 0, 5));
        assert_eq!(read(&src), "audio");
        assert_eq!(read(&d.path().join("b/song.mp3")), "audio");
    };

    copy_keeps_modification_time => |fs: &dyn FileSystem| {
        let d = tmp();
        let src = write(&d.path().join("a.mp3"), "x");
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
        fs::File::options().write(true).open(&src).unwrap().set_modified(old).unwrap();
        waxlab_fs::copy(fs, &src, &d.path().join("b.mp3"), Conflict::Replace).unwrap();
        assert_eq!(fs::metadata(d.path().join("b.mp3")).unwrap().modified().unwrap(), old);
    };

    copy_conflicts_follow_the_policy => |fs: &dyn FileSystem| {
        let d = tmp();
        let src = write(&d.path().join("a/song.mp3"), "new");
        let dst = write(&d.path().join("b/song.mp3"), "old");
        let t = waxlab_fs::copy(fs, &src, &dst, Conflict::Skip).unwrap();
        assert_eq!((t.files, t.skipped), (0, 1));
        assert_eq!(read(&dst), "old");
        let t = waxlab_fs::copy(fs, &src, &dst, Conflict::KeepBoth).unwrap();
        assert_eq!(t.dest, d.path().join("b/song (copy).mp3"));
        let t = waxlab_fs::copy(fs, &src, &dst, Conflict::KeepBoth).unwrap();
        assert_eq!(t.dest, d.path().join("b/song (copy 2).mp3"));
        let t = waxlab_fs::copy(fs, &src, &dst, Conflict::Replace).unwrap();
        assert_eq!(t.replaced, 1);
        assert_eq!(read(&dst), "new");
    };

    copy_folder_merges_into_existing_folder => |fs: &dyn FileSystem| {
        let d = tmp();
        write(&d.path().join("src/Album/01.mp3"), "new 01");
        write(&d.path().join("src/Album/CD2/03.mp3"), "new 03");
        write(&d.path().join("dst/Album/01.mp3"), "old 01");
        write(&d.path().join("dst/Album/02.mp3"), "only in destination");
        waxlab_fs::copy(fs, &d.path().join("src/Album"), &d.path().join("dst/Album"), Conflict::Replace).unwrap();
        let (files, _) = snapshot(&d.path().join("dst"));
        assert_eq!(files["Album/01.mp3"], "new 01");
        assert_eq!(files["Album/02.mp3"], "only in destination");
        assert_eq!(files["Album/CD2/03.mp3"], "new 03");
    };

    copy_folder_with_skip_adds_only_missing_files => |fs: &dyn FileSystem| {
        let d = tmp();
        write(&d.path().join("src/A/01.mp3"), "new 01");
        write(&d.path().join("src/A/02.mp3"), "new 02");
        write(&d.path().join("dst/A/01.mp3"), "old 01");
        let t = waxlab_fs::copy(fs, &d.path().join("src/A"), &d.path().join("dst/A"), Conflict::Skip).unwrap();
        assert_eq!((t.files, t.skipped), (1, 1));
        assert_eq!(read(&d.path().join("dst/A/01.mp3")), "old 01");
        assert_eq!(read(&d.path().join("dst/A/02.mp3")), "new 02");
    };

    copy_refuses_folder_into_itself => |fs: &dyn FileSystem| {
        let d = tmp();
        write(&d.path().join("Album/01.mp3"), "1");
        let r = waxlab_fs::copy(fs, &d.path().join("Album"), &d.path().join("Album/Album"), Conflict::Replace);
        assert!(matches!(r, Err(FsError::Invalid(_))));
    };

    copy_refuses_to_replace_folder_by_file_and_back => |fs: &dyn FileSystem| {
        let d = tmp();
        let f = write(&d.path().join("a/x"), "file");
        write(&d.path().join("b/x/keep.mp3"), "keep");
        let r = waxlab_fs::copy(fs, &f, &d.path().join("b/x"), Conflict::Replace);
        assert!(matches!(r, Err(FsError::Conflict { .. })));
        assert_eq!(read(&d.path().join("b/x/keep.mp3")), "keep");
        let r = waxlab_fs::copy(fs, &d.path().join("b/x"), &d.path().join("a/x"), Conflict::Replace);
        assert!(matches!(r, Err(FsError::Conflict { .. })));
        assert_eq!(read(&f), "file");
    };

    copy_onto_itself_is_a_noop => |fs: &dyn FileSystem| {
        let d = tmp();
        let f = write(&d.path().join("song.mp3"), "precious");
        let t = waxlab_fs::copy(fs, &f, &f, Conflict::Replace).unwrap();
        assert!(t.is_noop());
        assert_eq!(read(&f), "precious");
    };

    duplicate_in_place_with_keep_both => |fs: &dyn FileSystem| {
        let d = tmp();
        let f = write(&d.path().join("song.mp3"), "x");
        let t = waxlab_fs::copy(fs, &f, &f, Conflict::KeepBoth).unwrap();
        assert_eq!(t.dest, d.path().join("song (copy).mp3"));
        let dir = d.path().join("Album");
        fs::create_dir(&dir).unwrap();
        let t = waxlab_fs::copy(fs, &dir, &dir, Conflict::KeepBoth).unwrap();
        assert_eq!(t.dest, d.path().join("Album (copy)"));
    };

    move_file_and_replace => |fs: &dyn FileSystem| {
        let d = tmp();
        let src = write(&d.path().join("a/song.mp3"), "new");
        let dst = write(&d.path().join("b/song.mp3"), "old");
        let t = waxlab_fs::move_(fs, &src, &dst, Conflict::Replace).unwrap();
        assert_eq!((t.files, t.replaced), (1, 1));
        assert!(!src.exists());
        assert_eq!(read(&dst), "new");
    };

    move_with_skip_and_keep_both => |fs: &dyn FileSystem| {
        let d = tmp();
        let src = write(&d.path().join("a/song.mp3"), "new");
        let dst = write(&d.path().join("b/song.mp3"), "old");
        let t = waxlab_fs::move_(fs, &src, &dst, Conflict::Skip).unwrap();
        assert_eq!(t.skipped, 1);
        assert!(src.exists());
        let t = waxlab_fs::move_(fs, &src, &dst, Conflict::KeepBoth).unwrap();
        assert_eq!(t.dest, d.path().join("b/song (copy).mp3"));
        assert!(!src.exists());
        assert_eq!(read(&dst), "old");
    };

    move_folder_merges_and_keeps_destination_only_files => |fs: &dyn FileSystem| {
        // A1
        let d = tmp();
        write(&d.path().join("src/Album/01.mp3"), "new 01");
        write(&d.path().join("src/Album/CD2/03.mp3"), "new 03");
        write(&d.path().join("dst/Album/01.mp3"), "old 01");
        write(&d.path().join("dst/Album/02.mp3"), "only in destination");
        waxlab_fs::move_(fs, &d.path().join("src/Album"), &d.path().join("dst/Album"), Conflict::Replace).unwrap();
        let (files, _) = snapshot(d.path());
        assert_eq!(files["dst/Album/01.mp3"], "new 01");
        assert_eq!(files["dst/Album/02.mp3"], "only in destination");
        assert_eq!(files["dst/Album/CD2/03.mp3"], "new 03");
        assert!(!d.path().join("src/Album").exists(), "emptied source folder removed");
    };

    move_folder_merge_with_skip_keeps_skipped_sources => |fs: &dyn FileSystem| {
        let d = tmp();
        write(&d.path().join("src/A/01.mp3"), "new 01");
        write(&d.path().join("src/A/02.mp3"), "new 02");
        write(&d.path().join("dst/A/01.mp3"), "old 01");
        waxlab_fs::move_(fs, &d.path().join("src/A"), &d.path().join("dst/A"), Conflict::Skip).unwrap();
        assert_eq!(read(&d.path().join("src/A/01.mp3")), "new 01", "skipped file stays at the source");
        assert_eq!(read(&d.path().join("dst/A/01.mp3")), "old 01");
        assert_eq!(read(&d.path().join("dst/A/02.mp3")), "new 02");
    };

    move_refuses_folder_into_itself => |fs: &dyn FileSystem| {
        let d = tmp();
        write(&d.path().join("Album/01.mp3"), "1");
        let r = waxlab_fs::move_(fs, &d.path().join("Album"), &d.path().join("Album/sub/Album"), Conflict::Replace);
        assert!(r.is_err());
        assert!(d.path().join("Album/01.mp3").exists());
    };

    rename_never_overwrites => |fs: &dyn FileSystem| {
        let d = tmp();
        let f = write(&d.path().join("a.mp3"), "x");
        write(&d.path().join("taken.mp3"), "y");
        assert!(matches!(waxlab_fs::rename(fs, &f, "taken.mp3"), Err(FsError::AlreadyExists(_))));
        assert!(matches!(waxlab_fs::rename(fs, &f, ""), Err(FsError::Invalid(_))));
        assert!(matches!(waxlab_fs::rename(fs, &f, "x/y"), Err(FsError::Invalid(_))));
        assert!(matches!(waxlab_fs::rename(fs, &f, ".."), Err(FsError::Invalid(_))));
        assert_eq!(read(&d.path().join("taken.mp3")), "y");
        let to = waxlab_fs::rename(fs, &f, " b.mp3 ").unwrap();
        assert_eq!(to, d.path().join("b.mp3"));
        assert_eq!(read(&to), "x");
    };

    rename_case_only => |fs: &dyn FileSystem| {
        let d = tmp();
        let f = write(&d.path().join("song.mp3"), "x");
        waxlab_fs::rename(fs, &f, "Song.mp3").unwrap();
        assert_eq!(snapshot(d.path()).0.keys().cloned().collect::<Vec<_>>(), vec!["Song.mp3"]);
    };

    create_dir_and_delete => |fs: &dyn FileSystem| {
        let d = tmp();
        let p = waxlab_fs::create_dir(fs, d.path(), "New").unwrap();
        assert!(p.is_dir());
        assert!(matches!(waxlab_fs::create_dir(fs, d.path(), "New"), Err(FsError::AlreadyExists(_))));
        write(&p.join("x/y.mp3"), "1");
        waxlab_fs::delete_permanently(fs, &p).unwrap();
        assert!(!p.exists());
        waxlab_fs::create_dir_all(fs, &d.path().join("a/b/c")).unwrap();
        assert!(d.path().join("a/b/c").is_dir());
    };
}

// ---------- platform-dependent ----------

#[test]
fn a4_same_file_through_other_case_is_never_destroyed() {
    // The real disk where it ignores case, and a disk that ignores case everywhere (the Linux CI)
    let d = tmp();
    let simulated = FaultFs::new(RealFs).ignore_case();
    let fs: &dyn FileSystem = if case_insensitive(d.path()) {
        &RealFs
    } else {
        &simulated
    };
    let src = write(&d.path().join("Dir/song.mp3"), "precious audio");
    let t = waxlab_fs::copy(fs, &src, &d.path().join("DIR/song.mp3"), Conflict::Replace).unwrap();
    assert!(t.is_noop());
    assert_eq!(read(&src), "precious audio");
    let t = waxlab_fs::move_(fs, &src, &d.path().join("DIR/song.mp3"), Conflict::Replace).unwrap();
    assert_eq!(t.skipped, 1, "the same file under the same name: nothing to do");
    assert_eq!(read(&src), "precious audio");
    // A different file name spelling of the same file: case-only rename
    waxlab_fs::move_(fs, &src, &d.path().join("DIR/Song.mp3"), Conflict::Replace).unwrap();
    assert_eq!(
        snapshot(&d.path().join("Dir")).0.keys().cloned().collect::<Vec<_>>(),
        vec!["Song.mp3"]
    );
}

#[cfg(unix)]
#[test]
fn a2_symlinks_are_copied_and_moved_as_symlinks() {
    let d = tmp();
    write(&d.path().join("src/Album/01.mp3"), "1");
    std::os::unix::fs::symlink("01.mp3", d.path().join("src/Album/link.mp3")).unwrap();
    std::os::unix::fs::symlink("/nonexistent/target", d.path().join("src/Album/dangling")).unwrap();
    waxlab_fs::copy(
        &RealFs,
        &d.path().join("src/Album"),
        &d.path().join("copy"),
        Conflict::Replace,
    )
    .unwrap();
    assert_eq!(
        fs::read_link(d.path().join("copy/link.mp3")).unwrap(),
        std::path::Path::new("01.mp3")
    );
    assert_eq!(
        fs::read_link(d.path().join("copy/dangling")).unwrap(),
        std::path::Path::new("/nonexistent/target")
    );
    waxlab_fs::move_(
        &RealFs,
        &d.path().join("src/Album"),
        &d.path().join("moved"),
        Conflict::Replace,
    )
    .unwrap();
    assert!(fs::symlink_metadata(d.path().join("moved/link.mp3"))
        .unwrap()
        .file_type()
        .is_symlink());
}

#[cfg(unix)]
#[test]
fn delete_never_follows_symlinks() {
    let d = tmp();
    write(&d.path().join("outside/keep.mp3"), "keep");
    fs::create_dir(d.path().join("trashme")).unwrap();
    std::os::unix::fs::symlink(d.path().join("outside"), d.path().join("trashme/link")).unwrap();
    waxlab_fs::delete_permanently(&RealFs, &d.path().join("trashme")).unwrap();
    assert_eq!(read(&d.path().join("outside/keep.mp3")), "keep");
}

#[test]
fn read_only_source_can_be_copied_and_replaced() {
    let d = tmp();
    let src = write(&d.path().join("ro.mp3"), "locked card");
    let mut perms = fs::metadata(&src).unwrap().permissions();
    perms.set_readonly(true);
    fs::set_permissions(&src, perms.clone()).unwrap();
    write(&d.path().join("out/ro.mp3"), "old");
    waxlab_fs::copy(&RealFs, &src, &d.path().join("out/ro.mp3"), Conflict::Replace).unwrap();
    assert_eq!(read(&d.path().join("out/ro.mp3")), "locked card");
    for p in [src, d.path().join("out/ro.mp3")] {
        let mut perms = fs::metadata(&p).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(&p, perms).unwrap();
    }
}

#[test]
fn property_copy_then_move_preserves_random_trees() {
    for seed in 1..=25u64 {
        let d = tmp();
        let mut rng = Lcg(seed);
        let n = random_tree(&d.path().join("src"), &mut rng, 3);
        let (before, _) = snapshot(&d.path().join("src"));
        assert_eq!(before.len(), n);
        let t = waxlab_fs::copy(
            &RealFs,
            &d.path().join("src"),
            &d.path().join("copy"),
            Conflict::Replace,
        )
        .unwrap();
        assert_eq!(t.files as usize, n);
        assert_eq!(snapshot(&d.path().join("copy")).0, before, "seed {seed}");
        // Merge the copy back over a second random tree
        random_tree(&d.path().join("other"), &mut Lcg(seed + 1000), 2);
        let (other_before, _) = snapshot(&d.path().join("other"));
        waxlab_fs::move_(
            &RealFs,
            &d.path().join("copy"),
            &d.path().join("other"),
            Conflict::Replace,
        )
        .unwrap();
        let (merged, temps) = snapshot(&d.path().join("other"));
        assert!(temps.is_empty());
        for (k, v) in &before {
            assert_eq!(&merged[k], v, "seed {seed}: moved file {k}");
        }
        for k in other_before.keys() {
            assert!(merged.contains_key(k), "seed {seed}: destination-only file {k} lost");
        }
        assert!(!d.path().join("copy").exists());
    }
}

// ---------- rewrite_in_place ----------

#[test]
fn rewrite_in_place_edits_through_a_temp_with_the_same_extension() {
    let d = tmp();
    let f = write(&d.path().join("Track 01.flac"), "audio+old tags");
    let mut seen = None;
    waxlab_fs::rewrite_in_place::<FsError>(&RealFs, &f, |tmp| {
        seen = Some(tmp.to_path_buf());
        assert_eq!(
            tmp.extension().unwrap(),
            "flac",
            "writers detect the format by extension"
        );
        assert!(waxlab_fs::is_temp_name(&tmp.file_name().unwrap().to_string_lossy()));
        fs::write(tmp, "audio+new tags").unwrap();
        Ok(())
    })
    .unwrap();
    assert_eq!(read(&f), "audio+new tags");
    assert!(!seen.unwrap().exists());
    assert!(snapshot(d.path()).1.is_empty());
}

#[test]
fn rewrite_in_place_error_leaves_the_original_untouched() {
    let d = tmp();
    let f = write(&d.path().join("a.mp3"), "original");
    let r = waxlab_fs::rewrite_in_place(&RealFs, &f, |tmp| {
        fs::write(tmp, "half written").unwrap();
        Err(FsError::Invalid("writer failed".into()))
    });
    assert!(r.is_err());
    assert_eq!(read(&f), "original");
    assert!(snapshot(d.path()).1.is_empty(), "temporary removed");
}

#[cfg(unix)]
#[test]
fn rewrite_in_place_keeps_symlinks_as_links() {
    let d = tmp();
    let real = write(&d.path().join("real/a.mp3"), "old");
    std::os::unix::fs::symlink(&real, d.path().join("link.mp3")).unwrap();
    waxlab_fs::rewrite_in_place::<FsError>(&RealFs, &d.path().join("link.mp3"), |tmp| {
        fs::write(tmp, "new").unwrap();
        Ok(())
    })
    .unwrap();
    assert!(fs::symlink_metadata(d.path().join("link.mp3"))
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(read(&real), "new");
}

#[test]
fn remove_temp_file_refuses_anything_but_temporaries() {
    let d = tmp();
    let user = write(&d.path().join("song.mp3"), "x");
    let hidden_user = write(&d.path().join(".hidden.mp3"), "x");
    let case = write(&d.path().join(".song.mp3.wlcase-1-0"), "only copy");
    let old_case = write(&d.path().join(".wl-case-1-Song.mp3"), "only copy");
    let tmp1 = write(&d.path().join(".song.mp3.wltmp-1-0"), "partial");
    let legacy = write(&d.path().join(".song.wlconv.1-2.mp3"), "partial");
    for p in [&user, &hidden_user, &case, &old_case] {
        assert!(!waxlab_fs::remove_temp_file(&RealFs, p).unwrap(), "{p:?}");
        assert!(p.exists());
    }
    for p in [&tmp1, &legacy] {
        assert!(waxlab_fs::remove_temp_file(&RealFs, p).unwrap(), "{p:?}");
        assert!(!p.exists());
    }
}

// ---- 1.9: trash refuses clearly, before touching anything ----

#[test]
fn trash_of_a_missing_path_is_not_found_and_moves_nothing() {
    let d = tmp();
    let keep = write(&d.path().join("keep.mp3"), "k");
    let missing = d.path().join("missing.mp3");
    // `keep` is listed first: a partial trash would move it before failing on `missing`
    let r = waxlab_fs::trash(&RealFs, &[keep.clone(), missing]);
    assert!(matches!(r, Err(waxlab_fs::FsError::NotFound(_))), "{r:?}");
    assert_eq!(read(&keep), "k");
}

#[cfg(windows)]
#[test]
fn local_disk_has_a_recycle_bin() {
    let d = tmp();
    assert_eq!(waxlab_fs::sys::windows_no_recycle_bin(d.path()), None);
}

// ---- write_via_temp: base of edit export (R-017), mixdown (R-018) and downloads (R-020) ----

/// R-017: a failing producer (ffmpeg error, Stop) over an existing file left it destroyed
#[test]
fn write_via_temp_failure_leaves_the_existing_file_and_no_temporary() {
    let d = tmp();
    let target = write(&d.path().join("mix.wav"), "original");
    let r: Result<(), FsError> = waxlab_fs::write_via_temp(&RealFs, &target, |tmp| {
        assert!(
            tmp.to_string_lossy().ends_with(".wav"),
            "temp keeps the extension: {tmp:?}"
        );
        fs::write(tmp, "half").unwrap();
        Err(FsError::Cancelled)
    });
    assert!(matches!(r, Err(FsError::Cancelled)));
    assert_eq!(read(&target), "original");
    assert_eq!(all_names(d.path()), vec!["mix.wav"]);
}

#[test]
fn write_via_temp_success_replaces_atomically() {
    let d = tmp();
    let target = write(&d.path().join("mix.wav"), "original");
    let r: Result<(), FsError> = waxlab_fs::write_via_temp(&RealFs, &target, |tmp| {
        fs::write(tmp, "new").unwrap();
        Ok(())
    });
    r.unwrap();
    assert_eq!(read(&target), "new");
    assert_eq!(all_names(d.path()), vec!["mix.wav"]);
}

/// R-020: a download that produced nothing (cut connection) replaced the file with 0 bytes
#[test]
fn write_via_temp_refuses_an_empty_result() {
    let d = tmp();
    let target = write(&d.path().join("song.mp3"), "previous");
    let r: Result<(), FsError> = waxlab_fs::write_via_temp(&RealFs, &target, |tmp| {
        fs::write(tmp, "").unwrap();
        Ok(())
    });
    assert!(r.is_err());
    assert_eq!(read(&target), "previous");
    assert_eq!(all_names(d.path()), vec!["song.mp3"]);
    let fresh = d.path().join("new.mp3");
    let r: Result<(), FsError> = waxlab_fs::write_via_temp(&RealFs, &fresh, |_| Ok(()));
    assert!(r.is_err(), "producer that wrote nothing at all");
    assert!(!fresh.exists());
}

/// R-018: a mixdown named like an existing file overwrote it
#[test]
fn unique_dest_path_never_returns_a_taken_name() {
    let d = tmp();
    let taken = write(&d.path().join("Mix.wav"), "a");
    write(&d.path().join("Mix (copy).wav"), "b");
    let free = waxlab_fs::unique_dest_path(&RealFs, d.path(), "Mix.wav", false);
    assert!(!free.exists(), "{free:?}");
    assert_eq!(free.parent(), taken.parent());
    assert!(free.to_string_lossy().ends_with(".wav"));
}
