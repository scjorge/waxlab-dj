//! One item of a same-volume move: renamed in place through waxlab-fs.

use crate::fs_utils::{
    clear_readonly_if_windows, files_look_identical, mtime_secs, unique_dest_path_typed, ClaimedDests,
};
use crate::types::ConflictPolicy;
use anyhow::{anyhow, Error};
use std::fs;
use std::path::{Path, PathBuf};

/// What a same-volume move did with one item
pub(crate) enum FastMove {
    Moved(PathBuf, u64),
    /// The destination already held the same bytes: the source was dropped
    Identical(PathBuf),
    /// Already where it should be
    Noop,
}

pub(crate) fn fast_move_one(
    src: &Path,
    dest_dir: &Path,
    policy: ConflictPolicy,
    claimed: &mut ClaimedDests,
) -> Result<FastMove, Error> {
    let name = src
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("Invalid source filename: {}", src.display()))?;
    let is_dir = src.is_dir();
    let cand = dest_dir.join(name);
    let dst = match policy {
        ConflictPolicy::Rename => unique_dest_path_typed(dest_dir, name, is_dir),
        ConflictPolicy::Overwrite => cand,
        ConflictPolicy::SkipIdentical if cand.exists() && !is_dir => {
            let smeta = fs::metadata(src)?;
            // Same size and date is not proof: the source is only dropped when the content is
            // byte-identical (R-022)
            if files_look_identical(&cand, smeta.len(), mtime_secs(&smeta))
                && crate::verify_files_equal(src, &cand).unwrap_or(false)
            {
                waxlab_fs::delete_permanently(waxlab_fs::real(), src)?;
                return Ok(FastMove::Identical(cand));
            }
            unique_dest_path_typed(dest_dir, name, is_dir)
        }
        ConflictPolicy::SkipIdentical if cand.exists() => unique_dest_path_typed(dest_dir, name, is_dir),
        ConflictPolicy::SkipIdentical => cand,
    };
    let dst = claimed.claim(dst, is_dir);
    if dst == src {
        return Ok(FastMove::Noop);
    }
    // waxlab-fs: an existing file is replaced atomically, an existing folder is merged — never
    // renamed away and deleted (R-021)
    let conflict = if policy == ConflictPolicy::Overwrite {
        if dst.is_file() {
            clear_readonly_if_windows(&dst);
        }
        waxlab_fs::Conflict::Replace
    } else {
        waxlab_fs::Conflict::KeepBoth
    };
    waxlab_fs::move_(waxlab_fs::real(), src, &dst, conflict)?;
    let size = if is_dir {
        0
    } else {
        fs::metadata(&dst).map(|m| m.len()).unwrap_or(0)
    };
    Ok(FastMove::Moved(dst, size))
}
