//! Protocol test harness: runs the real HTTP + websocket server in-process, on a free port, with
//! the app data directory redirected to a temporary folder (`WAXLAB_DATA_DIR`), so tests never
//! touch the user's settings or library database on any OS.
#![allow(dead_code, unused_imports)]

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::net::SocketAddr;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};
use waxlab_ui::StartContext;

pub use waxlab_test_support::{Fixture, Format, TestDir};

/// Isolated app data dir for this test binary (set before anything reads settings)
fn isolate_app_data() {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    DATA.get_or_init(|| {
        let d = TestDir::new("appdata");
        // Safe: done once, before the server or any settings access starts
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        // Transfers over that folder that never start the detached worker: it would be this
        // test binary, launched again (R-029)
        let base = waxlab_transfer::TransferDb::default_base_dir().expect("transfer folder");
        let bridge = waxlab_transfer::TransferBridge::new_at(base, false);
        assert!(waxlab_ui::use_transfers(std::sync::Arc::new(
            waxlab_app::transfer::Transfers::with(bridge)
        )));
        d
    });
}

/// Contract samples (4.6): with `WL_CONTRACT_SAMPLES=<dir>`, every event the server sends is
/// appended to `<dir>/<pid>.jsonl`; `scripts/check-contract.mjs` then typechecks them against
/// the generated `ServerEvent`
fn record_sample(v: &Value) {
    use std::io::Write;
    static FILE: OnceLock<Option<std::sync::Mutex<std::fs::File>>> = OnceLock::new();
    let file = FILE.get_or_init(|| {
        let dir = std::path::PathBuf::from(std::env::var_os("WL_CONTRACT_SAMPLES")?);
        // Test output requested by the caller (not user data)
        std::fs::create_dir_all(&dir).ok()?;
        let f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(format!("{}.jsonl", std::process::id())))
            .ok()?;
        Some(std::sync::Mutex::new(f))
    });
    if let Some(f) = file {
        let mut f = f.lock().unwrap_or_else(|e| e.into_inner());
        let _ = writeln!(f, "{v}");
    }
}

pub struct TestServer {
    pub addr: SocketAddr,
    _shutdown: tokio::sync::oneshot::Sender<()>,
}

impl TestServer {
    pub async fn start() -> TestServer {
        isolate_app_data();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().unwrap();
        let app = waxlab_ui::build_router(StartContext {
            server_mode: true,
            start_path: None,
            expose: false,
            browser: false,
        });
        let (tx, rx) = tokio::sync::oneshot::channel::<()>();
        tokio::spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = rx.await;
                })
                .await
                .ok();
        });
        TestServer { addr, _shutdown: tx }
    }

    pub fn url(&self, path_and_query: &str) -> String {
        format!("http://{}{}", self.addr, path_and_query)
    }

    /// GET returning (status, body bytes)
    pub async fn get(&self, path: &str, query: &[(&str, &str)]) -> (u16, Vec<u8>) {
        let res = reqwest::Client::new()
            .get(self.url(path))
            .query(query)
            .send()
            .await
            .expect("http get");
        let status = res.status().as_u16();
        (status, res.bytes().await.expect("body").to_vec())
    }

    pub async fn ws(&self) -> WsClient {
        let (stream, _) = tokio_tungstenite::connect_async(format!("ws://{}/ws", self.addr))
            .await
            .expect("ws connect");
        WsClient { stream }
    }
}

pub struct WsClient {
    stream: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl WsClient {
    pub async fn send(&mut self, msg: Value) {
        self.stream
            .send(Message::Text(msg.to_string().into()))
            .await
            .expect("ws send");
    }

    /// Next JSON message (any action), or panic after `timeout`
    pub async fn next(&mut self, timeout: Duration) -> Value {
        loop {
            let msg = tokio::time::timeout(timeout, self.stream.next())
                .await
                .expect("timed out waiting for a websocket message")
                .expect("websocket closed")
                .expect("websocket error");
            if let Message::Text(t) = msg {
                let v: Value = serde_json::from_str(&t).expect("server sent invalid JSON");
                record_sample(&v);
                return v;
            }
        }
    }

    /// Wait for the first message whose `action` equals `action`, returning it and the skipped ones
    pub async fn expect(&mut self, action: &str, timeout: Duration) -> (Value, Vec<Value>) {
        let deadline = tokio::time::Instant::now() + timeout;
        let mut skipped = vec![];
        loop {
            let left = deadline.saturating_duration_since(tokio::time::Instant::now());
            assert!(
                !left.is_zero(),
                "timed out waiting for action `{action}`; got {skipped:?}"
            );
            let m = self.next(left).await;
            if m["action"] == action {
                return (m, skipped);
            }
            skipped.push(m);
        }
    }
}
