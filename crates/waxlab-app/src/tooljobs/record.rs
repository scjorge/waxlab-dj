//! Each tool's per-file result as a row of its job log: the state and a short message (the error,
//! or what changed). Kept here so the tools only add one call to their result loop.

use super::{ItemState, JobLog};
use std::path::Path;
use waxlab_fs::FileSystem;

/// A file that failed: `Missing` when it is gone (moved, renamed, drive unplugged), else `Failed`
pub fn failure(fs: &dyn FileSystem, path: &Path) -> ItemState {
    if fs.symlink_metadata(path).is_err() {
        ItemState::Missing
    } else {
        ItemState::Failed
    }
}

fn join(parts: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let s: Vec<String> = parts.into_iter().flatten().filter(|p| !p.is_empty()).collect();
    (!s.is_empty()).then(|| s.join(" · "))
}

impl JobLog {
    pub fn converter(&self, fs: &dyn FileSystem, s: &crate::converter::ConvertStatus) {
        use crate::converter::ConvertState;
        let state = match s.state {
            ConvertState::Done => ItemState::Done,
            ConvertState::Skipped => ItemState::Skipped,
            ConvertState::Failed => failure(fs, &s.path),
        };
        self.file(&s.path, state, s.error.clone(), s.output_path.as_deref());
    }

    /// Only the final step of each file: written, skipped or failed (analyzed, in a dry run)
    pub fn loudness(
        &self,
        fs: &dyn FileSystem,
        config: &waxlab_loudness::LoudnessConfig,
        s: &waxlab_loudness::LoudnessStatus,
    ) {
        use waxlab_loudness::TrackState;
        let t = &s.track;
        let state = match t.state {
            TrackState::Written => ItemState::Done,
            TrackState::Skipped => ItemState::Skipped,
            TrackState::Failed => failure(fs, &t.path),
            // A dry run ends at the analysis; with album gain, at the second report (with the album)
            TrackState::Analyzed if config.dry_run && config.mode.album() == t.album_loudness.is_some() => {
                ItemState::Done
            }
            TrackState::Analyzed => return,
        };
        let msg = join([
            t.error.clone(),
            t.loudness.map(|l| format!("{l:.1} LUFS")),
            t.applied_gain
                .filter(|g| g.abs() >= 0.01)
                .map(|g| format!("{g:+.1} dB applied")),
        ]);
        self.file(&t.path, state, msg, None);
    }

    pub fn renamer(&self, fs: &dyn FileSystem, o: &waxlab_renamer::RenameOutcome) {
        use waxlab_renamer::RenameState;
        let state = match o.state {
            RenameState::Done => ItemState::Done,
            RenameState::Skipped => ItemState::Skipped,
            RenameState::Failed => failure(fs, &o.from),
        };
        self.file(&o.from, state, o.error.clone(), Some(&o.to));
    }

    /// `ok` has nothing to fix; `needs_fix` (a dry run) and `fixed` list what was found / done
    pub fn repair(&self, fs: &dyn FileSystem, r: &waxlab_tag::repair::RepairFileResult) {
        let (state, detail) = match r.state.as_str() {
            "ok" => (ItemState::Skipped, &r.issues),
            "fixed" => (ItemState::Done, &r.actions),
            "needs_fix" => (ItemState::Done, &r.issues),
            _ => (failure(fs, &r.path), &r.issues),
        };
        let msg = join([r.error.clone(), (!detail.is_empty()).then(|| detail.join(", "))]);
        self.file(&r.path, state, msg, None);
    }

    /// Files cut short by Stop (`cancelled`) are not results
    pub fn analyzer(&self, fs: &dyn FileSystem, r: &crate::analyzer::AnalyzerFileResult) {
        let state = match r.state.as_str() {
            "cancelled" => return,
            "failed" | "error" => failure(fs, &r.path),
            "reused" | "skipped" => ItemState::Skipped,
            _ => ItemState::Done,
        };
        let msg = join([
            r.error.clone(),
            r.bpm.map(|b| format!("{b:.0} BPM")),
            r.camelot.clone().or_else(|| r.key.clone()),
            r.detected_genre.clone(),
        ]);
        self.file(&r.path, state, msg, None);
    }

    /// One row per file and platform tried
    pub fn autotag(&self, fs: &dyn FileSystem, w: &waxlab_autotag::TaggingStatusWrap) {
        use waxlab_autotag::TaggingState;
        let s = &w.status;
        let state = match s.status {
            TaggingState::Ok => ItemState::Done,
            TaggingState::Skipped => ItemState::Skipped,
            TaggingState::Error => failure(fs, &s.path),
        };
        let msg = join([Some(w.platform.clone()), s.message.clone()]);
        self.file(&s.path, state, msg, None);
    }
}
