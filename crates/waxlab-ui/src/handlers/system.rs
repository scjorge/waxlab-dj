//! System: settings, log, init, folders, drives, dialogs, self-update (task 3.17): the websocket actions and their handler.

use super::{reply_lossy, try_reply_lossy};
use crate::dialogs;
use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use waxlab_app::system;
use waxlab_app::{explorer, transfer};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "SystemAction", optional_fields = nullable)]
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
    /// macOS: System Settings → Privacy & Security → Full Disk Access (a folder refused by mistake)
    OpenPrivacySettings,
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
    let ws = websocket;
    match action {
        Action::Init => init(ws, context).await?,
        Action::Exit => {
            context.app.transfers.shutdown_if_idle();
            std::process::exit(0);
        }
        Action::SaveSettings { settings } => system::save_settings(&settings)?,
        Action::LoadSettings => {
            if let Some(msg) = system::load_settings() {
                send_socket(ws, msg).await.ok();
            }
        }
        Action::DefaultCustomPlatformSettings => {
            send_socket(ws, system::default_custom_platform_settings()).await.ok();
        }
        Action::Browse { path, context } => {
            if let Some(path) = tokio::task::spawn_blocking(move || dialogs::pick_folder(path)).await? {
                let msg = system::SystemEvent::Browse { path, context };
                send_socket(ws, msg).await.ok();
            }
        }
        Action::GetLog => {
            send_socket(ws, system::log()).await.ok();
        }
        Action::Browser { url } => webbrowser::open(&url)?,
        Action::OpenSettingsFolder => system::open_settings_folder(&context.app)?,
        Action::OpenPrivacySettings => system::open_privacy_settings(&context.app),
        Action::OpenFolder { path } | Action::OpenFile { path } => explorer::open(&context.app, &path),
        Action::RevealFile { path } => explorer::reveal(&context.app, &path),
        // Cover art chosen in the in-app image picker (drag & drop into the webview is disabled)
        Action::ReadImageFile { path } => reply_lossy(ws, move || system::read_image(&path)).await?,
        Action::AppSelfUpdate { url } => self_update(ws, url).await?,
        // File browser list dir
        Action::FolderBrowser { path, child, base } => {
            try_reply_lossy(ws, move || system::folder_browser(&path, &child, base)).await?
        }
        Action::ExternalStorages => reply_lossy(ws, system::external_storages).await?,
    }
    Ok(())
}

/// The initial info, then the transfer queue (read off the runtime: it may wait for the worker)
async fn init(websocket: &mut WebSocket, context: &mut SocketContext) -> Result<(), Error> {
    let start_context = serde_json::to_value(&context.start_context)?;
    send_socket(
        websocket,
        system::init(&context.app, start_context, super::bindings::protocol_version()),
    )
    .await
    .ok();
    let app = context.app.clone();
    tokio::spawn(async move {
        let events = app.events.clone();
        if let Ok(Ok(msg)) = tokio::task::spawn_blocking(move || transfer::snapshot(&app)).await {
            events.emit(msg);
        }
    });
    Ok(())
}

/// Download and install an update, then restart (`appUpdateStatus` along the way)
async fn self_update(websocket: &mut WebSocket, url: String) -> Result<(), Error> {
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
    Ok(())
}
