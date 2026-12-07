//! Syncing Apple Music, one way: the selection's tree is mirrored in one folder playlist this
//! destination owns. Phase 1 adds the tracks to Music (or finds them); phase 2 sets the folders and
//! playlists. Only what this destination created is ever changed or deleted, and no track is ever
//! deleted from the Music library.

use super::m3u::Phase;
use super::note::{Change, ExportNote};
use super::source::Source;
use super::store::{self, ItemState};
use super::tally::ProblemCause;
use super::AppleMusicOptions;
use crate::tooljobs::ItemState as Row;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use waxlab_export::music::{MusicDriver, MusicError, MusicId, BATCH};

/// Batches in a row that time out before the sync gives up
const MAX_TIMEOUTS: usize = 3;

/// The key of the destination's own folder playlist, and of each folder inside it
const ROOT_KEY: &str = "root";

fn folder_key(path: &[String]) -> String {
    format!("folder:{}", path.join("/"))
}

fn track_key(path: &str) -> String {
    format!("track:{path}")
}

fn mtime(path: &str) -> i64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn cause(e: &MusicError) -> ProblemCause {
    match e {
        MusicError::NotInstalled => ProblemCause::MusicNotInstalled,
        MusicError::PermissionDenied => ProblemCause::MusicPermission,
        MusicError::Timeout => ProblemCause::MusicTimeout,
        MusicError::NotFound | MusicError::Failed(_) => ProblemCause::MusicFailed,
    }
}

/// Counts timeouts in a row; a fatal error or too many timeouts end the phase
fn give_up(ph: &mut Phase, e: &MusicError, timeouts: &mut usize) -> bool {
    *timeouts = if *e == MusicError::Timeout { *timeouts + 1 } else { 0 };
    if e.is_fatal() || *timeouts >= MAX_TIMEOUTS {
        ph.tally.fatal = Some(cause(e));
        ph.tally.problem(cause(e), "", 1);
        return true;
    }
    false
}

/// Phase 1: every track of the selection in Music. Returns the Music id of each file (the ones
/// known before included), and whether it stopped.
pub(crate) fn tracks(
    music: &dyn MusicDriver,
    dest_id: &str,
    opts: &AppleMusicOptions,
    source: &Source,
    ph: &mut Phase,
) -> (HashMap<String, MusicId>, bool) {
    // Music must answer before anything is done: any error here ends the sync
    if let Err(e) = music.check() {
        give_up(ph, &e, &mut MAX_TIMEOUTS.saturating_sub(1));
        return (HashMap::new(), false);
    }
    let retried: HashSet<&str> = ph.retry.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    // Each file once, missing files apart; a retry takes its failed files and retried playlists
    let mut wanted: Vec<(&str, bool)> = vec![];
    for item in &source.items {
        let whole = retried.is_empty() || retried.contains(item.key.as_str());
        for (t, available) in item.tracks.iter().zip(&item.available) {
            if (whole || retried.contains(track_key(&t.path).as_str())) && seen.insert(t.path.as_str()) {
                wanted.push((t.path.as_str(), *available));
            }
        }
    }
    let mut known = store::music_tracks(dest_id).unwrap_or_default();
    ph.log.set_total(wanted.len());
    let mut stopped = false;
    let mut timeouts = 0;

    // The ids known before: still in Music? (a track deleted in Music is added again)
    let cached: Vec<(&str, String)> = wanted
        .iter()
        .filter_map(|(p, _)| known.get(*p).map(|(id, _)| (*p, id.clone())))
        .collect();
    let mut gone = vec![];
    for batch in cached.chunks(BATCH) {
        let ids: Vec<String> = batch.iter().map(|(_, id)| id.clone()).collect();
        match music.tracks_exist(&ids) {
            Ok(exists) => gone.extend(
                batch
                    .iter()
                    .zip(exists)
                    .filter(|(_, e)| !e)
                    .map(|((p, _), _)| p.to_string()),
            ),
            Err(e) if give_up(ph, &e, &mut timeouts) => return (HashMap::new(), false),
            // Not known to be there: found again (adding a file Music has gives its id back)
            Err(_) => gone.extend(batch.iter().map(|(p, _)| p.to_string())),
        }
    }
    for p in &gone {
        known.remove(p);
    }
    let mut changed: Vec<(String, Option<(String, i64)>)> = gone.iter().map(|p| (p.clone(), None)).collect();

    // Linked (known) files: refreshed when their file changed since the last sync
    let mut refresh = vec![];
    let mut to_add = vec![];
    for (path, available) in &wanted {
        if ph.log.is_logged(Path::new(path)) {
            continue;
        }
        match known.get(*path) {
            Some((id, seen_mtime)) => {
                let now = if *available { mtime(path) } else { *seen_mtime };
                ph.tally.tracks_linked += 1;
                if opts.refresh && *available && now > *seen_mtime {
                    refresh.push((path.to_string(), id.clone(), now));
                } else {
                    ph.log.file(
                        Path::new(path),
                        Row::Skipped,
                        ExportNote::AlreadyInMusic.message(),
                        None,
                    );
                }
            }
            None if !available => {
                ph.tally.missing += 1;
                ph.tally.problem(ProblemCause::MissingFile, path, 1);
                ph.log.file(Path::new(path), Row::Missing, None, None);
            }
            None => to_add.push(path.to_string()),
        }
    }
    // A file is recorded as read only once Music read it: a refused refresh is asked again
    for batch in refresh.chunks(BATCH) {
        let ids: Vec<MusicId> = batch.iter().map(|(_, id, _)| id.clone()).collect();
        let result = music.refresh(&ids);
        for (path, id, now) in batch {
            let note = match &result {
                Ok(()) => {
                    changed.push((path.clone(), Some((id.clone(), *now))));
                    ExportNote::TagsRefreshed
                }
                Err(e) => ExportNote::refresh_failed(e),
            };
            let row = if result.is_ok() { Row::Done } else { Row::Skipped };
            ph.log.file(Path::new(path), row, note.message(), None);
        }
        match result {
            Ok(()) => timeouts = 0,
            Err(e) => {
                ph.tally.problem(cause(&e), &batch[0].0, batch.len() as u64);
                if give_up(ph, &e, &mut timeouts) {
                    break;
                }
            }
        }
    }
    for batch in to_add.chunks(BATCH) {
        if ph.tally.fatal.is_some() {
            break;
        }
        if (ph.stop)() {
            stopped = true;
            break;
        }
        match music.add_files(batch) {
            Ok(ids) => {
                timeouts = 0;
                for (path, id) in batch.iter().zip(ids.into_iter().chain(std::iter::repeat(None))) {
                    match id {
                        Some(id) => {
                            ph.tally.tracks_added += 1;
                            known.insert(path.clone(), (id.clone(), mtime(path)));
                            changed.push((path.clone(), Some((id, mtime(path)))));
                            ph.log
                                .file(Path::new(path), Row::Done, ExportNote::AddedToMusic.message(), None);
                        }
                        None => {
                            ph.tally.fail(&track_key(path), ProblemCause::MusicFailed, path);
                            ph.log.file(
                                Path::new(path),
                                Row::Failed,
                                ExportNote::not_added(path).message(),
                                None,
                            );
                        }
                    }
                }
            }
            Err(e) => {
                for path in batch {
                    ph.tally.fail(&track_key(path), cause(&e), path);
                    ph.log
                        .file(Path::new(path), Row::Failed, ExportNote::music(&e).message(), None);
                }
                if give_up(ph, &e, &mut timeouts) {
                    break;
                }
            }
        }
    }
    let _ = store::set_music_tracks(dest_id, &changed);
    let ids = known.into_iter().map(|(p, (id, _))| (p, id)).collect();
    (ids, stopped)
}

/// Phase 2: the folders and playlists, in the destination's folder playlist; true when stopped
pub(crate) fn playlists(
    music: &dyn MusicDriver,
    opts: &AppleMusicOptions,
    source: &Source,
    before: &[ItemState],
    ids: &HashMap<String, MusicId>,
    ph: &mut Phase,
) -> bool {
    let old: HashMap<&str, &ItemState> = before.iter().map(|b| (b.key.as_str(), b)).collect();
    let old_id = |key: &str| old.get(key).map(|b| b.external_id.as_str()).filter(|i| !i.is_empty());
    let selected: Vec<_> = source
        .items
        .iter()
        .filter(|i| super::listed(&i.key, Some(opts)))
        .collect();
    // What the destination keeps: every selected playlist and the folders above them, set in
    // this run or not (one set before a stop, or one that failed, is still selected)
    let mut kept: HashSet<String> = HashSet::from([ROOT_KEY.to_string()]);
    for i in &selected {
        kept.insert(i.key.clone());
        kept.extend((1..=i.folders.len()).map(|depth| folder_key(&i.folders[..depth])));
    }
    // Each playlist's row in the log: its label, numbered when another one has the same (a
    // resumed run skips the rows already there)
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let rows: Vec<String> = selected
        .iter()
        .map(|i| {
            let n = seen.entry(i.label.as_str()).or_insert(0);
            *n += 1;
            if *n == 1 {
                i.label.clone()
            } else {
                format!("{} ({n})", i.label)
            }
        })
        .collect();
    let items: Vec<_> = selected
        .into_iter()
        .zip(rows)
        .filter(|(i, _)| ph.retry.is_empty() || ph.retry.iter().any(|k| *k == i.key))
        .collect();
    ph.log.set_total(items.len());
    let mut timeouts = 0;
    let root = match music.ensure_folder(old_id(ROOT_KEY), &opts.folder_name, None) {
        Ok(id) => id,
        Err(e) => {
            give_up(ph, &e, &mut 0);
            ph.tally.fail(ROOT_KEY, cause(&e), &opts.folder_name);
            return false;
        }
    };
    let folder_state = |key: String, label: String, id: &str| ItemState {
        key,
        label,
        fingerprint: String::new(),
        tracks: 0,
        external_id: id.to_string(),
    };
    ph.tally
        .set
        .push(folder_state(ROOT_KEY.into(), opts.folder_name.clone(), &root));
    let mut folders: HashMap<String, MusicId> = HashMap::new();
    for (item, entry) in items {
        let entry = Path::new(&entry);
        if ph.log.is_logged(entry) {
            continue;
        }
        if (ph.stop)() {
            return true;
        }
        // The folders above it, made (or found) from the top
        let mut parent = root.clone();
        let mut failed = None;
        for depth in 1..=item.folders.len() {
            let path = &item.folders[..depth];
            let key = folder_key(path);
            if let Some(id) = folders.get(&key) {
                parent = id.clone();
                continue;
            }
            match music.ensure_folder(old_id(&key), &path[depth - 1], Some(&parent)) {
                Ok(id) => {
                    ph.tally.set.push(folder_state(key.clone(), path.join(" / "), &id));
                    folders.insert(key, id.clone());
                    parent = id;
                }
                Err(e) => {
                    failed = Some(e);
                    break;
                }
            }
        }
        let tracks: Vec<MusicId> = item.tracks.iter().filter_map(|t| ids.get(&t.path).cloned()).collect();
        let fingerprint = item.fingerprint();
        let unchanged = old.get(item.key.as_str()).is_some_and(|b| b.fingerprint == fingerprint);
        let result = failed.map(Err).unwrap_or(Ok(())).and_then(|()| {
            let id = music.ensure_playlist(old_id(&item.key), &item.name, &parent)?;
            if unchanged && old_id(&item.key) == Some(id.as_str()) && music.count(&id)? == tracks.len() {
                return Ok((id, false));
            }
            music.clear(&id)?;
            for batch in tracks.chunks(BATCH) {
                music.append(&id, batch)?;
            }
            Ok((id, true))
        });
        match result {
            Ok((id, wrote)) => {
                timeouts = 0;
                let created = old_id(&item.key).is_none_or(|o| o != id);
                let count = if wrote {
                    music.count(&id).unwrap_or(tracks.len())
                } else {
                    tracks.len()
                };
                let change = match (wrote, created) {
                    (false, _) => Change::Unchanged,
                    (true, true) => Change::Created,
                    (true, false) => Change::Updated,
                };
                match change {
                    Change::Unchanged => ph.tally.unchanged += 1,
                    Change::Created => ph.tally.created += 1,
                    Change::Updated => ph.tally.updated += 1,
                }
                if count != tracks.len() {
                    ph.tally.problem(ProblemCause::CountMismatch, &item.label, 1);
                }
                let note = ExportNote::Playlist {
                    change,
                    tracks: tracks.len() as u64,
                    music_lists: (count != tracks.len()).then_some(count as u64),
                    not_in_music: (item.tracks.len() - tracks.len()) as u64,
                };
                let row = if wrote { Row::Done } else { Row::Skipped };
                ph.log.file(entry, row, note.message(), None);
                ph.tally.set.push(ItemState {
                    key: item.key.clone(),
                    label: item.label.clone(),
                    fingerprint,
                    tracks: item.tracks.len() as u64,
                    external_id: id,
                });
            }
            Err(e) => {
                ph.tally.fail(&item.key, cause(&e), &item.label);
                ph.log.file(entry, Row::Failed, ExportNote::music(&e).message(), None);
                if give_up(ph, &e, &mut timeouts) {
                    return false;
                }
            }
        }
    }
    if ph.retry.is_empty() {
        for b in before.iter().filter(|b| !kept.contains(&b.key)) {
            // Folders stay (a folder holds what the user may have put in it); playlists go
            if b.key.starts_with("folder:") || b.key == ROOT_KEY {
                ph.tally.removed_keys.push(b.key.clone());
                continue;
            }
            match music.delete_playlist(&b.external_id) {
                Ok(()) => {
                    ph.tally.removed += 1;
                    ph.tally.removed_keys.push(b.key.clone());
                    ph.log.file(
                        Path::new(&b.label),
                        Row::Done,
                        ExportNote::RemovedFromMusic.message(),
                        None,
                    );
                }
                Err(e) => {
                    ph.tally.fail(&b.key, cause(&e), &b.label);
                    ph.log
                        .file(Path::new(&b.label), Row::Failed, ExportNote::music(&e).message(), None);
                }
            }
        }
    }
    false
}
