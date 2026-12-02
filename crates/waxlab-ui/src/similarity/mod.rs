pub mod db;
pub mod discovery;
pub mod effnet;
pub mod embedding;
pub mod identity;
pub mod playlists;
pub mod roots;
pub mod search;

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
