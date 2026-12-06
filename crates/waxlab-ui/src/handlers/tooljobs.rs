//! Background tasks (ADR 002): the websocket actions of the batch tool jobs panel and their handler.

use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use waxlab_app::tooljobs::{self, ItemQuery};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "ToolJobsAction")]
pub(crate) enum Action {
    ToolJobsList,
    /// A page of a job's log
    #[serde(rename_all = "camelCase")]
    ToolJobItems {
        job_id: String,
        #[serde(default)]
        query: ItemQuery,
    },
    #[serde(rename_all = "camelCase")]
    ToolJobStop {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    ToolJobDelete {
        job_id: String,
    },
    ToolJobsClearFinished,
    /// Start an interrupted or stopped job again from where it stopped
    #[serde(rename_all = "camelCase")]
    ToolJobResume {
        job_id: String,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    let ctx = context.app.clone();
    match action {
        Action::ToolJobsList => super::reply(websocket, move || tooljobs::list(&ctx)).await,
        Action::ToolJobItems { job_id, query } => {
            super::reply(websocket, move || tooljobs::items(&ctx, job_id, query)).await
        }
        Action::ToolJobStop { job_id } => {
            tooljobs::stop(&ctx, &job_id);
            Ok(())
        }
        Action::ToolJobDelete { job_id } => super::reply(websocket, move || tooljobs::delete(&ctx, job_id)).await,
        Action::ToolJobsClearFinished => super::reply(websocket, move || tooljobs::clear_finished(&ctx)).await,
        Action::ToolJobResume { job_id } => {
            match tokio::task::spawn_blocking(move || tooljobs::resume(&ctx, &job_id)).await? {
                Some(refused) => crate::socket::send_socket(websocket, refused).await,
                None => Ok(()),
            }
        }
    }
}
