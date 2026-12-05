//! Loudness (task 3.5): the websocket actions and their handler.

use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::loudness;
use waxlab_loudness::LoudnessConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub(crate) enum Action {
    LoudnessStart {
        config: LoudnessConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    LoudnessStop,
}

pub(crate) async fn handle(
    action: Action,
    _websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::LoudnessStart { config, files } => {
            info!("Loudness config: {config:?}");
            loudness::start(&context.app, config, files);
        }
        Action::LoudnessStop => {
            info!("LoudnessStop requested");
            loudness::stop(&context.app);
        }
    }
    Ok(())
}
