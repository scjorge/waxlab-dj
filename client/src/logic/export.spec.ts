import { describe, expect, it } from 'vitest';
import type { DestinationView, ExportSyncSummary, PlaylistNode } from '../generated/protocol';
import {
    canRetry, canSync, checkOf, chosenPlaylists, destinationStats, draftIssues, newDestination, summaryCounts, syncWhen, toggle,
    uniqueName,
} from './export';

function node(nodeId: string, parentId: string | null, kind: PlaylistNode['kind'] = 'playlist', sortOrder = 0): PlaylistNode {
    return {
        nodeId, parentId, kind, name: nodeId, sortOrder, color: '', icon: '', smartRulesJson: '', smartLimit: null,
        smartSort: '', itemCount: null, createdAt: 0, updatedAt: 0,
    };
}

// Sets / (Friday, Saturday, Old / (A, B)), Warmup, Peak (smart)
const nodes = [
    node('sets', null, 'folder', 0), node('fri', 'sets', 'playlist', 0), node('sat', 'sets', 'playlist', 1),
    node('old', 'sets', 'folder', 2), node('a', 'old', 'playlist', 0), node('b', 'old', 'playlist', 1),
    node('warmup', null, 'playlist', 1), node('peak', null, 'smart', 2),
];

function summary(over: Partial<ExportSyncSummary> = {}): ExportSyncSummary {
    return {
        jobId: 'j', startedAt: 10, finishedAt: 25, result: 'completed', retry: false, created: 0, updated: 0, removed: 0,
        unchanged: 0, tracksAdded: 0, tracksLinked: 0, missing: 0, failed: 0, problems: [], failedKeys: [], ...over,
    };
}

function view(over: Partial<DestinationView> = {}): DestinationView {
    return {
        destination: newDestination('m3u', 'X'), state: 'upToDate', unavailable: null, changes: [], missingChoices: [],
        last: null, runningJob: null, copies: [], ...over,
    };
}

describe('export destinations', () => {
    it('a new destination has the options of its type only', () => {
        const m = newDestination('m3u', 'USB');
        expect(m.m3u?.conflict).toBe('skip');
        expect(m.music).toBeNull();
        const a = newDestination('appleMusic', 'Music');
        expect(a.music?.folderName).toBe('WaxLab DJ');
        expect(a.m3u).toBeNull();
        expect(uniqueName('USB', ['USB', 'USB 2'])).toBe('USB 3');
        expect(uniqueName('New', [])).toBe('New');
    });

    it('a destination needs a name, a folder (M3U) and something to export', () => {
        const d = newDestination('m3u', ' ');
        d.selection = { library: true, playlists: { kind: 'chosen', nodes: [] } };
        expect(draftIssues(d)).toEqual(['noName', 'noFolder', 'noPlaylists']);
        expect(draftIssues(newDestination('appleMusic', 'Music'))).toEqual([]);
        // The library and the playlists go together or alone, never neither
        const m = newDestination('appleMusic', 'Music');
        m.selection = { library: false, playlists: { kind: 'none' } };
        expect(draftIssues(m)).toEqual(['nothing']);
        m.selection.library = true;
        expect(draftIssues(m)).toEqual([]);
    });

    it('a backup needs its folders, not a selection of playlists', () => {
        const b = newDestination('backup', 'Backup');
        expect(b.backup?.copies).toEqual(['']);
        expect(b.m3u).toBeNull();
        expect(draftIssues(b)).toEqual(['noReference', 'noCopies']);
        b.backup = { ...b.backup!, reference: '/music', copies: ['/usb'] };
        b.selection = { library: false, playlists: { kind: 'none' } };
        expect(draftIssues(b)).toEqual([]);
    });
});

describe('playlist choice tree', () => {
    it('a chosen folder checks everything inside it; its folders above show some', () => {
        expect(checkOf('a', nodes, ['old'])).toBe('on');
        expect(checkOf('sets', nodes, ['old'])).toBe('some');
        expect(checkOf('fri', nodes, ['old'])).toBe('off');
        expect(checkOf('warmup', nodes, [])).toBe('off');
    });

    it('checking a folder takes it whole, in place of what was chosen inside it', () => {
        expect(toggle('sets', nodes, ['a', 'fri', 'warmup'])).toEqual(['warmup', 'sets']);
        expect(toggle('warmup', nodes, ['warmup'])).toEqual([]);
    });

    it('unchecking inside a chosen folder keeps the rest of it, level by level', () => {
        const next = toggle('a', nodes, ['sets']);
        expect(next.sort()).toEqual(['b', 'fri', 'sat'].sort());
        expect(checkOf('a', nodes, next)).toBe('off');
        expect(checkOf('b', nodes, next)).toBe('on');
        expect(checkOf('sets', nodes, next)).toBe('some');
    });

    it('the playlists exported: smart ones count as lists, folders never', () => {
        expect(chosenPlaylists({ kind: 'all' }, nodes).map(n => n.nodeId)).toEqual(['fri', 'sat', 'a', 'b', 'warmup', 'peak']);
        expect(chosenPlaylists({ kind: 'chosen', nodes: ['old', 'peak'] }, nodes).map(n => n.nodeId)).toEqual(['a', 'b', 'peak']);
        expect(chosenPlaylists({ kind: 'none' }, nodes)).toEqual([]);
    });
});

describe('what a destination shows', () => {
    it('the counts of a sync leave zeros out, in a fixed order', () => {
        expect(summaryCounts(summary({ failed: 1, created: 3 }))).toEqual([{ key: 'created', n: 3 }, { key: 'failed', n: 1 }]);
    });

    it('retry needs failed items and no sync running; a sync needs the destination there', () => {
        expect(canRetry(view({ last: summary({ failedKeys: ['playlist:a'] }) }))).toBe(true);
        expect(canRetry(view({ last: summary() }))).toBe(false);
        expect(canRetry(view({ state: 'running', last: summary({ failedKeys: ['x'] }) }))).toBe(false);
        expect(canSync(view({ state: 'unavailable' }))).toBe(false);
        expect(canSync(view({ state: 'pending' }))).toBe(true);
    });
});

describe('destinationStats', () => {
    it('is empty before the first sync', () => {
        expect(destinationStats(view({ last: null }))).toEqual({ playlists: null, tracks: null, problems: null });
    });

    it('counts the playlists and tracks the last sync left and what needs a look', () => {
        const last = summary({ created: 3, updated: 9, unchanged: 30, removed: 4, tracksAdded: 5, tracksLinked: 100, missing: 2, failed: 1 });
        expect(destinationStats(view({ last }))).toEqual({ playlists: 42, tracks: 105, problems: 3 });
    });
});

describe('syncWhen', () => {
    it('writes the finish time in the given locale', () => {
        const s = summary({ finishedAt: Date.UTC(2026, 11, 6, 14, 25) / 1000 });
        expect(syncWhen(s, 'pt-BR')).toMatch(/06\/12\/2026/);
    });
});
