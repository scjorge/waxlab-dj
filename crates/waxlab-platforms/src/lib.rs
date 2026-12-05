// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;
#[macro_use]
extern crate waxlab_shared;

pub mod bandcamp;
mod bandcamp_genres;
pub mod beatport;
pub mod beatsource;
pub mod bpmsupreme;
pub mod deezer;
pub mod discogs;
pub mod itunes;
pub mod junodownload;
pub mod lrclib;
pub mod musicbrainz;
pub mod musixmatch;
pub mod spotify;
pub mod traxsource;
