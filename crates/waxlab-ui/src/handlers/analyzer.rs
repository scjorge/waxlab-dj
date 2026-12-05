//! Analyzer and repair (task 3.9): the websocket actions and their handler.

use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::repair::{self, RepairConfig};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "AnalyzerAction", optional_fields = nullable)]
pub(crate) enum Action {
    AnalyzerStart {
        config: waxlab_app::analyzer::AnalyzerConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    AnalyzerStop,
    RepairStart {
        config: RepairConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    RepairStop,
}

pub(crate) async fn handle(
    action: Action,
    _websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::AnalyzerStart { config, files } => {
            waxlab_app::analyzer::start(&context.app, config, files);
        }
        Action::AnalyzerStop => waxlab_app::analyzer::stop(&context.app),
        Action::RepairStart { config, files } => {
            repair::start(&context.app, config, files);
        }
        Action::RepairStop => repair::stop(&context.app),
    }
    Ok(())
}
