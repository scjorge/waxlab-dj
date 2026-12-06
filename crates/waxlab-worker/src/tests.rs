use super::*;
use serde::Deserialize;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Msg {
    n: u32,
}

/// The transfer worker's names must not change: a worker started by the previous build is found
/// (pinged, asked to stop when idle) only at the same lock, socket and pipe
#[test]
fn transfer_names_are_the_ones_older_builds_use() {
    let dir = Path::new("/data/app");
    let ep = Endpoint::new(dir, "transfer");
    assert_eq!(ep.lock_path(), dir.join("transfer.lock"));
    #[cfg(unix)]
    assert_eq!(ep.socket_path(), dir.join("transfer.sock"));
    #[cfg(windows)]
    assert!(ep.pipe_name().starts_with(r"\\.\pipe\waxlab-dj-transfer-"));
}

#[cfg(unix)]
#[test]
fn a_long_folder_gets_a_short_socket_path() {
    let long = PathBuf::from(format!("/tmp/{}", "x".repeat(120)));
    let sock = Endpoint::new(&long, "tools").socket_path();
    assert!(sock.as_os_str().len() < 104, "{}", sock.display());
    assert!(sock.to_string_lossy().starts_with("/tmp/waxlab-dj-tools-"));
    assert_ne!(sock, Endpoint::new(&long, "transfer").socket_path());
}

#[test]
fn only_one_process_holds_the_lock() {
    let dir = tempfile::tempdir().unwrap();
    let ep = Endpoint::new(dir.path(), "tools");
    assert!(!ep.is_running());
    let g1 = ep.acquire_lock().unwrap();
    assert!(g1.is_some());
    assert!(ep.acquire_lock().unwrap().is_none());
    assert!(ep.is_running());
    // Another worker in the same folder has its own lock
    assert!(Endpoint::new(dir.path(), "other").acquire_lock().unwrap().is_some());
    drop(g1);
    // Released, but a process forked meanwhile by a parallel test may hold the descriptor until
    // its exec closes it (seen on the macOS CI)
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while ep.acquire_lock().unwrap().is_none() {
        assert!(std::time::Instant::now() < deadline, "the lock is released");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn requests_reach_the_server_and_it_stops_on_shutdown() {
    let dir = tempfile::tempdir().unwrap();
    let ep = Endpoint::new(dir.path(), "tools");
    let shutdown = Arc::new(Notify::new());
    let server = {
        let ep = ep.clone();
        let shutdown = Arc::clone(&shutdown);
        tokio::spawn(async move {
            ep.serve(shutdown, |conn| async move {
                let (r, mut w) = tokio::io::split(conn);
                let mut line = String::new();
                if BufReader::new(r).read_line(&mut line).await.is_ok() {
                    if let Ok(m) = serde_json::from_str::<Msg>(line.trim()) {
                        let _ = write_line(&mut w, &Msg { n: m.n * 2 }).await;
                    }
                }
            })
            .await
        })
    };
    // The server comes up asynchronously: retry for a while
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let reply: Msg = loop {
        match ep.request(&Msg { n: 21 }).await {
            Ok(r) => break r,
            Err(e) => {
                assert!(tokio::time::Instant::now() < deadline, "server never answered: {e}");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }
    };
    assert_eq!(reply, Msg { n: 42 });

    // The accept loop may not be waiting yet when notified: notify until it ends
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while !server.is_finished() {
        assert!(tokio::time::Instant::now() < deadline, "server stops on shutdown");
        shutdown.notify_waiters();
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    server.await.unwrap().unwrap();
    #[cfg(unix)]
    assert!(!ep.socket_path().exists(), "the socket file is removed");
    assert!(
        ep.request::<_, Msg>(&Msg { n: 1 }).await.is_err(),
        "nothing listens any more"
    );
}

#[tokio::test]
async fn a_server_that_closes_without_answering_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let ep = Endpoint::new(dir.path(), "tools");
    let shutdown = Arc::new(Notify::new());
    let ep2 = ep.clone();
    let sd = Arc::clone(&shutdown);
    // It reads the request, then closes without a reply (as a worker that crashed mid-request)
    let server = tokio::spawn(async move {
        ep2.serve(sd, |conn| async move {
            let mut line = String::new();
            let _ = BufReader::new(conn).read_line(&mut line).await;
        })
        .await
    });
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let err = loop {
        match ep.request::<_, Msg>(&Msg { n: 1 }).await {
            Err(WorkerError::EmptyResponse(name)) => break name,
            Err(_) if tokio::time::Instant::now() < deadline => tokio::time::sleep(Duration::from_millis(20)).await,
            other => panic!("expected an empty response, got {other:?}"),
        }
    };
    assert_eq!(err, "tools");
    server.abort();
}
