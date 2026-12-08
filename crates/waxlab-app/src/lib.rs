//! The application layer (refactor phase 3): one use case per feature, shared by the GUI and the
//! CLI. Interfaces (`waxlab-ui` handlers, the CLI) parse input, call a use case and forward its
//! events; they hold no business rules.
//!
//! - [`context`]: `AppContext`, the ports a use case may use (files, media, library, events, jobs);
//! - [`events`]: `EventSink`, where use cases publish what happens (websocket today, a recorder in
//!   tests);
//! - [`jobs`]: `JobRunner`, the one implementation of start / stop / drain / generations that every
//!   long job uses.

#![deny(clippy::unwrap_used, clippy::expect_used)]

// The modules moved from waxlab-ui use the macros unqualified
#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;

pub mod analyzer;
pub mod audioview;
pub mod autotag;
pub mod browser;
pub mod claims;
pub mod context;
pub mod converter;
pub mod edit;
pub mod errors;
pub mod events;
pub mod explorer;
pub mod explorer_info;
pub mod export;
pub mod jobs;
pub mod library;
pub mod loudness;
pub mod player;
pub mod playlists;
pub mod power;
pub mod quicktag;
pub mod renamer;
pub mod repair;
pub mod scan;
pub mod similarity;
pub mod standardize;
pub mod stems;
pub mod stream;
pub mod system;
pub mod tageditor;
pub mod tags;
pub mod testing;
pub mod tooljobs;
pub mod track_waves;
pub mod transfer;
// Every OS: a backup checks its copies against mounted volumes (none on Windows, drives are roots)
mod volumes;

pub use context::{AppContext, Desktop, LibraryRepo, NoLibrary, RecordingDesktop, RecordingLibrary, SystemDesktop};
pub use events::{EventSink, Events, RecordingSink};
pub use jobs::{
    report_panicked, run_pool, spawn_blocking_guarded, spawn_guarded, JobError, JobKind, JobRunner, JobToken, Policy,
    PoolOutcome, ProgressEvent, Run,
};
