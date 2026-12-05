// Moved from waxlab-ui (refactor 3.8-3.12): legacy code, unwrap/expect cleanup is phase 5
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{OnceLock, RwLock};

pub mod db;
pub mod discovery;
pub mod effnet;
pub mod embedding;
pub mod identity;
pub mod playlists;
pub mod roots;
pub mod search;

#[derive(Debug, Clone, Default)]
pub struct LibraryScope {
    pub roots: Vec<String>,
    pub excluded: Vec<String>,
    pub configured: bool,
}

static LIBRARY_SCOPE: OnceLock<RwLock<LibraryScope>> = OnceLock::new();

fn scope_lock() -> &'static RwLock<LibraryScope> {
    LIBRARY_SCOPE.get_or_init(|| RwLock::new(LibraryScope::default()))
}

fn norm_lib_path(p: &str) -> String {
    let mut s = p.trim().replace('\\', "/");
    while s.len() > 1 && s.ends_with('/') {
        s.pop();
    }
    #[cfg(target_os = "windows")]
    {
        s = s.to_lowercase();
    }
    s
}

fn is_under_dir(path: &str, dir: &str) -> bool {
    if dir.is_empty() {
        return false;
    }
    if path == dir {
        return true;
    }
    if dir == "/" {
        return path.starts_with('/');
    }
    path.starts_with(&format!("{}/", dir))
}

pub fn set_library_scope(roots: Vec<String>, excluded: Vec<String>) {
    let norm_roots: Vec<String> = roots
        .into_iter()
        .map(|r| norm_lib_path(&r))
        .filter(|r| !r.is_empty())
        .collect();
    let norm_excl: Vec<String> = excluded
        .into_iter()
        .map(|e| norm_lib_path(&e))
        .filter(|e| !e.is_empty())
        .collect();
    if let Ok(mut guard) = scope_lock().write() {
        guard.roots = norm_roots;
        guard.excluded = norm_excl;
        guard.configured = true;
    }
}

pub fn get_library_scope() -> LibraryScope {
    scope_lock().read().map(|g| g.clone()).unwrap_or_default()
}

pub fn is_path_in_library(path: &str) -> bool {
    let Ok(guard) = scope_lock().read() else {
        return true;
    };
    if !guard.configured {
        return true;
    }
    if guard.roots.is_empty() {
        return false;
    }
    let np = norm_lib_path(path);
    if guard.excluded.iter().any(|ex| is_under_dir(&np, ex)) {
        return false;
    }
    guard.roots.iter().any(|r| is_under_dir(&np, r))
}

pub const SPECTRAL_MODEL_NAME: &str = "waxlab-spectral-embed";
pub const SPECTRAL_MODEL_VERSION: &str = "1.0.0";
pub const EMBEDDING_DIM: usize = 192;

pub const EFFNET_MODEL_NAME: &str = "discogs-effnet";
pub const EFFNET_MODEL_VERSION: &str = "1.0.0";
pub const EFFNET_DIM: usize = 1280;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelSpec {
    pub name: &'static str,
    pub version: &'static str,
    pub dim: usize,
    pub is_effnet: bool,
}

pub fn model_spec(use_effnet: bool) -> ModelSpec {
    if use_effnet {
        ModelSpec {
            name: EFFNET_MODEL_NAME,
            version: EFFNET_MODEL_VERSION,
            dim: EFFNET_DIM,
            is_effnet: true,
        }
    } else {
        ModelSpec {
            name: SPECTRAL_MODEL_NAME,
            version: SPECTRAL_MODEL_VERSION,
            dim: EMBEDDING_DIM,
            is_effnet: false,
        }
    }
}
