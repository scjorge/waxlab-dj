//! Converter (task 3.4): the websocket actions and their handler.

use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::converter;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "ConverterAction", optional_fields = nullable)]
pub(crate) enum Action {
    #[serde(rename_all = "camelCase")]
    ConvertAudio {
        path: PathBuf,
        format: String,
        delete_original: bool,
    },
    ConverterStart {
        config: converter::ConverterConfig,
        #[serde(default)]
        files: Option<Vec<PathBuf>>,
    },
    ConverterStop,
}

pub(crate) async fn handle(
    action: Action,
    _websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::ConvertAudio {
            path,
            format,
            delete_original,
        } => {
            converter::convert_one(&context.app, path, format, delete_original);
        }
        Action::ConverterStart { config, files } => {
            converter::start(&context.app, config, files);
        }
        Action::ConverterStop => converter::stop(&context.app),
    }
    Ok(())
}
