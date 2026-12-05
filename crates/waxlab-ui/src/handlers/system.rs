//! System: settings, log, init, folders, drives, dialogs, self-update (task 3.17): the websocket actions and their handler.

use crate::dialogs;
use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use waxlab_app::system;
use waxlab_app::{explorer, transfer};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub(crate) enum Action {
    Init,
    Exit,
    SaveSettings {
        settings: Value,
    },
    LoadSettings,
    DefaultCustomPlatformSettings,
    Browse {
        path: Option<String>,
        context: Option<String>,
    },
    Browser {
        url: String,
    },
    OpenSettingsFolder,
    OpenFolder {
        path: PathBuf,
    },
    OpenFile {
        path: PathBuf,
    },
    RevealFile {
        path: PathBuf,
    },
    ReadImageFile {
        path: String,
    },
    GetLog,
    AppSelfUpdate {
        url: String,
    },
    FolderBrowser {
        path: PathBuf,
        child: String,
        base: bool,
    },
    ExternalStorages,
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        // Get initial info
        Action::Init => {
            let start_context = serde_json::to_value(&context.start_context)?;
            send_socket(websocket, system::init(&context.app, start_context))
                .await
                .ok();
            let app = context.app.clone();
            tokio::spawn(async move {
                let events = app.events.clone();
                if let Ok(Ok(msg)) = tokio::task::spawn_blocking(move || transfer::snapshot(&app)).await {
                    events.emit(msg);
                }
            });
        }
        Action::Exit => {
            context.app.transfers.shutdown_if_idle();
            std::process::exit(0);
        }
        Action::SaveSettings { settings } => system::save_settings(&settings)?,
        Action::LoadSettings => {
            if let Some(msg) = system::load_settings() {
                send_socket(websocket, msg).await.ok();
            }
        }
        Action::DefaultCustomPlatformSettings => {
            send_socket(websocket, system::default_custom_platform_settings())
                .await
                .ok();
        }
        Action::Browse { path, context } => {
            if let Some(path) = tokio::task::spawn_blocking(move || dialogs::pick_folder(path)).await? {
                send_socket(
                    websocket,
                    json!({ "action": "browse", "path": path, "context": context }),
                )
                .await
                .ok();
            }
        }
        Action::GetLog => {
            send_socket(websocket, system::log()).await.ok();
        }
        Action::Browser { url } => webbrowser::open(&url)?,
        Action::OpenSettingsFolder => system::open_settings_folder(&context.app)?,
        Action::OpenFolder { path } | Action::OpenFile { path } => explorer::open(&context.app, &path),
        Action::RevealFile { path } => explorer::reveal(&context.app, &path),
        // Cover art chosen in the in-app image picker (drag & drop into the webview is disabled)
        Action::ReadImageFile { path } => {
            let msg = tokio::task::spawn_blocking(move || system::read_image(&path)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::AppSelfUpdate { url } => {
            send_socket(websocket, system::update_status("downloading", None))
                .await
                .ok();
            match tokio::task::spawn_blocking(move || system::perform_self_update(&url)).await? {
                Ok(()) => {
                    send_socket(websocket, system::update_status("restarting", None))
                        .await
                        .ok();
                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                    std::process::exit(0);
                }
                Err(e) => {
                    error!("Self-update failed: {e}");
                    send_socket(websocket, system::update_status("error", Some(e.to_string())))
                        .await
                        .ok();
                }
            }
        }
        // File browser list dir
        Action::FolderBrowser { path, child, base } => {
            let msg = tokio::task::spawn_blocking(move || system::folder_browser(&path, &child, base)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::ExternalStorages => {
            let msg = tokio::task::spawn_blocking(system::external_storages).await?;
            send_socket(websocket, msg).await.ok();
        }
    }
    Ok(())
}
