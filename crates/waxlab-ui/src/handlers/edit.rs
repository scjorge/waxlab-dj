//! Edit: waveform editor, export, mixdown, projects (task 3.10): the websocket actions and their handler.

use crate::dialogs;
use crate::socket::{send_all, send_socket, SocketContext};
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
    /// Join clips of a track into one file (spec `docs/specs/edit-join-clips.md`)
    EditJoinClips(edit::JoinRequest),
    /// Stop the running export (clip, mixdown or join)
    EditStopRender,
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
    /// Project folders (spec docs/specs/edit-project-folders.md)
    EditFolderCreate {
        name: String,
    },
    EditFolderRename {
        id: String,
        name: String,
    },
    EditFolderDelete {
        id: String,
    },
    /// `folderId` null: out of any folder
    #[serde(rename_all = "camelCase")]
    EditProjectMoveToFolder {
        project_id: String,
        folder_id: Option<String>,
    },
    /// The folders the interface kept in `localStorage`, sent once
    EditFoldersImportLegacy(edit::LegacyFolders),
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
            edit::start_export(&context.app, req);
        }
        Action::EditMixdown(req) => {
            edit::start_mixdown(&context.app, req);
        }
        Action::EditJoinClips(req) => {
            edit::start_join(&context.app, req);
        }
        Action::EditStopRender => edit::stop_render(&context.app),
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
        Action::EditFolderCreate { name } => folder_reply(websocket, context, |p| p.folder_create(&name)).await,
        Action::EditFolderRename { id, name } => {
            folder_reply(websocket, context, |p| p.folder_rename(&id, &name)).await
        }
        Action::EditFolderDelete { id } => folder_reply(websocket, context, |p| p.folder_delete(&id)).await,
        Action::EditProjectMoveToFolder { project_id, folder_id } => {
            folder_reply(websocket, context, |p| {
                p.move_to_folder(&project_id, folder_id.as_deref())
            })
            .await
        }
        Action::EditFoldersImportLegacy(legacy) => {
            folder_reply(websocket, context, |p| p.import_legacy_folders(legacy)).await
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

/// Answer a folder action with the new list. On a failure the error goes first, then the list as
/// it is on disk, so the screen never shows a change that was not saved.
async fn folder_reply(
    websocket: &mut WebSocket,
    context: &mut SocketContext,
    action: impl FnOnce(&edit::Projects) -> Result<Value, Error>,
) {
    let msgs = folder_messages(&context.app, action);
    send_all(websocket, msgs).await.ok();
}

fn folder_messages(
    app: &waxlab_app::context::AppContext,
    action: impl FnOnce(&edit::Projects) -> Result<Value, Error>,
) -> Vec<Value> {
    let failure = |e: &Error| waxlab_app::events::CommonEvent::failure(e);
    let projects = match edit::Projects::new(app) {
        Ok(p) => p,
        Err(e) => return vec![failure(&e)],
    };
    match action(&projects) {
        Ok(list) => vec![list],
        Err(e) => {
            warn!("Edit folder action failed");
            let mut msgs = vec![failure(&e)];
            msgs.extend(projects.list().ok());
            msgs
        }
    }
}
