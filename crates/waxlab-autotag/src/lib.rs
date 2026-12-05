// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;
#[macro_use]
extern crate waxlab_shared;

use anyhow::Error;
use rand::seq::SliceRandom;
use std::collections::HashMap;
use waxlab_renamer::{Renamer, RenamerConfig, TemplateParser};

use chrono::Datelike;
use chrono::Local;
use crossbeam_channel::{unbounded, Receiver, Sender};
use execute::Execute;
use regex::Regex;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::default::Default;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use walkdir::WalkDir;
use waxlab_player::AudioSources;
use waxlab_shared::Settings;
use waxlab_tag::{AudioFileFormat, CoverType, Field, Tag, TagDate, TagImpl};
use waxlab_tagger::{AudioFileInfo, AutotaggerSource, AutotaggerSourceBuilder, StylesOptions, TaggerConfig, Track};
use waxlab_tagger::{FileTaggedStatus, LyricsExt, MatchReason, MatchingUtils, SupportedTag, TrackMatch};

use crate::shazam::Shazam;
mod shazam;

pub mod audiofeatures;
pub mod platforms;
pub mod repo;

mod album;
mod file_info;
mod manual;
mod tagger;
mod track_write;

// Re-exports
pub use file_info::*;
pub use manual::*;
pub use platforms::{AutotaggerPlatforms, AUTOTAGGER_PLATFORMS};
pub use tagger::*;
pub use track_write::*;

/// Stop switch of the running tagging job

pub trait TaggerConfigExt {
    /// Add custom platform configs to the default config
    fn custom_default() -> TaggerConfig;
}
impl TaggerConfigExt for TaggerConfig {
    fn custom_default() -> TaggerConfig {
        let mut custom = HashMap::new();
        let autotagger_platforms = AUTOTAGGER_PLATFORMS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for platform in &autotagger_platforms.platforms {
            if !platform.info.platform.custom_options.options.is_empty() {
                let mut options = HashMap::new();
                for option in &platform.info.platform.custom_options.options {
                    options.insert(option.id.to_string(), option.value.json_value());
                }
                custom.insert(
                    platform.info.platform.id.to_string(),
                    serde_json::to_value(options).unwrap_or(serde_json::Value::Null),
                );
            }
        }
        let mut default = TaggerConfig::default();
        default.custom = custom.into();
        default
    }
}

/// `BEATPORT` for the `BEATPORT_TRACK_ID` tag: the platform's serialized name, upper case
fn platform_tag_prefix(platform: &impl Serialize) -> String {
    serde_json::to_value(platform)
        .ok()
        .and_then(|v| v.as_str().map(str::to_uppercase))
        .unwrap_or_default()
}
