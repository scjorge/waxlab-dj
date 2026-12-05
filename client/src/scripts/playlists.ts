import { ref } from 'vue';
import { Notify } from 'quasar';
import { t } from './i18n';
import type { Send , EventsWithPrefix } from './protocol';

export interface PlaylistNode {
    nodeId: string;
    parentId?: string | null;
    kind: 'folder' | 'playlist' | 'smart';
    name: string;
    sortOrder: number;
    color: string;
    icon: string;
    smartRulesJson: string;
    smartLimit?: number | null;
    smartSort: string;
    itemCount?: number | null;
    createdAt: number;
    updatedAt: number;
}

export interface SmartRule {
    field: string;
    op: string;
    value: string;
    value2?: string;
}

export interface SmartRulesConfig {
    matchMode: 'all' | 'any';
    rules: SmartRule[];
}

export interface PlaylistTrackItem {
    itemId: string;
    playlistId: string;
    position: number;
    trackId: string;
    path: string;
    filename: string;
    artist: string;
    title: string;
    album: string;
    genre: string;
    bpm?: number | null;
    key?: string | null;
    energy?: number | null;
    rating?: number | null;
    mood?: string;
    comments?: string;
    durationSec: number;
    available: boolean;
    analyzed: boolean;
    addedAt: number;
}

export const playlistState = ref({
    nodes: [] as PlaylistNode[],
    selectedNodeId: null as string | null,
    tracks: [] as PlaylistTrackItem[],
    loadingTree: false,
    loadingTracks: false,
});

export function usePlaylistActions(send: Send) {
    let pendingCreatedTracks: { name: string; paths: string[] } | null = null;
    let pendingCopyTarget: { sourceNodeId: string; parentId?: string | null; name: string; color?: string } | null = null;

    function loadTree() {
        playlistState.value.loadingTree = true;
        send('playlistListTree');
    }

    function selectNode(nodeId: string | null) {
        playlistState.value.selectedNodeId = nodeId;
        if (!nodeId) {
            playlistState.value.tracks = [];
            return;
        }
        playlistState.value.loadingTracks = true;
        send('playlistGetTracks', { nodeId });
    }

    function createNode(params: {
        parentId?: string | null;
        kind: 'folder' | 'playlist' | 'smart';
        name: string;
        color?: string;
        smartRulesJson?: string;
        smartLimit?: number | null;
        smartSort?: string;
    }) {
        send('playlistCreateNode', {
            parentId: params.parentId || null,
            kind: params.kind,
            name: params.name,
            color: params.color || '',
            smartRulesJson: params.smartRulesJson || '',
            smartLimit: params.smartLimit ?? null,
            smartSort: params.smartSort || '',
        });
    }

    function updateNode(params: {
        nodeId: string;
        name?: string;
        parentId?: string | null;
        color?: string;
        smartRulesJson?: string;
        smartLimit?: number | null;
        smartSort?: string;
    }) {
        send('playlistUpdateNode', params);
    }

    function deleteNode(nodeId: string) {
        send('playlistDeleteNode', { nodeId });
    }

    function reorderNodes(parentId: string | null, orderedNodeIds: string[]) {
        send('playlistReorderNodes', { parentId, orderedNodeIds });
    }

    function addTracks(playlistId: string, paths: string[]) {
        if (!paths.length) return;
        send('playlistAddTracks', { playlistId, paths });
    }

    function removeItems(playlistId: string, itemIds: string[]) {
        if (!itemIds.length) return;
        send('playlistRemoveItems', { playlistId, itemIds });
    }

    function duplicateItems(playlistId: string, itemIds: string[]) {
        if (!itemIds.length) return;
        send('playlistDuplicateItems', { playlistId, itemIds });
    }

    function reorderItems(playlistId: string, orderedItemIds: string[]) {
        send('playlistReorderItems', { playlistId, orderedItemIds });
    }

    function exportM3u(nodeId: string, destPath: string) {
        send('playlistExportM3u', { nodeId, destPath });
    }

    function importM3u(m3uPath: string, parentId?: string | null, name?: string) {
        send('playlistImportM3u', { m3uPath, parentId: parentId || null, name: name || null });
    }

    function createPlaylistWithTracks(params: { parentId?: string | null; name: string; color?: string }, paths: string[]) {
        pendingCreatedTracks = paths.length > 0 ? { name: params.name, paths } : null;
        createNode({
            kind: 'playlist',
            parentId: params.parentId || null,
            name: params.name,
            color: params.color || '',
        });
    }

    function duplicateAsStatic(node: PlaylistNode, nameSuffix?: string) {
        if (node.kind === 'folder') return;
        const suffix = nameSuffix || (node.kind === 'smart' ? t('playlists.staticSuffix') : t('playlists.copySuffix'));
        const newName = `${node.name} (${suffix})`;
        if (node.nodeId === playlistState.value.selectedNodeId && !playlistState.value.loadingTracks) {
            const paths = playlistState.value.tracks.map(tr => tr.path).filter(Boolean);
            createPlaylistWithTracks({ parentId: node.parentId, name: newName, color: node.color }, paths);
            return;
        }
        pendingCopyTarget = {
            sourceNodeId: node.nodeId,
            parentId: node.parentId,
            name: newName,
            color: node.color,
        };
        send('playlistGetTracks', { nodeId: node.nodeId });
    }

    function handlePlaylistEvent(json: EventsWithPrefix<'playlist'>) {
        switch (json.action) {
            case 'playlistTree':
                playlistState.value.nodes = json.nodes || [];
                playlistState.value.loadingTree = false;
                break;
            case 'playlistNodeCreated':
                playlistState.value.nodes = json.nodes || [];
                if (
                    pendingCreatedTracks
                    && json.node?.nodeId
                    && json.node.kind === 'playlist'
                    && json.node.name === pendingCreatedTracks.name
                ) {
                    const paths = pendingCreatedTracks.paths;
                    pendingCreatedTracks = null;
                    addTracks(json.node.nodeId, paths);
                }
                if (json.node?.nodeId && json.node.kind !== 'folder') {
                    selectNode(json.node.nodeId);
                }
                break;
            case 'playlistNodeUpdated':
                playlistState.value.nodes = json.nodes || [];
                if (json.node?.nodeId && json.node.nodeId === playlistState.value.selectedNodeId) {
                    selectNode(json.node.nodeId);
                }
                break;
            case 'playlistNodeDeleted':
                playlistState.value.nodes = json.nodes || [];
                if (json.nodeId === playlistState.value.selectedNodeId) {
                    playlistState.value.selectedNodeId = null;
                    playlistState.value.tracks = [];
                }
                break;
            case 'playlistTracks':
                if (pendingCopyTarget && pendingCopyTarget.sourceNodeId === json.nodeId) {
                    const target = pendingCopyTarget;
                    pendingCopyTarget = null;
                    const paths = ((json.tracks || []) as PlaylistTrackItem[]).map(tr => tr.path).filter(Boolean);
                    createPlaylistWithTracks({ parentId: target.parentId, name: target.name, color: target.color }, paths);
                }
                if (json.nodeId === playlistState.value.selectedNodeId) {
                    playlistState.value.tracks = json.tracks || [];
                }
                playlistState.value.loadingTracks = false;
                break;
            case 'playlistTracksAdded':
                playlistState.value.nodes = json.nodes || [];
                if (json.playlistId === playlistState.value.selectedNodeId) {
                    selectNode(json.playlistId);
                }
                Notify.create({
                    message: t('playlists.tracksAdded', { count: json.added ?? 0 }),
                    color: 'positive',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 2200,
                });
                break;
            case 'playlistItemsRemoved':
                playlistState.value.nodes = json.nodes || [];
                if (json.playlistId === playlistState.value.selectedNodeId) {
                    playlistState.value.tracks = json.tracks || [];
                }
                break;
            case 'playlistItemsDuplicated': {
                playlistState.value.nodes = json.nodes || [];
                if (json.playlistId === playlistState.value.selectedNodeId) {
                    playlistState.value.tracks = json.tracks || [];
                }
                const count = (json.newItemIds || []).length;
                if (count > 0) {
                    Notify.create({
                        message: t('playlists.tracksDuplicated', { count }),
                        color: 'positive',
                        textColor: 'black',
                        position: 'top-right',
                        timeout: 2200,
                    });
                }
                break;
            }
            case 'playlistItemsReordered':
                if (json.playlistId === playlistState.value.selectedNodeId) {
                    playlistState.value.tracks = json.tracks || [];
                }
                break;
            case 'playlistM3uExported':
                Notify.create({
                    message: `Exported ${json.count ?? 0} track(s) to M3U8`,
                    color: 'positive',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 2500,
                });
                break;
            case 'playlistM3uImported':
                playlistState.value.nodes = json.nodes || [];
                if (json.node?.nodeId) {
                    selectNode(json.node.nodeId);
                }
                Notify.create({
                    message: t('notify.imported', { count: json.count ?? 0 }),
                    color: 'positive',
                    textColor: 'black',
                    position: 'top-right',
                    timeout: 2500,
                });
                break;
        }
    }

    return {
        loadTree,
        selectNode,
        createNode,
        updateNode,
        deleteNode,
        reorderNodes,
        addTracks,
        removeItems,
        duplicateItems,
        reorderItems,
        exportM3u,
        importM3u,
        createPlaylistWithTracks,
        duplicateAsStatic,
        handlePlaylistEvent,
    };
}
