//! Syncing an M3U folder. A hidden manifest in the folder lists each file this destination wrote
//! with the hash of what it wrote: only those files are ever replaced or trashed, and only while
//! they still hold that content (a file edited outside the app is left alone). Every write is
//! atomic; nothing else in the folder is touched.

use super::source::{Item, Source};
use super::store::{self, ItemState};
use super::tally::{ProblemCause, Tally};
use super::{ExportConflict, M3uOptions};
use crate::tooljobs::{ItemState as Row, JobLog};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use waxlab_export::{digest, m3u, names};
use waxlab_fs::FileSystem;

/// The manifest's file name in the destination folder
pub(crate) const MANIFEST: &str = ".waxlab-export.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct Manifest {
    #[serde(default)]
    destination: String,
    /// Relative path (with `/`) → hash of the content written
    #[serde(default)]
    files: BTreeMap<String, String>,
}

fn rel_key(rel: &Path) -> String {
    rel.to_string_lossy().replace('\\', "/")
}

fn read_manifest(folder: &Path) -> Manifest {
    std::fs::read(folder.join(MANIFEST))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// The hash of a file's content now (`None`: not there or unreadable)
fn hash_of(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(digest([String::from_utf8_lossy(&bytes).as_ref()]))
}

pub(crate) struct Phase<'a> {
    pub log: &'a JobLog,
    pub stop: &'a dyn Fn() -> bool,
    pub tally: &'a mut Tally,
    /// Only these items (a retry); empty: everything, removals included
    pub retry: &'a [String],
}

struct Run<'a, 'p> {
    fs: &'a dyn FileSystem,
    opts: &'a M3uOptions,
    manifest: Manifest,
    ph: &'a mut Phase<'p>,
}

impl Run<'_, '_> {
    fn save_manifest(&mut self) -> bool {
        let Ok(json) = serde_json::to_vec_pretty(&self.manifest) else {
            return false;
        };
        waxlab_fs::write_atomic(self.fs, &self.opts.folder.join(MANIFEST), &json).is_ok()
    }

    /// Write one playlist file (see the module docs); its state once written or found right
    fn item(&mut self, item: &Item, rel: &Path) -> Option<ItemState> {
        let dir = self.opts.folder.join(rel);
        let dir = dir.parent().unwrap_or(&self.opts.folder).to_path_buf();
        let (text, kept_absolute) = m3u::render(&item.tracks, self.opts.paths, &dir);
        let hash = digest([text.as_str()]);
        let (target, key) = self
            .our_copy(rel, &hash)
            .unwrap_or_else(|| (self.opts.folder.join(rel), rel_key(rel)));
        let tally = &mut *self.ph.tally;
        tally.problem(ProblemCause::KeptAbsolute, &item.label, kept_absolute as u64);
        let missing = item.missing() as u64;
        tally.missing += missing;
        let first_missing = item.tracks.iter().zip(&item.available).find(|(_, a)| !**a);
        tally.problem(
            ProblemCause::MissingFile,
            first_missing.map(|(t, _)| t.path.as_str()).unwrap_or(""),
            missing,
        );
        let note = (missing > 0).then(|| format!("{missing} tracks not found now (kept in the list)"));
        let state = |external: String| ItemState {
            key: item.key.clone(),
            label: item.label.clone(),
            fingerprint: item.fingerprint(),
            tracks: item.tracks.len() as u64,
            external_id: external,
        };
        let current = hash_of(&target);
        // Already what it should be (also a file written just before an interruption)
        if current.as_deref() == Some(hash.as_str()) {
            self.manifest.files.insert(key.clone(), hash);
            tally.unchanged += 1;
            self.ph.log.file(
                &target,
                Row::Skipped,
                Some(note.unwrap_or_else(|| "unchanged".into())),
                None,
            );
            return Some(state(key));
        }
        let ours = self.manifest.files.get(&key).cloned();
        let mut dest = target.clone();
        let created = match (&current, &ours) {
            (None, _) => true,
            (Some(now), Some(wrote)) if now == wrote => false,
            (Some(_), Some(_)) => {
                tally.problem(ProblemCause::EditedByUser, &target.to_string_lossy(), 1);
                self.ph.log.file(
                    &target,
                    Row::Skipped,
                    Some("changed outside the app: left as it is".into()),
                    None,
                );
                return None;
            }
            (Some(_), None) => match self.opts.conflict {
                ExportConflict::Skip => {
                    tally.problem(ProblemCause::NotOurs, &target.to_string_lossy(), 1);
                    self.ph.log.file(
                        &target,
                        Row::Skipped,
                        Some("a file of this name is already there".into()),
                        None,
                    );
                    return None;
                }
                ExportConflict::Replace => false,
                ExportConflict::KeepBoth => {
                    let name = rel
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    dest = waxlab_fs::unique_dest_path(self.fs, &dir, &name, false);
                    true
                }
            },
        };
        let written = waxlab_fs::create_dir_all(self.fs, &dir)
            .and_then(|()| waxlab_fs::write_atomic(self.fs, &dest, text.as_bytes()));
        if let Err(e) = written {
            tally.fail(&item.key, ProblemCause::WriteFailed, &dest.to_string_lossy());
            self.ph.log.file(&dest, Row::Failed, Some(e.to_string()), None);
            return None;
        }
        let dest_key = dest.strip_prefix(&self.opts.folder).map(rel_key).unwrap_or(key);
        self.manifest.files.insert(dest_key.clone(), hash);
        if created {
            tally.created += 1
        } else {
            tally.updated += 1
        }
        let what = if created { "written" } else { "updated" };
        let message = note.map(|n| format!("{what}; {n}")).unwrap_or_else(|| what.to_string());
        self.ph.log.file(&dest, Row::Done, Some(message), None);
        // A crash between the file and the manifest is caught by the content check above
        self.save_manifest();
        Some(state(dest_key))
    }

    /// Keep both: the copy an earlier sync wrote beside a file that is not ours, while that file
    /// still holds the name (else every sync would write one more copy and trash the last)
    fn our_copy(&self, rel: &Path, hash: &str) -> Option<(PathBuf, String)> {
        if self.opts.conflict != ExportConflict::KeepBoth || self.manifest.files.contains_key(&rel_key(rel)) {
            return None;
        }
        if hash_of(&self.opts.folder.join(rel))? == hash {
            return None;
        }
        let name = rel.file_name()?.to_str()?;
        (1..100)
            .map(|i| rel.with_file_name(waxlab_fs::copy_name(name, false, i)))
            .find(|copy| self.manifest.files.contains_key(&rel_key(copy)))
            .map(|copy| (self.opts.folder.join(&copy), rel_key(&copy)))
    }

    /// An old file of this destination (a playlist no longer selected, or the old name of one
    /// renamed or moved): to the trash if it still holds what we wrote. True once it is gone
    /// (trashed or already not there); false when left, edited outside the app or failing
    fn drop_old(&mut self, rel: &str, item_key: &str, why: &str) -> bool {
        let target = self.opts.folder.join(rel);
        let wrote = self.manifest.files.remove(rel);
        let tally = &mut *self.ph.tally;
        match (hash_of(&target), wrote) {
            (None, _) => true,
            (Some(now), Some(wrote)) if now == wrote => {
                if let Err(e) = waxlab_fs::trash(self.fs, &[target.clone()]) {
                    self.manifest.files.insert(rel.to_string(), wrote);
                    tally.fail(item_key, ProblemCause::WriteFailed, &target.to_string_lossy());
                    self.ph.log.file(&target, Row::Failed, Some(e.to_string()), None);
                    return false;
                }
                self.ph
                    .log
                    .file(&target, Row::Done, Some(format!("{why}: moved to the trash")), None);
                true
            }
            (Some(_), _) => {
                tally.problem(ProblemCause::EditedByUser, &target.to_string_lossy(), 1);
                self.ph.log.file(
                    &target,
                    Row::Skipped,
                    Some(format!("{why}, but changed outside the app: left as it is")),
                    None,
                );
                false
            }
        }
    }

    /// A playlist no longer selected
    fn remove(&mut self, before: &ItemState) {
        self.ph.tally.removed_keys.push(before.key.clone());
        let existed = self.opts.folder.join(&before.external_id).exists();
        if self.drop_old(&before.external_id, &before.key, "no longer selected") {
            self.ph.tally.removed += existed as u64;
        } else if self.ph.tally.failed_keys.iter().any(|k| *k == before.key) {
            // Not trashed: it stays this destination's, tried again next time
            self.ph.tally.removed_keys.pop();
        }
    }

    /// The old file of a playlist written under a new name (renamed or moved). The same file under
    /// another case (a case-insensitive disk) is the new one: only its manifest entry goes
    fn moved(&mut self, old_rel: &str, new_rel: &str, item_key: &str) {
        let (old, new) = (self.opts.folder.join(old_rel), self.opts.folder.join(new_rel));
        if self.fs.same_file(&old, &new) {
            if old_rel != new_rel {
                self.manifest.files.remove(old_rel);
            }
            return;
        }
        self.drop_old(old_rel, item_key, "renamed or moved");
    }
}

/// Sync the folder with `source`; true when it stopped midway
pub(crate) fn sync(
    fs: &dyn FileSystem,
    dest_id: &str,
    opts: &M3uOptions,
    source: &Source,
    before: &[ItemState],
    ph: &mut Phase,
) -> bool {
    if !opts.folder.is_dir() && waxlab_fs::create_dir_all(fs, &opts.folder).is_err() {
        ph.tally.fatal = Some(ProblemCause::FolderGone);
        ph.tally
            .problem(ProblemCause::FolderGone, &opts.folder.to_string_lossy(), 1);
        return false;
    }
    let mut manifest = read_manifest(&opts.folder);
    manifest.destination = dest_id.to_string();
    let named: Vec<(Vec<String>, String)> = source
        .items
        .iter()
        .map(|i| (i.folders.clone(), i.name.clone()))
        .collect();
    let files: Vec<PathBuf> = names::playlist_files(&named, opts.layout, opts.format.ext());
    ph.log.set_total(source.items.len());
    let mut run = Run { fs, opts, manifest, ph };
    let mut stopped = false;
    for (item, rel) in source.items.iter().zip(&files) {
        if !run.ph.retry.is_empty() && !run.ph.retry.iter().any(|k| *k == item.key) {
            continue;
        }
        if run.ph.log.is_logged(&opts.folder.join(rel)) {
            continue;
        }
        if (run.ph.stop)() {
            stopped = true;
            break;
        }
        if let Some(state) = run.item(item, rel) {
            run.ph.tally.set.push(state);
        }
    }
    // Renamed or moved playlists: their old files
    let moves: Vec<(String, String, String)> = run
        .ph
        .tally
        .set
        .iter()
        .filter_map(|now| {
            let was = before.iter().find(|b| b.key == now.key)?;
            (!was.external_id.is_empty() && was.external_id != now.external_id)
                .then(|| (was.external_id.clone(), now.external_id.clone(), now.key.clone()))
        })
        .collect();
    for (old, new, key) in moves {
        run.moved(&old, &new, &key);
    }
    if !stopped && run.ph.retry.is_empty() {
        for b in before.iter().filter(|b| !source.items.iter().any(|i| i.key == b.key)) {
            run.remove(b);
        }
    }
    run.save_manifest();
    if !stopped && run.ph.retry.is_empty() {
        clean_retired(fs, dest_id, run.ph);
    }
    stopped
}

/// The folders this destination moved away from: its lists there that still hold what it wrote
/// go to the trash; edited ones and other files stay. A folder not there now (an unplugged
/// drive) is tried again at the next sync
fn clean_retired(fs: &dyn FileSystem, dest_id: &str, ph: &mut Phase) {
    for folder in store::retired(dest_id).unwrap_or_default() {
        if !folder.is_dir() {
            continue;
        }
        let mut manifest = read_manifest(&folder);
        // Another destination's folder now, or nothing of ours: only forgotten
        let ours = manifest.destination == dest_id;
        let mut left = BTreeMap::new();
        for (rel, wrote) in std::mem::take(&mut manifest.files).into_iter().filter(|_| ours) {
            let target = folder.join(&rel);
            match hash_of(&target) {
                None => {}
                Some(now) if now == wrote => match waxlab_fs::trash(fs, &[target.clone()]) {
                    Ok(()) => {
                        ph.tally.removed += 1;
                        let why = "the destination moved to another folder: moved to the trash";
                        ph.log.file(&target, Row::Done, Some(why.into()), None);
                    }
                    Err(e) => {
                        ph.tally
                            .problem(ProblemCause::WriteFailed, &target.to_string_lossy(), 1);
                        ph.log.file(&target, Row::Failed, Some(e.to_string()), None);
                        left.insert(rel, wrote);
                    }
                },
                Some(_) => {
                    ph.tally
                        .problem(ProblemCause::EditedByUser, &target.to_string_lossy(), 1);
                    let why = "the destination moved, but this changed outside the app: left as it is";
                    ph.log.file(&target, Row::Skipped, Some(why.into()), None);
                }
            }
        }
        let path = folder.join(MANIFEST);
        let done = if !ours || !path.exists() {
            true
        } else if left.is_empty() {
            waxlab_fs::trash(fs, &[path]).is_ok()
        } else {
            manifest.files = left;
            if let Ok(json) = serde_json::to_vec_pretty(&manifest) {
                let _ = waxlab_fs::write_atomic(fs, &path, &json);
            }
            false
        };
        if done {
            let _ = store::set_retired(dest_id, &folder, false);
        }
    }
}
