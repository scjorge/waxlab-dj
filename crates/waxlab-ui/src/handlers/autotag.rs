//! Autotag, platforms and Spotify sign-in (task 3.15): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use waxlab_app::autotag::{self, TaggerConfigs};
use waxlab_playlist::UIPlaylist;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "AutotagAction", optional_fields = nullable)]
pub(crate) enum Action {
    LoadPlatforms,
    StartTagging {
        config: TaggerConfigs,
        playlist: Option<UIPlaylist>,
    },
    StopTagging,
    ConfigCallback {
        config: Value,
        platform: String,
        id: String,
    },
    RepoManifest,
    #[serde(rename_all = "camelCase")]
    InstallPlatform {
        id: String,
        version: String,
        is_native: bool,
    },
    #[serde(rename_all = "camelCase")]
    SpotifyAuthorize {
        client_id: String,
        client_secret: String,
    },
    SpotifyAuthorized,
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::LoadPlatforms => {
            let msg = tokio::task::spawn_blocking(autotag::platforms).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::ConfigCallback { config, platform, id } => {
            let msg = tokio::task::spawn_blocking(move || autotag::config_callback(&platform, &id, config)).await?;
            if let Some(msg) = msg {
                send_socket(websocket, msg).await.ok();
            }
        }
        Action::StartTagging { config, playlist } => {
            autotag::start(&context.app, config, playlist, context.spotify.clone())?;
        }
        Action::StopTagging => autotag::stop(&context.app),
        Action::SpotifyAuthorize {
            client_id,
            client_secret,
        } => {
            let spotify = tokio::task::spawn_blocking(move || {
                autotag::spotify_authorize(&client_id, &client_secret, |url| Ok(webbrowser::open(url)?))
            })
            .await??;
            context.spotify = Some(spotify);
            send_socket(websocket, autotag::spotify_authorized_reply(true))
                .await
                .ok();
            debug!("Spotify Authorized!");
        }
        Action::SpotifyAuthorized => {
            send_socket(websocket, autotag::spotify_authorized_reply(context.spotify.is_some()))
                .await
                .ok();
        }
        Action::RepoManifest => {
            send_socket(websocket, autotag::manifest().await?).await.ok();
        }
        Action::InstallPlatform { id, version, is_native } => {
            let msg = tokio::task::spawn_blocking(move || autotag::install_platform(&id, &version, is_native)).await?;
            send_socket(websocket, msg).await.ok();
        }
    }
    Ok(())
}
