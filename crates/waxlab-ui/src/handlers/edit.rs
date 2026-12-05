//! Edit: waveform editor, export, mixdown, projects (task 3.10): the websocket actions and their handler.

use crate::dialogs;
use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use waxlab_app::edit;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "EditAction", optional_fields = nullable)]
pub(crate) enum Action {
    EditPickFile,
    EditLoad {
        path: PathBuf,
    },
    #[serde(rename_all = "camelCase")]
    EditAnalyzeKey {
        path: PathBuf,
        clip_id: String,
    },
    EditExport(edit::ExportRequest),
    EditMixdown(edit::MixdownRequest),
    EditListProjects,
    #[serde(rename_all = "camelCase")]
    EditCreateProject {
        name: String,
        copy_audio: bool,
    },
    EditLoadProject {
        id: String,
    },
    EditSaveProject {
        project: Value,
    },
    EditRenameProject {
        id: String,
        name: String,
    },
    EditDeleteProject {
        id: String,
    },
    #[serde(rename_all = "camelCase")]
    EditImportAudio {
        project_id: String,
        path: PathBuf,
        copy_audio: bool,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::EditPickFile => {
            if let Some(picked) = tokio::task::spawn_blocking(dialogs::pick_audio_file).await? {
                send_socket(websocket, edit::EditEvent::EditFilePicked { path: picked })
                    .await
                    .ok();
            }
        }
        Action::EditLoad { path } => {
            let msg = tokio::task::spawn_blocking(move || edit::load(&path)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditAnalyzeKey { path, clip_id } => {
            let msg = tokio::task::spawn_blocking(move || edit::analyze_key(&path, &clip_id)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditExport(req) => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || edit::export(&app, &req)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditMixdown(req) => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || edit::mixdown(&app, &req)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditListProjects => {
            send_socket(websocket, edit::Projects::new(&context.app)?.list()?)
                .await
                .ok();
        }
        Action::EditCreateProject { name, copy_audio } => {
            let msg = edit::Projects::new(&context.app)?.create(&name, copy_audio)?;
            send_socket(websocket, msg).await.ok();
        }
        Action::EditLoadProject { id } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.load(&id)?)
                .await
                .ok();
        }
        Action::EditSaveProject { project } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.save(project)?)
                .await
                .ok();
        }
        Action::EditRenameProject { id, name } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.rename(&id, &name)?)
                .await
                .ok();
        }
        Action::EditDeleteProject { id } => {
            send_socket(websocket, edit::Projects::new(&context.app)?.delete(&id)?)
                .await
                .ok();
        }
        Action::EditImportAudio {
            project_id,
            path,
            copy_audio,
        } => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || {
                edit::Projects::new(&app)?.import_audio(&project_id, &path, copy_audio)
            })
            .await??;
            send_socket(websocket, msg).await.ok();
        }
    }
    Ok(())
}
