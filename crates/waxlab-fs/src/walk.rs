//! Reading a folder tree without changing it: what the Explorer's info adds up (size, files,
//! subfolders). Nothing here writes to the disk.
//!
//! - Links (symbolic links, Windows junctions) inside the tree are not followed: no loops, and
//!   nothing outside the folder is counted. The root itself is followed, since the user picked it.
//! - A file with several hard links is reported once.
//! - A subfolder that cannot be read is reported and the walk goes on.
//! - The visitor stops the walk by returning `ControlFlow::Break`.

use crate::error::FsError;
use crate::fs::FileSystem;
use std::collections::HashSet;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

/// What the walk finds, in no set order
#[derive(Debug)]
pub enum Visit<'a> {
    /// A regular file and its length in bytes
    File { path: &'a Path, len: u64 },
    /// A subfolder (the root is not reported)
    Dir(&'a Path),
    /// A folder or item that could not be read; the walk goes on without it
    Unreadable { path: &'a Path, error: &'a FsError },
}

/// Visit everything under `root` (or `root` itself, when it is a file). Returns `Break` when the
/// visitor stopped it.
pub fn walk(fs: &dyn FileSystem, root: &Path, visit: &mut dyn FnMut(Visit<'_>) -> ControlFlow<()>) -> ControlFlow<()> {
    let meta = match fs.metadata(root) {
        Ok(m) => m,
        Err(error) => {
            return visit(Visit::Unreadable {
                path: root,
                error: &error,
            })
        }
    };
    if !meta.is_dir() {
        return visit(Visit::File {
            path: root,
            len: meta.len(),
        });
    }
    let mut seen: HashSet<(u64, u64)> = HashSet::new();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let children = match fs.read_dir(&dir) {
            Ok(c) => c,
            Err(error) => {
                visit(Visit::Unreadable {
                    path: &dir,
                    error: &error,
                })?;
                continue;
            }
        };
        for child in children {
            let meta = match fs.symlink_metadata(&child) {
                Ok(m) => m,
                Err(error) => {
                    visit(Visit::Unreadable {
                        path: &child,
                        error: &error,
                    })?;
                    continue;
                }
            };
            let kind = meta.file_type();
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                visit(Visit::Dir(&child))?;
                pending.push(child);
            } else if kind.is_file() {
                if let Some(id) = fs.hard_link_id(&child, &meta) {
                    if !seen.insert(id) {
                        continue;
                    }
                }
                visit(Visit::File {
                    path: &child,
                    len: meta.len(),
                })?;
            }
        }
    }
    ControlFlow::Continue(())
}
