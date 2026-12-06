//! Library standardize (spec `docs/specs/library-standardize.md`): the websocket actions that start
//! and stop a run. Its progress reaches the windows as tool job updates (Background tasks).

use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use waxlab_app::standardize::{self, StandardizeRequest};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "StandardizeAction")]
pub(crate) enum Action {
    /// Start a run (or a simulation); a refusal comes back as `standardizeRefused`
    StandardizeStart {
        request: StandardizeRequest,
    },
    StandardizeStop,
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    let ctx = context.app.clone();
    match action {
        Action::StandardizeStart { request } => {
            match tokio::task::spawn_blocking(move || standardize::start(&ctx, request)).await? {
                Some(refused) => crate::socket::send_socket(websocket, refused).await,
                None => Ok(()),
            }
        }
        Action::StandardizeStop => {
            standardize::stop(&ctx);
            Ok(())
        }
    }
}
