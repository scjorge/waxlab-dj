//! Playlists (task 3.13): the websocket actions and their handler.

use crate::dialogs;
use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use waxlab_app::playlists;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "PlaylistsAction", optional_fields = nullable)]
pub(crate) enum Action {
    GeneratePlaylist {
        paths: Vec<String>,
    },
    PlaylistListTree,
    PlaylistCreateNode(playlists::NewNode),
    PlaylistUpdateNode(playlists::NodeUpdate),
    #[serde(rename_all = "camelCase")]
    PlaylistReorderNodes {
        parent_id: Option<String>,
        ordered_node_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistDeleteNode {
        node_id: String,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistGetTracks {
        node_id: String,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistAddTracks {
        playlist_id: String,
        paths: Vec<PathBuf>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistRemoveItems {
        playlist_id: String,
        item_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistDuplicateItems {
        playlist_id: String,
        item_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistReorderItems {
        playlist_id: String,
        ordered_item_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistExportM3u {
        node_id: String,
        dest_path: PathBuf,
    },
    #[serde(rename_all = "camelCase")]
    PlaylistImportM3u {
        m3u_path: PathBuf,
        parent_id: Option<String>,
        name: Option<String>,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::GeneratePlaylist { paths } => {
            if let Some(path) = tokio::task::spawn_blocking(dialogs::save_playlist_path).await? {
                send_socket(websocket, playlists::save_m3u(&context.app, &paths, Path::new(&path))?)
                    .await
                    .ok();
            }
        }
        Action::PlaylistListTree => {
            let msg = tokio::task::spawn_blocking(move || playlists::tree()).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistCreateNode(node) => {
            let msg = tokio::task::spawn_blocking(move || playlists::create(node)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistUpdateNode(update) => {
            let msg = tokio::task::spawn_blocking(move || playlists::update(update)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistDeleteNode { node_id } => {
            let msg = tokio::task::spawn_blocking(move || playlists::delete(&node_id)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistReorderNodes {
            parent_id,
            ordered_node_ids,
        } => {
            let msg =
                tokio::task::spawn_blocking(move || playlists::reorder_nodes(parent_id, &ordered_node_ids)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistGetTracks { node_id } => {
            let msg = tokio::task::spawn_blocking(move || playlists::tracks(&node_id)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistAddTracks { playlist_id, paths } => {
            let msg = tokio::task::spawn_blocking(move || playlists::add_tracks(&playlist_id, &paths)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistRemoveItems { playlist_id, item_ids } => {
            let msg = tokio::task::spawn_blocking(move || playlists::remove_items(&playlist_id, &item_ids)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistDuplicateItems { playlist_id, item_ids } => {
            let msg =
                tokio::task::spawn_blocking(move || playlists::duplicate_items(&playlist_id, &item_ids)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistReorderItems {
            playlist_id,
            ordered_item_ids,
        } => {
            let msg = tokio::task::spawn_blocking(move || playlists::reorder_items(&playlist_id, &ordered_item_ids))
                .await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistExportM3u { node_id, dest_path } => {
            let msg = tokio::task::spawn_blocking(move || playlists::export_m3u(&node_id, &dest_path)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::PlaylistImportM3u {
            m3u_path,
            parent_id,
            name,
        } => {
            let msg = tokio::task::spawn_blocking(move || playlists::import_m3u(&m3u_path, parent_id, name)).await??;
            send_socket(websocket, msg).await.ok();
        } // Stream platforms, API calls are blocking. Errors are sent as `streamError` so the UI can recover.
    }
    Ok(())
}
