use anyhow::Error;
use directories::UserDirs;
use dunce::canonicalize;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use waxlab_playlist::{get_files_from_playlist_file, PLAYLIST_EXTENSIONS};
use waxlab_tag::EXTENSIONS;

pub struct FileBrowser {
    playlists: bool,
    files: bool,
}

impl FileBrowser {
    /// List files in dir with a join path or use default directory
    /// returns new path because it can change
    pub fn list_dir_or_default(
        path: Option<PathBuf>,
        subdir: Option<String>,
        playlists: bool,
        files: bool,
        recursive: bool,
    ) -> Result<(PathBuf, Vec<FolderEntry>), Error> {
        let user_dirs = UserDirs::new().ok_or(anyhow!("Invalid home dir!"))?;
        let path = path.unwrap_or(
            user_dirs
                .audio_dir()
                .map(|p| p.to_owned())
                .unwrap_or(user_dirs.home_dir().to_owned()),
        );
        let subdir = subdir.unwrap_or(String::new());
        // Override for playlists
        let path = if !path.is_dir() {
            if subdir == ".." {
                path.parent().ok_or(anyhow!("Invalid playlist parent!"))?.to_owned()
            } else {
                path.to_owned()
            }
        } else {
            canonicalize(path.join(subdir))?
        };
        Ok((path.clone(), Self::list_dir(path, playlists, files, recursive)?))
    }

    /// List files in dir
    pub fn list_dir(
        path: impl AsRef<Path>,
        playlists: bool,
        files: bool,
        recursive: bool,
    ) -> Result<Vec<FolderEntry>, Error> {
        let browser = FileBrowser { playlists, files };
        match recursive {
            true => browser.list_dir_recursive(path),
            false => browser.list_dir_internal(path),
        }
    }

    fn list_dir_internal(&self, path: impl AsRef<Path>) -> Result<Vec<FolderEntry>, Error> {
        // Load playlist tracks
        if !path.as_ref().is_dir() {
            let files = get_files_from_playlist_file(path)?;
            return Ok(files
                .iter()
                .filter_map(|e| self.validate_path(Path::new(e).to_owned()))
                .collect());
        }

        // Load files from directory
        let mut out = vec![];
        for e in std::fs::read_dir(path)? {
            if let Ok(e) = e {
                if let Some(fe) = self.validate_path(e.path()) {
                    out.push(fe);
                }
            }
        }
        out.sort_by(|a, b| {
            a.path
                .to_string_lossy()
                .to_lowercase()
                .cmp(&b.path.to_string_lossy().to_lowercase())
        });
        Ok(out)
    }

    // Get only supported files from all subdirectories
    fn list_dir_recursive(&self, path: impl AsRef<Path>) -> Result<Vec<FolderEntry>, Error> {
        // Check if playlist
        if !path.as_ref().is_dir() {
            return self.list_dir_internal(path);
        }

        let mut out = vec![];
        for e in WalkDir::new(path) {
            if let Ok(e) = e {
                if let Some(fe) = self.validate_path(e.path().to_owned()) {
                    if !fe.dir {
                        out.push(fe);
                    }
                }
            }
        }
        Ok(out)
    }

    // Check if path is supported
    fn validate_path(&self, path: PathBuf) -> Option<FolderEntry> {
        let dir = path.is_dir();
        let mut playlist = false;
        let filename = path.file_name()?.to_str()?.to_owned();
        // Filter extensions
        if !dir {
            // Playlist
            if self.playlists && PLAYLIST_EXTENSIONS.iter().any(|e| filename.to_lowercase().ends_with(e)) {
                playlist = true;
            } else {
                // Music files
                if !self.files || path.extension().is_none() {
                    return None;
                }
                let extension = path.extension().unwrap().to_str()?.to_lowercase();
                if !EXTENSIONS.iter().any(|e| *e == extension) {
                    return None;
                }
            }
        }

        if filename.starts_with('.') {
            return None;
        }
        Some(FolderEntry {
            dir,
            playlist,
            path,
            filename,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderEntry {
    pub path: PathBuf,
    pub filename: String,
    pub dir: bool,
    pub playlist: bool,
}

pub struct FolderBrowser;

impl FolderBrowser {
    /// List all subfolders in a directory
    pub fn list_dir(path: impl AsRef<Path>) -> Result<DirectoryEntry, Error> {
        // Windows root dir override
        #[cfg(target_os = "windows")]
        if path.as_ref().to_string_lossy() == "/" {
            use sysinfo::Disks;
            let disks = Disks::new_with_refreshed_list();
            let disks = disks
                .list()
                .iter()
                .map(|d| DirectoryEntry {
                    path: d.mount_point().to_string_lossy().replace(":\\", ":").into(),
                    children: None,
                })
                .collect::<Vec<_>>();
            return Ok(DirectoryEntry {
                children: Some(disks),
                path: PathBuf::from("/".to_string()),
            });
        }

        // List dir
        let mut folders = std::fs::read_dir(&path)?
            .into_iter()
            .filter_map(|e| match e {
                Ok(e) => {
                    let path = e.path();
                    if path.is_dir() && path.file_name().is_some() {
                        Some(path)
                    } else {
                        None
                    }
                }
                Err(_) => None,
            })
            .collect::<Vec<_>>();
        // Sort
        folders.sort_by(|a, b| {
            a.to_string_lossy()
                .to_lowercase()
                .cmp(&b.to_string_lossy().to_lowercase())
        });
        let children = folders
            .into_iter()
            .map(|f| DirectoryEntry {
                path: f,
                children: None,
            })
            .collect();

        Ok(DirectoryEntry {
            children: Some(children),
            path: path.as_ref().into(),
        })
    }

    /// Generate tree structure from base path
    pub fn generate_base(path: impl AsRef<Path>) -> Result<DirectoryEntry, Error> {
        let mut path = canonicalize(path.as_ref())?;
        let mut last_entry: Option<DirectoryEntry> = None;

        loop {
            let children = Self::list_dir(&path)?;
            // Merge children
            let entry = DirectoryEntry {
                children: Some(
                    children
                        .children
                        .unwrap()
                        .into_iter()
                        .filter_map(|e| match last_entry.as_ref() {
                            Some(last) => {
                                if last.path == e.path {
                                    Some(last.clone())
                                } else {
                                    Some(e)
                                }
                            }
                            None => Some(e),
                        })
                        .collect(),
                ),
                path: path.to_owned(),
            };

            // Go to parent
            last_entry = Some(entry);
            path = match path.parent() {
                Some(parent) => parent.to_owned(),
                None => break,
            }
        }

        Ok(last_entry.unwrap())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<DirectoryEntry>>,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerEntry {
    pub path: PathBuf,
    pub filename: String,
    pub dir: bool,
    pub playlist: bool,
    pub is_audio: bool,
    pub ext: String,
    pub size: u64,
    pub mtime_sec: i64,
    pub readonly: bool,
}

pub struct ExplorerOps;

impl ExplorerOps {
    pub fn list_dir(path: Option<PathBuf>, show_hidden: bool) -> Result<(PathBuf, Vec<ExplorerEntry>), Error> {
        let user_dirs = UserDirs::new().ok_or_else(|| anyhow!("Invalid home dir!"))?;
        let target = path.unwrap_or_else(|| {
            user_dirs
                .audio_dir()
                .map(|p| p.to_owned())
                .unwrap_or_else(|| user_dirs.home_dir().to_owned())
        });
        let canon = canonicalize(&target).unwrap_or(target);
        if !canon.is_dir() {
            return Err(anyhow!("Not a directory: {}", canon.display()));
        }

        let mut entries = Vec::new();
        for entry in std::fs::read_dir(&canon)? {
            let Ok(entry) = entry else { continue };
            let p = entry.path();
            let Some(filename) = p.file_name().and_then(|s| s.to_str()).map(|s| s.to_string()) else {
                continue;
            };
            if !show_hidden && filename.starts_with('.') {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            let dir = meta.is_dir();
            let ext = if dir {
                String::new()
            } else {
                p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_lowercase())
                    .unwrap_or_default()
            };
            let playlist = !dir && PLAYLIST_EXTENSIONS.iter().any(|e| filename.to_lowercase().ends_with(e));
            let is_audio = !dir && !ext.is_empty() && EXTENSIONS.iter().any(|e| *e == ext);
            let mtime_sec = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);

            entries.push(ExplorerEntry {
                path: p,
                filename,
                dir,
                playlist,
                is_audio,
                ext,
                size: if dir { 0 } else { meta.len() },
                mtime_sec,
                readonly: meta.permissions().readonly(),
            });
        }

        entries.sort_by_cached_key(|e| (!e.dir, e.filename.to_lowercase()));

        Ok((canon, entries))
    }

    pub fn unique_dest_path(dst_dir: &Path, name: &str) -> PathBuf {
        let candidate = dst_dir.join(name);
        let is_dir = candidate.is_dir();
        waxlab_transfer::fs_utils::unique_dest_path_typed(dst_dir, name, is_dir)
    }

    fn copy_recursive(src: &Path, dst: &Path) -> Result<(), Error> {
        let meta = std::fs::symlink_metadata(src)?;
        if meta.file_type().is_symlink() {
            return Ok(());
        }
        if meta.is_dir() {
            std::fs::create_dir_all(dst)?;
            for entry in std::fs::read_dir(src)? {
                let entry = entry?;
                let child_src = entry.path();
                let child_dst = dst.join(entry.file_name());
                Self::copy_recursive(&child_src, &child_dst)?;
            }
        } else {
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(src, dst)?;
        }
        Ok(())
    }

    pub fn copy_entries(sources: &[PathBuf], dst_dir: &Path, overwrite: bool) -> Result<Vec<(String, String)>, Error> {
        if !dst_dir.is_dir() {
            return Err(anyhow!("Destination is not a directory: {}", dst_dir.display()));
        }
        let mut pairs = Vec::new();
        for src in sources {
            if !src.exists() {
                continue;
            }
            let name = src
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow!("Invalid source filename: {}", src.display()))?;
            if src.is_dir() && dst_dir.starts_with(src) {
                return Err(anyhow!("Cannot copy a folder into itself: {}", src.display()));
            }
            let dst = if overwrite && dst_dir.join(name) != *src {
                dst_dir.join(name)
            } else {
                Self::unique_dest_path(dst_dir, name)
            };
            if dst == *src {
                continue;
            }
            Self::copy_recursive(src, &dst)?;
            pairs.push((src.to_string_lossy().to_string(), dst.to_string_lossy().to_string()));
        }
        Ok(pairs)
    }

    pub fn move_entries(sources: &[PathBuf], dst_dir: &Path, overwrite: bool) -> Result<Vec<(String, String)>, Error> {
        if !dst_dir.is_dir() {
            return Err(anyhow!("Destination is not a directory: {}", dst_dir.display()));
        }
        let mut pairs = Vec::new();
        for src in sources {
            if !src.exists() {
                continue;
            }
            let name = src
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow!("Invalid source filename: {}", src.display()))?;
            if src.is_dir() && dst_dir.starts_with(src) {
                return Err(anyhow!("Cannot move a folder into itself: {}", src.display()));
            }
            let dst = if overwrite {
                dst_dir.join(name)
            } else {
                Self::unique_dest_path(dst_dir, name)
            };
            if dst == *src {
                continue;
            }
            if overwrite && dst.exists() {
                if dst.is_dir() {
                    std::fs::remove_dir_all(&dst)?;
                } else {
                    std::fs::remove_file(&dst)?;
                }
            }
            if std::fs::rename(src, &dst).is_err() {
                Self::copy_recursive(src, &dst)?;
                if src.is_dir() {
                    std::fs::remove_dir_all(src)?;
                } else {
                    std::fs::remove_file(src)?;
                }
            }
            pairs.push((src.to_string_lossy().to_string(), dst.to_string_lossy().to_string()));
        }
        Ok(pairs)
    }

    pub fn delete_entries(paths: &[PathBuf], permanent: bool) -> Result<Vec<String>, Error> {
        let existing: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
        if existing.is_empty() {
            return Ok(Vec::new());
        }
        if permanent {
            for p in &existing {
                if p.is_dir() {
                    std::fs::remove_dir_all(p)?;
                } else {
                    std::fs::remove_file(p)?;
                }
            }
        } else {
            trash::delete_all(&existing).map_err(|e| anyhow!("Trash error: {e}"))?;
        }
        Ok(existing.into_iter().map(|p| p.to_string_lossy().to_string()).collect())
    }

    pub fn rename_entry(path: &Path, new_name: &str) -> Result<(String, String), Error> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') {
            return Err(anyhow!("Invalid name: {new_name}"));
        }
        let parent = path.parent().ok_or_else(|| anyhow!("No parent directory"))?;
        let dst = parent.join(trimmed);
        if dst == path {
            return Ok((path.to_string_lossy().to_string(), dst.to_string_lossy().to_string()));
        }
        // On case-insensitive volumes (APFS/HFS+/exFAT/NTFS defaults) "track.mp3" -> "Track.mp3"
        // resolves to the same file; that is a case-only rename, not a conflict.
        if dst.exists() && !Self::is_same_entry(path, &dst) {
            return Err(anyhow!("Target already exists: {}", dst.display()));
        }
        if dst.exists() {
            // Case-only rename (R-015): some filesystems (exFAT, SMB shares, Wine) treat a direct
            // rename as a no-op, so go through a temporary name
            let tmp = parent.join(format!(".wl-case-{}-{trimmed}", std::process::id()));
            std::fs::rename(path, &tmp)?;
            if let Err(e) = std::fs::rename(&tmp, &dst) {
                let _ = std::fs::rename(&tmp, path);
                return Err(e.into());
            }
            return Ok((path.to_string_lossy().to_string(), dst.to_string_lossy().to_string()));
        }
        std::fs::rename(path, &dst)?;
        Ok((path.to_string_lossy().to_string(), dst.to_string_lossy().to_string()))
    }

    fn is_same_entry(a: &Path, b: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            match (std::fs::symlink_metadata(a), std::fs::symlink_metadata(b)) {
                (Ok(ma), Ok(mb)) => ma.dev() == mb.dev() && ma.ino() == mb.ino(),
                _ => false,
            }
        }
        #[cfg(not(unix))]
        {
            match (canonicalize(a), canonicalize(b)) {
                (Ok(ca), Ok(cb)) => ca.to_string_lossy().to_lowercase() == cb.to_string_lossy().to_lowercase(),
                _ => false,
            }
        }
    }

    pub fn create_dir(parent: &Path, name: &str) -> Result<PathBuf, Error> {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') {
            return Err(anyhow!("Invalid folder name: {name}"));
        }
        let target = parent.join(trimmed);
        if target.exists() {
            return Err(anyhow!("Folder already exists: {}", target.display()));
        }
        std::fs::create_dir_all(&target)?;
        Ok(target)
    }

    pub fn duplicate_entries(sources: &[PathBuf]) -> Result<Vec<(String, String)>, Error> {
        let mut pairs = Vec::new();
        for src in sources {
            if !src.exists() {
                continue;
            }
            let Some(parent) = src.parent() else { continue };
            let Some(name) = src.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            let dst = Self::unique_dest_path(parent, name);
            Self::copy_recursive(src, &dst)?;
            pairs.push((src.to_string_lossy().to_string(), dst.to_string_lossy().to_string()));
        }
        Ok(pairs)
    }
}
