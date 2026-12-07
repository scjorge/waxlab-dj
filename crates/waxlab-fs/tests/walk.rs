//! The read-only walk behind the Explorer's info: totals, links, unreadable folders, stopping.

mod common;

use common::{snapshot, tmp, write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use waxlab_fs::{walk, FaultFs, FileSystem, RealFs, Visit};

#[derive(Default, Debug)]
struct Totals {
    files: Vec<(PathBuf, u64)>,
    dirs: Vec<PathBuf>,
    unreadable: Vec<PathBuf>,
}

fn totals(fs: &dyn FileSystem, root: &Path) -> Totals {
    let mut t = Totals::default();
    let flow = walk(fs, root, &mut |v| {
        match v {
            Visit::File { path, len } => t.files.push((path.to_path_buf(), len)),
            Visit::Dir(p) => t.dirs.push(p.to_path_buf()),
            Visit::Unreadable { path, .. } => t.unreadable.push(path.to_path_buf()),
        }
        ControlFlow::Continue(())
    });
    assert_eq!(flow, ControlFlow::Continue(()));
    t
}

fn bytes(t: &Totals) -> u64 {
    t.files.iter().map(|(_, n)| n).sum()
}

#[test]
fn a_folder_adds_up_its_files_and_subfolders_and_writes_nothing() {
    let d = tmp();
    write(&d.path().join("a.mp3"), "12345");
    write(&d.path().join("sub/b.flac"), "123");
    write(&d.path().join("sub/deep/c.wav"), "1234567");
    std::fs::create_dir(d.path().join("empty")).unwrap();
    let before = snapshot(d.path());
    let t = totals(&RealFs, d.path());
    assert_eq!(t.files.len(), 3);
    assert_eq!(bytes(&t), 15);
    assert_eq!(t.dirs.len(), 3, "sub, sub/deep and empty; not the root");
    assert!(t.unreadable.is_empty());
    assert_eq!(snapshot(d.path()), before);
}

#[test]
fn a_file_root_is_that_file_and_a_missing_root_is_unreadable() {
    let d = tmp();
    let f = write(&d.path().join("a.mp3"), "1234");
    let t = totals(&RealFs, &f);
    assert_eq!(t.files, vec![(f, 4)]);
    let t = totals(&RealFs, &d.path().join("gone"));
    assert_eq!(t.unreadable, vec![d.path().join("gone")]);
}

// A subfolder without permission must not hide the rest of the total
#[test]
fn an_unreadable_subfolder_is_reported_and_the_rest_still_counts() {
    let d = tmp();
    write(&d.path().join("a.mp3"), "12345");
    write(&d.path().join("locked/b.mp3"), "123");
    write(&d.path().join("open/c.mp3"), "12");
    let fs = FaultFs::new(RealFs).deny_read_dir(&d.path().join("locked"));
    let t = totals(&fs, d.path());
    assert_eq!(t.unreadable, vec![d.path().join("locked")]);
    assert_eq!(bytes(&t), 7);
    assert_eq!(t.dirs.len(), 2);
}

#[test]
fn the_visitor_stops_the_walk() {
    let d = tmp();
    for i in 0..20 {
        write(&d.path().join(format!("{i}.mp3")), "1");
    }
    let mut seen = 0;
    let flow = walk(&RealFs, d.path(), &mut |_| {
        seen += 1;
        if seen == 5 {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    assert_eq!(flow, ControlFlow::Break(()));
    assert_eq!(seen, 5);
}

// A link back to a parent folder would loop forever, and a link elsewhere would count other files
#[cfg(unix)]
#[test]
fn links_inside_the_tree_are_not_followed() {
    let d = tmp();
    let root = d.path().join("root");
    write(&root.join("a.mp3"), "12345");
    write(&d.path().join("outside/big.wav"), "1234567890");
    std::os::unix::fs::symlink(&root, root.join("loop")).unwrap();
    std::os::unix::fs::symlink(d.path().join("outside"), root.join("elsewhere")).unwrap();
    std::os::unix::fs::symlink(d.path().join("outside/big.wav"), root.join("big.wav")).unwrap();
    let t = totals(&RealFs, &root);
    assert_eq!(bytes(&t), 5);
    assert!(t.dirs.is_empty());
}

#[test]
fn a_hard_linked_file_counts_once() {
    let d = tmp();
    let a = write(&d.path().join("a.mp3"), "12345");
    std::fs::create_dir(d.path().join("sub")).unwrap();
    std::fs::hard_link(&a, d.path().join("sub/same.mp3")).unwrap();
    write(&d.path().join("b.mp3"), "123");
    let t = totals(&RealFs, d.path());
    assert_eq!(t.files.len(), 2);
    assert_eq!(bytes(&t), 8);
}

#[test]
fn a_single_link_file_has_no_hard_link_identity() {
    let d = tmp();
    let a = write(&d.path().join("a.mp3"), "1");
    let meta = std::fs::metadata(&a).unwrap();
    assert_eq!(RealFs.hard_link_id(&a, &meta), None);
    std::fs::hard_link(&a, d.path().join("b.mp3")).unwrap();
    let meta = std::fs::metadata(&a).unwrap();
    let fs = FaultFs::new(RealFs);
    assert!(fs.hard_link_id(&a, &meta).is_some());
    assert_eq!(
        fs.hard_link_id(&a, &meta),
        RealFs.hard_link_id(&d.path().join("b.mp3"), &meta)
    );
}
