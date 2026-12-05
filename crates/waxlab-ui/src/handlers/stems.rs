//! Stem separation (task 3.11): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "StemsAction", optional_fields = nullable)]
pub(crate) enum Action {
    StemsListModels,
    #[serde(rename_all = "camelCase")]
    StemsCheckCache {
        path: PathBuf,
        model_id: String,
    },
    StemsSeparate(waxlab_app::stems::SeparateRequest),
    #[serde(rename_all = "camelCase")]
    StemsCancel {
        job_id: String,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::StemsListModels => {
            send_socket(websocket, waxlab_app::stems::models_reply()).await.ok();
        }
        Action::StemsCheckCache { path, model_id } => {
            let msg = tokio::task::spawn_blocking(move || waxlab_app::stems::cache_reply(&path, &model_id)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::StemsCancel { job_id } => waxlab_app::stems::cancel_job(&context.app, &job_id),
        Action::StemsSeparate(req) => {
            waxlab_app::stems::separate(&context.app, req);
        }
    }
    Ok(())
}
