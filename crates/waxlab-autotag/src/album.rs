//! Per-album tagging: which album each folder belongs to, from the tracks matched so far.

use super::*;

/// For keeping track of per-album tagging
pub(crate) struct AlbumTagContext {
    /// path: stats
    pub(crate) folders: HashMap<PathBuf, AlbumTagFolderStats>,
}

impl AlbumTagContext {
    /// Create new instance
    pub fn new() -> AlbumTagContext {
        AlbumTagContext {
            folders: Default::default(),
        }
    }

    /// Initialize internal counters
    pub fn init(&mut self, paths: &[PathBuf]) {
        for path in paths {
            if let Some(path) = path.parent() {
                let stats = self.folders.entry(path.to_owned()).or_default();
                stats.files += 1;
            }
        }
    }

    /// Save info from tagging status data
    /// Returns (Path, Release ID)
    pub fn process(&mut self, status: &TaggingStatus, config: &TaggerConfig) -> Option<(PathBuf, String)> {
        let release_id = status.release_id.as_ref()?;
        // Get folder path
        let path = status.path.parent()?;
        let stats = self.folders.get_mut(path)?;
        if stats.marked {
            return None;
        }

        let count = match stats.albums.get_mut(release_id) {
            Some(v) => {
                *v = *v + 1;
                *v
            }
            None => {
                stats.albums.insert(release_id.to_string(), 1);
                1
            }
        };

        // Should be considered as
        if (count as f32 / stats.files as f32) >= config.album_tagging_ratio {
            stats.marked = true;
            return Some((path.to_owned(), release_id.to_owned()));
        }
        None
    }

    /// Check if path is marked
    pub fn is_marked(&self, path: impl AsRef<Path>) -> bool {
        if let Some(parent) = path.as_ref().parent() {
            if let Some(stats) = self.folders.get(parent) {
                return stats.marked;
            }
        }
        false
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct AlbumTagFolderStats {
    /// How many files
    pub files: usize,
    /// album_id: count
    pub albums: HashMap<String, usize>,
    /// Is already marked as album
    pub marked: bool,
}

impl AlbumTagFolderStats {
    /// Get album ID with highest count
    pub fn get_album_id(&self) -> Option<String> {
        self.albums.iter().max_by_key(|(_, c)| **c).map(|(i, _)| i.to_string())
    }
}
