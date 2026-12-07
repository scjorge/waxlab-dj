//! Library, similarity and discovery (task 3.12): the websocket actions and their handler.

use super::{reply_lossy, try_reply_lossy};
use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::library;

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
#[ts(rename = "LibraryAction", optional_fields = nullable)]
pub(crate) enum Action {
    SimilarityFind {
        query: waxlab_app::similarity::search::SimilarityQuery,
    },
    #[serde(rename_all = "camelCase")]
    SimilarityScoreTracks {
        source_path: String,
        target_track_ids: Vec<String>,
    },
    SimilarityStats,
    SimilarityRebuildIndex,
    SimilarityPurgeMissing,
    #[serde(rename_all = "camelCase")]
    SimilarityRootsList {
        stream_download_dir: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    SimilarityRootRelink {
        root_id: String,
        new_path: PathBuf,
    },
    #[serde(rename_all = "camelCase")]
    SimilarityRelocateMissing {
        old_path: PathBuf,
        new_path: PathBuf,
    },
    DiscoveryBySeeds {
        query: waxlab_app::similarity::discovery::DiscoverySeedQuery,
    },
    DiscoveryJourney {
        query: waxlab_app::similarity::discovery::DiscoveryJourneyQuery,
    },
    DiscoveryJourneyAlternatives {
        query: waxlab_app::similarity::discovery::DiscoveryJourneyAlternativesQuery,
    },
    DiscoveryGalaxyMap {
        query: waxlab_app::similarity::discovery::DiscoveryMapQuery,
    },
    DiscoveryClusters {
        query: waxlab_app::similarity::discovery::DiscoveryClustersQuery,
    },
    #[serde(rename_all = "camelCase")]
    DiscoveryTrackSearch {
        query: String,
        limit: Option<usize>,
    },
    #[serde(rename_all = "camelCase")]
    LibrarySyncConfig {
        roots: Vec<String>,
        excluded: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    LibraryGetTracks {
        query: Option<String>,
        only_unanalyzed: Option<bool>,
        limit: Option<usize>,
    },
    LibraryGetAnalyzedPaths,
    LibraryDashboard,
    LibraryDuplicatePaths,
    /// The mini waveforms of these tracks (spec mini-waveform.md)
    #[serde(rename_all = "camelCase")]
    LibraryTrackWaves {
        track_ids: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    LibraryScanRoots {
        roots: Vec<String>,
        excluded: Vec<String>,
    },
    LibraryScanCancel,
}

pub(crate) async fn handle(
    action: Action,
    websocket: &mut WebSocket,
    context: &mut SocketContext,
) -> Result<(), Error> {
    let ws = websocket;
    match action {
        Action::SimilarityFind { query } => reply_lossy(ws, move || library::find_similar(query)).await?,
        Action::SimilarityScoreTracks {
            source_path,
            target_track_ids,
        } => reply_lossy(ws, move || library::score_tracks(source_path, target_track_ids)).await?,
        Action::DiscoveryBySeeds { query } => reply_lossy(ws, move || library::discover_by_seeds(query)).await?,
        Action::DiscoveryJourney { query } => reply_lossy(ws, move || library::discover_journey(query)).await?,
        Action::DiscoveryGalaxyMap { query } => reply_lossy(ws, move || library::discover_galaxy_map(query)).await?,
        Action::DiscoveryJourneyAlternatives { query } => {
            reply_lossy(ws, move || library::discover_journey_alternatives(query)).await?
        }
        Action::DiscoveryClusters { query } => reply_lossy(ws, move || library::discover_clusters(query)).await?,
        Action::DiscoveryTrackSearch { query, limit } => {
            reply_lossy(ws, move || library::discovery_track_search(&query, limit)).await?
        }
        Action::LibrarySyncConfig { roots, excluded } => {
            send_socket(ws, library::sync_config(roots, excluded)).await.ok();
        }
        Action::LibraryGetAnalyzedPaths => reply_lossy(ws, library::analyzed_paths).await?,
        Action::LibraryGetTracks {
            query,
            only_unanalyzed,
            limit,
        } => {
            let app = context.app.clone();
            reply_lossy(ws, move || {
                library::tracks(&app, query.as_deref(), only_unanalyzed.unwrap_or(false), limit)
            })
            .await?
        }
        Action::LibraryDashboard => reply_lossy(ws, library::dashboard).await?,
        Action::LibraryDuplicatePaths => reply_lossy(ws, library::duplicate_paths).await?,
        Action::LibraryTrackWaves { track_ids } => {
            reply_lossy(ws, move || waxlab_app::track_waves::track_waves(track_ids).into()).await?
        }
        Action::LibraryScanCancel => library::scan_cancel(&context.app),
        Action::LibraryScanRoots { roots, excluded } => {
            library::scan(&context.app, roots, excluded);
        }
        Action::SimilarityStats => reply_lossy(ws, library::stats).await?,
        Action::SimilarityRebuildIndex => reply_lossy(ws, library::rebuild_index).await?,
        Action::SimilarityPurgeMissing => reply_lossy(ws, library::purge_missing).await?,
        Action::SimilarityRootsList { stream_download_dir } => {
            try_reply_lossy(ws, move || library::roots(stream_download_dir.as_deref())).await?
        }
        Action::SimilarityRootRelink { root_id, new_path } => {
            try_reply_lossy(ws, move || library::relink_root(&root_id, &new_path)).await?
        }
        Action::SimilarityRelocateMissing { old_path, new_path } => {
            try_reply_lossy(ws, move || library::relocate_missing(&old_path, &new_path)).await?
        }
    }
    Ok(())
}
