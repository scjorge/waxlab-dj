//! File names of exported playlists: valid on every OS and unique in their folder, also on
//! case-insensitive disks.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// How playlist folders become files
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportLayout")]
pub enum Layout {
    /// A playlist folder is a folder: `House/Deep.m3u8`
    #[default]
    Subfolders,
    /// Everything in one folder: `House - Deep.m3u8`
    Flat,
}

/// Longest name kept (characters, before the extension): long enough to read, short enough for
/// deep folders on Windows
const MAX_NAME: usize = 120;

fn clean(name: &str, fallback: &str) -> String {
    let short: String = name.trim().chars().take(MAX_NAME).collect();
    waxlab_fs::sanitize_component(&short, fallback)
}

/// The relative path of each playlist file, in order: `(folders, name)` → `folders/name.ext` (or
/// `Folder - name.ext` flat). Names that collide in a folder, also only by case, get ` (2)`,
/// ` (3)`…
pub fn playlist_files(items: &[(Vec<String>, String)], layout: Layout, ext: &str) -> Vec<PathBuf> {
    let mut used: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    items
        .iter()
        .map(|(folders, name)| {
            let (dir, base) = match layout {
                Layout::Subfolders => (
                    folders.iter().map(|f| clean(f, "Folder")).collect::<PathBuf>(),
                    clean(name, "Playlist"),
                ),
                Layout::Flat => {
                    let mut parts = folders.clone();
                    parts.push(name.clone());
                    (PathBuf::new(), clean(&parts.join(" - "), "Playlist"))
                }
            };
            let taken = used.entry(dir.clone()).or_default();
            let mut file = format!("{base}.{ext}");
            let mut n = 2;
            while !taken.insert(file.to_lowercase()) {
                file = format!("{base} ({n}).{ext}");
                n += 1;
            }
            dir.join(file)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(folders: &[&str], name: &str) -> (Vec<String>, String) {
        (folders.iter().map(|s| s.to_string()).collect(), name.into())
    }

    #[test]
    fn names_are_portable_and_unique_also_by_case() {
        let files = playlist_files(
            &[
                item(&["House"], "Deep"),
                item(&["House"], "deep"),
                item(&["A:B"], "CON"),
                item(&[], "Sets. "),
            ],
            Layout::Subfolders,
            "m3u8",
        );
        let shown: Vec<String> = files.iter().map(|p| p.to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(
            shown,
            ["House/Deep.m3u8", "House/deep (2).m3u8", "A_B/_CON.m3u8", "Sets.m3u8"]
        );
    }

    #[test]
    fn flat_joins_the_folders_into_the_name() {
        let files = playlist_files(&[item(&["House", "Old"], "Y2K"), item(&[], "")], Layout::Flat, "m3u");
        assert_eq!(
            files,
            [PathBuf::from("House - Old - Y2K.m3u"), PathBuf::from("Playlist.m3u")]
        );
    }

    #[test]
    fn long_names_are_cut_and_stay_unique() {
        let long = "x".repeat(300);
        let files = playlist_files(&[item(&[], &long), item(&[], &long)], Layout::Flat, "m3u8");
        assert_eq!(files[0].to_string_lossy().len(), MAX_NAME + ".m3u8".len());
        assert!(files[1].to_string_lossy().ends_with(" (2).m3u8"));
    }
}
