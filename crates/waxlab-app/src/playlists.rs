//! Playlists (task 3.13): the library's playlist tree (folders, playlists, smart playlists) and
//! M3U import / export. The data lives in the library database (`crate::similarity::playlists`);
//! the M3U file is written through `waxlab-fs`.
//!
//! Every change answers with the new tree (`nodes`) so the sidebar never goes stale.

use crate::context::AppContext;
use crate::similarity::playlists as db;
use anyhow::Error;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// `playlistTree {nodes}`
pub fn tree() -> Result<Value, Error> {
    Ok(PlaylistEvent::PlaylistTree {
        nodes: db::list_nodes()?,
    }
    .into())
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct NewNode {
    pub parent_id: Option<String>,
    /// `folder`, `playlist` or `smart`
    pub kind: String,
    pub name: String,
    #[serde(default)]
    #[ts(as = "Option<String>", optional)]
    pub color: String,
    #[serde(default)]
    #[ts(as = "Option<String>", optional)]
    pub smart_rules_json: String,
    pub smart_limit: Option<i64>,
    #[serde(default)]
    #[ts(as = "Option<String>", optional)]
    pub smart_sort: String,
}

/// `playlistNodeCreated {node, nodes}`
pub fn create(n: NewNode) -> Result<Value, Error> {
    let node = db::create_node(
        n.parent_id,
        &n.kind,
        &n.name,
        &n.color,
        &n.smart_rules_json,
        n.smart_limit,
        &n.smart_sort,
    )?;
    let nodes = db::list_nodes()?;
    Ok(PlaylistEvent::PlaylistNodeCreated { node, nodes }.into())
}

/// A field sent as `null` (clear it) is not the same as a field not sent (keep it)
fn double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Some(Option::<T>::deserialize(deserializer)?))
}

/// Changes to a node; absent fields stay as they are
#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct NodeUpdate {
    pub node_id: String,
    pub name: Option<String>,
    /// `null` moves the node to the top level
    #[serde(default, deserialize_with = "double_option")]
    pub parent_id: Option<Option<String>>,
    pub color: Option<String>,
    pub smart_rules_json: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub smart_limit: Option<Option<i64>>,
    pub smart_sort: Option<String>,
}

/// `playlistNodeUpdated {node, nodes}`
pub fn update(u: NodeUpdate) -> Result<Value, Error> {
    let node = db::update_node(
        &u.node_id,
        u.name,
        u.parent_id,
        u.color,
        u.smart_rules_json,
        u.smart_limit,
        u.smart_sort,
    )?;
    let nodes = db::list_nodes()?;
    Ok(PlaylistEvent::PlaylistNodeUpdated { node, nodes }.into())
}

/// Delete a node (a folder takes its children): `playlistNodeDeleted {nodeId, nodes}`. Only the
/// playlist entries go; the audio files are never touched.
pub fn delete(node_id: &str) -> Result<Value, Error> {
    db::delete_node(node_id)?;
    let nodes = db::list_nodes()?;
    Ok(PlaylistEvent::PlaylistNodeDeleted {
        node_id: node_id.to_string(),
        nodes,
    }
    .into())
}

/// `playlistTree {nodes}`
pub fn reorder_nodes(parent_id: Option<String>, ordered_node_ids: &[String]) -> Result<Value, Error> {
    let nodes = db::reorder_nodes(parent_id, ordered_node_ids)?;
    Ok(PlaylistEvent::PlaylistTree { nodes }.into())
}

/// `playlistTracks {nodeId, tracks}` (a smart playlist evaluates its rules)
pub fn tracks(node_id: &str) -> Result<Value, Error> {
    let tracks = db::get_tracks(node_id)?;
    Ok(PlaylistEvent::PlaylistTracks {
        node_id: node_id.to_string(),
        tracks,
    }
    .into())
}

/// `playlistTracksAdded {playlistId, added, nodes}`
pub fn add_tracks(playlist_id: &str, paths: &[PathBuf]) -> Result<Value, Error> {
    let added = db::add_tracks(playlist_id, paths)?;
    let nodes = db::list_nodes()?;
    Ok(PlaylistEvent::PlaylistTracksAdded {
        playlist_id: playlist_id.to_string(),
        added,
        nodes,
    }
    .into())
}

/// `playlistItemsRemoved {playlistId, removed, tracks, nodes}`
pub fn remove_items(playlist_id: &str, item_ids: &[String]) -> Result<Value, Error> {
    let removed = db::remove_items(playlist_id, item_ids)?;
    Ok(PlaylistEvent::PlaylistItemsRemoved {
        playlist_id: playlist_id.to_string(),
        removed,
        tracks: db::get_tracks(playlist_id)?,
        nodes: db::list_nodes()?,
    }
    .into())
}

/// `playlistItemsDuplicated {playlistId, newItemIds, tracks, nodes}`
pub fn duplicate_items(playlist_id: &str, item_ids: &[String]) -> Result<Value, Error> {
    let new_ids = db::duplicate_items(playlist_id, item_ids)?;
    Ok(PlaylistEvent::PlaylistItemsDuplicated {
        playlist_id: playlist_id.to_string(),
        new_item_ids: new_ids,
        tracks: db::get_tracks(playlist_id)?,
        nodes: db::list_nodes()?,
    }
    .into())
}

/// `playlistItemsReordered {playlistId, tracks}`
pub fn reorder_items(playlist_id: &str, ordered_item_ids: &[String]) -> Result<Value, Error> {
    db::reorder_items(playlist_id, ordered_item_ids)?;
    let tracks = db::get_tracks(playlist_id)?;
    Ok(PlaylistEvent::PlaylistItemsReordered {
        playlist_id: playlist_id.to_string(),
        tracks,
    }
    .into())
}

/// Write a playlist as M3U (atomically): `playlistM3uExported {count}`
pub fn export_m3u(node_id: &str, dest: &Path) -> Result<Value, Error> {
    let count = db::export_m3u(node_id, dest)?;
    Ok(PlaylistEvent::PlaylistM3uExported { count }.into())
}

/// A new playlist from an M3U file: `playlistM3uImported {node, count, nodes}`
pub fn import_m3u(m3u: &Path, parent_id: Option<String>, name: Option<String>) -> Result<Value, Error> {
    let (node, count) = db::import_m3u(m3u, parent_id, name)?;
    let nodes = db::list_nodes()?;
    Ok(PlaylistEvent::PlaylistM3uImported { node, count, nodes }.into())
}

/// Save `paths` as an M3U playlist at `dest` (atomically): `notify {message}`
pub fn save_m3u(ctx: &AppContext, paths: &[String], dest: &Path) -> Result<Value, Error> {
    let files: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    let playlist = waxlab_playlist::create_m3u_playlist(&files);
    waxlab_fs::write_atomic(ctx.fs.as_ref(), dest, playlist.as_bytes())?;
    Ok(crate::events::CommonEvent::notify(format!(
        "Playlist saved to: {}",
        dest.display()
    )))
}

/// Events of the playlist tree (folders, playlists, smart playlists)
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum PlaylistEvent {
    PlaylistTree {
        nodes: Vec<db::PlaylistNode>,
    },
    PlaylistNodeCreated {
        node: db::PlaylistNode,
        nodes: Vec<db::PlaylistNode>,
    },
    PlaylistNodeUpdated {
        node: db::PlaylistNode,
        nodes: Vec<db::PlaylistNode>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistNodeDeleted {
        node_id: String,
        nodes: Vec<db::PlaylistNode>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistTracks {
        node_id: String,
        tracks: Vec<db::PlaylistTrackItem>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistTracksAdded {
        playlist_id: String,
        added: usize,
        nodes: Vec<db::PlaylistNode>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistItemsRemoved {
        playlist_id: String,
        removed: usize,
        tracks: Vec<db::PlaylistTrackItem>,
        nodes: Vec<db::PlaylistNode>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistItemsDuplicated {
        playlist_id: String,
        new_item_ids: Vec<String>,
        tracks: Vec<db::PlaylistTrackItem>,
        nodes: Vec<db::PlaylistNode>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistItemsReordered {
        playlist_id: String,
        tracks: Vec<db::PlaylistTrackItem>,
    },
    PlaylistM3uExported {
        count: usize,
    },
    PlaylistM3uImported {
        node: db::PlaylistNode,
        count: usize,
        nodes: Vec<db::PlaylistNode>,
    },
}
crate::event_value!(PlaylistEvent);
