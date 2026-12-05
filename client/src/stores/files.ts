// Explorer, transfers and playlists, and keeping the library views current (6.1)
import { useExplorerActions, explorerState } from '../scripts/explorer';
import { useTransferActions, transferState } from '../scripts/transfers';
import { usePlaylistActions, playlistState } from '../scripts/playlists';
import { libraryState, loadAnalyzedPaths, loadLibraryDashboard, loadLibraryTracks, markTrackAnalyzed, patchLibraryTracks, registerLibraryEvents } from '../scripts/library';
import { handleRepairSocketEvent } from '../scripts/repair';
import { send, storeEvents } from './connection';
import { settings, saveSettings } from './settings';
import { onPlaylistTracksForQuickTag } from './quicktag';

export { explorerState, transferState, playlistState };

export const explorer = useExplorerActions(
    (action, ...params) => send(action, ...params),
    (op, pairs, deleted) => syncSavedTracksWithExplorerOp(op, pairs, deleted)
);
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
    let changed = false;
    if ((op === 'move' || op === 'rename') && pairs.length > 0) {
        settings.value.savedTracks = settings.value.savedTracks.map((saved) => {
            for (const [oldP, newP] of pairs) {
                if (saved === oldP) {
                    changed = true;
                    return newP;
                }
                const sep = oldP.includes('\\') ? '\\' : '/';
                const prefix = oldP.endsWith('/') || oldP.endsWith('\\') ? oldP : `${oldP}${sep}`;
                if (saved.startsWith(prefix)) {
                    changed = true;
                    const newSep = newP.includes('\\') ? '\\' : '/';
                    const newPrefix = newP.endsWith('/') || newP.endsWith('\\') ? newP : `${newP}${newSep}`;
                    return `${newPrefix}${saved.slice(prefix.length)}`;
                }
            }
            return saved;
        });
    } else if ((op === 'delete' || op === 'deletePermanent') && deleted.length > 0) {
        const before = settings.value.savedTracks.length;
        settings.value.savedTracks = settings.value.savedTracks.filter((saved) => {
            return !deleted.some((del) => {
                if (saved === del) return true;
                const prefix = del.endsWith('/') || del.endsWith('\\') ? del : `${del}/`;
                return saved.startsWith(prefix);
            });
        });
        if (settings.value.savedTracks.length !== before) {
            changed = true;
        }
    }
    if (changed) {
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
