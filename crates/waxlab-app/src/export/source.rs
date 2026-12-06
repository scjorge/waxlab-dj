//! What a destination should have now, read from the library database: the selected playlists
//! (smart ones evaluated now, exported as plain lists) and/or the whole library, with their tracks.

use crate::similarity::db::with_db;
use crate::similarity::playlists::{get_tracks, list_nodes};
use anyhow::Error;
use waxlab_export::m3u::Track;
use waxlab_export::plan::{self, Node, NodeKind, Planned, PlaylistChoice, Selection, LIBRARY_KEY};

/// One playlist (or the library list) to export
#[derive(Debug, Clone)]
pub(crate) struct Item {
    pub key: String,
    /// "Folder / Playlist"
    pub label: String,
    pub folders: Vec<String>,
    pub name: String,
    pub tracks: Vec<Track>,
    /// Per track: the file is there now
    pub available: Vec<bool>,
}

impl Item {
    pub fn fingerprint(&self) -> String {
        plan::fingerprint(&self.label, self.tracks.iter().map(|t| t.path.as_str()))
    }

    pub fn planned(&self) -> Planned {
        Planned {
            key: self.key.clone(),
            label: self.label.clone(),
            fingerprint: self.fingerprint(),
            tracks: self.tracks.len() as u64,
        }
    }

    pub fn missing(&self) -> usize {
        self.available.iter().filter(|a| !**a).count()
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Source {
    pub items: Vec<Item>,
    /// Chosen folders and playlists that were deleted
    pub missing_choices: Vec<String>,
}

/// The name of the whole-library list
pub(crate) const LIBRARY_NAME: &str = "Library";

fn tree() -> Result<Vec<Node>, Error> {
    Ok(list_nodes()?
        .into_iter()
        .map(|n| Node {
            kind: if n.kind == "folder" {
                NodeKind::Folder
            } else {
                NodeKind::Playlist
            },
            id: n.node_id,
            parent_id: n.parent_id,
            name: n.name,
            order: n.sort_order,
        })
        .collect())
}

/// The tracks of library or playlist rows (two row types with the same fields), and whether each
/// file is there now
macro_rules! tracks_of {
    ($rows:expr) => {{
        let rows = $rows;
        let available: Vec<bool> = rows.iter().map(|t| t.available).collect();
        let tracks: Vec<Track> = rows
            .into_iter()
            .map(|t| Track {
                path: t.path,
                artist: t.artist,
                title: t.title,
                duration_sec: t.duration_sec,
            })
            .collect();
        (tracks, available)
    }};
}

fn library() -> Result<Item, Error> {
    let rows = with_db(|db| Ok(db.list_library_tracks("", false, usize::MAX).tracks))?;
    let rows: Vec<_> = rows
        .into_iter()
        .filter(|t| crate::similarity::is_path_in_library(&t.path))
        .collect();
    let (tracks, available) = tracks_of!(rows);
    Ok(Item {
        key: LIBRARY_KEY.to_string(),
        label: LIBRARY_NAME.to_string(),
        folders: vec![],
        name: LIBRARY_NAME.to_string(),
        available,
        tracks,
    })
}

/// What `selection` takes now: the library list first (when chosen), then the playlists
pub(crate) fn load(selection: &Selection) -> Result<Source, Error> {
    let mut items = vec![];
    if selection.library {
        items.push(library()?);
    }
    if selection.playlists == PlaylistChoice::None {
        return Ok(Source {
            items,
            missing_choices: vec![],
        });
    }
    let nodes = tree()?;
    for s in plan::selected(&nodes, selection) {
        let (tracks, available) = tracks_of!(get_tracks(&s.id)?);
        items.push(Item {
            key: s.key(),
            label: s.label(),
            available,
            tracks,
            folders: s.folders,
            name: s.name,
        });
    }
    Ok(Source {
        items,
        missing_choices: plan::missing_choices(&nodes, selection),
    })
}
