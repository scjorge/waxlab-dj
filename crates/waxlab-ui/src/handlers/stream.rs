//! Streaming platforms and yt-dlp (task 3.16): the websocket actions and their handler.

use super::{replies, reply, reply_lossy};
use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use waxlab_app::stream;
use waxlab_stream::spotify::PlayerCommand;
use waxlab_stream::{CollectionKind, Platform, StreamTrack};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "StreamAction", optional_fields = nullable)]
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
    let ws = websocket;
    match action {
        Action::YtdlpVersion => reply_lossy(ws, stream::ytdlp_version).await?,
        Action::YtdlpUpdate => reply_lossy(ws, stream::ytdlp_update).await?,
        Action::StreamStatus => send_socket(ws, stream::status()).await?,
        Action::StreamConfigure {
            platform,
            client_id,
            client_secret,
            api_key,
        } => {
            replies(ws, move || {
                stream::configure(platform, &client_id, client_secret.as_deref(), api_key.as_deref())
            })
            .await?
        }
        Action::StreamLogin { platform } => {
            replies(ws, move || {
                stream::login(platform, |url| {
                    webbrowser::open(url).ok();
                })
            })
            .await?
        }
        Action::StreamLoginCancel { platform } => send_socket(ws, stream::login_cancel(platform)).await?,
        Action::StreamLogout { platform } => replies(ws, move || stream::logout(platform)).await?,
        Action::StreamLibrary { platform } => reply(ws, move || stream::library(platform)).await?,
        Action::StreamTracks {
            platform,
            kind,
            id,
            cursor,
        } => reply(ws, move || stream::tracks(platform, kind, &id, cursor.as_deref())).await?,
        Action::StreamArtist { platform, id } => reply(ws, move || stream::artist(platform, &id)).await?,
        Action::StreamSearch {
            platform,
            query,
            cursor,
        } => reply(ws, move || stream::search(platform, &query, cursor.as_deref())).await?,
        Action::StreamMatch { track, targets } => replies(ws, move || stream::match_track(&track, &targets)).await?,
        Action::StreamPlayer { player } => reply(ws, move || stream::player(player)).await?,
        Action::StreamTidalPlay {
            track_id,
            audio_quality,
        } => reply(ws, move || stream::tidal_play(&track_id, audio_quality.as_deref())).await?,
        Action::StreamAudioPlay {
            platform,
            track_id,
            url,
        } => reply(ws, move || stream::audio_play(platform, &track_id, &url)).await?,
        // In the background: the reply comes as an event when the file is on disk
        Action::StreamDownload(req) => {
            stream::start_download(&context.app, req);
        }
        Action::StreamDownloadedKeys => reply(ws, stream::downloaded_keys).await?,
    }
    Ok(())
}
