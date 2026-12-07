//! Syncing Apple Music, one way: the selection's tree is mirrored in one folder playlist this
//! destination owns. Phase 1 adds the tracks to Music (or finds them); phase 2 sets the folders and
//! playlists. Only what this destination created is ever changed or deleted, and no track is ever
//! deleted from the Music library.
//!
//! At scale (spec `docs/specs/export-music-scale.md`) a sync sends Music about what changed: the
//! tracks it knows are not checked one by one (only weekly, or when the user asks), a playlist
//! gets only its new tracks appended when that is all that changed, and a track deleted in Music
//! shows when its playlist lists fewer tracks than were written: it is added again there.

use super::m3u::Phase;
use super::note::{Change, ExportNote};
use super::source::Source;
use super::store::{self, ItemState};
use super::tally::ProblemCause;
use super::AppleMusicOptions;
use crate::tooljobs::ItemState as Row;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use waxlab_export::diff::{self, Write};
use waxlab_export::music::{MusicDriver, MusicError, MusicId, BATCH};
use waxlab_export::plan::LIBRARY_KEY;

/// Batches in a row that time out before the sync gives up
const MAX_TIMEOUTS: usize = 3;

/// How often every known track is checked in Music (a week, in seconds)
const FULL_CHECK_EVERY: i64 = 7 * 24 * 3600;

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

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
    full_check: bool,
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

    // The ids known before: still in Music? Asked weekly or on demand only (a million tracks are
    // ten thousand calls); in between, a track deleted in Music is found by its playlist
    let checking = full_check || now() - store::last_full_check(dest_id).unwrap_or(0) >= FULL_CHECK_EVERY;
    let cached: Vec<(&str, String)> = wanted
        .iter()
        .filter(|_| checking)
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
    if checking {
        let _ = store::set_last_full_check(dest_id, now());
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

/// What the last sync left of a playlist
struct Previous<'a> {
    /// Its Music id
    id: Option<&'a str>,
    /// What it wrote there (none in a store from before the lists were kept)
    tracks: Option<&'a [MusicId]>,
    /// Its tracks are the same paths as then
    fingerprint_same: bool,
}

/// A playlist as this sync left it
struct Written {
    id: MusicId,
    /// Something was sent to it
    wrote: bool,
    /// What it should list, in order
    tracks: Vec<MusicId>,
    /// What Music lists
    count: usize,
}

fn append_all(music: &dyn MusicDriver, id: &str, tracks: &[MusicId]) -> Result<(), MusicError> {
    tracks.chunks(BATCH).try_for_each(|batch| music.append(id, batch))
}

fn refill(music: &dyn MusicDriver, id: &str, tracks: &[MusicId]) -> Result<(), MusicError> {
    music.clear(id)?;
    append_all(music, id, tracks)
}

/// Sets one playlist (in its folder `parent`) by the difference with what the last sync wrote.
/// When Music then lists fewer tracks, some were deleted in Music: they are added again and the
/// playlist filled once more (a track Music refuses again is left out and reported).
fn write_playlist(
    music: &dyn MusicDriver,
    dest_id: &str,
    item: &super::source::Item,
    parent: &str,
    prev: Previous,
    ids: &mut HashMap<String, MusicId>,
    ph: &mut Phase,
) -> Result<Written, MusicError> {
    let mut tracks: Vec<MusicId> = item.tracks.iter().filter_map(|t| ids.get(&t.path).cloned()).collect();
    let id = music.ensure_playlist(prev.id, &item.name, parent)?;
    let same = prev.id == Some(id.as_str());
    let before = prev.tracks.filter(|_| same);
    // The whole library keeps the order tracks joined it: new ones land at the end
    if item.key == LIBRARY_KEY {
        tracks = diff::joined_order(before.unwrap_or(&[]), &tracks);
    }
    let in_music = music.count(&id)?;
    let plan = match diff::plan_write(before, in_music, &tracks) {
        // A store from before the lists were kept: the same paths and count as then
        Write::Refill if before.is_none() && same && prev.fingerprint_same && in_music == tracks.len() => {
            Write::Unchanged
        }
        p => p,
    };
    match plan {
        Write::Unchanged => {}
        Write::Append(from) => append_all(music, &id, &tracks[from..])?,
        Write::Refill => refill(music, &id, &tracks)?,
    }
    let mut count = if plan == Write::Unchanged {
        in_music
    } else {
        music.count(&id)?
    };
    if count < tracks.len() {
        tracks = add_back(music, dest_id, item, &tracks, ids, ph)?;
        refill(music, &id, &tracks)?;
        count = music.count(&id)?;
    }
    if plan != Write::Unchanged || before.is_none() || count != in_music {
        let _ = store::set_music_playlist(dest_id, &item.key, &tracks);
    }
    Ok(Written {
        id,
        wrote: plan != Write::Unchanged || count != in_music,
        tracks,
        count,
    })
}

/// The playlist's tracks once the ones gone from Music are added again: in the same places, a
/// file Music refuses left out (and reported). The new ids are kept for the next syncs.
fn add_back(
    music: &dyn MusicDriver,
    dest_id: &str,
    item: &super::source::Item,
    tracks: &[MusicId],
    ids: &mut HashMap<String, MusicId>,
    ph: &mut Phase,
) -> Result<Vec<MusicId>, MusicError> {
    let mut gone: HashSet<MusicId> = HashSet::new();
    for batch in tracks.chunks(BATCH) {
        match music.tracks_exist(batch) {
            Ok(exists) => gone.extend(batch.iter().zip(exists).filter(|(_, e)| !e).map(|(t, _)| t.clone())),
            Err(e) if e.is_fatal() || e == MusicError::Timeout => return Err(e),
            // Not known to be there: added again (adding a file Music has gives its id back)
            Err(_) => gone.extend(batch.iter().cloned()),
        }
    }
    let paths: Vec<String> = item
        .tracks
        .iter()
        .filter(|t| ids.get(&t.path).is_some_and(|i| gone.contains(i)))
        .map(|t| t.path.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let mut renamed: HashMap<MusicId, Option<MusicId>> = HashMap::new();
    let mut changed = vec![];
    for batch in paths.chunks(BATCH) {
        let added = music.add_files(batch)?;
        for (path, new) in batch.iter().zip(added.into_iter().chain(std::iter::repeat(None))) {
            let Some(old) = ids.get(path).cloned() else { continue };
            match &new {
                Some(n) => {
                    ids.insert(path.clone(), n.clone());
                    changed.push((path.clone(), Some((n.clone(), mtime(path)))));
                }
                None => {
                    ids.remove(path);
                    changed.push((path.clone(), None));
                    ph.tally.problem(ProblemCause::MusicFailed, path, 1);
                }
            }
            renamed.insert(old, new);
        }
    }
    let _ = store::set_music_tracks(dest_id, &changed);
    Ok(tracks
        .iter()
        .filter_map(|t| match renamed.get(t) {
            Some(new) => new.clone(),
            None => Some(t.clone()),
        })
        .collect())
}

/// Phase 2: the folders and playlists, in the destination's folder playlist; true when stopped
pub(crate) fn playlists(
    music: &dyn MusicDriver,
    dest_id: &str,
    opts: &AppleMusicOptions,
    source: &Source,
    before: &[ItemState],
    ids: &mut HashMap<String, MusicId>,
    ph: &mut Phase,
) -> bool {
    let written = store::music_playlists(dest_id).unwrap_or_default();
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
        let fingerprint = item.fingerprint();
        let result = match failed {
            Some(e) => Err(e),
            None => {
                let prev = Previous {
                    id: old_id(&item.key),
                    tracks: written.get(&item.key).map(Vec::as_slice),
                    fingerprint_same: old.get(item.key.as_str()).is_some_and(|b| b.fingerprint == fingerprint),
                };
                write_playlist(music, dest_id, item, &parent, prev, ids, ph)
            }
        };
        match result {
            Ok(Written {
                id,
                wrote,
                tracks,
                count,
            }) => {
                timeouts = 0;
                let created = old_id(&item.key).is_none_or(|o| o != id);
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
                    not_in_music: item.tracks.len().saturating_sub(tracks.len()) as u64,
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
