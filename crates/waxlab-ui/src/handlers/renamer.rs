//! Renamer (task 3.6): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::renamer;
use waxlab_renamer::RenamerConfig;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "RenamerAction", optional_fields = nullable)]
pub(crate) enum Action {
    RenamerSyntaxHighlight {
        template: String,
    },
    RenamerAutocomplete {
        template: String,
    },
    RenamerPreview {
        config: RenamerConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    RenamerStart {
        config: RenamerConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    RenamerStop,
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        // Syntax highlight for renamer
        Action::RenamerSyntaxHighlight { template } => {
            send_socket(websocket, renamer::highlight_reply(&template)).await.ok();
        }
        // Autocomplete data
        Action::RenamerAutocomplete { template } => {
            send_socket(websocket, renamer::autocomplete(&template)).await.ok();
        }
        // Generate new names but don't rename
        Action::RenamerPreview { config, files } => {
            super::reply_lossy(websocket, move || renamer::preview_reply(&config, files)).await?;
        }
        Action::RenamerStart { config, files } => {
            renamer::start(&context.app, config, files);
        }
        Action::RenamerStop => renamer::stop(&context.app),
    }
    Ok(())
}
