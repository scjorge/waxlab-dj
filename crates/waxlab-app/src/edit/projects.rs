//! The multitrack projects: folders, the index database and imported audio

use super::folders::{change, Folders, LegacyFolders};
use super::EditEvent;
use crate::context::AppContext;
use anyhow::Error;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

// ---- Projects ----

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The multitrack projects: one folder per project (`project.json`, optional `audio/` with copies
/// of the imported files) and an index database for the list
pub struct Projects<'a> {
    ctx: &'a AppContext,
    root: PathBuf,
}

impl<'a> Projects<'a> {
    /// The projects of the app data folder
    pub fn new(ctx: &'a AppContext) -> Result<Projects<'a>, Error> {
        Projects::at(ctx, waxlab_shared::Settings::get_folder()?.join("edit_projects"))
    }

    pub fn at(ctx: &'a AppContext, root: PathBuf) -> Result<Projects<'a>, Error> {
        waxlab_fs::create_dir_all(ctx.fs.as_ref(), &root)?;
        Ok(Projects { ctx, root })
    }

    /// The folder of a project's own audio: imported copies, joined clips
    pub fn audio_dir(&self, id: &str) -> Result<PathBuf, Error> {
        Ok(self.dir(id)?.join("audio"))
    }

    fn dir(&self, id: &str) -> Result<PathBuf, Error> {
        // An id is one folder name: never a path out of the projects folder
        if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\', ':']) {
            return Err(anyhow!("Invalid project id"));
        }
        Ok(self.root.join(id))
    }

    fn index(&self) -> Result<rusqlite::Connection, Error> {
        let conn = rusqlite::Connection::open(self.root.join("index.db"))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS edit_projects_index (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 copy_audio INTEGER NOT NULL,
                 created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL,
                 track_count INTEGER NOT NULL,
                 clip_count INTEGER NOT NULL
             );",
        )?;
        Ok(conn)
    }

    fn index_upsert(&self, v: &Value) -> Result<(), Error> {
        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or_default();
        if id.is_empty() {
            return Ok(());
        }
        let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("Untitled");
        let copy_audio = i64::from(v.get("copyAudio").and_then(|x| x.as_bool()).unwrap_or(true));
        let created_at = v.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(0);
        let updated_at = v.get("updatedAt").and_then(|x| x.as_i64()).unwrap_or(0);
        let count = |k: &str| v.get(k).and_then(|x| x.as_array()).map(|a| a.len() as i64).unwrap_or(0);
        self.index()?.execute(
            "INSERT INTO edit_projects_index (id, name, copy_audio, created_at, updated_at, track_count, clip_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 copy_audio = excluded.copy_audio,
                 created_at = excluded.created_at,
                 updated_at = excluded.updated_at,
                 track_count = excluded.track_count,
                 clip_count = excluded.clip_count",
            rusqlite::params![
                id,
                name,
                copy_audio,
                created_at,
                updated_at,
                count("tracks"),
                count("clips")
            ],
        )?;
        Ok(())
    }

    /// The ids of the project folders on disk (a folder with a `project.json`)
    fn disk_ids(&self) -> Result<HashSet<String>, Error> {
        let mut ids = HashSet::new();
        for path in self.ctx.fs.read_dir(&self.root)? {
            let is_project = self.ctx.fs.metadata(&path).is_ok_and(|m| m.is_dir())
                && self.ctx.fs.metadata(&path.join("project.json")).is_ok();
            if is_project {
                if let Some(id) = path.file_name().and_then(|n| n.to_str()) {
                    ids.insert(id.to_string());
                }
            }
        }
        Ok(ids)
    }

    fn folders(&self) -> Folders<'_> {
        Folders::new(self.ctx.fs.as_ref(), &self.root)
    }

    /// `editProjectsList {projects, folders}`, most recent first. The index follows the folders:
    /// projects missing from it are added, deleted folders are dropped; so does the folder map.
    pub fn list(&self) -> Result<Value, Error> {
        let conn = self.index()?;
        let disk_ids = self.disk_ids()?;
        let mut indexed_ids = std::collections::HashSet::new();
        {
            let mut stmt = conn.prepare("SELECT id FROM edit_projects_index")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            for id in rows.flatten() {
                indexed_ids.insert(id);
            }
        }
        for id in disk_ids.difference(&indexed_ids) {
            if let Ok(v) = self.read(id) {
                let _ = self.index_upsert(&v);
            }
        }
        for id in indexed_ids.difference(&disk_ids) {
            let _ = conn.execute("DELETE FROM edit_projects_index WHERE id = ?1", rusqlite::params![id]);
        }
        let mut stmt = conn.prepare(
            "SELECT id, name, copy_audio, created_at, updated_at, track_count, clip_count
             FROM edit_projects_index
             ORDER BY updated_at DESC",
        )?;
        let folder_file = self.folders().for_list(&disk_ids, now_ms());
        let projects: Vec<EditProjectSummary> = stmt
            .query_map([], |row| {
                Ok(EditProjectSummary {
                    id: row.get::<_, String>(0)?,
                    name: row.get::<_, String>(1)?,
                    copy_audio: row.get::<_, i64>(2)? != 0,
                    created_at: row.get::<_, i64>(3)? as u64,
                    updated_at: row.get::<_, i64>(4)? as u64,
                    track_count: row.get::<_, i64>(5)? as usize,
                    clip_count: row.get::<_, i64>(6)? as usize,
                    folder_id: None,
                })
            })?
            .filter_map(|r| r.ok())
            .map(|mut p: EditProjectSummary| {
                p.folder_id = folder_file.projects.get(&p.id).cloned();
                p
            })
            .collect();
        Ok(EditEvent::EditProjectsList {
            projects,
            folders: folder_file.folders,
        }
        .into())
    }

    // ---- Folders (spec docs/specs/edit-project-folders.md) ----

    /// A new folder (a blank name creates none): the new list
    pub fn folder_create(&self, name: &str) -> Result<Value, Error> {
        let now = now_ms();
        self.folders().update(now, |f| change::create(f, name, now))?;
        self.list()
    }

    /// Rename a folder (a blank name or an unknown id changes nothing): the new list
    pub fn folder_rename(&self, id: &str, name: &str) -> Result<Value, Error> {
        self.folders().update(now_ms(), |f| change::rename(f, id, name))?;
        self.list()
    }

    /// Delete a folder; its projects stay, without a folder: the new list
    pub fn folder_delete(&self, id: &str) -> Result<Value, Error> {
        self.folders().update(now_ms(), |f| change::delete(f, id))?;
        self.list()
    }

    /// Put a project in a folder, or out of any (`None`). An unknown or unsafe project id, or an
    /// unknown folder, changes nothing: the new list
    pub fn move_to_folder(&self, project_id: &str, folder_id: Option<&str>) -> Result<Value, Error> {
        let exists = self
            .dir(project_id)
            .is_ok_and(|d| self.ctx.fs.metadata(&d.join("project.json")).is_ok());
        if exists {
            self.folders()
                .update(now_ms(), |f| change::move_project(f, project_id, folder_id))?;
        }
        self.list()
    }

    /// Import the folders the interface kept in `localStorage`, once: the new list
    pub fn import_legacy_folders(&self, legacy: LegacyFolders) -> Result<Value, Error> {
        self.folders().import_legacy(legacy, &self.disk_ids()?)?;
        self.list()
    }

    fn read(&self, id: &str) -> Result<Value, Error> {
        let raw = std::fs::read_to_string(self.dir(id)?.join("project.json"))?;
        Ok(serde_json::from_str(&raw)?)
    }

    fn write(&self, dir: &Path, project: &Value) -> Result<(), Error> {
        waxlab_fs::create_dir_all(self.ctx.fs.as_ref(), dir)?;
        let json = serde_json::to_string_pretty(project)?;
        waxlab_fs::write_atomic(self.ctx.fs.as_ref(), &dir.join("project.json"), json.as_bytes())?;
        let _ = self.index_upsert(project);
        Ok(())
    }

    /// A new project with two empty tracks: `editProjectLoaded {project}`
    pub fn create(&self, name: &str, copy_audio: bool) -> Result<Value, Error> {
        self.create_at(name, copy_audio, now_ms())
    }

    /// `create` at a given time (milliseconds since 1970)
    pub fn create_at(&self, name: &str, copy_audio: bool, now: u64) -> Result<Value, Error> {
        let slug: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect::<String>()
            .trim_matches('_')
            .to_string();
        let base = if slug.is_empty() {
            format!("project_{now}")
        } else {
            format!("{}_{now}", &slug[..slug.len().min(28)])
        };
        // Creating the folder claims the id: one made in the same millisecond gets "_2"…
        let mut found = None;
        for n in 1..1000 {
            let id = if n == 1 { base.clone() } else { format!("{base}_{n}") };
            let dir = self.dir(&id)?;
            match self.ctx.fs.create_dir(&dir) {
                Ok(()) => {
                    found = Some((id, dir));
                    break;
                }
                Err(_) if self.ctx.fs.symlink_metadata(&dir).is_ok() => continue,
                Err(e) => return Err(e.into()),
            }
        }
        let (id, dir) = found.ok_or_else(|| anyhow!("No free project id for {base:?}"))?;
        if copy_audio {
            waxlab_fs::create_dir_all(self.ctx.fs.as_ref(), &dir.join("audio"))?;
        }
        let project = json!({
            "id": id,
            "name": if name.trim().is_empty() { "Untitled Project" } else { name.trim() },
            "copyAudio": copy_audio,
            "createdAt": now,
            "updatedAt": now,
            "bpm": 120,
            "gridDiv": 1,
            "snapToGrid": true,
            "loopEnabled": false,
            "tracks": [
                { "id": format!("tr_{now}_1"), "name": "Audio 1", "color": "#ff9d00", "muted": false, "solo": false, "volumeDb": 0, "pan": 0 },
                { "id": format!("tr_{now}_2"), "name": "Audio 2", "color": "#00d2ff", "muted": false, "solo": false, "volumeDb": 0, "pan": 0 }
            ],
            "clips": []
        });
        self.write(&dir, &project)?;
        Ok(EditEvent::EditProjectLoaded { project }.into())
    }

    /// `editProjectLoaded {project}`
    pub fn load(&self, id: &str) -> Result<Value, Error> {
        Ok(EditEvent::EditProjectLoaded {
            project: self.read(id)?,
        }
        .into())
    }

    /// Save (atomically): `editProjectSaved {id, updatedAt}`
    pub fn save(&self, mut project: Value) -> Result<Value, Error> {
        let id = project
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing project id"))?
            .to_string();
        let now = now_ms();
        if let Some(obj) = project.as_object_mut() {
            obj.insert("updatedAt".to_string(), json!(now));
        }
        self.write(&self.dir(&id)?, &project)?;
        Ok(EditEvent::EditProjectSaved { id, updated_at: now }.into())
    }

    /// Rename (a blank name changes nothing): the new list
    pub fn rename(&self, id: &str, name: &str) -> Result<Value, Error> {
        let clean = name.trim();
        let dir = self.dir(id)?;
        if !clean.is_empty() && self.ctx.fs.metadata(&dir.join("project.json")).is_ok() {
            let mut project = self.read(id)?;
            if let Some(obj) = project.as_object_mut() {
                obj.insert("name".to_string(), json!(clean));
                obj.insert("updatedAt".to_string(), json!(now_ms()));
            }
            self.write(&dir, &project)?;
        }
        self.list()
    }

    /// Delete the project folder (with its copied audio, never the originals): the new list
    pub fn delete(&self, id: &str) -> Result<Value, Error> {
        let dir = self.dir(id)?;
        if self.ctx.fs.symlink_metadata(&dir).is_ok() {
            waxlab_fs::delete_permanently(self.ctx.fs.as_ref(), &dir)?;
        }
        if let Ok(conn) = self.index() {
            let _ = conn.execute("DELETE FROM edit_projects_index WHERE id = ?1", rusqlite::params![id]);
        }
        self.list()
    }

    /// Add a file to a project: with `copy_audio` a copy goes to the project's `audio/` (the same
    /// file already there is reused, a different one with the same name gets `_1`, `_2`…).
    /// `editAudioImported {originalPath, path}`
    pub fn import_audio(&self, id: &str, path: &Path, copy_audio: bool) -> Result<Value, Error> {
        let original = path.to_string_lossy().to_string();
        let final_path = if copy_audio {
            let audio_dir = self.audio_dir(id)?;
            waxlab_fs::create_dir_all(self.ctx.fs.as_ref(), &audio_dir)?;
            if path.starts_with(&audio_dir) {
                path.to_path_buf()
            } else {
                self.copy_into(path, &audio_dir)?
            }
        } else {
            path.to_path_buf()
        };
        Ok(EditEvent::EditAudioImported {
            original_path: original,
            path: final_path,
        }
        .into())
    }

    fn copy_into(&self, path: &Path, audio_dir: &Path) -> Result<PathBuf, Error> {
        let fs = self.ctx.fs.as_ref();
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("audio");
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("audio");
        for idx in 0..10_000usize {
            let dest = match idx {
                0 => audio_dir.join(fname),
                _ if ext.is_empty() => audio_dir.join(format!("{stem}_{idx}")),
                _ => audio_dir.join(format!("{stem}_{idx}.{ext}")),
            };
            if fs.symlink_metadata(&dest).is_err() {
                waxlab_fs::copy(fs, path, &dest, waxlab_fs::Conflict::Skip)?;
                return Ok(dest);
            }
            // The same file imported before is reused; the same name and size is not enough
            if waxlab_fs::same_content(path, &dest)? {
                return Ok(dest);
            }
        }
        Err(anyhow!("No free name for {fname:?} in the project"))
    }
}

/// A saved project, as the project list shows it
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct EditProjectSummary {
    pub id: String,
    pub name: String,
    pub copy_audio: bool,
    pub created_at: u64,
    pub updated_at: u64,
    pub track_count: usize,
    pub clip_count: usize,
    /// The folder it is in (none: "No folder")
    pub folder_id: Option<String>,
}
