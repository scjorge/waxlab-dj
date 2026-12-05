//! Explorer (task 3.3): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::explorer::{self, TransferOptions};
use waxlab_app::transfer;
use waxlab_transfer::TransferOp;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub(crate) enum Action {
    DeleteFiles {
        paths: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerList {
        path: Option<String>,
        show_hidden: Option<bool>,
        pane_id: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerCopy {
        sources: Vec<PathBuf>,
        dest_dir: PathBuf,
        pane_id: Option<String>,
        #[serde(flatten)]
        options: TransferOptions,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerMove {
        sources: Vec<PathBuf>,
        dest_dir: PathBuf,
        pane_id: Option<String>,
        #[serde(flatten)]
        options: TransferOptions,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerDelete {
        paths: Vec<PathBuf>,
        permanent: Option<bool>,
        pane_id: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerRename {
        path: PathBuf,
        new_name: String,
        pane_id: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerMkdir {
        parent: PathBuf,
        name: String,
        pane_id: Option<String>,
    },
    /// Copies next to the originals (no overwrite option)
    #[serde(rename_all = "camelCase")]
    ExplorerDuplicate {
        sources: Vec<PathBuf>,
        pane_id: Option<String>,
        #[serde(flatten)]
        options: TransferOptions,
    },
    #[serde(rename_all = "camelCase")]
    ExplorerReveal {
        path: PathBuf,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::ExplorerReveal { path } => explorer::reveal(&context.app, &path),
        Action::DeleteFiles { paths } => {
            let app = context.app.clone();
            tokio::task::spawn_blocking(move || explorer::trash_files(&app, &paths)).await??;
        }
        Action::ExplorerList {
            path,
            show_hidden,
            pane_id,
        } => {
            // A huge folder or a sleeping external drive can take seconds: list off the socket
            // loop so the player, other panes and transfers stay responsive
            let app = context.app.clone();
            let path = path.map(PathBuf::from);
            tokio::spawn(async move {
                let (p, id) = (path.clone(), pane_id.clone());
                let events = app.events.clone();
                let msg = tokio::task::spawn_blocking(move || {
                    explorer::list_reply(&app, p, show_hidden.unwrap_or(false), id)
                })
                .await
                .unwrap_or_else(|e| explorer::list_error_reply(pane_id, path, &e.to_string()));
                events.emit(msg);
            });
        }
        Action::ExplorerCopy {
            sources,
            dest_dir,
            pane_id,
            options,
        } => submit(context, TransferOp::Copy, sources, Some(dest_dir), pane_id, options),
        Action::ExplorerMove {
            sources,
            dest_dir,
            pane_id,
            options,
        } => submit(context, TransferOp::Move, sources, Some(dest_dir), pane_id, options),
        Action::ExplorerDuplicate {
            sources,
            pane_id,
            options,
        } => {
            let options = TransferOptions {
                overwrite: None,
                ..options
            };
            submit(context, TransferOp::Duplicate, sources, None, pane_id, options)
        }
        Action::ExplorerDelete {
            paths,
            permanent,
            pane_id,
        } => {
            let op = match permanent.unwrap_or(false) {
                true => TransferOp::DeletePermanent,
                false => TransferOp::Delete,
            };
            submit(context, op, paths, None, pane_id, Default::default())
        }
        Action::ExplorerRename {
            path,
            new_name,
            pane_id,
        } => {
            let app = context.app.clone();
            let msg =
                tokio::task::spawn_blocking(move || explorer::rename_reply(&app, &path, &new_name, pane_id)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::ExplorerMkdir { parent, name, pane_id } => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || explorer::mkdir_reply(&app, &parent, &name, pane_id)).await?;
            send_socket(websocket, msg).await.ok();
        }
    }
    Ok(())
}

/// Queue an Explorer operation on the transfer worker
fn submit(
    context: &SocketContext,
    op: TransferOp,
    sources: Vec<PathBuf>,
    dest_dir: Option<PathBuf>,
    pane_id: Option<String>,
    options: TransferOptions,
) {
    let req = explorer::transfer_request(op, sources, dest_dir, pane_id, options);
    transfer::submit(&context.app, req);
}
