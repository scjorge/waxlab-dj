//! The one place HTTP clients are made (task 5.7): every request has a deadline, so a platform
//! that stops answering ends in an error the user sees instead of a job stuck forever. The rest of
//! the workspace may not call `reqwest::Client::new/builder` or `reqwest::get` (clippy lock).
//!
//! Callers may raise the total timeout for big downloads (`.timeout(..)` on the builder); the
//! connect timeout stays.

#![allow(clippy::disallowed_methods)]

use std::time::Duration;

/// Time to open the connection
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Time for a whole request (an API call or a page)
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Builder of a blocking client with the app's timeouts
pub fn blocking() -> reqwest::blocking::ClientBuilder {
    reqwest::blocking::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
}

/// Builder of an async client with the app's timeouts
pub fn client() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::time::Instant;

    /// A server that accepts the connection and never answers: the request ends at the deadline
    #[test]
    fn a_server_that_never_answers_ends_in_a_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                std::thread::sleep(Duration::from_secs(20));
            }
        });
        let c = blocking().timeout(Duration::from_millis(500)).build().unwrap();
        let t = Instant::now();
        let err = c.get(format!("http://{addr}/")).send().unwrap_err();
        assert!(err.is_timeout(), "{err}");
        assert!(t.elapsed() < Duration::from_secs(10), "{:?}", t.elapsed());
    }
}
