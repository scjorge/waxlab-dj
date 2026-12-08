//! Library Export & Sync (spec `docs/specs/library-export.md`): the websocket actions of the
//! Export & Sync tab. A sync's progress reaches the windows as tool job updates (Background
//! tasks) and ends with `exportDone`; a changed list of destinations goes to every window.

use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use waxlab_app::context::AppContext;
use waxlab_app::export::{self, ExportDestination};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "ExportAction")]
pub(crate) enum Action {
    /// Every destination with its state (`exportDestinations`)
    ExportList,
    /// Add (empty id) or change a destination; a refusal comes back as `exportRefused`
    ExportSave {
        destination: ExportDestination,
    },
    ExportDelete {
        id: String,
    },
    ExportHistory {
        id: String,
    },
    /// What a sync would do now (`exportPreview`), writing nothing
    ExportPreview {
        id: String,
    },
    #[serde(rename_all = "camelCase")]
    ExportSync {
        id: String,
        retry_failed: bool,
        /// Apple Music: also check that every track added before is still in Music
        #[serde(default)]
        full_check: bool,
        /// Backup: go ahead with the copies that wait for the user's confirmation
        #[serde(default)]
        confirm: bool,
    },
    ExportStop,
    /// Backup: delete for good what the copies' removed-files folders hold
    ExportBackupEmptyRemoved {
        id: String,
    },
}

/// A new list goes to every window; a refusal only to the one that asked
async fn answer(ctx: &AppContext, value: Value, websocket: &mut WebSocket) -> Result<(), Error> {
    if value["action"] == "exportDestinations" {
        ctx.events.emit(value);
        Ok(())
    } else {
        crate::socket::send_socket(websocket, value).await
    }
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    let ctx = context.app.clone();
    let inner = ctx.clone();
    // The library database and Music are read off the async threads
    let value = tokio::task::spawn_blocking(move || match action {
        Action::ExportList => Some(export::list(&inner)),
        Action::ExportSave { destination } => Some(export::save(&inner, destination)),
        Action::ExportDelete { id } => Some(export::delete(&inner, &id)),
        Action::ExportHistory { id } => Some(export::history(&id)),
        Action::ExportPreview { id } => Some(export::preview(&id)),
        Action::ExportSync {
            id,
            retry_failed,
            full_check,
            confirm,
        } => {
            let refused = export::sync(&inner, &id, retry_failed, full_check, confirm);
            if refused.is_none() {
                // The destination shows its running job at once
                inner.events.emit(export::list(&inner));
            }
            refused
        }
        Action::ExportStop => {
            export::stop(&inner);
            None
        }
        Action::ExportBackupEmptyRemoved { id } => Some(export::backup_empty_removed(&inner, &id)),
    })
    .await?;
    match value {
        Some(v) => answer(&ctx, v, websocket).await,
        None => Ok(()),
    }
}
