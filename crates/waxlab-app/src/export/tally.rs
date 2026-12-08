//! The summary of a sync: what it did, the problems grouped by cause, and the items a retry
//! takes again.

use super::store::ItemState;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportProblemCause")]
pub enum ProblemCause {
    /// A track's file was not there
    MissingFile,
    /// A playlist file could not be written or trashed
    WriteFailed,
    /// A file of the same name that this destination did not write (left as it was)
    NotOurs,
    /// A playlist file changed outside the app since this destination wrote it (left as it was)
    EditedByUser,
    /// Relative paths were asked for, but the track is on another drive
    KeptAbsolute,
    /// macOS did not let the app control Music
    MusicPermission,
    MusicNotInstalled,
    MusicTimeout,
    /// Music refused a file or an operation
    MusicFailed,
    /// A playlist in Music does not list as many tracks as it should
    CountMismatch,
    /// The destination folder was gone
    FolderGone,
    /// A chosen folder or playlist was deleted
    ChoiceGone,
    /// Backup: the reference folder is not there or cannot be read (nothing was changed)
    ReferenceGone,
    /// Backup: the reference folder has no files (nothing was changed)
    ReferenceEmpty,
    /// Backup: a copy's drive or folder is not there
    CopyUnavailable,
    /// Backup: a copy waits for the user's confirmation (left as it was)
    NeedsConfirmation,
    /// Backup: a copy read back did not match the original (the old file was kept)
    ChecksumMismatch,
    /// Backup: removals not done in a copy where other files failed
    RemovalsHeld,
    /// Backup: a file left out, its name collides with another's in the copy
    NameCollision,
    /// Backup: a file where a folder goes (or the reverse), done at the next sync
    Deferred,
    /// Backup: symbolic links are not followed
    LinkSkipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportProblem")]
pub struct Problem {
    pub cause: ProblemCause,
    #[ts(type = "number")]
    pub count: u64,
    /// One of the items, to show
    pub example: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportSyncResult")]
pub enum SyncResult {
    Completed,
    /// Completed, with problems
    Warnings,
    Failed,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportSyncSummary")]
pub struct SyncSummary {
    pub job_id: String,
    #[ts(type = "number")]
    pub started_at: i64,
    #[ts(type = "number")]
    pub finished_at: i64,
    pub result: SyncResult,
    /// A retry of the failed items of the sync before
    pub retry: bool,
    #[ts(type = "number")]
    pub created: u64,
    #[ts(type = "number")]
    pub updated: u64,
    #[ts(type = "number")]
    pub removed: u64,
    #[ts(type = "number")]
    pub unchanged: u64,
    #[ts(type = "number")]
    pub tracks_added: u64,
    #[ts(type = "number")]
    pub tracks_linked: u64,
    #[ts(type = "number")]
    pub missing: u64,
    #[ts(type = "number")]
    pub failed: u64,
    pub problems: Vec<Problem>,
    /// The items a retry takes again (`playlist:<id>`, `library`, `track:<path>`)
    #[serde(default)]
    pub failed_keys: Vec<String>,
}

/// What a sync did so far
#[derive(Debug, Default)]
pub(crate) struct Tally {
    pub created: u64,
    pub updated: u64,
    pub removed: u64,
    pub unchanged: u64,
    pub tracks_added: u64,
    pub tracks_linked: u64,
    pub missing: u64,
    pub failed: u64,
    problems: BTreeMap<ProblemCause, (u64, Option<String>)>,
    pub failed_keys: Vec<String>,
    /// Items as the destination has them now
    pub set: Vec<ItemState>,
    /// Items the destination no longer has
    pub removed_keys: Vec<String>,
    /// A problem that ended the sync
    pub fatal: Option<ProblemCause>,
}

impl Tally {
    pub fn problem(&mut self, cause: ProblemCause, example: &str, count: u64) {
        if count == 0 {
            return;
        }
        let entry = self.problems.entry(cause).or_insert((0, None));
        entry.0 += count;
        if entry.1.is_none() && !example.is_empty() {
            entry.1 = Some(example.to_string());
        }
    }

    /// An item failed: counted, grouped and kept for a retry
    pub fn fail(&mut self, key: &str, cause: ProblemCause, example: &str) {
        self.failed += 1;
        self.problem(cause, example, 1);
        if !self.failed_keys.iter().any(|k| k == key) {
            self.failed_keys.push(key.to_string());
        }
    }

    pub fn summary(self, job_id: &str, started_at: i64, finished_at: i64, stopped: bool, retry: bool) -> SyncSummary {
        let result = if stopped {
            SyncResult::Stopped
        } else if self.fatal.is_some() {
            SyncResult::Failed
        } else if self.failed > 0 && self.created + self.updated + self.removed + self.unchanged == 0 {
            SyncResult::Failed
        } else if !self.problems.is_empty() {
            SyncResult::Warnings
        } else {
            SyncResult::Completed
        };
        SyncSummary {
            job_id: job_id.to_string(),
            started_at,
            finished_at,
            result,
            retry,
            created: self.created,
            updated: self.updated,
            removed: self.removed,
            unchanged: self.unchanged,
            tracks_added: self.tracks_added,
            tracks_linked: self.tracks_linked,
            missing: self.missing,
            failed: self.failed,
            problems: self
                .problems
                .into_iter()
                .map(|(cause, (count, example))| Problem { cause, count, example })
                .collect(),
            failed_keys: self.failed_keys,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_follows_what_happened() {
        let s = |t: Tally, stopped| t.summary("j", 0, 1, stopped, false).result;
        assert_eq!(
            s(
                Tally {
                    created: 1,
                    ..Default::default()
                },
                false
            ),
            SyncResult::Completed
        );
        assert_eq!(s(Tally::default(), true), SyncResult::Stopped);
        let mut t = Tally {
            updated: 1,
            ..Default::default()
        };
        t.fail("playlist:a", ProblemCause::WriteFailed, "/x.m3u8");
        t.fail("playlist:a", ProblemCause::WriteFailed, "/y.m3u8");
        let sum = t.summary("j", 0, 1, false, false);
        assert_eq!(sum.result, SyncResult::Warnings);
        assert_eq!(sum.failed_keys, ["playlist:a"]);
        assert_eq!(
            sum.problems,
            [Problem {
                cause: ProblemCause::WriteFailed,
                count: 2,
                example: Some("/x.m3u8".into())
            }]
        );
        let mut t = Tally::default();
        t.fail("library", ProblemCause::WriteFailed, "");
        assert_eq!(s(t, false), SyncResult::Failed);
    }
}
