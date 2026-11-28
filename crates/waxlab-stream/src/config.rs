//! Configuration constants for TIDAL authentication and API endpoints.
//! Update `TIDAL_CLIENT_ID` and `TIDAL_CLIENT_SECRET` here to change the built-in defaults.

pub const TIDAL_CLIENT_ID: &str = "fX2JxdmntZWK0ixT";
pub const TIDAL_CLIENT_SECRET: &str = "1Nn9AfDAjxrgJFJbKNWLeAyKGVGmINuXPPLHVXAvxAg=";

pub const TIDAL_AUTH_BASE: &str = "https://auth.tidal.com/v1/oauth2";
pub const TIDAL_AUTH_SCOPE: &str = "r_usr+w_usr+w_sub";

pub const TIDAL_API_BASE_V1: &str = "https://api.tidal.com/v1";
pub const TIDAL_API_BASE_V2: &str = "https://openapi.tidal.com/v2";
pub const TIDAL_API_BASE_RESOURCES: &str = "https://resources.tidal.com";

/// SoundCloud public API v2 endpoints (credential-free, dynamic client_id discovery)
pub const SOUNDCLOUD_BASE_URL: &str = "https://soundcloud.com";
pub const SOUNDCLOUD_API_V2_BASE: &str = "https://api-v2.soundcloud.com";
pub const SOUNDCLOUD_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/84.0.4147.105 Safari/537.36";
