//! What a destination gets: the selection resolved against the playlist tree, the fingerprint of
//! each item, and the changes since the last sync.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// What a destination exports: the whole library (one list), playlists, or both
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportSelection")]
pub struct Selection {
    /// Every track of the library, as one list ("Library")
    #[serde(default)]
    pub library: bool,
    pub playlists: PlaylistChoice,
}

/// The playlists a destination exports
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(rename = "ExportPlaylistChoice")]
pub enum PlaylistChoice {
    None,
    /// Every playlist, the ones created later too
    All,
    /// These folders (everything inside them, now and later) and playlists
    Chosen {
        nodes: Vec<String>,
    },
}

impl Selection {
    /// Nothing to export: no library and no playlist chosen
    pub fn is_empty(&self) -> bool {
        !self.library
            && match &self.playlists {
                PlaylistChoice::None => true,
                PlaylistChoice::All => false,
                PlaylistChoice::Chosen { nodes } => nodes.is_empty(),
            }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Folder,
    /// A playlist or a smart playlist: both export as a plain list of tracks
    Playlist,
}

/// A node of the playlist tree, as the library database has it
#[derive(Debug, Clone)]
pub struct Node {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: NodeKind,
    pub name: String,
    pub order: i64,
}

/// A playlist the selection takes, with the names of the folders above it (top first)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected {
    pub id: String,
    pub name: String,
    pub folders: Vec<String>,
}

impl Selected {
    /// The key of its sync state
    pub fn key(&self) -> String {
        playlist_key(&self.id)
    }

    /// "Folder / Sub / Playlist", as the screen and the log show it
    pub fn label(&self) -> String {
        let mut parts = self.folders.clone();
        parts.push(self.name.clone());
        parts.join(" / ")
    }
}

/// The sync state key of a playlist
pub fn playlist_key(id: &str) -> String {
    format!("playlist:{id}")
}

/// The sync state key of the whole library list
pub const LIBRARY_KEY: &str = "library";

/// The playlists `selection` takes, in tree order (siblings by their order, then name). A chosen
/// folder takes everything under it; a chosen id that no longer exists is ignored (see
/// [`missing_choices`]).
pub fn selected(nodes: &[Node], selection: &Selection) -> Vec<Selected> {
    let chosen: HashSet<&str> = match &selection.playlists {
        PlaylistChoice::None => return vec![],
        PlaylistChoice::All => HashSet::new(),
        PlaylistChoice::Chosen { nodes } => nodes.iter().map(String::as_str).collect(),
    };
    let all = selection.playlists == PlaylistChoice::All;
    let ids: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let mut children: HashMap<Option<&str>, Vec<&Node>> = HashMap::new();
    for n in nodes {
        // A node whose parent is gone is shown at the top, as the tree does
        let parent = n.parent_id.as_deref().filter(|p| ids.contains(p));
        children.entry(parent).or_default().push(n);
    }
    for list in children.values_mut() {
        list.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
    }
    let mut out = vec![];
    let mut stack: Vec<(&Node, Vec<String>, bool)> = vec![];
    let push_children = |stack: &mut Vec<_>, parent: Option<&str>, folders: Vec<String>, taken: bool| {
        if let Some(list) = children.get(&parent) {
            for n in list.iter().rev() {
                stack.push((*n, folders.clone(), taken));
            }
        }
    };
    push_children(&mut stack, None, vec![], all);
    while let Some((node, folders, inherited)) = stack.pop() {
        let taken = inherited || chosen.contains(node.id.as_str());
        match node.kind {
            NodeKind::Playlist if taken => out.push(Selected {
                id: node.id.clone(),
                name: node.name.clone(),
                folders,
            }),
            NodeKind::Playlist => {}
            NodeKind::Folder => {
                let mut inner = folders;
                inner.push(node.name.clone());
                push_children(&mut stack, Some(node.id.as_str()), inner, taken);
            }
        }
    }
    out
}

/// The chosen folders and playlists that are no longer in the tree
pub fn missing_choices(nodes: &[Node], selection: &Selection) -> Vec<String> {
    let PlaylistChoice::Chosen { nodes: chosen } = &selection.playlists else {
        return vec![];
    };
    let ids: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    chosen.iter().filter(|c| !ids.contains(c.as_str())).cloned().collect()
}

/// The fingerprint of a planned item: its label (name and place in the tree) and its ordered
/// track paths. Any change to them is a change to sync.
pub fn fingerprint<'a>(label: &'a str, paths: impl IntoIterator<Item = &'a str>) -> String {
    crate::digest(std::iter::once(label).chain(paths))
}

/// An item the destination should have now
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub key: String,
    pub label: String,
    pub fingerprint: String,
    pub tracks: u64,
}

/// An item as the last sync left it
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Synced {
    pub key: String,
    pub label: String,
    pub fingerprint: String,
    pub tracks: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportChangeKind")]
pub enum ChangeKind {
    Added,
    Changed,
    Removed,
}

/// One item that differs from the last sync
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExportChange")]
pub struct Change {
    pub key: String,
    pub label: String,
    pub kind: ChangeKind,
    /// Tracks at the last sync (none for an added item)
    #[ts(type = "number | null")]
    pub tracks_before: Option<u64>,
    /// Tracks now (none for a removed item)
    #[ts(type = "number | null")]
    pub tracks_now: Option<u64>,
}

/// What changed between the last sync and now, in the plan's order, removed items last
pub fn changes(planned: &[Planned], synced: &[Synced]) -> Vec<Change> {
    let before: HashMap<&str, &Synced> = synced.iter().map(|s| (s.key.as_str(), s)).collect();
    let now: HashSet<&str> = planned.iter().map(|p| p.key.as_str()).collect();
    let mut out: Vec<Change> = planned
        .iter()
        .filter_map(|p| match before.get(p.key.as_str()) {
            None => Some(Change {
                key: p.key.clone(),
                label: p.label.clone(),
                kind: ChangeKind::Added,
                tracks_before: None,
                tracks_now: Some(p.tracks),
            }),
            Some(s) if s.fingerprint != p.fingerprint => Some(Change {
                key: p.key.clone(),
                label: p.label.clone(),
                kind: ChangeKind::Changed,
                tracks_before: Some(s.tracks),
                tracks_now: Some(p.tracks),
            }),
            Some(_) => None,
        })
        .collect();
    out.extend(synced.iter().filter(|s| !now.contains(s.key.as_str())).map(|s| Change {
        key: s.key.clone(),
        label: s.label.clone(),
        kind: ChangeKind::Removed,
        tracks_before: Some(s.tracks),
        tracks_now: None,
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, parent: Option<&str>, kind: NodeKind, order: i64) -> Node {
        Node {
            id: id.into(),
            parent_id: parent.map(Into::into),
            kind,
            name: id.to_uppercase(),
            order,
        }
    }

    fn tree() -> Vec<Node> {
        use NodeKind::*;
        vec![
            node("house", None, Folder, 1),
            node("deep", Some("house"), Playlist, 2),
            node("tech", Some("house"), Playlist, 1),
            node("old", Some("house"), Folder, 3),
            node("y2k", Some("old"), Playlist, 1),
            node("warmup", None, Playlist, 0),
        ]
    }

    fn playlists(p: PlaylistChoice) -> Selection {
        Selection {
            library: false,
            playlists: p,
        }
    }

    fn labels(s: &[Selected]) -> Vec<String> {
        s.iter().map(Selected::label).collect()
    }

    #[test]
    fn all_playlists_follow_the_tree_order_with_their_folders() {
        let s = selected(&tree(), &playlists(PlaylistChoice::All));
        assert_eq!(
            labels(&s),
            ["WARMUP", "HOUSE / TECH", "HOUSE / DEEP", "HOUSE / OLD / Y2K"]
        );
        let library_only = Selection {
            library: true,
            playlists: PlaylistChoice::None,
        };
        assert!(selected(&tree(), &library_only).is_empty());
        // The library goes along with playlists: the playlists are the same
        let both = Selection {
            library: true,
            playlists: PlaylistChoice::All,
        };
        assert_eq!(selected(&tree(), &both), s);
    }

    #[test]
    fn a_selection_without_library_or_playlists_is_empty() {
        assert!(playlists(PlaylistChoice::None).is_empty());
        assert!(playlists(PlaylistChoice::Chosen { nodes: vec![] }).is_empty());
        assert!(!Selection {
            library: true,
            playlists: PlaylistChoice::None
        }
        .is_empty());
        assert!(!playlists(PlaylistChoice::All).is_empty());
    }

    #[test]
    fn a_chosen_folder_takes_what_is_inside_it_now_and_later() {
        let choice = playlists(PlaylistChoice::Chosen {
            nodes: vec!["old".into(), "warmup".into()],
        });
        assert_eq!(labels(&selected(&tree(), &choice)), ["WARMUP", "HOUSE / OLD / Y2K"]);
        let mut later = tree();
        later.push(node("new", Some("old"), NodeKind::Playlist, 0));
        assert_eq!(
            labels(&selected(&later, &choice)),
            ["WARMUP", "HOUSE / OLD / NEW", "HOUSE / OLD / Y2K"]
        );
    }

    #[test]
    fn a_deleted_choice_is_reported_and_ignored() {
        let choice = playlists(PlaylistChoice::Chosen {
            nodes: vec!["gone".into(), "deep".into()],
        });
        assert_eq!(missing_choices(&tree(), &choice), ["gone"]);
        assert_eq!(labels(&selected(&tree(), &choice)), ["HOUSE / DEEP"]);
    }

    #[test]
    fn changes_list_added_changed_and_removed_items() {
        let p = |k: &str, f: &str, n| Planned {
            key: k.into(),
            label: k.into(),
            fingerprint: f.into(),
            tracks: n,
        };
        let s = |k: &str, f: &str, n| Synced {
            key: k.into(),
            label: k.into(),
            fingerprint: f.into(),
            tracks: n,
        };
        let out = changes(
            &[p("a", "1", 3), p("b", "2", 4), p("c", "3", 1)],
            &[s("a", "1", 3), s("b", "x", 2), s("d", "4", 5)],
        );
        let kinds: Vec<_> = out
            .iter()
            .map(|c| (c.key.as_str(), c.kind, c.tracks_before, c.tracks_now))
            .collect();
        assert_eq!(
            kinds,
            [
                ("b", ChangeKind::Changed, Some(2), Some(4)),
                ("c", ChangeKind::Added, None, Some(1)),
                ("d", ChangeKind::Removed, Some(5), None),
            ]
        );
    }

    #[test]
    fn the_fingerprint_follows_name_place_and_track_order() {
        let a = fingerprint("A", ["1", "2"]);
        assert_ne!(a, fingerprint("A", ["2", "1"]));
        assert_ne!(a, fingerprint("F / A", ["1", "2"]));
        assert_eq!(a, fingerprint("A", ["1", "2"]));
    }
}
