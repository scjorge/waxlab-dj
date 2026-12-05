//! Local player and waveform (task 3.16): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::player;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "PlayerAction", optional_fields = nullable)]
pub(crate) enum Action {
    Waveform {
        path: PathBuf,
    },
    /// The UI acknowledges each waveform bar; an ack after the last one changes nothing
    #[serde(rename = "_waveformRead")]
    WaveformRead,
    PlayerLoad {
        path: PathBuf,
    },
    PlayerPlay,
    PlayerPause,
    PlayerSeek {
        pos: u64,
    },
    PlayerVolume {
        volume: f32,
    },
    PlayerStop,
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::Waveform { path } => {
            let (waveform_rx, cancel_tx) = player::waveform(&path)?;
            // Streamed; the UI acknowledges each bar, a closed socket stops the generation
            for wave in waveform_rx {
                send_socket(websocket, player::wave_message(wave)).await.ok();
                if websocket.recv().await.is_none() {
                    cancel_tx.send(true).ok();
                }
            }
            send_socket(websocket, player::waveform_done()).await.ok();
        }
        Action::PlayerLoad { path } => {
            let (msg, source) = player::load(&path)?;
            send_socket(websocket, msg).await.ok();
            context.player.load_file(source);
        }
        Action::WaveformRead => {}
        Action::PlayerPlay => context.player.play(),
        Action::PlayerPause => context.player.pause(),
        Action::PlayerSeek { pos } => {
            send_socket(websocket, player::sync_reply(context.player.seek(pos)))
                .await
                .ok();
        }
        Action::PlayerVolume { volume } => context.player.volume(volume),
        Action::PlayerStop => context.player.stop(),
    }
    Ok(())
}
