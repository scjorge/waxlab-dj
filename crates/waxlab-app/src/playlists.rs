//! Playlists (task 3.13): the library's playlist tree (folders, playlists, smart playlists) and
//! M3U import / export. The data lives in the library database (`crate::similarity::playlists`);
//! the M3U file is written through `waxlab-fs`.
//!
//! Every change answers with the new tree (`nodes`) so the sidebar never goes stale.

use crate::context::AppContext;
use crate::similarity::playlists as db;
use anyhow::Error;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// `playlistTree {nodes}`
pub fn tree() -> Result<Value, Error> {
    Ok(json!({ "action": "playlistTree", "nodes": db::list_nodes()? }))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewNode {
    pub parent_id: Option<String>,
    /// `folder`, `playlist` or `smart`
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub smart_rules_json: String,
    pub smart_limit: Option<i64>,
    #[serde(default)]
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
    Ok(json!({ "action": "playlistNodeCreated", "node": node, "nodes": db::list_nodes()? }))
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
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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
    Ok(json!({ "action": "playlistNodeUpdated", "node": node, "nodes": db::list_nodes()? }))
}

/// Delete a node (a folder takes its children): `playlistNodeDeleted {nodeId, nodes}`. Only the
/// playlist entries go; the audio files are never touched.
pub fn delete(node_id: &str) -> Result<Value, Error> {
    db::delete_node(node_id)?;
    Ok(json!({ "action": "playlistNodeDeleted", "nodeId": node_id, "nodes": db::list_nodes()? }))
}

/// `playlistTree {nodes}`
pub fn reorder_nodes(parent_id: Option<String>, ordered_node_ids: &[String]) -> Result<Value, Error> {
    Ok(json!({ "action": "playlistTree", "nodes": db::reorder_nodes(parent_id, ordered_node_ids)? }))
}

/// `playlistTracks {nodeId, tracks}` (a smart playlist evaluates its rules)
pub fn tracks(node_id: &str) -> Result<Value, Error> {
    Ok(json!({ "action": "playlistTracks", "nodeId": node_id, "tracks": db::get_tracks(node_id)? }))
}

/// `playlistTracksAdded {playlistId, added, nodes}`
pub fn add_tracks(playlist_id: &str, paths: &[PathBuf]) -> Result<Value, Error> {
    let added = db::add_tracks(playlist_id, paths)?;
    Ok(
        json!({ "action": "playlistTracksAdded", "playlistId": playlist_id, "added": added, "nodes": db::list_nodes()? }),
    )
}

/// `playlistItemsRemoved {playlistId, removed, tracks, nodes}`
pub fn remove_items(playlist_id: &str, item_ids: &[String]) -> Result<Value, Error> {
    let removed = db::remove_items(playlist_id, item_ids)?;
    Ok(json!({
        "action": "playlistItemsRemoved",
        "playlistId": playlist_id,
        "removed": removed,
        "tracks": db::get_tracks(playlist_id)?,
        "nodes": db::list_nodes()?
    }))
}

/// `playlistItemsDuplicated {playlistId, newItemIds, tracks, nodes}`
pub fn duplicate_items(playlist_id: &str, item_ids: &[String]) -> Result<Value, Error> {
    let new_ids = db::duplicate_items(playlist_id, item_ids)?;
    Ok(json!({
        "action": "playlistItemsDuplicated",
        "playlistId": playlist_id,
        "newItemIds": new_ids,
        "tracks": db::get_tracks(playlist_id)?,
        "nodes": db::list_nodes()?
    }))
}

/// `playlistItemsReordered {playlistId, tracks}`
pub fn reorder_items(playlist_id: &str, ordered_item_ids: &[String]) -> Result<Value, Error> {
    db::reorder_items(playlist_id, ordered_item_ids)?;
    Ok(json!({ "action": "playlistItemsReordered", "playlistId": playlist_id, "tracks": db::get_tracks(playlist_id)? }))
}

/// Write a playlist as M3U (atomically): `playlistM3uExported {count}`
pub fn export_m3u(node_id: &str, dest: &Path) -> Result<Value, Error> {
    Ok(json!({ "action": "playlistM3uExported", "count": db::export_m3u(node_id, dest)? }))
}

/// A new playlist from an M3U file: `playlistM3uImported {node, count, nodes}`
pub fn import_m3u(m3u: &Path, parent_id: Option<String>, name: Option<String>) -> Result<Value, Error> {
    let (node, count) = db::import_m3u(m3u, parent_id, name)?;
    Ok(json!({ "action": "playlistM3uImported", "node": node, "count": count, "nodes": db::list_nodes()? }))
}

/// Save `paths` as an M3U playlist at `dest` (atomically): `notify {message}`
pub fn save_m3u(ctx: &AppContext, paths: &[String], dest: &Path) -> Result<Value, Error> {
    let files: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    let playlist = waxlab_playlist::create_m3u_playlist(&files);
    waxlab_fs::write_atomic(ctx.fs.as_ref(), dest, playlist.as_bytes())?;
    Ok(json!({ "action": "notify", "message": format!("Playlist saved to: {}", dest.display()) }))
}
