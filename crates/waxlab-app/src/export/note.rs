//! What a row of a sync's log says, as data. The row's `message` holds it as JSON and the
//! interface words it in the user's language (`client/src/logic/jobMessage.ts`), so a log is
//! never English-only nor a generic "failed".

use serde::Serialize;
use std::collections::BTreeMap;
use waxlab_export::music::MusicError;
use waxlab_fs::FsError;

/// What happened to a playlist file (M3U) or a playlist in Music
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportNoteChange")]
pub enum Change {
    Unchanged,
    Created,
    Updated,
}

/// Why an old file or playlist of the destination goes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportDropReason")]
pub enum DropReason {
    /// Its playlist is no longer selected
    NotSelected,
    /// Its playlist was renamed or moved: the file under the old name
    Renamed,
    /// The destination now writes to another folder
    DestinationMoved,
}

/// Where a backup put a file the reference no longer has
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "BackupRemovedTo")]
pub enum RemovedTo {
    Trash,
    /// The hidden removed-files folder of a drive without a trash
    Folder,
    /// Deleted for good (the backup's choice)
    Deleted,
}

/// A Music error, by kind (`detail` keeps Music's own words for the generic one)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportMusicErrorKind")]
pub enum MusicErrorKind {
    NotInstalled,
    Permission,
    Timeout,
    NotFound,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(tag = "note", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ExportNote {
    // Tracks in Music
    AlreadyInMusic,
    AddedToMusic,
    TagsRefreshed,
    /// Music did not import the file because of its format (FLAC, Ogg…): convert it first
    FormatNotInMusic {
        format: String,
    },
    /// Music did not import a file of a format it takes: damaged, protected or unreadable
    NotAddedByMusic,
    // Playlists in Music
    Playlist {
        change: Change,
        tracks: u64,
        /// Music lists another number of tracks than were put in
        music_lists: Option<u64>,
        /// Tracks of the playlist that are not in Music (not added, or missing files)
        not_in_music: u64,
    },
    RemovedFromMusic,
    // M3U files
    M3u {
        change: Change,
        missing: u64,
    },
    EditedOutside,
    NameTaken,
    Trashed {
        why: DropReason,
    },
    LeftEdited {
        why: DropReason,
    },
    // Backups
    /// A file copied into (new) or updated in a backup copy
    BackupCopied {
        change: Change,
    },
    /// Renamed in the copy to the reference's letter case
    BackupRenamed,
    /// A file the reference no longer has, removed from the copy
    BackupRemoved {
        to: RemovedTo,
    },
    /// The copy was left as it was until the user confirms
    BackupConfirm {
        reason: waxlab_export::backup::Confirm,
    },
    /// The copy's drive or folder was not there
    BackupUnavailable,
    /// Removals not done because other files of the copy failed
    BackupRemovalsHeld {
        count: u64,
    },
    // Errors
    Music {
        kind: MusicErrorKind,
        detail: String,
        /// The tags of a track already in Music were not refreshed
        refresh: bool,
    },
    /// A disk error: its code and data when the app knows it (`errors.<code>` in the
    /// interface), else its text
    Failed {
        error: String,
        code: Option<String>,
        params: BTreeMap<String, String>,
    },
}

impl ExportNote {
    pub fn music(e: &MusicError) -> ExportNote {
        Self::music_error(e, false)
    }

    pub fn refresh_failed(e: &MusicError) -> ExportNote {
        Self::music_error(e, true)
    }

    fn music_error(e: &MusicError, refresh: bool) -> ExportNote {
        let (kind, detail) = match e {
            MusicError::NotInstalled => (MusicErrorKind::NotInstalled, String::new()),
            MusicError::PermissionDenied => (MusicErrorKind::Permission, String::new()),
            MusicError::Timeout => (MusicErrorKind::Timeout, String::new()),
            MusicError::NotFound => (MusicErrorKind::NotFound, String::new()),
            MusicError::Failed(d) => (MusicErrorKind::Failed, d.clone()),
        };
        ExportNote::Music { kind, detail, refresh }
    }

    /// Music returned no track for this file: its format, when Music never takes it
    pub fn not_added(path: &str) -> ExportNote {
        match waxlab_media::formats::refused_by_apple_music(path) {
            Some(f) => ExportNote::FormatNotInMusic {
                format: f.id.to_ascii_uppercase(),
            },
            None => ExportNote::NotAddedByMusic,
        }
    }

    pub fn failed(e: &FsError) -> ExportNote {
        let known = crate::errors::describe(e);
        ExportNote::Failed {
            error: e.to_string(),
            code: known.as_ref().map(|c| c.code.to_string()),
            params: known.map(|c| c.params).unwrap_or_default(),
        }
    }

    /// The row's message
    pub fn message(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_is_json_the_interface_reads_by_its_note_field() {
        assert_eq!(
            ExportNote::AddedToMusic.message().as_deref(),
            Some(r#"{"note":"addedToMusic"}"#)
        );
        let n = ExportNote::Playlist {
            change: Change::Created,
            tracks: 3,
            music_lists: Some(2),
            not_in_music: 1,
        };
        assert_eq!(
            n.message().as_deref(),
            Some(r#"{"note":"playlist","change":"created","tracks":3,"musicLists":2,"notInMusic":1}"#)
        );
    }

    // The log said only "Music did not add this file": now the reason, by the file's format
    #[test]
    fn a_file_music_did_not_add_says_why() {
        assert_eq!(
            ExportNote::not_added("/m/a.flac"),
            ExportNote::FormatNotInMusic { format: "FLAC".into() }
        );
        assert_eq!(ExportNote::not_added("/m/a.mp3"), ExportNote::NotAddedByMusic);
        assert_eq!(
            ExportNote::music(&MusicError::Failed("boom".into())),
            ExportNote::Music {
                kind: MusicErrorKind::Failed,
                detail: "boom".into(),
                refresh: false
            }
        );
    }

    #[test]
    fn a_disk_error_carries_its_code_for_the_interface() {
        let n = ExportNote::failed(&FsError::NoSpace("/usb/a.m3u8".into()));
        let ExportNote::Failed { code, params, .. } = n else {
            panic!("{n:?}")
        };
        assert_eq!(code.as_deref(), Some("fs.noSpace"));
        assert_eq!(params["path"], "/usb/a.m3u8");
    }
}
