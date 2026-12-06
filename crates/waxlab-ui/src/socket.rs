use anyhow::Error;
use axum::extract::ws::{Message, WebSocket};

use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use waxlab_platforms::spotify::Spotify;
use waxlab_player::AudioPlayer;

use crate::StartContext;
use waxlab_app::transfer;

/// What one websocket connection keeps across messages
pub(crate) struct SocketContext {
    pub(crate) player: AudioPlayer,
    pub(crate) spotify: Option<Spotify>,
    pub(crate) start_context: StartContext,
    /// Use cases (`waxlab-app`); their events go to this connection
    pub(crate) app: waxlab_app::AppContext,
}

impl SocketContext {
    pub fn new(start_context: StartContext, bg_tx: tokio::sync::mpsc::UnboundedSender<Value>) -> SocketContext {
        SocketContext {
            player: AudioPlayer::new(),
            spotify: None,
            start_context,
            app: crate::app::for_connection(Arc::new(bg_tx)),
        }
    }
}

pub(crate) async fn handle_ws_connection(mut websocket: WebSocket, context: StartContext) -> Result<(), Error> {
    let (bg_tx, mut bg_rx) = tokio::sync::mpsc::unbounded_channel::<Value>();
    let mut context = SocketContext::new(context, bg_tx);
    let transfers = context.app.transfers.bridge();
    if let Err(e) = &transfers {
        error!("Transfer worker unavailable: {e}");
    }
    let mut transfer_rx = transfers.as_ref().ok().map(|b| b.subscribe());
    // Background tasks: the running batch's progress reaches every window (ADR 002)
    let mut tool_jobs_rx = Some(context.app.tool_jobs.subscribe());

    loop {
        tokio::select! {
            biased;
            maybe_msg = websocket.recv() => {
                let Some(message) = maybe_msg else {
                    break;
                };
                match message {
                    Ok(msg) => {
                        match msg.to_text() {
                            Ok(text) => {
                                // Handle the WS message
                                match handle_message(text, &mut websocket, &mut context).await {
                                    Ok(_) => {},
                                    Err(err) => {
                                        // Send error to UI
                                        // 5.6: the request may carry settings or tokens: only its action above debug
                                        let action = serde_json::from_str::<serde_json::Value>(text)
                                            .ok()
                                            .and_then(|v| v.get("action").and_then(|a| a.as_str()).map(str::to_string))
                                            .unwrap_or_default();
                                        error!("Websocket action '{action}' failed: {err:#}");
                                        debug!("Websocket request: {text}");
                                        send_socket(&mut websocket, waxlab_app::events::CommonEvent::failure(&err)).await.ok();
                                    }
                                }
                            },
                            Err(e) => warn!("WebSocket Message is not text: {e}"),
                        }
                    }

                    Err(e) => {
                        warn!("WebSocket error: {e}");
                    }
                }
            }
            Some(bg_val) = bg_rx.recv() => {
                send_socket(&mut websocket, bg_val).await.ok();
            }
            ev_res = async {
                match transfer_rx.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                match ev_res {
                    Ok(ev) => {
                        if let Some(payload) = transfer::event_message(ev) {
                            send_socket(&mut websocket, payload).await.ok();
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        if let Ok(msg) = transfer::snapshot(&context.app) {
                            send_socket(&mut websocket, msg).await.ok();
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => transfer_rx = None,
                }
            }
            ev_res = async {
                match tool_jobs_rx.as_mut() {
                    Some(rx) => rx.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                match ev_res {
                    Ok(ev) => {
                        send_socket(&mut websocket, serde_json::Value::from(ev)).await.ok();
                    }
                    // Too far behind: the whole list instead of the missed updates
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        send_socket(&mut websocket, waxlab_app::tooljobs::list(&context.app)).await.ok();
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => tool_jobs_rx = None,
                }
            }
        }
    }

    Ok(())
}

/// Send several replies in order
pub(crate) async fn send_all(ws: &mut WebSocket, msgs: Vec<Value>) -> Result<(), Error> {
    for m in msgs {
        send_socket(ws, m).await?;
    }
    Ok(())
}

/// Serialize and send to socket with warning intercept
pub(crate) async fn send_socket<D: Serialize>(ws: &mut WebSocket, json: D) -> Result<(), Error> {
    match send_socket_inner(ws, json).await {
        Ok(_) => Ok(()),
        Err(e) => {
            warn!("Failed sending to socket: {e}");
            Err(e)
        }
    }
}

/// Serialize and send to socket
async fn send_socket_inner<D: Serialize>(ws: &mut WebSocket, json: D) -> Result<(), Error> {
    ws.send(Message::from(serde_json::to_string(&json)?)).await?;
    Ok(())
}

async fn handle_message(text: &str, websocket: &mut WebSocket, context: &mut SocketContext) -> Result<(), Error> {
    crate::handlers::dispatch(text, websocket, context).await
}
