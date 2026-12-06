//! Explorer use case with fakes: what the library and the desktop are told, failures injected
//! with `FaultFs`, and the transfer-job rules. File behavior itself is in
//! `explorer_characterization.rs`.
//!
//! Trash is only exercised with an injected failure: a real trash call would hit the user's trash.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;
use waxlab_app::explorer::{self, TransferOptions};
use waxlab_app::testing::TestApp;
use waxlab_fs::{FaultFs, Op, RealFs};
use waxlab_test_support::TestDir;
use waxlab_transfer::{ConflictPolicy, TransferOp};

fn s(p: &std::path::Path) -> String {
    p.to_string_lossy().to_string()
}

#[test]
fn list_puts_folders_first_marks_audio_and_playlists_and_hides_dot_files() {
    let d = TestDir::new("app_list");
    fs::create_dir(d.join("zeta")).unwrap();
    fs::write(d.join("B.MP3"), b"x").unwrap();
    fs::write(d.join("a.m3u8"), b"#").unwrap();
    fs::write(d.join(".hidden"), b"").unwrap();
    fs::write(d.join("notes.txt"), b"").unwrap();
    let app = TestApp::new();
    let (dir, entries) = explorer::list(&app.ctx, Some(d.path().to_path_buf()), false).unwrap();
    assert_eq!(dir, dunce::canonicalize(d.path()).unwrap());
    let names: Vec<_> = entries.iter().map(|e| e.filename.as_str()).collect();
    assert_eq!(names, ["zeta", "a.m3u8", "B.MP3", "notes.txt"]);
    let mp3 = &entries[2];
    assert!(mp3.is_audio && !mp3.dir && mp3.ext == "mp3" && mp3.size == 1);
    assert!(entries[1].playlist && !entries[1].is_audio);
    let (_, all) = explorer::list(&app.ctx, Some(d.path().to_path_buf()), true).unwrap();
    assert_eq!(all.len(), 5);
}

#[test]
fn list_of_a_file_or_missing_folder_is_an_error() {
    let d = TestDir::new("app_list_err");
    fs::write(d.join("f"), b"").unwrap();
    let app = TestApp::new();
    assert!(explorer::list(&app.ctx, Some(d.join("f")), false).is_err());
    assert!(explorer::list(&app.ctx, Some(d.join("missing")), false).is_err());
}

#[test]
fn rename_tells_the_library_and_a_failed_rename_does_not() {
    let d = TestDir::new("app_rename");
    let f = d.join("old.mp3");
    fs::write(&f, b"audio").unwrap();
    let app = TestApp::new();
    let (a, b) = explorer::rename(&app.ctx, &f, "new.mp3").unwrap();
    assert_eq!(
        (a.as_str(), b.as_str()),
        (s(&f).as_str(), s(&d.join("new.mp3")).as_str())
    );
    assert_eq!(app.library.calls(), [format!("moved {a} -> {b}")]);

    let failing = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(
        Op::Rename,
        1,
        ErrorKind::PermissionDenied,
    )));
    assert!(explorer::rename(&failing.ctx, &d.join("new.mp3"), "x.mp3").is_err());
    assert!(failing.library.calls().is_empty());
    assert_eq!(fs::read(d.join("new.mp3")).unwrap(), b"audio", "file untouched");
}

#[test]
fn trash_refused_leaves_files_and_library_alone() {
    let d = TestDir::new("app_trash");
    let f = d.join("song.mp3");
    fs::write(&f, b"audio").unwrap();
    let app = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(
        Op::Trash,
        1,
        ErrorKind::Unsupported,
    )));
    assert!(explorer::trash_files(&app.ctx, &[s(&f)]).is_err());
    assert!(f.exists());
    assert!(app.library.calls().is_empty());
}

#[test]
fn permanent_delete_reports_only_what_existed_and_tells_the_library() {
    let d = TestDir::new("app_delete");
    let f = d.join("a.mp3");
    fs::write(&f, b"x").unwrap();
    fs::create_dir_all(d.join("dir/sub")).unwrap();
    let app = TestApp::new();
    let gone = explorer::delete(&app.ctx, &[f.clone(), d.join("dir"), d.join("missing")], true).unwrap();
    assert_eq!(gone, [s(&f), s(&d.join("dir"))]);
    assert_eq!(
        app.library.calls(),
        [format!("deleted {}", s(&f)), format!("deleted {}", s(&d.join("dir")))]
    );
    assert!(explorer::delete(&app.ctx, &[d.join("missing")], true)
        .unwrap()
        .is_empty());
}

#[test]
fn move_tells_the_library_every_pair() {
    let d = TestDir::new("app_move");
    fs::create_dir_all(d.join("src")).unwrap();
    fs::create_dir_all(d.join("dst")).unwrap();
    fs::write(d.join("src/a.mp3"), b"a").unwrap();
    let app = TestApp::new();
    let pairs = explorer::move_entries(&app.ctx, &[d.join("src/a.mp3")], &d.join("dst"), false).unwrap();
    assert_eq!(pairs.len(), 1);
    assert_eq!(app.library.calls().len(), 1);
    assert!(d.join("dst/a.mp3").exists() && !d.join("src/a.mp3").exists());
}

#[test]
fn copy_failure_midway_never_touches_the_source_or_leaves_a_partial_file() {
    let d = TestDir::new("app_copy_fault");
    fs::create_dir_all(d.join("dst")).unwrap();
    fs::write(d.join("a.mp3"), b"audio").unwrap();
    fs::write(d.join("dst/a.mp3"), b"old").unwrap();
    // Fail the final rename of the atomic replace
    let app = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(Op::Rename, 1, ErrorKind::Other)));
    assert!(explorer::copy(&app.ctx, &[d.join("a.mp3")], &d.join("dst"), true).is_err());
    assert_eq!(fs::read(d.join("a.mp3")).unwrap(), b"audio");
    assert_eq!(fs::read(d.join("dst/a.mp3")).unwrap(), b"old");
    assert_eq!(
        waxlab_test_support::list_names(&d.join("dst")),
        ["a.mp3"],
        "no temporary left"
    );
}

#[test]
fn open_and_reveal_go_to_the_desktop() {
    let app = TestApp::new();
    explorer::open(&app.ctx, std::path::Path::new("/x/a.mp3"));
    explorer::reveal(&app.ctx, std::path::Path::new("/x/b.mp3"));
    assert_eq!(
        app.desktop.calls(),
        [
            ("open".to_string(), PathBuf::from("/x/a.mp3")),
            ("reveal".to_string(), PathBuf::from("/x/b.mp3"))
        ]
    );
}

#[test]
fn transfer_request_defaults_and_old_overwrite_flag() {
    let src = vec![PathBuf::from("/a")];
    let r = explorer::transfer_request(
        TransferOp::Copy,
        src.clone(),
        Some("/d".into()),
        None,
        TransferOptions::default(),
    );
    assert_eq!(r.options.conflict_policy, ConflictPolicy::Rename);
    assert!(!r.options.verify_checksum && r.options.sanitize_fat_names);

    let r = explorer::transfer_request(
        TransferOp::Move,
        src.clone(),
        Some("/d".into()),
        Some("left".into()),
        TransferOptions {
            overwrite: Some(true),
            ..Default::default()
        },
    );
    assert_eq!(r.options.conflict_policy, ConflictPolicy::Overwrite);
    assert_eq!(r.pane_id.as_deref(), Some("left"));

    // An explicit policy wins over the old flag
    let r = explorer::transfer_request(
        TransferOp::Copy,
        src.clone(),
        Some("/d".into()),
        None,
        TransferOptions {
            overwrite: Some(true),
            conflict_policy: Some(ConflictPolicy::SkipIdentical),
            verify_checksum: Some(true),
            sanitize_fat_names: Some(false),
        },
    );
    assert_eq!(r.options.conflict_policy, ConflictPolicy::SkipIdentical);
    assert!(r.options.verify_checksum && !r.options.sanitize_fat_names);

    // Deletes ignore copy options
    let r = explorer::transfer_request(TransferOp::DeletePermanent, src, None, None, TransferOptions::default());
    assert!(r.dest_dir.is_none());
}

/// 5.2: a disk error reaches the interface with its translatable code and the path
#[test]
fn a_rename_onto_an_existing_name_answers_a_translatable_error() {
    let d = TestDir::new("app_rename_code");
    fs::write(d.join("a.mp3"), b"a").unwrap();
    fs::write(d.join("b.mp3"), b"b").unwrap();
    let app = TestApp::new();
    let v = explorer::rename_reply(&app.ctx, &d.join("a.mp3"), "b.mp3", None);
    assert_eq!(v["action"], "error", "{v}");
    assert_eq!(v["code"], "fs.alreadyExists", "{v}");
    assert!(v["params"]["path"].as_str().unwrap().ends_with("b.mp3"), "{v}");
    assert!(v["message"].as_str().unwrap().contains("b.mp3"), "{v}");
}

/// A move or permanent delete that failed on its second item returned the error without telling
/// the library about the first one, which was already moved or gone
#[test]
fn a_failure_midway_still_tells_the_library_what_already_changed() {
    let d = TestDir::new("app_partial");
    fs::create_dir_all(d.join("src")).unwrap();
    fs::create_dir_all(d.join("dst")).unwrap();
    for n in ["a.mp3", "b.mp3"] {
        fs::write(d.join("src").join(n), b"x").unwrap();
    }
    let srcs = [d.join("src/a.mp3"), d.join("src/b.mp3")];
    let app = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(
        Op::Rename,
        2,
        ErrorKind::PermissionDenied,
    )));
    assert!(explorer::move_entries(&app.ctx, &srcs, &d.join("dst"), false).is_err());
    assert!(d.join("dst/a.mp3").exists() && d.join("src/b.mp3").exists());
    assert_eq!(
        app.library.calls(),
        // The destination is built as dst + name: on Windows that is `dst\\a.mp3`, not `dst/a.mp3`
        [format!("moved {} -> {}", s(&srcs[0]), s(&d.join("dst").join("a.mp3")))]
    );

    let moved = [d.join("dst/a.mp3"), d.join("src/b.mp3")];
    let app = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(
        Op::RemoveFile,
        2,
        ErrorKind::PermissionDenied,
    )));
    assert!(explorer::delete(&app.ctx, &moved, true).is_err());
    assert!(!moved[0].exists() && moved[1].exists());
    assert_eq!(app.library.calls(), [format!("deleted {}", s(&moved[0]))]);
}
