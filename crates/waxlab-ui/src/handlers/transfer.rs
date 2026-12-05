//! Transfer queue (task 3.14): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use waxlab_app::transfer;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "TransferAction", optional_fields = nullable)]
pub(crate) enum Action {
    TransferList,
    #[serde(rename_all = "camelCase")]
    TransferPause {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferResume {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferCancel {
        job_id: String,
        cleanup_partial: Option<bool>,
    },
    #[serde(rename_all = "camelCase")]
    TransferRetryFailed {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferPrioritize {
        job_id: String,
    },
    #[serde(rename_all = "camelCase")]
    TransferDismiss {
        job_id: String,
    },
    TransferClearFinished,
    #[serde(rename_all = "camelCase")]
    TransferMarkUiSynced {
        job_id: String,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::TransferList => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || transfer::snapshot(&app)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::TransferPause { job_id } => {
            transfer::command(&context.app, transfer::Command::Pause(job_id));
        }
        Action::TransferResume { job_id } => {
            transfer::command(&context.app, transfer::Command::Resume(job_id));
        }
        Action::TransferPrioritize { job_id } => {
            transfer::command(&context.app, transfer::Command::Prioritize(job_id));
        }
        Action::TransferCancel {
            job_id,
            cleanup_partial,
        } => {
            let cleanup_partial = cleanup_partial.unwrap_or(false);
            transfer::command(
                &context.app,
                transfer::Command::Cancel {
                    job_id,
                    cleanup_partial,
                },
            );
        }
        Action::TransferRetryFailed { job_id } => {
            transfer::command(&context.app, transfer::Command::RetryFailed(job_id));
        }
        Action::TransferDismiss { job_id } => {
            transfer::command(&context.app, transfer::Command::Dismiss(job_id));
        }
        Action::TransferClearFinished => {
            transfer::command(&context.app, transfer::Command::ClearFinished);
        }
        Action::TransferMarkUiSynced { job_id } => {
            transfer::command(&context.app, transfer::Command::MarkUiSynced(job_id));
        } // Manually tag a file
    }
    Ok(())
}
