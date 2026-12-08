//! Edge cases and error paths of the safe operations (refused names, conflicts, missing paths,
//! long names) and of the typed errors.

mod common;

use common::*;
use std::io::{Error, ErrorKind};
use std::path::Path;
use waxlab_fs::{Conflict, FsError, RealFs};

#[test]
fn every_error_has_a_stable_ui_key_and_a_message() {
    let p = Path::new("/x/song.mp3");
    let all = [
        FsError::NotFound(p.into()),
        FsError::AlreadyExists(p.into()),
        FsError::PermissionDenied(p.into()),
        FsError::InUse(p.into()),
        FsError::NoSpace(p.into()),
        FsError::CrossDevice(p.into()),
        FsError::Conflict {
            path: p.into(),
            reason: "r".into(),
        },
        FsError::Invalid("bad".into()),
        FsError::Cancelled,
        FsError::TrashUnavailable {
            path: p.into(),
            reason: "usb".into(),
        },
        FsError::Mismatch(p.into()),
        FsError::Io {
            path: p.into(),
            source: Error::other("boom"),
        },
    ];
    let mut keys = std::collections::HashSet::new();
    for e in &all {
        assert!(e.i18n_key().starts_with("fs.error."));
        assert!(keys.insert(e.i18n_key()), "unique key {}", e.i18n_key());
        assert!(!e.to_string().is_empty());
    }
    assert!(all[0].is_not_found() && !all[1].is_not_found());
}

#[test]
fn io_errors_are_classified_by_kind() {
    let p = Path::new("/x");
    let k = |kind| FsError::from_io(Error::from(kind), p);
    assert!(matches!(k(ErrorKind::NotFound), FsError::NotFound(_)));
    assert!(matches!(k(ErrorKind::AlreadyExists), FsError::AlreadyExists(_)));
    assert!(matches!(k(ErrorKind::PermissionDenied), FsError::PermissionDenied(_)));
    assert!(matches!(k(ErrorKind::StorageFull), FsError::NoSpace(_)));
    assert!(matches!(k(ErrorKind::CrossesDevices), FsError::CrossDevice(_)));
    assert!(matches!(k(ErrorKind::ResourceBusy), FsError::InUse(_)));
    assert!(matches!(k(ErrorKind::Other), FsError::Io { .. }));
}

#[test]
fn the_shared_real_fs_works() {
    let d = tmp();
    let f = d.path().join("a.txt");
    waxlab_fs::write_atomic(waxlab_fs::real(), &f, b"x").unwrap();
    assert_eq!(read(&f), "x");
}

#[test]
fn invalid_names_are_refused_everywhere() {
    let d = tmp();
    let f = write(&d.path().join("a.mp3"), "a");
    for bad in ["", "  ", ".", "..", "a/b", "a\\b", "nul\0"] {
        assert!(
            matches!(waxlab_fs::validate_name(bad), Err(FsError::Invalid(_))),
            "{bad:?}"
        );
        assert!(waxlab_fs::rename(&RealFs, &f, bad).is_err(), "rename {bad:?}");
        assert!(waxlab_fs::create_dir(&RealFs, d.path(), bad).is_err(), "mkdir {bad:?}");
    }
    assert_eq!(waxlab_fs::validate_name("  ok.mp3 ").unwrap(), "ok.mp3");
    assert_eq!(read(&f), "a");
}

#[test]
fn rename_edge_cases() {
    let d = tmp();
    let f = write(&d.path().join("a.mp3"), "a");
    // Same name: nothing to do
    assert_eq!(waxlab_fs::rename(&RealFs, &f, "a.mp3").unwrap(), f);
    // Missing source
    assert!(waxlab_fs::rename(&RealFs, &d.path().join("missing"), "b")
        .unwrap_err()
        .is_not_found());
    // Plain rename
    let b = waxlab_fs::rename(&RealFs, &f, "b.mp3").unwrap();
    assert_eq!(read(&b), "a");
    assert!(!f.exists());
}

#[test]
fn create_dir_edge_cases() {
    let d = tmp();
    let made = waxlab_fs::create_dir(&RealFs, d.path(), "New").unwrap();
    assert!(made.is_dir());
    assert!(matches!(
        waxlab_fs::create_dir(&RealFs, d.path(), "New"),
        Err(FsError::AlreadyExists(_))
    ));
    // create_dir_all: nested, idempotent, refuses a file in the way
    let deep = d.path().join("x/y/z");
    waxlab_fs::create_dir_all(&RealFs, &deep).unwrap();
    waxlab_fs::create_dir_all(&RealFs, &deep).unwrap();
    assert!(deep.is_dir());
    let file = write(&d.path().join("file"), "f");
    assert!(matches!(
        waxlab_fs::create_dir_all(&RealFs, &file),
        Err(FsError::AlreadyExists(_))
    ));
    assert!(waxlab_fs::create_dir_all(&RealFs, &file.join("sub")).is_err());
    assert_eq!(read(&file), "f");
}

#[test]
fn delete_and_copy_of_missing_paths_are_not_found() {
    let d = tmp();
    let missing = d.path().join("missing");
    assert!(waxlab_fs::delete_permanently(&RealFs, &missing)
        .unwrap_err()
        .is_not_found());
    assert!(
        waxlab_fs::copy(&RealFs, &missing, &d.path().join("b"), Conflict::Replace)
            .unwrap_err()
            .is_not_found()
    );
    assert!(
        waxlab_fs::move_(&RealFs, &missing, &d.path().join("b"), Conflict::Replace)
            .unwrap_err()
            .is_not_found()
    );
}

#[test]
fn unique_names_for_folders_files_without_extension_and_many_copies() {
    let d = tmp();
    // A folder name with a dot keeps it whole
    std::fs::create_dir(d.path().join("Album.v2")).unwrap();
    assert_eq!(
        waxlab_fs::unique_dest_path(&RealFs, d.path(), "Album.v2", true),
        d.path().join("Album.v2 (copy)")
    );
    // A file without extension
    write(&d.path().join("README"), "r");
    assert_eq!(
        waxlab_fs::unique_dest_path(&RealFs, d.path(), "README", false),
        d.path().join("README (copy)")
    );
    // Several copies already there
    write(&d.path().join("s.mp3"), "1");
    write(&d.path().join("s (copy).mp3"), "2");
    write(&d.path().join("s (copy 2).mp3"), "3");
    assert_eq!(
        waxlab_fs::unique_dest_path(&RealFs, d.path(), "s.mp3", false),
        d.path().join("s (copy 3).mp3")
    );
    // Free name: unchanged
    assert_eq!(
        waxlab_fs::unique_dest_path(&RealFs, d.path(), "new.mp3", false),
        d.path().join("new.mp3")
    );
}

#[test]
fn temporaries_of_very_long_names_stay_under_the_name_limit() {
    let long = "ç".repeat(200); // 400 bytes
    let target = Path::new("/music").join(format!("{long}.flac"));
    let t = waxlab_fs::ops::temp_path_keeping_ext(&target).unwrap();
    let name = t.file_name().unwrap().to_string_lossy().to_string();
    assert!(name.len() <= 255, "{} bytes", name.len());
    assert!(name.starts_with('.') && name.ends_with(".flac"));
    assert!(waxlab_fs::is_temp_name(&name));
    let plain = waxlab_fs::ops::temp_path_for(&Path::new("/music").join(&long)).unwrap();
    assert!(plain.file_name().unwrap().len() <= 255);
    // No extension: same as the plain temporary
    let t = waxlab_fs::ops::temp_path_keeping_ext(Path::new("/music/noext")).unwrap();
    assert!(waxlab_fs::is_temp_name(&t.file_name().unwrap().to_string_lossy()));
    // Relative name: next to it, in the current folder
    let rel = waxlab_fs::ops::temp_path_for(Path::new("x.mp3")).unwrap();
    assert_eq!(rel.parent(), Some(Path::new(".")));
    // A root has no file name
    assert!(matches!(
        waxlab_fs::ops::temp_path_for(Path::new("/")),
        Err(FsError::Invalid(_))
    ));
}

#[test]
fn leftover_temporaries_are_recognized_but_case_intermediates_never() {
    for name in [
        ".a.mp3.wltmp-1-2",
        "song.onetagger-tmp",
        ".a.wltmp",
        ".a.wlconv.mp3",
        ".a.waxlab_repair.flac",
        ".a.edit-tmp.wav",
    ] {
        assert!(waxlab_fs::is_leftover_temp(name), "{name}");
    }
    for name in ["a.mp3", ".hidden", ".a.mp3.wlcase-1-2", "a.wltmp-1-2"] {
        assert!(!waxlab_fs::is_leftover_temp(name), "{name}");
    }
}

#[test]
fn remove_temp_file_ignores_folders_named_like_temporaries() {
    let d = tmp();
    let dir = d.path().join(".x.wltmp-1-1");
    std::fs::create_dir(&dir).unwrap();
    assert!(!waxlab_fs::remove_temp_file(&RealFs, &dir).unwrap());
    assert!(dir.is_dir());
    let f = write(&d.path().join(".y.wltmp-1-1"), "t");
    assert!(waxlab_fs::remove_temp_file(&RealFs, &f).unwrap());
    assert!(!f.exists());
}

#[test]
fn move_refuses_to_replace_a_folder_by_a_file_and_back() {
    let d = tmp();
    let f = write(&d.path().join("a.mp3"), "a");
    let folder = d.path().join("dir");
    write(&folder.join("x.mp3"), "x");
    assert!(matches!(
        waxlab_fs::move_(&RealFs, &f, &folder, Conflict::Replace),
        Err(FsError::Conflict { .. })
    ));
    let other = write(&d.path().join("b.mp3"), "b");
    assert!(matches!(
        waxlab_fs::move_(&RealFs, &folder, &other, Conflict::Replace),
        Err(FsError::Conflict { .. })
    ));
    assert_eq!(read(&f), "a");
    assert_eq!(read(&folder.join("x.mp3")), "x");
    assert_eq!(read(&other), "b");
}

#[test]
fn transfer_counts_are_reported() {
    let d = tmp();
    let src = d.path().join("src");
    write(&src.join("a.mp3"), "aaaa");
    write(&src.join("b.mp3"), "bb");
    let dst = d.path().join("dst");
    write(&dst.join("a.mp3"), "old");
    let t = waxlab_fs::copy(&RealFs, &src, &dst, Conflict::Replace).unwrap();
    assert_eq!((t.files, t.replaced, t.skipped, t.bytes), (2, 1, 0, 6));
    assert!(!t.is_noop());
    let t = waxlab_fs::copy(&RealFs, &src, &dst, Conflict::Skip).unwrap();
    assert_eq!((t.files, t.skipped), (0, 2));
    assert!(t.is_noop());
}

/// A disk whose copies come out short (failing USB stick, full card that lies)
struct ShortCopies(RealFs);

impl waxlab_fs::FileSystem for ShortCopies {
    fn symlink_metadata(&self, p: &Path) -> waxlab_fs::FsResult<std::fs::Metadata> {
        self.0.symlink_metadata(p)
    }
    fn metadata(&self, p: &Path) -> waxlab_fs::FsResult<std::fs::Metadata> {
        self.0.metadata(p)
    }
    fn read_dir(&self, p: &Path) -> waxlab_fs::FsResult<Vec<std::path::PathBuf>> {
        self.0.read_dir(p)
    }
    fn read_link(&self, p: &Path) -> waxlab_fs::FsResult<std::path::PathBuf> {
        self.0.read_link(p)
    }
    fn canonicalize(&self, p: &Path) -> waxlab_fs::FsResult<std::path::PathBuf> {
        self.0.canonicalize(p)
    }
    fn same_file(&self, a: &Path, b: &Path) -> bool {
        self.0.same_file(a, b)
    }
    fn create_dir(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        self.0.create_dir(p)
    }
    fn copy_file_new(&self, from: &Path, to: &Path) -> waxlab_fs::FsResult<u64> {
        let data = std::fs::read(from).unwrap();
        self.0.write_new(to, &data[..data.len() / 2])?;
        Ok(data.len() as u64)
    }
    fn write_new(&self, p: &Path, data: &[u8]) -> waxlab_fs::FsResult<()> {
        self.0.write_new(p, data)
    }
    fn sync_file(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        self.0.sync_file(p)
    }
    fn sync_dir(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        self.0.sync_dir(p)
    }
    fn rename(&self, from: &Path, to: &Path) -> waxlab_fs::FsResult<()> {
        // Every rename crosses drives, so moves copy
        if from
            .file_name()
            .is_some_and(|n| waxlab_fs::is_temp_name(&n.to_string_lossy()))
        {
            self.0.rename(from, to)
        } else {
            Err(FsError::CrossDevice(to.to_path_buf()))
        }
    }
    fn remove_file(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        self.0.remove_file(p)
    }
    fn remove_dir(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        self.0.remove_dir(p)
    }
    fn symlink(&self, target: &Path, link: &Path, target_is_dir: bool) -> waxlab_fs::FsResult<()> {
        self.0.symlink(target, link, target_is_dir)
    }
    fn trash(&self, paths: &[std::path::PathBuf]) -> waxlab_fs::FsResult<()> {
        self.0.trash(paths)
    }
}

#[test]
fn a_short_copy_is_detected_and_neither_side_is_lost() {
    let d = tmp();
    let src = write(&d.path().join("a.mp3"), "0123456789");
    let dst = write(&d.path().join("b.mp3"), "old");
    let fs = ShortCopies(RealFs);
    let err = waxlab_fs::copy(&fs, &src, &dst, Conflict::Replace).unwrap_err();
    assert!(err.to_string().contains("incomplete"), "{err}");
    let err = waxlab_fs::move_(&fs, &src, &dst, Conflict::Replace).unwrap_err();
    assert!(err.to_string().contains("incomplete"), "{err}");
    assert_eq!(read(&src), "0123456789", "source kept");
    assert_eq!(read(&dst), "old", "destination kept");
    assert_eq!(all_names(d.path()), ["a.mp3", "b.mp3"], "no temporary left");
}

#[cfg(unix)]
#[test]
fn moving_across_drives_replaces_files_and_recreates_symlinks() {
    let d = tmp();
    let fs = waxlab_fs::FaultFs::new(RealFs).fail_on(waxlab_fs::Op::Rename, 1, ErrorKind::CrossesDevices);
    let src = write(&d.path().join("a.mp3"), "new");
    let dst = write(&d.path().join("b.mp3"), "old");
    let t = waxlab_fs::move_(&fs, &src, &dst, Conflict::Replace).unwrap();
    assert_eq!((t.files, t.replaced), (1, 1));
    assert_eq!(read(&dst), "new");
    assert!(!src.exists());

    let fs = waxlab_fs::FaultFs::new(RealFs).fail_on(waxlab_fs::Op::Rename, 1, ErrorKind::CrossesDevices);
    let link = d.path().join("link");
    std::os::unix::fs::symlink("b.mp3", &link).unwrap();
    let moved = d.path().join("link2");
    waxlab_fs::move_(&fs, &link, &moved, Conflict::Replace).unwrap();
    assert_eq!(std::fs::read_link(&moved).unwrap(), Path::new("b.mp3"));
    assert!(std::fs::symlink_metadata(&link).is_err());
}

#[test]
fn copy_file_replacing_refuses_a_folder_and_a_non_file() {
    let d = tmp();
    let file = write(&d.path().join("a.mp3"), "x");
    std::fs::create_dir_all(d.path().join("dir")).unwrap();
    let e = waxlab_fs::copy_file_replacing(&RealFs, &file, &d.path().join("dir"), false).unwrap_err();
    assert!(matches!(e, FsError::Conflict { .. }), "{e:?}");
    let e = waxlab_fs::copy_file_replacing(&RealFs, &d.path().join("dir"), &d.path().join("b"), false).unwrap_err();
    assert!(matches!(e, FsError::Invalid(_)), "{e:?}");
    let n = waxlab_fs::copy_file_replacing(&RealFs, &file, &d.path().join("new.mp3"), true).unwrap();
    assert_eq!((n, read(&d.path().join("new.mp3")).as_str()), (1, "x"));
}
