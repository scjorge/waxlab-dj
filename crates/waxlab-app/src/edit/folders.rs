//! Folders of the Edit projects (spec `docs/specs/edit-project-folders.md`): labels that group
//! projects in the list, kept in `edit_projects/folders.json` next to the project folders. Not in
//! `index.db`, which is a cache rebuilt from the folders. Every save is atomic; a file that cannot
//! be read is kept aside, never overwritten.

use anyhow::Error;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use waxlab_fs::FileSystem;

/// The version of `folders.json` this code writes and reads
const VERSION: u32 = 1;
/// Longest folder name, in characters
const MAX_NAME: usize = 100;
/// Longest folder id taken from the old `localStorage` data
const MAX_ID: usize = 64;
const FILE: &str = "folders.json";

/// One read-change-write at a time (several windows share the file)
static LOCK: Mutex<()> = Mutex::new(());

/// A folder of the project list
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct EditProjectFolder {
    pub id: String,
    pub name: String,
}

/// The folders the interface kept in `localStorage` (`waxlab_edit_folders_v1`), sent once
#[derive(Debug, Clone, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(default)]
pub struct LegacyFolders {
    pub folders: Vec<EditProjectFolder>,
    /// Project id → folder id
    pub projects: BTreeMap<String, String>,
}

/// The contents of `folders.json`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct FolderFile {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub folders: Vec<EditProjectFolder>,
    /// Project id → folder id
    #[serde(default)]
    pub projects: BTreeMap<String, String>,
}

impl FolderFile {
    fn has_folder(&self, id: &str) -> bool {
        self.folders.iter().any(|f| f.id == id)
    }

    /// Drop the entries of projects that are gone and of folders that no longer exist; true when
    /// something was dropped
    fn prune(&mut self, projects: &HashSet<String>) -> bool {
        let folders: HashSet<String> = self.folders.iter().map(|f| f.id.clone()).collect();
        let before = self.projects.len();
        self.projects.retain(|p, f| projects.contains(p) && folders.contains(f));
        self.projects.len() != before
    }

    fn new_id(&self, now: u64) -> String {
        (1..)
            .map(|n| format!("fld_{now}_{n}"))
            .find(|id| !self.has_folder(id))
            .unwrap_or_default()
    }
}

/// A trimmed name of at most `MAX_NAME` characters; None when blank
pub(super) fn clean_name(name: &str) -> Option<String> {
    let t = name.trim();
    (!t.is_empty()).then(|| t.chars().take(MAX_NAME).collect::<String>().trim_end().to_string())
}

/// `folders.json` of a projects folder
pub(super) struct Folders<'a> {
    fs: &'a dyn FileSystem,
    root: &'a Path,
}

impl<'a> Folders<'a> {
    pub fn new(fs: &'a dyn FileSystem, root: &'a Path) -> Folders<'a> {
        Folders { fs, root }
    }

    fn path(&self) -> PathBuf {
        self.root.join(FILE)
    }

    fn exists(&self) -> bool {
        self.fs.symlink_metadata(&self.path()).is_ok()
    }

    /// The file's contents; none yet is empty. A file that cannot be read (corrupt, or written by
    /// a newer version) is renamed to `folders.json.bak-<ms>` and the folders start empty.
    fn load(&self, now: u64) -> FolderFile {
        let path = self.path();
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return FolderFile::default();
        };
        match serde_json::from_str::<FolderFile>(&raw) {
            Ok(file) if file.version <= VERSION => file,
            other => {
                let why = match other {
                    Ok(f) => format!("version {}", f.version),
                    Err(e) => e.to_string(),
                };
                warn!("Edit project folders unreadable ({why}): kept aside");
                if let Err(e) = waxlab_fs::rename(self.fs, &path, &format!("{FILE}.bak-{now}")) {
                    warn!("Could not keep the unreadable project folders aside");
                    debug!("{e}");
                }
                FolderFile::default()
            }
        }
    }

    fn store(&self, file: &FolderFile) -> Result<(), Error> {
        let file = FolderFile {
            version: VERSION,
            ..file.clone()
        };
        let json = serde_json::to_string_pretty(&file)?;
        waxlab_fs::write_atomic(self.fs, &self.path(), json.as_bytes())?;
        Ok(())
    }

    /// Temporaries of `folders.json` a crash left behind
    fn clean_temps(&self) {
        let prefix = format!(".{FILE}");
        for p in self.fs.read_dir(self.root).unwrap_or_default() {
            let leftover = p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&prefix) && waxlab_fs::is_temp_name(n));
            if leftover {
                let _ = waxlab_fs::remove_temp_file(self.fs, &p);
            }
        }
    }

    /// The folders for the list of `projects` (ids of the project folders on disk), with the map
    /// cleaned up. A failed cleanup save only logs: the list is still right.
    pub fn for_list(&self, projects: &HashSet<String>, now: u64) -> FolderFile {
        let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        self.clean_temps();
        let mut file = self.load(now);
        if file.prune(projects) {
            if let Err(e) = self.store(&file) {
                warn!("Could not save the cleaned project folders");
                debug!("{e}");
            }
        }
        file
    }

    /// Read, change and save. `change` returns false when nothing changed (nothing is written).
    pub fn update(&self, now: u64, change: impl FnOnce(&mut FolderFile) -> bool) -> Result<(), Error> {
        let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let mut file = self.load(now);
        if change(&mut file) {
            self.store(&file)?;
        }
        Ok(())
    }

    /// Import the old `localStorage` folders: only before `folders.json` exists and when some
    /// project exists (a fresh data folder brings nothing back)
    pub fn import_legacy(&self, legacy: LegacyFolders, projects: &HashSet<String>) -> Result<(), Error> {
        let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        if self.exists() || projects.is_empty() || legacy.folders.is_empty() {
            return Ok(());
        }
        let mut file = FolderFile::default();
        for f in legacy.folders {
            let id = f.id.trim().to_string();
            let valid = !id.is_empty() && id.len() <= MAX_ID && !file.has_folder(&id);
            if let (true, Some(name)) = (valid, clean_name(&f.name)) {
                file.folders.push(EditProjectFolder { id, name });
            }
        }
        file.projects = legacy.projects;
        file.prune(projects);
        self.store(&file)
    }
}

/// The changes the actions make, on the loaded file
pub(super) mod change {
    use super::*;

    pub fn create(file: &mut FolderFile, name: &str, now: u64) -> bool {
        let Some(name) = clean_name(name) else { return false };
        let id = file.new_id(now);
        file.folders.push(EditProjectFolder { id, name });
        true
    }

    pub fn rename(file: &mut FolderFile, id: &str, name: &str) -> bool {
        let Some(name) = clean_name(name) else { return false };
        match file.folders.iter_mut().find(|f| f.id == id) {
            Some(f) if f.name != name => {
                f.name = name;
                true
            }
            _ => false,
        }
    }

    /// The folder goes; its projects stay, without a folder
    pub fn delete(file: &mut FolderFile, id: &str) -> bool {
        if !file.has_folder(id) {
            return false;
        }
        file.folders.retain(|f| f.id != id);
        file.projects.retain(|_, f| f != id);
        true
    }

    /// `folder` None: out of any folder. An unknown folder changes nothing.
    pub fn move_project(file: &mut FolderFile, project: &str, folder: Option<&str>) -> bool {
        match folder {
            Some(f) if !file.has_folder(f) => false,
            Some(f) => file.projects.insert(project.to_string(), f.to_string()).as_deref() != Some(f),
            None => file.projects.remove(project).is_some(),
        }
    }
}
