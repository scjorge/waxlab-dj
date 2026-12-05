//! Renamer (task 3.6): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;
use waxlab_app::renamer;
use waxlab_renamer::RenamerConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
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
            send_socket(
                websocket,
                json!({ "action": "renamerSyntaxHighlight", "html": renamer::highlight(&template) }),
            )
            .await
            .ok();
        }
        // Autocomplete data
        Action::RenamerAutocomplete { template } => {
            let mut msg = renamer::autocomplete(&template);
            msg["action"] = json!("renamerAutocomplete");
            send_socket(websocket, msg).await.ok();
        }
        // Generate new names but don't rename
        Action::RenamerPreview { config, files } => {
            let files = tokio::task::spawn_blocking(move || renamer::preview(&config, files)).await?;
            send_socket(websocket, json!({ "action": "renamerPreview", "files": files }))
                .await
                .ok();
        }
        Action::RenamerStart { config, files } => {
            renamer::start(&context.app, config, files);
        }
        Action::RenamerStop => renamer::stop(&context.app),
    }
    Ok(())
}
