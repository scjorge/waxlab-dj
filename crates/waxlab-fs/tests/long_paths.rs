//! A5 (task 7.1): paths longer than the 260 characters of Windows' `MAX_PATH`.
//!
//! The Rust standard library turns long paths into `\\?\` paths by itself on Windows, so every
//! operation of the crate that goes through it works past `MAX_PATH` without a manifest. This test
//! proves it on each system (the CI runs it on Windows) and keeps it that way. The recycle bin is
//! not here: it is the Shell's API, never called on a test machine (checklist 7.3).

mod common;

use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use waxlab_fs::{Conflict, FsError, RealFs};

/// A folder of `tmp` nested until its path passes 300 characters
fn deep_dir(root: &Path, tag: &str) -> PathBuf {
    let mut p = root.join(tag);
    let mut level = 0;
    while p.as_os_str().len() <= 300 {
        p = p.join(format!("{level:02} a folder name long enough to pass max path quickly"));
        level += 1;
    }
    p
}

#[test]
fn a5_every_operation_works_on_paths_longer_than_260_characters() {
    let d = tmp();
    let fs_ = &RealFs;
    let src_dir = deep_dir(d.path(), "src");
    let dst_dir = deep_dir(d.path(), "dst");
    assert!(src_dir.as_os_str().len() > 300, "{}", src_dir.display());

    waxlab_fs::create_dir_all(fs_, &src_dir).unwrap();
    waxlab_fs::create_dir_all(fs_, &dst_dir).unwrap();

    // Write, then replace atomically
    let song = src_dir.join("01 - A track with a long name as well.mp3");
    waxlab_fs::write_atomic(fs_, &song, b"one").unwrap();
    waxlab_fs::write_atomic(fs_, &song, b"two").unwrap();
    assert_eq!(read(&song), "two");

    // Copy a file, then copy over it, keeping both
    let copy = dst_dir.join("copy.mp3");
    waxlab_fs::copy(fs_, &song, &copy, Conflict::Replace).unwrap();
    assert_eq!(read(&copy), "two");
    let t = waxlab_fs::copy(fs_, &song, &copy, Conflict::KeepBoth).unwrap();
    assert_ne!(t.dest, copy);
    assert_eq!(read(&t.dest), "two");

    // Rename (also only the case) and move
    let renamed = waxlab_fs::rename(fs_, &copy, "Renamed.mp3").unwrap();
    let renamed = waxlab_fs::rename(fs_, &renamed, "renamed.mp3").unwrap();
    assert_eq!(renamed.file_name().unwrap(), "renamed.mp3");
    let moved = src_dir.join("moved.mp3");
    waxlab_fs::move_(fs_, &renamed, &moved, Conflict::Replace).unwrap();
    assert!(!renamed.exists());
    assert_eq!(read(&moved), "two");

    // Edit in place and write through a temporary
    waxlab_fs::rewrite_in_place::<FsError>(fs_, &song, |p| {
        fs::write(p, "edited").map_err(|e| FsError::from_io(e, p))
    })
    .unwrap();
    assert_eq!(read(&song), "edited");
    let exported = src_dir.join("export.wav");
    waxlab_fs::write_via_temp::<FsError>(fs_, &exported, |p| {
        fs::write(p, "wave").map_err(|e| FsError::from_io(e, p))
    })
    .unwrap();
    assert_eq!(read(&exported), "wave");
    let free = waxlab_fs::unique_dest_path(fs_, &src_dir, "export.wav", false);
    assert!(!free.exists());

    // A whole folder: copy, then move it over the copy (merge)
    let tree = src_dir.join("tree");
    write(&tree.join("sub/inner.flac"), "inner");
    let tree_copy = dst_dir.join("tree");
    waxlab_fs::copy(fs_, &tree, &tree_copy, Conflict::Replace).unwrap();
    assert_eq!(read(&tree_copy.join("sub/inner.flac")), "inner");
    write(&tree.join("sub/inner.flac"), "newer");
    waxlab_fs::move_(fs_, &tree, &tree_copy, Conflict::Replace).unwrap();
    assert!(!tree.exists());
    assert_eq!(read(&tree_copy.join("sub/inner.flac")), "newer");

    // Delete
    waxlab_fs::delete_permanently(fs_, &tree_copy).unwrap();
    assert!(!tree_copy.exists());

    assert_eq!(snapshot(d.path()).1, Vec::<String>::new(), "no temporaries left");
}
