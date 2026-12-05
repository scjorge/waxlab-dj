//! Streaming platforms and yt-dlp (task 3.16): the websocket actions and their handler.

use crate::socket::{send_all, send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use waxlab_app::stream;
use waxlab_stream::spotify::PlayerCommand;
use waxlab_stream::{CollectionKind, Platform, StreamTrack};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub(crate) enum Action {
    YtdlpVersion,
    YtdlpUpdate,
    StreamStatus,
    #[serde(rename_all = "camelCase")]
    StreamConfigure {
        platform: Platform,
        client_id: String,
        client_secret: Option<String>,
        api_key: Option<String>,
    },
    StreamLogin {
        platform: Platform,
    },
    StreamLoginCancel {
        platform: Platform,
    },
    StreamLogout {
        platform: Platform,
    },
    StreamLibrary {
        platform: Platform,
    },
    StreamTracks {
        platform: Platform,
        kind: CollectionKind,
        id: String,
        cursor: Option<String>,
    },
    StreamArtist {
        platform: Platform,
        id: String,
    },
    /// `cursor`: next page of tracks
    StreamSearch {
        platform: Platform,
        query: String,
        cursor: Option<String>,
    },
    StreamMatch {
        track: StreamTrack,
        targets: Vec<Platform>,
    },
    /// Spotify Connect playback
    StreamPlayer {
        player: PlayerCommand,
    },
    /// TIDAL stream playback manifest
    #[serde(rename_all = "camelCase")]
    StreamTidalPlay {
        track_id: String,
        audio_quality: Option<String>,
    },
    /// Direct audio stream URL resolution (Beatport preview / Bandcamp stream)
    #[serde(rename_all = "camelCase")]
    StreamAudioPlay {
        platform: Platform,
        track_id: String,
        url: String,
    },
    /// Download a stream track to disk
    StreamDownload(stream::DownloadRequest),
    StreamDownloadedKeys,
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::YtdlpVersion => {
            let msg = tokio::task::spawn_blocking(stream::ytdlp_version).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::YtdlpUpdate => {
            let msg = tokio::task::spawn_blocking(stream::ytdlp_update).await?;
            send_socket(websocket, msg).await.ok();
        }

        Action::StreamStatus => send_socket(websocket, stream::status()).await?,
        Action::StreamConfigure {
            platform,
            client_id,
            client_secret,
            api_key,
        } => {
            let msgs = tokio::task::spawn_blocking(move || {
                stream::configure(platform, &client_id, client_secret.as_deref(), api_key.as_deref())
            })
            .await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamLogin { platform } => {
            let msgs = tokio::task::spawn_blocking(move || {
                stream::login(platform, |url| {
                    webbrowser::open(url).ok();
                })
            })
            .await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamLoginCancel { platform } => send_socket(websocket, stream::login_cancel(platform)).await?,
        Action::StreamLogout { platform } => {
            let msgs = tokio::task::spawn_blocking(move || stream::logout(platform)).await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamLibrary { platform } => {
            let msg = tokio::task::spawn_blocking(move || stream::library(platform)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamTracks {
            platform,
            kind,
            id,
            cursor,
        } => {
            let msg =
                tokio::task::spawn_blocking(move || stream::tracks(platform, kind, &id, cursor.as_deref())).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamArtist { platform, id } => {
            let msg = tokio::task::spawn_blocking(move || stream::artist(platform, &id)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamSearch {
            platform,
            query,
            cursor,
        } => {
            let msg = tokio::task::spawn_blocking(move || stream::search(platform, &query, cursor.as_deref())).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamMatch { track, targets } => {
            let msgs = tokio::task::spawn_blocking(move || stream::match_track(&track, &targets)).await?;
            send_all(websocket, msgs).await?;
        }
        Action::StreamPlayer { player } => {
            let msg = tokio::task::spawn_blocking(move || stream::player(player)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamTidalPlay {
            track_id,
            audio_quality,
        } => {
            let msg =
                tokio::task::spawn_blocking(move || stream::tidal_play(&track_id, audio_quality.as_deref())).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamAudioPlay {
            platform,
            track_id,
            url,
        } => {
            let msg = tokio::task::spawn_blocking(move || stream::audio_play(platform, &track_id, &url)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamDownload(req) => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || stream::download(&app, req)).await?;
            send_socket(websocket, msg).await?;
        }
        Action::StreamDownloadedKeys => {
            let msg = tokio::task::spawn_blocking(stream::downloaded_keys).await?;
            send_socket(websocket, msg).await?;
        }
    }
    Ok(())
}
