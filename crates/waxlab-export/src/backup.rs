//! Backups (spec `docs/specs/backups.md`): the plan that makes a copy folder an exact mirror of a
//! reference folder. Pure: it compares two listings and says what to copy, update, rename and
//! remove; the use case lists the folders and does the work through `waxlab-fs`.
//!
//! Names are matched as the copy will hold them: each part made valid on every OS (FAT drives
//! included) and compared ignoring letter case, so a copy on a case-insensitive drive never gets
//! two files that would land on the same name, and a case-only rename stays a rename.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

/// The hidden file in each copy folder that says which backup owns it
pub const MARKER: &str = ".waxlab-backup";
/// The hidden folder at a copy's root that keeps removed files on drives without a trash
pub const REMOVED_DIR: &str = ".waxlab-backup-removed";

/// Dates closer than this are equal: FAT keeps times in 2-second steps
const DATE_TOLERANCE: i64 = 2;
/// More removals than this always ask first
const MANY_REMOVALS: usize = 500;

/// How two files with the same name are told apart
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "BackupCompare")]
pub enum Compare {
    /// Size and modification date (fast)
    #[default]
    SizeDate,
    /// Size, then every byte (slow, reads both)
    Content,
}

/// Why a copy's sync waits for the user's confirmation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "BackupConfirm")]
pub enum Confirm {
    /// The first sync of a folder that already holds files the reference does not have
    FirstSync,
    /// More than 20% of the copy's files, or more than 500, would be removed
    ManyRemovals,
    /// The folder is not the one synced before (another drive at the same place, or a folder
    /// of another backup)
    OtherFolder,
}

/// One file or folder of a listing, relative to its root (`/` separators)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub rel: String,
    pub is_dir: bool,
    pub size: u64,
    /// Seconds since the epoch
    pub mtime: i64,
}

/// A file of the reference and where it goes in the copy
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    pub reference: String,
    pub copy: String,
}

/// What one sync of one copy does
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Files not in the copy yet
    pub create: Vec<Pair>,
    /// Files that differ
    pub update: Vec<Pair>,
    pub unchanged: u64,
    /// Files whose name differs only in letter case: (path in the copy now, new file name)
    pub rename_case: Vec<(String, String)>,
    /// Empty folders of the reference missing in the copy
    pub make_dirs: Vec<String>,
    /// Files of the copy that the reference does not have
    pub remove: Vec<String>,
    /// Folders of the copy that the reference does not have, deepest first (removed when empty)
    pub remove_dirs: Vec<String>,
    /// Reference files left out: their name, made valid, collides with another one's
    pub collisions: Vec<String>,
    /// Reference items left for the next sync: a file is where a folder goes, or the other way
    /// round (the copy's item is removed first)
    pub deferred: Vec<String>,
    /// Files in the copy (for the removal guard)
    pub copy_files: u64,
}

impl Plan {
    /// Whether the removals are many enough to ask first
    pub fn many_removals(&self) -> bool {
        let n = self.remove.len();
        n > MANY_REMOVALS || (n > 0 && n * 5 > self.copy_files as usize)
    }

    pub fn is_empty(&self) -> bool {
        self.create.is_empty()
            && self.update.is_empty()
            && self.rename_case.is_empty()
            && self.make_dirs.is_empty()
            && self.remove.is_empty()
            && self.remove_dirs.is_empty()
    }
}

/// Names never copied nor removed: system files, this app's own files and temporaries
pub fn ignored(name: &str) -> bool {
    const SYSTEM: &[&str] = &[
        ".DS_Store",
        "Thumbs.db",
        "desktop.ini",
        ".Spotlight-V100",
        ".Trashes",
        ".fseventsd",
        ".TemporaryItems",
        "System Volume Information",
        "$RECYCLE.BIN",
        MARKER,
        REMOVED_DIR,
    ];
    SYSTEM.iter().any(|s| s.eq_ignore_ascii_case(name))
        || name.starts_with("._")
        || waxlab_fs::is_temp_name(name)
        || waxlab_fs::is_leftover_temp(name)
        || (name.starts_with('.') && name.ends_with(".part") && name.contains(".waxlab."))
}

/// A reference path as the copy holds it: each part valid on every OS
pub fn copy_rel(rel: &str) -> String {
    rel.split('/')
        .map(|part| waxlab_fs::sanitize_component(part, "_"))
        .collect::<Vec<_>>()
        .join("/")
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}

fn parent(rel: &str) -> &str {
    rel.rsplit_once('/').map_or("", |(p, _)| p)
}

fn name(rel: &str) -> &str {
    rel.rsplit_once('/').map_or(rel, |(_, n)| n)
}

fn is_ignored_path(rel: &str) -> bool {
    rel.split('/').any(ignored)
}

fn same_by_size_date(r: &Entry, c: &Entry) -> bool {
    r.size == c.size && (r.mtime - c.mtime).abs() <= DATE_TOLERANCE
}

/// The plan for one copy. `same_content` compares two files byte for byte (only called with
/// [`Compare::Content`], for files of equal size).
pub fn plan(reference: &[Entry], copy: &[Entry], compare: Compare, same_content: &dyn Fn(&Pair) -> bool) -> Plan {
    let mut out = Plan::default();
    let reference: Vec<&Entry> = reference.iter().filter(|e| !is_ignored_path(&e.rel)).collect();
    let copy: Vec<&Entry> = copy.iter().filter(|e| !is_ignored_path(&e.rel)).collect();
    out.copy_files = copy.iter().filter(|e| !e.is_dir).count() as u64;

    // The reference by the name the copy holds; a second name landing on the same one is left out
    let mut wanted: Vec<(String, &Entry)> = vec![];
    let mut taken: HashSet<String> = HashSet::new();
    let mut sorted = reference.clone();
    sorted.sort_by(|a, b| a.rel.cmp(&b.rel));
    for e in sorted {
        let target = copy_rel(&e.rel);
        if taken.insert(lower(&target)) {
            wanted.push((target, e));
        } else if !e.is_dir {
            out.collisions.push(e.rel.clone());
        }
    }
    let wanted_by_lower: HashMap<String, usize> = wanted.iter().enumerate().map(|(i, (t, _))| (lower(t), i)).collect();

    // Pair the copy's items: the exact name first, then one differing only in case
    let mut paired: HashMap<usize, &Entry> = HashMap::new();
    let mut extra: Vec<&Entry> = vec![];
    let exact: HashMap<&str, usize> = wanted.iter().enumerate().map(|(i, (t, _))| (t.as_str(), i)).collect();
    let mut later = vec![];
    for c in &copy {
        match exact.get(c.rel.as_str()) {
            Some(&i) => {
                paired.insert(i, c);
            }
            None => later.push(*c),
        }
    }
    for c in later {
        match wanted_by_lower.get(&lower(&c.rel)) {
            Some(&i) if !paired.contains_key(&i) => {
                paired.insert(i, c);
            }
            _ => extra.push(c),
        }
    }

    // A file where a folder goes (or the reverse): the copy's item goes, the reference's waits
    let mut clashes: Vec<String> = vec![];
    paired.retain(|&i, c| {
        let same_type = wanted[i].1.is_dir == c.is_dir;
        if !same_type {
            clashes.push(lower(&wanted[i].0));
            extra.push(c);
        }
        same_type
    });
    let deferred = |target: &str| {
        let t = lower(target);
        clashes.iter().any(|c| t == *c || t.starts_with(&format!("{c}/")))
    };

    // The copy's folders by lower-case path, so new files go into an existing folder as it is spelled
    let copy_dirs: HashMap<String, &str> = copy
        .iter()
        .filter(|e| e.is_dir)
        .map(|e| (lower(&e.rel), e.rel.as_str()))
        .collect();
    let in_copy_spelling = |target: &str| -> String {
        let parts: Vec<&str> = target.split('/').collect();
        let mut done = String::new();
        for (k, part) in parts.iter().enumerate() {
            let next = if done.is_empty() {
                (*part).to_string()
            } else {
                format!("{done}/{part}")
            };
            let is_last = k + 1 == parts.len();
            done = match copy_dirs.get(&lower(&next)) {
                Some(actual) if !is_last => (*actual).to_string(),
                _ => next,
            };
        }
        done
    };

    let has_children: HashSet<String> = wanted
        .iter()
        .filter_map(|(t, _)| t.rsplit_once('/').map(|(p, _)| lower(p)))
        .flat_map(|p| {
            let mut all = vec![];
            let mut cur = p.as_str();
            loop {
                all.push(cur.to_string());
                match cur.rsplit_once('/') {
                    Some((up, _)) => cur = up,
                    None => break,
                }
            }
            all
        })
        .collect();

    for (i, (target, r)) in wanted.iter().enumerate() {
        if deferred(target) {
            out.deferred.push(r.rel.clone());
            continue;
        }
        match paired.get(&i) {
            None if r.is_dir => {
                if !has_children.contains(&lower(target)) {
                    out.make_dirs.push(in_copy_spelling(target));
                }
            }
            None => out.create.push(Pair {
                reference: r.rel.clone(),
                copy: in_copy_spelling(target),
            }),
            Some(_) if r.is_dir => {}
            Some(c) => {
                let mut at = c.rel.clone();
                if c.rel != *target && parent(&c.rel) == parent(target) {
                    out.rename_case.push((c.rel.clone(), name(target).to_string()));
                    at = target.clone();
                }
                let pair = Pair {
                    reference: r.rel.clone(),
                    copy: at,
                };
                let same = match compare {
                    Compare::SizeDate => same_by_size_date(r, c),
                    Compare::Content => r.size == c.size && same_content(&pair),
                };
                if same {
                    out.unchanged += 1;
                } else {
                    out.update.push(pair);
                }
            }
        }
    }

    let mut dirs: BTreeSet<String> = BTreeSet::new();
    for c in extra {
        if c.is_dir {
            dirs.insert(c.rel.clone());
        } else {
            out.remove.push(c.rel.clone());
        }
    }
    out.remove.sort();
    let mut dirs: Vec<String> = dirs.into_iter().collect();
    dirs.sort_by(|a, b| b.matches('/').count().cmp(&a.matches('/').count()).then(b.cmp(a)));
    out.remove_dirs = dirs;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(rel: &str, size: u64, mtime: i64) -> Entry {
        Entry {
            rel: rel.into(),
            is_dir: false,
            size,
            mtime,
        }
    }

    fn d(rel: &str) -> Entry {
        Entry {
            rel: rel.into(),
            is_dir: true,
            size: 0,
            mtime: 0,
        }
    }

    fn by_date(r: &[Entry], c: &[Entry]) -> Plan {
        plan(r, c, Compare::SizeDate, &|_| {
            panic!("no content check by size and date")
        })
    }

    fn pair(r: &str, c: &str) -> Pair {
        Pair {
            reference: r.into(),
            copy: c.into(),
        }
    }

    #[test]
    fn new_changed_and_gone_files() {
        let reference = [d("A"), f("A/1.mp3", 10, 100), f("A/2.mp3", 20, 100), f("3.mp3", 5, 100)];
        let copy = [d("A"), f("A/1.mp3", 10, 100), f("A/2.mp3", 21, 100), f("old.mp3", 1, 1)];
        let p = by_date(&reference, &copy);
        assert_eq!(p.create, [pair("3.mp3", "3.mp3")]);
        assert_eq!(p.update, [pair("A/2.mp3", "A/2.mp3")]);
        assert_eq!(p.unchanged, 1);
        assert_eq!(p.remove, ["old.mp3"]);
        assert_eq!(p.copy_files, 3);
    }

    #[test]
    fn dates_two_seconds_apart_are_equal_fat_keeps_two_second_steps() {
        let p = by_date(&[f("a.mp3", 1, 101)], &[f("a.mp3", 1, 100)]);
        assert_eq!((p.unchanged, p.update.len()), (1, 0));
        let p = by_date(&[f("a.mp3", 1, 104)], &[f("a.mp3", 1, 100)]);
        assert_eq!(p.update.len(), 1);
    }

    #[test]
    fn by_content_equal_sizes_are_read_and_dates_ignored() {
        let reference = [f("same.mp3", 3, 500), f("diff.mp3", 3, 100), f("size.mp3", 4, 100)];
        let copy = [f("same.mp3", 3, 1), f("diff.mp3", 3, 100), f("size.mp3", 3, 100)];
        let p = plan(&reference, &copy, Compare::Content, &|p| p.reference == "same.mp3");
        assert_eq!(p.unchanged, 1);
        assert_eq!(p.update, [pair("diff.mp3", "diff.mp3"), pair("size.mp3", "size.mp3")]);
    }

    #[test]
    fn a_case_only_rename_is_a_rename_never_a_remove_and_a_copy() {
        let p = by_date(&[d("A"), f("A/Track.mp3", 1, 1)], &[d("A"), f("A/track.mp3", 1, 1)]);
        assert_eq!(p.rename_case, [("A/track.mp3".to_string(), "Track.mp3".to_string())]);
        assert!(p.remove.is_empty() && p.create.is_empty());
        assert_eq!(p.unchanged, 1);
    }

    #[test]
    fn a_folder_spelled_in_another_case_is_kept_and_used() {
        let p = by_date(
            &[d("House"), f("House/a.mp3", 1, 1), f("House/b.mp3", 1, 1)],
            &[d("house"), f("house/a.mp3", 1, 1)],
        );
        assert_eq!(p.create, [pair("House/b.mp3", "house/b.mp3")]);
        assert!(p.remove.is_empty() && p.remove_dirs.is_empty() && p.rename_case.is_empty());
    }

    #[test]
    fn names_invalid_on_windows_get_safe_names_and_collisions_are_left_out() {
        let p = by_date(
            &[
                f("a:b.mp3", 1, 1),
                f("a_b.mp3", 1, 1),
                f("x.mp3", 1, 1),
                f("X.mp3", 1, 1),
            ],
            &[],
        );
        assert_eq!(p.create, [pair("X.mp3", "X.mp3"), pair("a:b.mp3", "a_b.mp3")]);
        assert_eq!(p.collisions, ["a_b.mp3", "x.mp3"]);
        // Already copied under its safe name: unchanged, not copied again on every sync
        let p = by_date(&[f("a:b.mp3", 1, 1)], &[f("a_b.mp3", 1, 1)]);
        assert_eq!((p.unchanged, p.remove.len()), (1, 0));
    }

    #[test]
    fn folders_the_reference_lacks_go_deepest_first_and_empty_ones_are_made() {
        let p = by_date(
            &[d("Empty"), d("Full"), f("Full/a.mp3", 1, 1)],
            &[d("Old"), d("Old/Sub"), f("Old/Sub/x.mp3", 1, 1)],
        );
        assert_eq!(p.remove, ["Old/Sub/x.mp3"]);
        assert_eq!(p.remove_dirs, ["Old/Sub", "Old"]);
        assert_eq!(p.make_dirs, ["Empty"]);
        assert_eq!(p.create, [pair("Full/a.mp3", "Full/a.mp3")]);
    }

    #[test]
    fn a_file_where_a_folder_goes_waits_for_the_next_sync() {
        // The reference has a folder "x" with a file; the copy has a file "x"
        let p = by_date(&[d("x"), f("x/a.mp3", 1, 1)], &[f("x", 1, 1)]);
        assert_eq!(p.remove, ["x"]);
        assert_eq!(p.deferred, ["x", "x/a.mp3"]);
        assert!(p.create.is_empty());
        // The other way round: the copy's folder (and what is in it) goes, the file waits
        let p = by_date(&[f("y", 1, 1)], &[d("y"), f("y/old.mp3", 1, 1)]);
        assert_eq!(p.remove, ["y/old.mp3"]);
        assert_eq!(p.remove_dirs, ["y"]);
        assert_eq!(p.deferred, ["y"]);
    }

    #[test]
    fn system_files_temporaries_and_our_own_files_are_ignored_on_both_sides() {
        let reference = [
            f(".DS_Store", 1, 1),
            f("._a.mp3", 1, 1),
            f("a.mp3", 1, 1),
            f("Thumbs.db", 1, 1),
        ];
        let copy = [
            f(MARKER, 1, 1),
            d(REMOVED_DIR),
            f(&format!("{REMOVED_DIR}/old.mp3"), 1, 1),
            f("desktop.ini", 1, 1),
            f(".a.mp3.waxlab.1234abcd.part", 1, 1),
        ];
        let p = by_date(&reference, &copy);
        assert_eq!(p.create, [pair("a.mp3", "a.mp3")]);
        assert!(p.remove.is_empty() && p.remove_dirs.is_empty());
        assert_eq!(p.copy_files, 0);
    }

    #[test]
    fn many_removals_ask_first() {
        let copy: Vec<Entry> = (0..10).map(|i| f(&format!("{i}.mp3"), 1, 1)).collect();
        let keep: Vec<Entry> = copy[..8].to_vec();
        assert!(!by_date(&keep, &copy).many_removals(), "2 of 10 is 20%: not more");
        assert!(by_date(&copy[..7], &copy).many_removals(), "3 of 10");
        let big: Vec<Entry> = (0..3000).map(|i| f(&format!("{i}.mp3"), 1, 1)).collect();
        assert!(by_date(&big[..2499], &big).many_removals(), "501 removals");
        assert!(!by_date(&big[..2500], &big).many_removals(), "500 removals, under 20%");
        assert!(!by_date(&copy, &copy).many_removals());
    }

    #[test]
    fn an_identical_copy_is_an_empty_plan() {
        let both = [d("A"), f("A/1.mp3", 1, 1)];
        let p = by_date(&both, &both);
        assert!(p.is_empty());
        assert_eq!(p.unchanged, 1);
    }
}
