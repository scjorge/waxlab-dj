//! The Apple Music port: what a sync asks of Music. The adapter drives Music with AppleScript
//! (macOS only, [`crate::AppleScriptMusic`]); tests use a fake.
//!
//! Every call is blocking and takes a batch (at most [`BATCH`] items), so a sync can stop between
//! calls. Nothing here deletes a track from the Music library: `set_tracks` only changes which
//! tracks a playlist lists, and `delete_playlist` is only called on playlists the sync created.

/// A persistent id Music gives a track or a playlist
pub type MusicId = String;

/// The most items one call takes
pub const BATCH: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MusicError {
    #[error("the Music app is not installed")]
    NotInstalled,
    /// macOS refused to let the app control Music (Privacy › Automation)
    #[error("permission to control Music was denied")]
    PermissionDenied,
    #[error("Music did not answer in time")]
    Timeout,
    /// The playlist or folder is not in Music any more
    #[error("not found in Music")]
    NotFound,
    #[error("{0}")]
    Failed(String),
}

impl MusicError {
    /// Errors that stop the whole sync: no later call can work either
    pub fn is_fatal(&self) -> bool {
        matches!(self, MusicError::NotInstalled | MusicError::PermissionDenied)
    }
}

pub trait MusicDriver: Send + Sync {
    /// The Music app is on this computer (a quick look, without opening it)
    fn installed(&self) -> bool;
    /// Music is installed and the app may control it (opens Music when it is closed)
    fn check(&self) -> Result<(), MusicError>;
    /// Add files to the Music library, or find them when they are there: one id per path, `None`
    /// when Music could not add that file
    fn add_files(&self, paths: &[String]) -> Result<Vec<Option<MusicId>>, MusicError>;
    /// Which of these tracks are still in Music
    fn tracks_exist(&self, ids: &[MusicId]) -> Result<Vec<bool>, MusicError>;
    /// The folder playlist `id` when it is still in Music (renamed to `name` and moved into
    /// `parent` if it differs), else a new one; its id
    fn ensure_folder(&self, id: Option<&str>, name: &str, parent: Option<&str>) -> Result<MusicId, MusicError>;
    /// The same for a playlist, always inside a folder
    fn ensure_playlist(&self, id: Option<&str>, name: &str, parent: &str) -> Result<MusicId, MusicError>;
    /// Empty the playlist (its tracks stay in the library)
    fn clear(&self, playlist: &str) -> Result<(), MusicError>;
    /// Add these tracks at the end of the playlist, in order
    fn append(&self, playlist: &str, tracks: &[MusicId]) -> Result<(), MusicError>;
    /// How many tracks the playlist lists
    fn count(&self, playlist: &str) -> Result<usize, MusicError>;
    /// Delete a playlist or folder playlist (one the sync created)
    fn delete_playlist(&self, id: &str) -> Result<(), MusicError>;
    /// Make Music read these tracks' tags again
    fn refresh(&self, ids: &[MusicId]) -> Result<(), MusicError>;
}
