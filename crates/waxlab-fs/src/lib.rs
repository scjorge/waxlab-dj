//! `waxlab-fs`: the only place allowed to change the disk (ADR 002).
//!
//! Every operation here keeps the invariants of `docs/refactor/01-arquitetura-alvo.md`: at any
//! instant the original is intact **or** the complete result exists, nothing is overwritten
//! without being asked, folders are merged, and errors are typed.

pub mod error;
pub mod fault;
pub mod fs;
pub mod ops;
pub mod sys;

pub use error::{FsError, FsResult};
pub use fault::{FaultFs, Op};
pub use fs::{FileSystem, RealFs};
pub use ops::{
    copy, create_dir, create_dir_all, delete_permanently, is_leftover_temp, is_temp_name, move_, remove_temp_file,
    rename, rewrite_in_place, trash, unique_dest_path, validate_name, write_atomic, write_via_temp, Conflict, Transfer,
};

/// The real disk, for callers that don't inject a `FileSystem`
pub fn real() -> &'static RealFs {
    static REAL: RealFs = RealFs;
    &REAL
}
