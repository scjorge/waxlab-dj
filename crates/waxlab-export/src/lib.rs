//! Exporting and syncing the library to other apps (ADR 003, spec
//! `docs/specs/library-export.md`).
//!
//! The pure part: a selection of the library becomes a plan (the playlists in tree order with
//! their folders), each planned item gets a fingerprint, and comparing fingerprints with the last
//! sync tells what changed. Names valid on every OS and the M3U text are made here too. This
//! crate writes no file: the use case writes through `waxlab-fs`.
//!
//! Apps driven by scripting have a port: [`music::MusicDriver`] (Apple Music), with its adapter
//! built only on macOS.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod backup;
pub mod diff;
pub mod m3u;
pub mod music;
pub mod names;
pub mod plan;

#[cfg(target_os = "macos")]
mod applescript;
#[cfg(target_os = "macos")]
pub use applescript::AppleScriptMusic;

/// A short hex digest (16 bytes of sha256) of `parts`, each ended by a NUL so that `["ab", "c"]`
/// and `["a", "bc"]` differ
pub fn digest<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    for p in parts {
        h.update(p.as_bytes());
        h.update([0]);
    }
    h.finalize()[..16].iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn digest_separates_its_parts() {
        assert_ne!(super::digest(["ab", "c"]), super::digest(["a", "bc"]));
        assert_eq!(super::digest(["x"]).len(), 32);
    }
}
