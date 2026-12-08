// Library Export & Sync (spec docs/specs/library-export.md): the pure rules of the Export & Sync
// tab: new destinations, the playlist choice tree (tri-state), what a destination shows.
import type { Tone } from '../components/ui/tone';
import { backupIssues, newBackup } from './backup';
import type {
    DestinationKind, DestinationState, DestinationView, ExportChangeKind, ExportDestination, ExportPlaylistChoice,
    ExportSyncResult, ExportSyncSummary, PreviewAction,
} from '../generated/protocol';

/** A node of the playlist tree, as the playlist screen and the contract both have it */
export interface TreeNode {
    nodeId: string;
    parentId?: string | null;
    kind: 'folder' | 'playlist' | 'smart';
    name: string;
    sortOrder: number;
    itemCount?: number | null;
}

/** The folder playlist Music keeps everything in (the backend uses the same default) */
export const MUSIC_FOLDER = 'WaxLab DJ';

export function newDestination(kind: DestinationKind, name: string): ExportDestination {
    return {
        id: '',
        name,
        kind,
        selection: { library: false, playlists: { kind: 'all' } },
        m3u: kind === 'm3u'
            ? { folder: '', format: 'm3u8', paths: 'absolute', layout: 'subfolders', conflict: 'skip' }
            : null,
        music: kind === 'appleMusic' ? { folderName: MUSIC_FOLDER, libraryPlaylist: true, refresh: true } : null,
        backup: kind === 'backup' ? newBackup() : null,
    };
}

/** A name not used by another destination: "Name", "Name 2"… */
export function uniqueName(base: string, taken: string[]): string {
    if (!taken.includes(base)) return base;
    let n = 2;
    while (taken.includes(`${base} ${n}`)) n++;
    return `${base} ${n}`;
}

export type DraftIssue = 'noName' | 'noFolder' | 'noPlaylists' | 'nothing' | ReturnType<typeof backupIssues>[number];

/** What keeps a destination from being saved (the backend checks again, the folder overlap too) */
export function draftIssues(d: ExportDestination): DraftIssue[] {
    const out: DraftIssue[] = [];
    if (!d.name.trim()) out.push('noName');
    // A backup mirrors folders: no library or playlists to choose
    if (d.kind === 'backup') return d.backup ? [...out, ...backupIssues(d.backup)] : [...out, 'noReference'];
    if (d.kind === 'm3u' && !d.m3u?.folder.trim()) out.push('noFolder');
    const p = d.selection.playlists;
    if (p.kind === 'chosen' && p.nodes.length === 0) out.push('noPlaylists');
    else if (!d.selection.library && p.kind === 'none') out.push('nothing');
    return out;
}

// --- The playlist choice: a folder chosen takes everything in it, playlists added later too ---

export type Check = 'on' | 'off' | 'some';

function byId(nodes: TreeNode[]): Map<string, TreeNode> {
    return new Map(nodes.map(n => [n.nodeId, n]));
}

/** The node and its folders up to the top, nearest first */
function lineage(id: string, index: Map<string, TreeNode>): string[] {
    const out: string[] = [];
    let cur = index.get(id);
    while (cur && !out.includes(cur.nodeId)) {
        out.push(cur.nodeId);
        cur = cur.parentId ? index.get(cur.parentId) : undefined;
    }
    return out;
}

export function childrenOf<N extends TreeNode>(nodes: N[], parentId: string | null): N[] {
    return nodes.filter(n => (n.parentId ?? null) === parentId).sort((a, b) => a.sortOrder - b.sortOrder);
}

function descendants(nodes: TreeNode[], id: string): string[] {
    const out: string[] = [];
    const walk = (p: string) => childrenOf(nodes, p).forEach(c => { out.push(c.nodeId); walk(c.nodeId); });
    walk(id);
    return out;
}

/** On when the node or one of its folders is chosen; some when something inside it is */
export function checkOf(id: string, nodes: TreeNode[], chosen: string[]): Check {
    const index = byId(nodes);
    if (lineage(id, index).some(n => chosen.includes(n))) return 'on';
    return descendants(nodes, id).some(n => chosen.includes(n)) ? 'some' : 'off';
}

/** The choice after a click on a node: checking takes it whole; unchecking a node inside a chosen
 *  folder keeps the rest of that folder chosen, one level at a time */
export function toggle(id: string, nodes: TreeNode[], chosen: string[]): string[] {
    const index = byId(nodes);
    const inside = new Set(descendants(nodes, id));
    if (checkOf(id, nodes, chosen) !== 'on') {
        return [...chosen.filter(c => !inside.has(c)), id];
    }
    if (chosen.includes(id)) return chosen.filter(c => c !== id);
    // A folder above is chosen: replace it by its other children, down to this node
    const path = lineage(id, index);
    const top = path.findIndex(n => chosen.includes(n));
    const next = chosen.filter(c => c !== path[top]);
    for (let i = top; i > 0; i--) {
        const keep = path[i - 1];
        childrenOf(nodes, path[i]).forEach(c => { if (c.nodeId !== keep) next.push(c.nodeId); });
    }
    return next;
}

/** The playlists a choice exports now (smart ones included, as plain lists) */
export function chosenPlaylists<N extends TreeNode>(choice: ExportPlaylistChoice, nodes: N[]): N[] {
    if (choice.kind === 'none') return [];
    const lists = nodes.filter(n => n.kind !== 'folder');
    if (choice.kind === 'all') return lists;
    return lists.filter(n => checkOf(n.nodeId, nodes, choice.nodes) === 'on');
}

// --- What a destination shows ---

export const STATE_LOOK: Record<DestinationState, { icon: string; color: string }> = {
    never: { icon: 'mdi-circle-outline', color: 'wl-2' },
    upToDate: { icon: 'mdi-check-circle', color: 'positive' },
    pending: { icon: 'mdi-sync-alert', color: 'amber-5' },
    warnings: { icon: 'mdi-alert', color: 'amber-5' },
    failed: { icon: 'mdi-alert-circle', color: 'negative' },
    stopped: { icon: 'mdi-pause-circle', color: 'wl-1' },
    running: { icon: 'mdi-sync', color: 'primary' },
    unavailable: { icon: 'mdi-cancel', color: 'wl-2' },
};

export const KIND_ICON: Record<DestinationKind, string> = {
    m3u: 'mdi-playlist-music-outline',
    appleMusic: 'mdi-apple',
    backup: 'mdi-backup-restore',
};

/** The counts of a sync worth showing, in order (zeros left out) */
export type CountKey = 'created' | 'updated' | 'removed' | 'unchanged' | 'tracksAdded' | 'tracksLinked' | 'missing' | 'failed';
const COUNTS: CountKey[] = ['created', 'updated', 'removed', 'unchanged', 'tracksAdded', 'tracksLinked', 'missing', 'failed'];

export function summaryCounts(s: ExportSyncSummary): { key: CountKey; n: number }[] {
    return COUNTS.map(key => ({ key, n: s[key] })).filter(c => c.n > 0);
}

export function canRetry(v: DestinationView): boolean {
    return v.state !== 'running' && (v.last?.failedKeys.length ?? 0) > 0;
}

export function canSync(v: DestinationView): boolean {
    return v.state !== 'running' && v.state !== 'unavailable';
}

/** Seconds a sync took */
export function took(s: ExportSyncSummary): number {
    return Math.max(0, s.finishedAt - s.startedAt);
}

/** The colour of a destination's state (the list's dot, the detail's state line) */
export const STATE_TONE: Record<DestinationState, Tone> = {
    never: 'faint',
    upToDate: 'ok',
    pending: 'warn',
    warnings: 'warn',
    failed: 'err',
    stopped: 'muted',
    running: 'accent',
    unavailable: 'faint',
};

/** The colour of a finished sync */
export const RESULT_TONE: Record<ExportSyncResult, Tone> = {
    completed: 'ok',
    warnings: 'warn',
    failed: 'err',
    stopped: 'muted',
};

/** A pending change shown as the action the next sync takes on it */
export const CHANGE_ACTION: Record<ExportChangeKind, PreviewAction> = { added: 'create', changed: 'update', removed: 'remove' };

/** The colour of what a sync does to a playlist */
export const ACTION_TONE: Record<PreviewAction, Tone> = { create: 'ok', update: 'accent', remove: 'err', keep: 'faint' };

/** The readings of a destination's stat cards: playlists and tracks the last sync left in the
 *  target, and what needs a look (files not found and failed items). Null before a first sync. */
export function destinationStats(v: DestinationView): { playlists: number | null; tracks: number | null; problems: number | null } {
    const s = v.last;
    if (!s) return { playlists: null, tracks: null, problems: null };
    return {
        playlists: s.created + s.updated + s.unchanged,
        tracks: s.tracksAdded + s.tracksLinked,
        problems: s.missing + s.failed,
    };
}

/** When a sync finished, as the user's locale writes a date and time */
export function syncWhen(s: ExportSyncSummary, locale?: string): string {
    return new Date(s.finishedAt * 1000).toLocaleString(locale, {
        day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit',
    });
}
