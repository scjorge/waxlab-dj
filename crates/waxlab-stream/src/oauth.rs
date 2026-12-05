//! OAuth 2.0 Authorization Code + PKCE (S256), callback is received by the OneTagger web server

use anyhow::Error;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::Rng;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use waxlab_shared::{PORT, WEBSERVER_CALLBACKS};

use crate::{now, Platform, PlatformAuth, Token};

/// OAuth endpoints of a platform
pub struct OAuthConfig {
    pub auth_url: &'static str,
    pub token_url: &'static str,
    pub scopes: &'static str,
    /// Additional authorize URL parameters
    pub extra: &'static [(&'static str, &'static str)],
    /// Send client secret to token endpoint (Google desktop clients need it)
    pub send_secret: bool,
}

/// Pending login
pub struct PendingLogin {
    pub url: String,
    verifier: String,
    state: String,
}

/// Redirect URI which has to be registered in the platform's developer dashboard
pub fn redirect_uri(platform: Platform) -> String {
    format!("http://127.0.0.1:{}/oauth/{}", *PORT, platform.id())
}

/// Key of the web server callback
pub fn callback_key(platform: Platform) -> String {
    format!("oauth_{}", platform.id())
}

fn random_string(len: usize) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut rng = rand::thread_rng();
    (0..len).map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char).collect()
}

/// Generate authorize URL using effective credentials
pub fn start_with_creds(platform: Platform, config: &OAuthConfig, client_id: &str) -> Result<PendingLogin, Error> {
    if client_id.trim().is_empty() {
        return Err(anyhow!("Missing Client ID"));
    }
    let verifier = random_string(64);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_string(24);
    let mut params = vec![
        ("response_type", "code".to_string()),
        ("client_id", client_id.trim().to_string()),
        ("redirect_uri", redirect_uri(platform)),
        ("code_challenge_method", "S256".to_string()),
        ("code_challenge", challenge),
        ("state", state.clone()),
    ];
    if !config.scopes.trim().is_empty() {
        params.push(("scope", config.scopes.to_string()));
    }
    params.extend(config.extra.iter().map(|(k, v)| (*k, v.to_string())));
    let query = params
        .iter()
        .map(|(k, v)| format!("{k}={}", urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    WEBSERVER_CALLBACKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(&callback_key(platform));
    Ok(PendingLogin {
        url: format!("{}?{query}", config.auth_url),
        verifier,
        state,
    })
}

/// Generate authorize URL
pub fn start(platform: Platform, config: &OAuthConfig, auth: &PlatformAuth) -> Result<PendingLogin, Error> {
    start_with_creds(platform, config, &auth.client_id)
}

/// Wait for the redirect to the local web server and exchange the code for token
pub fn finish(
    platform: Platform,
    config: &OAuthConfig,
    auth: &PlatformAuth,
    pending: PendingLogin,
    timeout: Duration,
    cancel: Arc<AtomicBool>,
) -> Result<Token, Error> {
    let start = Instant::now();
    let uri = loop {
        if let Some(uri) = WEBSERVER_CALLBACKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&callback_key(platform))
        {
            break uri;
        }
        if cancel.load(Ordering::SeqCst) {
            return Err(anyhow!("Login cancelled"));
        }
        if start.elapsed() > timeout {
            return Err(anyhow!("Login timed out, no answer from the browser in {} minutes. If the login page showed an error, check the redirect URI and scopes of your app.", timeout.as_secs() / 60));
        }
        std::thread::sleep(Duration::from_millis(200));
    };

    // Parse ?code=...&state=... or ?error=...
    let query = uri.split_once('?').map(|q| q.1).unwrap_or_default();
    let param = |name: &str| {
        query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .find(|(k, _)| *k == name)
            .map(|(_, v)| {
                urlencoding::decode(&v.replace('+', " "))
                    .map(|v| v.to_string())
                    .unwrap_or_default()
            })
    };
    if let Some(error) = param("error") {
        return Err(anyhow!(
            "Login failed: {error} {}",
            param("error_description").unwrap_or_default()
        ));
    }
    if param("state").as_deref() != Some(pending.state.as_str()) {
        return Err(anyhow!("Login failed: invalid state"));
    }
    let code = param("code").ok_or(anyhow!("Login failed: missing code"))?;

    let mut form = vec![
        ("grant_type", "authorization_code".to_string()),
        ("code", code),
        ("redirect_uri", redirect_uri(platform)),
        ("client_id", auth.client_id.trim().to_string()),
        ("code_verifier", pending.verifier),
    ];
    if config.send_secret && !auth.client_secret.trim().is_empty() {
        form.push(("client_secret", auth.client_secret.trim().to_string()));
    }
    token_request(config, &form, None)
}

/// Refresh access token
pub fn refresh(config: &OAuthConfig, auth: &PlatformAuth, refresh_token: &str) -> Result<Token, Error> {
    let mut form = vec![
        ("grant_type", "refresh_token".to_string()),
        ("refresh_token", refresh_token.to_string()),
        ("client_id", auth.client_id.trim().to_string()),
    ];
    if config.send_secret && !auth.client_secret.trim().is_empty() {
        form.push(("client_secret", auth.client_secret.trim().to_string()));
    }
    token_request(config, &form, Some(refresh_token))
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
}

fn token_request(config: &OAuthConfig, form: &[(&str, String)], old_refresh: Option<&str>) -> Result<Token, Error> {
    let response = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?
        .post(config.token_url)
        .form(form)
        .send()
        .map_err(|e| anyhow!("Can't reach the login server: {}", crate::network_error(&e)))?;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().unwrap_or_default();
        return Err(anyhow!(
            "Token request failed ({status}): {}",
            crate::Session::error_message(&body)
        ));
    }
    let token: TokenResponse = response.json()?;
    Ok(Token {
        access_token: token.access_token,
        // Some platforms don't return new refresh token on refresh
        refresh_token: token.refresh_token.or(old_refresh.map(String::from)),
        expires_at: now() + token.expires_in.unwrap_or(3600),
    })
}
