//! Explorer (task 3.3): the websocket actions and their handler.

use super::reply_lossy;
use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;
use waxlab_app::explorer::{self, TransferOptions};
use waxlab_app::explorer_info;
use waxlab_app::transfer;
use waxlab_transfer::TransferOp;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "ExplorerAction", optional_fields = nullable)]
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
    /// What files, folders or a selection hold; answered by `explorerInfo` events
    ExplorerInfo {
        id: u32,
        paths: Vec<PathBuf>,
    },
    /// Stop the walk of request `id` (Stop, or the dialog closed)
    ExplorerInfoCancel {
        id: u32,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::ExplorerReveal { path } => explorer::reveal(&context.app, &path),
        Action::ExplorerInfo { id, paths } => info(context, id, paths),
        Action::ExplorerInfoCancel { id } => explorer_info::cancel(&context.app, id),
        Action::DeleteFiles { paths } => {
            let app = context.app.clone();
            tokio::task::spawn_blocking(move || explorer::trash_files(&app, &paths)).await??;
        }
        Action::ExplorerList {
            path,
            show_hidden,
            pane_id,
        } => list(context, path.map(PathBuf::from), show_hidden.unwrap_or(false), pane_id),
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
            reply_lossy(websocket, move || {
                explorer::rename_reply(&app, &path, &new_name, pane_id)
            })
            .await?
        }
        Action::ExplorerMkdir { parent, name, pane_id } => {
            let app = context.app.clone();
            reply_lossy(websocket, move || explorer::mkdir_reply(&app, &parent, &name, pane_id)).await?
        }
    }
    Ok(())
}

/// List a folder. A huge folder or a sleeping external drive can take seconds: listed off the
/// socket loop so the player, other panes and transfers stay responsive
fn list(context: &SocketContext, path: Option<PathBuf>, show_hidden: bool, pane_id: Option<String>) {
    let app = context.app.clone();
    tokio::spawn(async move {
        let (p, id) = (path.clone(), pane_id.clone());
        let events = app.events.clone();
        let msg = tokio::task::spawn_blocking(move || explorer::list_reply(&app, p, show_hidden, id))
            .await
            .unwrap_or_else(|e| explorer::list_error_reply(pane_id, path, &e.to_string()));
        events.emit(msg);
    });
}

/// Gather the info off the socket loop: a big folder or a sleeping drive takes a while. A panic
/// still answers the dialog.
fn info(context: &SocketContext, id: u32, paths: Vec<PathBuf>) {
    let app = context.app.clone();
    explorer_info::begin(&app, id);
    tokio::spawn(async move {
        let events = app.events.clone();
        if let Err(e) = tokio::task::spawn_blocking(move || explorer_info::run(&app, id, &paths)).await {
            events.emit(explorer_info::crashed_reply(id, &e.to_string()));
        }
    });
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
