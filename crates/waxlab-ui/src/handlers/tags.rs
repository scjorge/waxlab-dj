//! Quick Tag, Tag Editor, manual tagging and cue points (task 3.8): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::tags;
use waxlab_playlist::UIPlaylist;
use waxlab_tag::{TagChanges, TagSeparators};
use waxlab_tagger::{TaggerConfig, TrackMatch};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "TagsAction", optional_fields = nullable)]
pub(crate) enum Action {
    QuickTagLoad {
        path: Option<String>,
        playlist: Option<UIPlaylist>,
        recursive: Option<bool>,
        separators: TagSeparators,
        limit: Option<bool>,
    },
    QuickTagLoadFiles {
        paths: Vec<PathBuf>,
        separators: TagSeparators,
        path: Option<String>,
    },
    QuickTagLoadTrack {
        path: PathBuf,
        separators: TagSeparators,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadPause {
        job_id: String,
        paused: bool,
    },
    #[serde(rename_all = "camelCase")]
    QuickTagLoadCancel {
        job_id: String,
    },
    QuickTagSave {
        changes: TagChanges,
    },
    QuickTagFolder {
        path: Option<String>,
        subdir: Option<String>,
    },
    TagEditorFolder {
        path: Option<String>,
        subdir: Option<String>,
        recursive: Option<bool>,
    },
    TagEditorLoad {
        path: PathBuf,
    },
    TagEditorSave {
        changes: TagChanges,
    },
    ManualTag {
        config: TaggerConfig,
        path: PathBuf,
    },
    ManualTagApply {
        matches: Vec<TrackMatch>,
        path: PathBuf,
        config: TaggerConfig,
    },
    /// Read embedded Serato Hot Cues & Main CUE from audio file
    #[serde(rename_all = "camelCase")]
    TrackCuesLoad {
        path: PathBuf,
    },
    /// Write embedded Serato Hot Cues & Main CUE (plus optional Loops / Color / BeatGrid / Autotags) into audio file
    #[serde(rename_all = "camelCase")]
    TrackCuesSave {
        path: PathBuf,
        main_cue_ms: Option<u32>,
        hot_cues: Vec<waxlab_tag::serato::HotCuePoint>,
        #[serde(default)]
        saved_loops: Option<Vec<waxlab_tag::serato::SavedLoopPoint>>,
        #[serde(default)]
        track_color: Option<String>,
        #[serde(default)]
        bpm_lock: Option<bool>,
        #[serde(default)]
        beatgrid: Option<waxlab_tag::serato::SeratoBeatGrid>,
        #[serde(default)]
        autotags: Option<waxlab_tag::serato::SeratoAutotags>,
    },
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    match action {
        Action::TrackCuesLoad { path } => tags::track_cues_load(&context.app, path),
        Action::TrackCuesSave {
            path,
            main_cue_ms,
            hot_cues,
            saved_loops,
            track_color,
            bpm_lock,
            beatgrid,
            autotags,
        } => tags::track_cues_save(
            &context.app,
            path,
            waxlab_tag::serato::TrackCueData {
                main_cue_ms,
                hot_cues,
                has_embedded: true,
                has_cue_tags: true,
                saved_loops,
                track_color,
                bpm_lock,
                beatgrid,
                autotags,
            },
        ),
        // Load quicktag files or playlist
        Action::QuickTagLoad {
            path,
            playlist,
            recursive,
            separators,
            limit,
        } => tags::quicktag_load(&context.app, path, playlist, recursive, separators, limit),
        Action::QuickTagLoadFiles {
            paths,
            separators,
            path,
        } => tags::quicktag_load_files(&context.app, paths, separators, path),
        Action::QuickTagLoadTrack { path, separators } => tags::quicktag_load_track(&context.app, path, separators),
        Action::QuickTagLoadPause { job_id, paused } => tags::quicktag_load_pause(&context.app, &job_id, paused),
        Action::QuickTagLoadCancel { job_id } => tags::quicktag_load_cancel(&context.app, &job_id),
        Action::QuickTagSave { changes } => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || tags::quicktag_save(&app, changes)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::QuickTagFolder { path, subdir } => {
            send_socket(websocket, tags::quicktag_folder(path, subdir)?).await.ok();
        }
        Action::TagEditorFolder {
            path,
            subdir,
            recursive,
        } => {
            send_socket(websocket, tags::tag_editor_folder(path, subdir, recursive)?)
                .await
                .ok();
        }
        Action::TagEditorLoad { path } => {
            send_socket(websocket, tags::tag_editor_load(&path)?).await.ok();
        }
        Action::TagEditorSave { changes } => {
            let app = context.app.clone();
            for msg in tokio::task::spawn_blocking(move || tags::tag_editor_save(&app, changes)).await?? {
                send_socket(websocket, msg).await.ok();
            }
        }
        Action::ManualTag { config, path } => tags::manual_tag(&context.app, config, path),
        // Apply the tags from manual tagger (writes files: keep it off the socket loop)
        Action::ManualTagApply { matches, path, config } => tags::manual_tag_apply(&context.app, matches, path, config),
    }
    Ok(())
}
