import { ref } from 'vue';
import { Notify } from 'quasar';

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

export function usePlaylistActions(send: (action: string, params?: any) => void) {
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

    function reorderItems(playlistId: string, orderedItemIds: string[]) {
        send('playlistReorderItems', { playlistId, orderedItemIds });
    }

    function exportM3u(nodeId: string, destPath: string) {
        send('playlistExportM3u', { nodeId, destPath });
    }

    function importM3u(m3uPath: string, parentId?: string | null, name?: string) {
        send('playlistImportM3u', { m3uPath, parentId: parentId || null, name: name || null });
    }

    function handlePlaylistEvent(json: any) {
        switch (json.action) {
            case 'playlistTree':
                playlistState.value.nodes = json.nodes || [];
                playlistState.value.loadingTree = false;
                break;
            case 'playlistNodeCreated':
                playlistState.value.nodes = json.nodes || [];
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
                    message: `${json.added ?? 0} track(s) added to playlist`,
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
                    message: `Imported ${json.count ?? 0} track(s)`,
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
        reorderItems,
        exportM3u,
        importM3u,
        handlePlaylistEvent,
    };
}
