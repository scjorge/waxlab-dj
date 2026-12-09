//! Websocket handlers, one module per feature (refactor tasks 3.18–3.20). Each feature has its
//! own `Action` enum (the action names are the same as before: the frontend doesn't change) and an
//! `async fn handle`. A handler parses nothing and decides nothing: it calls the use case in
//! `waxlab-app` and sends its replies.
//!
//! [`dispatch`] reads only the action name, asks each feature whether it owns it (a probe with
//! just that name: cheap, whatever the message size), and parses the whole message once, for the
//! owner, so a malformed message gets serde's usual error.

use crate::socket::SocketContext;
use anyhow::Error;
use axum::extract::ws::WebSocket;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

mod analyzer;
mod autotag;
mod bindings;
mod converter;
mod edit;
mod explorer;
mod export;
mod library;
mod loudness;
mod player;
mod playlists;
mod renamer;
mod standardize;
mod stems;
mod stream;
mod system;
mod tags;
mod tooljobs;
mod transfer;

/// Run a blocking use case off the async runtime and send its reply
pub(crate) async fn reply(
    websocket: &mut WebSocket,
    use_case: impl FnOnce() -> Value + Send + 'static,
) -> Result<(), Error> {
    let msg = tokio::task::spawn_blocking(use_case).await?;
    crate::socket::send_socket(websocket, msg).await
}

/// Run a blocking use case off the async runtime and send its replies, in order
pub(crate) async fn replies(
    websocket: &mut WebSocket,
    use_case: impl FnOnce() -> Vec<Value> + Send + 'static,
) -> Result<(), Error> {
    let msgs = tokio::task::spawn_blocking(use_case).await?;
    crate::socket::send_all(websocket, msgs).await
}

/// `reply` where a reply that can't be sent (the page went away) isn't an error
pub(crate) async fn reply_lossy(
    websocket: &mut WebSocket,
    use_case: impl FnOnce() -> Value + Send + 'static,
) -> Result<(), Error> {
    let msg = tokio::task::spawn_blocking(use_case).await?;
    crate::socket::send_socket(websocket, msg).await.ok();
    Ok(())
}

/// `reply_lossy` for a use case that can fail (its error is the connection's error)
pub(crate) async fn try_reply_lossy(
    websocket: &mut WebSocket,
    use_case: impl FnOnce() -> Result<Value, Error> + Send + 'static,
) -> Result<(), Error> {
    let msg = tokio::task::spawn_blocking(use_case).await??;
    crate::socket::send_socket(websocket, msg).await.ok();
    Ok(())
}

#[derive(Deserialize)]
struct Name {
    action: String,
}

/// Whether `T` has a variant for `action`: unknown names are the only "unknown variant" error a
/// message with just the action can give
fn owns<T: DeserializeOwned>(probe: &Value, action: &str) -> bool {
    match T::deserialize(probe) {
        Ok(_) => true,
        Err(e) => !e.to_string().starts_with(&format!("unknown variant `{action}`")),
    }
}

macro_rules! route {
    ($text:expr, $action:expr, $ws:expr, $ctx:expr; $($m:ident),* $(,)?) => {{
        let probe = json!({ "action": $action });
        $(
            if owns::<$m::Action>(&probe, $action) {
                let action: $m::Action = serde_json::from_str($text)?;
                return $m::handle(action, $ws, $ctx).await;
            }
        )*
        Err(anyhow::anyhow!("unknown action `{}`", $action))
    }};
}

/// The feature that owns `action` (tests)
#[cfg(test)]
fn owner(action: &str) -> Vec<&'static str> {
    let probe = json!({ "action": action });
    let mut out = vec![];
    macro_rules! check { ($($m:ident),*) => { $( if owns::<$m::Action>(&probe, action) { out.push(stringify!($m)); } )* }; }
    check!(
        system,
        tags,
        explorer,
        library,
        playlists,
        stream,
        player,
        edit,
        transfer,
        converter,
        loudness,
        renamer,
        analyzer,
        stems,
        autotag,
        tooljobs,
        standardize,
        export
    );
    out
}

/// Parse a websocket message and run its feature's handler
pub(crate) async fn dispatch(text: &str, websocket: &mut WebSocket, context: &mut SocketContext) -> Result<(), Error> {
    let Name { action } = serde_json::from_str(text)?;
    route!(text, action.as_str(), websocket, context; system, tags, explorer, library, playlists, stream, player, edit, transfer, converter, loudness, renamer, analyzer, stems, autotag, tooljobs, standardize, export)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every action the frontend sends (the names of the single `Action` enum before the split)
    const ACTIONS: &[(&str, &[&str])] = &[
        (
            "system",
            &[
                "init",
                "exit",
                "saveSettings",
                "loadSettings",
                "defaultCustomPlatformSettings",
                "browse",
                "browser",
                "openSettingsFolder",
                "openFolder",
                "openFile",
                "revealFile",
                "readImageFile",
                "getLog",
                "appSelfUpdate",
                "folderBrowser",
                "externalStorages",
            ],
        ),
        (
            "tags",
            &[
                "quickTagLoad",
                "quickTagLoadFiles",
                "quickTagLoadTrack",
                "quickTagLoadPause",
                "quickTagLoadCancel",
                "quickTagSave",
                "quickTagFolder",
                "tagEditorFolder",
                "tagEditorLoad",
                "tagEditorSave",
                "trackCuesLoad",
                "trackCuesSave",
            ],
        ),
        (
            "explorer",
            &[
                "deleteFiles",
                "explorerList",
                "explorerCopy",
                "explorerMove",
                "explorerDelete",
                "explorerRename",
                "explorerMkdir",
                "explorerDuplicate",
                "explorerReveal",
            ],
        ),
        (
            "library",
            &[
                "similarityFind",
                "similarityScoreTracks",
                "similarityStats",
                "similarityRebuildIndex",
                "similarityPurgeMissing",
                "similarityRootsList",
                "similarityRootRelink",
                "similarityRelocateMissing",
                "discoveryBySeeds",
                "discoveryJourney",
                "discoveryJourneyAlternatives",
                "discoveryGalaxyMap",
                "discoveryClusters",
                "discoveryTrackSearch",
                "librarySyncConfig",
                "libraryGetTracks",
                "libraryGetAnalyzedPaths",
                "libraryDashboard",
                "libraryDuplicatePaths",
                "libraryScanRoots",
                "libraryScanCancel",
            ],
        ),
        (
            "playlists",
            &[
                "generatePlaylist",
                "playlistListTree",
                "playlistCreateNode",
                "playlistUpdateNode",
                "playlistReorderNodes",
                "playlistDeleteNode",
                "playlistGetTracks",
                "playlistAddTracks",
                "playlistRemoveItems",
                "playlistDuplicateItems",
                "playlistReorderItems",
                "playlistExportM3u",
                "playlistImportM3u",
            ],
        ),
        (
            "stream",
            &[
                "ytdlpVersion",
                "ytdlpUpdate",
                "streamStatus",
                "streamConfigure",
                "streamLogin",
                "streamLoginCancel",
                "streamLogout",
                "streamLibrary",
                "streamTracks",
                "streamArtist",
                "streamSearch",
                "streamMatch",
                "streamPlayer",
                "streamTidalPlay",
                "streamAudioPlay",
                "streamDownload",
                "streamDownloadedKeys",
            ],
        ),
        (
            "player",
            &[
                "waveform",
                "playerLoad",
                "playerPlay",
                "playerPause",
                "playerSeek",
                "playerVolume",
                "playerStop",
            ],
        ),
        (
            "edit",
            &[
                "editPickFile",
                "editLoad",
                "editAnalyzeKey",
                "editExport",
                "editMixdown",
                "editJoinClips",
                "editListProjects",
                "editCreateProject",
                "editLoadProject",
                "editSaveProject",
                "editRenameProject",
                "editDeleteProject",
                "editImportAudio",
            ],
        ),
        (
            "transfer",
            &[
                "transferList",
                "transferPause",
                "transferResume",
                "transferCancel",
                "transferRetryFailed",
                "transferPrioritize",
                "transferDismiss",
                "transferClearFinished",
                "transferMarkUiSynced",
            ],
        ),
        ("converter", &["convertAudio", "converterStart", "converterStop"]),
        (
            "tooljobs",
            &[
                "toolJobsList",
                "toolJobItems",
                "toolJobStop",
                "toolJobDelete",
                "toolJobsClearFinished",
                "toolJobResume",
            ],
        ),
        ("standardize", &["standardizeStart", "standardizeStop"]),
        (
            "export",
            &[
                "exportList",
                "exportSave",
                "exportDelete",
                "exportHistory",
                "exportPreview",
                "exportSync",
                "exportStop",
            ],
        ),
        ("loudness", &["loudnessStart", "loudnessStop"]),
        (
            "renamer",
            &[
                "renamerSyntaxHighlight",
                "renamerAutocomplete",
                "renamerPreview",
                "renamerStart",
                "renamerStop",
            ],
        ),
        (
            "analyzer",
            &["analyzerStart", "analyzerStop", "repairStart", "repairStop"],
        ),
        (
            "stems",
            &["stemsListModels", "stemsCheckCache", "stemsSeparate", "stemsCancel"],
        ),
        (
            "autotag",
            &[
                "loadPlatforms",
                "startTagging",
                "stopTagging",
                "configCallback",
                "repoManifest",
                "installPlatform",
                "spotifyAuthorize",
                "spotifyAuthorized",
            ],
        ),
    ];

    #[test]
    fn every_action_has_exactly_one_owner() {
        for (feature, actions) in ACTIONS {
            for a in *actions {
                assert_eq!(owner(a), [*feature], "{a}");
            }
        }
        assert!(owner("noSuchAction").is_empty());
    }

    #[test]
    fn a_malformed_message_of_a_known_action_keeps_the_serde_error() {
        let e = serde_json::from_str::<explorer::Action>(r#"{"action":"explorerRename"}"#).unwrap_err();
        assert!(e.to_string().contains("missing field"), "{e}");
        assert_eq!(owner("explorerRename"), ["explorer"]);
    }
}
