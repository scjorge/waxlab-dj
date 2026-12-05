//! Library, similarity and discovery (task 3.12): the websocket actions and their handler.

use crate::socket::{send_socket, SocketContext};
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use waxlab_app::library;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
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
    match action {
        Action::SimilarityFind { query } => {
            let msg = tokio::task::spawn_blocking(move || library::find_similar(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityScoreTracks {
            source_path,
            target_track_ids,
        } => {
            let msg = tokio::task::spawn_blocking(move || library::score_tracks(source_path, target_track_ids)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryBySeeds { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_by_seeds(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryJourney { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_journey(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryGalaxyMap { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_galaxy_map(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryJourneyAlternatives { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_journey_alternatives(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryClusters { query } => {
            let msg = tokio::task::spawn_blocking(move || library::discover_clusters(query)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::DiscoveryTrackSearch { query, limit } => {
            let msg = tokio::task::spawn_blocking(move || library::discovery_track_search(&query, limit)).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibrarySyncConfig { roots, excluded } => {
            send_socket(websocket, library::sync_config(roots, excluded)).await.ok();
        }
        Action::LibraryGetAnalyzedPaths => {
            let msg = tokio::task::spawn_blocking(move || library::analyzed_paths()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryGetTracks {
            query,
            only_unanalyzed,
            limit,
        } => {
            let app = context.app.clone();
            let msg = tokio::task::spawn_blocking(move || {
                library::tracks(&app, query.as_deref(), only_unanalyzed.unwrap_or(false), limit)
            })
            .await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryDashboard => {
            let msg = tokio::task::spawn_blocking(move || library::dashboard()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryDuplicatePaths => {
            let msg = tokio::task::spawn_blocking(move || library::duplicate_paths()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::LibraryScanCancel => library::scan_cancel(&context.app),
        Action::LibraryScanRoots { roots, excluded } => {
            library::scan(&context.app, roots, excluded);
        }
        Action::SimilarityStats => {
            let msg = tokio::task::spawn_blocking(move || library::stats()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRebuildIndex => {
            let msg = tokio::task::spawn_blocking(move || library::rebuild_index()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityPurgeMissing => {
            let msg = tokio::task::spawn_blocking(move || library::purge_missing()).await?;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRootsList { stream_download_dir } => {
            let msg = tokio::task::spawn_blocking(move || library::roots(stream_download_dir.as_deref())).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRootRelink { root_id, new_path } => {
            let msg = tokio::task::spawn_blocking(move || library::relink_root(&root_id, &new_path)).await??;
            send_socket(websocket, msg).await.ok();
        }
        Action::SimilarityRelocateMissing { old_path, new_path } => {
            let msg = tokio::task::spawn_blocking(move || library::relocate_missing(&old_path, &new_path)).await??;
            send_socket(websocket, msg).await.ok();
        }
    }
    Ok(())
}
