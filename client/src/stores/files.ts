// Explorer, transfers and playlists, and keeping the library views current (6.1)
import { useExplorerActions, explorerState } from '../scripts/explorer';
import { useTransferActions, transferState } from '../scripts/transfers';
import { usePlaylistActions, playlistState } from '../scripts/playlists';
import { libraryState, loadAnalyzedPaths, loadLibraryDashboard, loadLibraryTracks, markTrackAnalyzed, patchLibraryTracks, registerLibraryEvents } from '../scripts/library';
import { handleRepairSocketEvent } from '../scripts/repair';
import { send, storeEvents } from './connection';
import { settings, saveSettings } from './settings';
import { onPlaylistTracksForQuickTag } from './quicktag';
import { followFileOp } from '../logic/savedTracks';
import { isMacPermissionError } from '../logic/privacyHint';
import { info, onError } from './app';

export { explorerState, transferState, playlistState };

export const explorer = useExplorerActions((action, ...params) => send(action, ...params), {
    onSavedPathsSync: (op, pairs, deleted) => syncSavedTracksWithExplorerOp(op, pairs, deleted),
    // A folder macOS refused (Explorer or folder picker): the error dialog with the guide to
    // grant access, not a toast that says nothing about where
    onListError: (error, path) => {
        if (!isMacPermissionError(error, info.value.os)) return false;
        onError({ action: 'error', message: error, code: 'explorer.folderRefused', params: { path } });
        return true;
    },
});
export const transfers = useTransferActions(
    (action, ...params) => send(action, ...params),
    {
        onSyncBatch: (op, pairs, deleted) => syncSavedTracksWithExplorerOp(op, pairs, deleted),
        onRefreshExplorer: () => explorer.refreshVisiblePanes(),
    }
);
export const playlists = usePlaylistActions((action, ...params) => send(action, ...params));

/** Files moved, renamed or deleted: the saved tracks follow */
export function syncSavedTracksWithExplorerOp(op: string, pairs: [string, string][], deleted: string[]) {
    const next = followFileOp(settings.value.savedTracks, op, pairs, deleted);
    if (next) {
        settings.value.savedTracks = next;
        saveSettings(false);
    }
}

function reloadSelectedPlaylist() {
    if (playlistState.value.selectedNodeId) {
        playlists.selectNode(playlistState.value.selectedNodeId);
    }
}

export function registerFilesEvents() {
    for (const action of ['externalStorages', 'explorerList', 'explorerOpDone', 'similarityRoots', 'similarityRootRelinked', 'similarityMissingRelocated'] as const) {
        storeEvents.on(action, (json) => explorer.handleExplorerEvent(json));
    }
    for (const action of ['transferSnapshot', 'transferJobUpdated', 'transferBatchSynced', 'transferJobRemoved'] as const) {
        storeEvents.on(action, (json) => transfers.handleTransferEvent(json));
    }
    for (const action of ['playlistTree', 'playlistNodeCreated', 'playlistNodeUpdated', 'playlistNodeDeleted', 'playlistTracksAdded', 'playlistItemsRemoved', 'playlistItemsDuplicated', 'playlistItemsReordered', 'playlistM3uExported', 'playlistM3uImported'] as const) {
        storeEvents.on(action, (json) => playlists.handlePlaylistEvent(json));
    }
    storeEvents.on('playlistTracks', (json) => {
        playlists.handlePlaylistEvent(json);
        onPlaylistTracksForQuickTag(json);
    });

    storeEvents.on('libraryDurationsUpdated', (json) => {
        if (!Array.isArray(json.updates) || json.updates.length === 0) return;
        const durMap = new Map<string, number>();
        for (const u of json.updates) {
            if (u?.path && u.durationSec > 0) durMap.set(u.path, u.durationSec);
        }
        if (durMap.size > 0) {
            patchLibraryTracks(tr => durMap.has(tr.path), tr => ({ durationSec: durMap.get(tr.path)! }));
            for (const tr of playlistState.value.tracks) {
                const d = durMap.get(tr.path);
                if (d !== undefined) tr.durationSec = d;
            }
        }
    });

    // Analyzer and repair results change what the library shows
    storeEvents.on('analyzerProgress', (json) => {
        if (!json.status?.path) return;
        const simStatus = json.status.similarityStatus;
        if (simStatus === 'computed' || simStatus === 'reused') {
            markTrackAnalyzed(json.status.path);
            for (const pt of playlistState.value.tracks) {
                if (pt.path === json.status.path && !pt.analyzed) {
                    pt.analyzed = true;
                }
            }
        }
    });
    storeEvents.on('analyzerDone', (json) => {
        registerLibraryEvents();
        if (!json.stopped) {
            loadAnalyzedPaths();
            if (libraryState.tracks.length > 0) {
                loadLibraryTracks();
            }
        }
        if (libraryState.dashboard) {
            loadLibraryDashboard();
        }
        if (!json.stopped) reloadSelectedPlaylist();
    });
    storeEvents.onPrefix('repair', (json) => {
        handleRepairSocketEvent(json);
        if (json.action === 'repairDone' && !json.stopped && (json.fixedCount ?? 0) > 0) {
            registerLibraryEvents();
            loadLibraryTracks();
            if (libraryState.dashboard) {
                loadLibraryDashboard();
            }
            reloadSelectedPlaylist();
        }
    });
}
