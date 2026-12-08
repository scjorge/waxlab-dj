//! `waxlab-fs`: the only place allowed to change the disk.
//!
//! Every operation here keeps the invariants of CLAUDE.md ("Disk: only `waxlab-fs`"): at any
//! instant the original is intact **or** the complete result exists, nothing is overwritten
//! without being asked, folders are merged, and errors are typed.

// The one crate allowed to call the disk-changing std functions (clippy.toml)
#![allow(clippy::disallowed_methods)]
// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod content;
pub mod error;
pub mod fault;
pub mod fs;
pub mod names;
pub mod ops;
pub mod sys;
pub mod walk;

pub use content::same_content;
pub use error::{FsError, FsResult};
pub use fault::{FaultFs, Op};
pub use fs::{FileSystem, RealFs};
pub use names::sanitize_component;
pub use ops::{
    copy, copy_file_replacing, copy_name, copy_with, create_dir, create_dir_all, delete_permanently, is_leftover_temp,
    is_temp_name, move_, move_with, remove_temp_file, rename, rewrite_in_place, trash, unique_dest_path,
    unique_dest_path_where, validate_name, write_atomic, write_via_temp, Conflict, Control, Transfer,
};
pub use walk::{walk, Visit};

/// The real disk, for callers that don't inject a `FileSystem`
pub fn real() -> &'static RealFs {
    static REAL: RealFs = RealFs;
    &REAL
}
