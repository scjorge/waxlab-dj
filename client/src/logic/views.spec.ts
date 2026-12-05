import { describe, expect, it } from 'vitest';
import type { LibraryTrackItem } from '../scripts/library';
import type { PlaylistTrackItem } from '../scripts/playlists';
import type { TrackLoudness } from '../generated/protocol';
import { compareLibraryTracks, isUnderDir, matchesDashFilter, matchesSearch } from './libraryView';
import { camelotRank, comparePlaylistTracks, matchesPlaylistSearch } from './playlistView';
import { listEntries } from './explorerSort';
import { LoudnessResults, estimateEta, fmtTime } from './loudnessResults';
import { baseName, filterRepairResults, isAnalyzerFailure, pushRecent } from './toolResults';

const lib = (p: Partial<LibraryTrackItem>) => ({ path: '/m/x.mp3', filename: 'x.mp3', title: '', artist: '', genre: '', available: true, analyzed: false, ...p }) as LibraryTrackItem;

describe('library list', () => {
    it('dashboard_filters', () => {
        expect(matchesDashFilter(lib({ genre: '' }), { kind: 'missingGenre', label: '' })).toBe(true);
        expect(matchesDashFilter(lib({ genre: 'House, Deep House' }), { kind: 'genre', value: 'deep house', label: '' })).toBe(true);
        expect(matchesDashFilter(lib({ genre: 'Deep House' }), { kind: 'genre', value: 'house', label: '' })).toBe(false);
        expect(matchesDashFilter(lib({ available: false }), { kind: 'missingFile', label: '' })).toBe(true);
        expect(matchesDashFilter(lib({ key: ' 8A ' }), { kind: 'key', value: '8A', label: '' })).toBe(true);
    });

    it('bpm_buckets_match_the_backend_labels', () => {
        const bucket = (bpm: number | null, value: string) => matchesDashFilter(lib({ bpm }), { kind: 'bpm', value, label: '' });
        expect(bucket(99.9, '< 100')).toBe(true);
        expect(bucket(117.9, '100–117')).toBe(true);
        expect(bucket(118, '100–117')).toBe(false);
        expect(bucket(125.5, '118–125')).toBe(true);
        expect(bucket(135, '126–135')).toBe(true);
        expect(bucket(135.1, '> 135')).toBe(true);
        expect(bucket(null, 'Sem BPM')).toBe(true);
        expect(bucket(0, 'Sem BPM')).toBe(true);
        expect(bucket(120, 'Sem BPM')).toBe(false);
        expect(bucket(null, '< 100')).toBe(false);
    });

    it('search_and_sort', () => {
        expect(matchesSearch(lib({ artist: 'Daft Punk' }), ' daft ')).toBe(true);
        expect(matchesSearch(lib({ artist: 'Daft Punk' }), 'justice')).toBe(false);
        const list = [lib({ path: 'a', artist: 'b', bpm: 128 }), lib({ path: 'b', artist: 'a', bpm: null }), lib({ path: 'c', artist: 'c', bpm: 90 })];
        expect([...list].sort(compareLibraryTracks('artist', 'asc')).map(t => t.path)).toEqual(['b', 'a', 'c']);
        expect([...list].sort(compareLibraryTracks('bpm', 'desc')).map(t => t.path)).toEqual(['a', 'c', 'b']);
        expect([...list].sort(compareLibraryTracks('title', 'asc')).length).toBe(3);
    });

    it('is_under_dir_takes_either_separator_and_not_a_prefix_name', () => {
        expect(isUnderDir('C:\\Music\\a.mp3', 'C:/Music')).toBe(true);
        expect(isUnderDir('/m/Music2/a.mp3', '/m/Music')).toBe(false);
        expect(isUnderDir('/m/Music', '/m/Music/')).toBe(true);
        expect(isUnderDir('/m/a', '')).toBe(false);
    });
});

const pl = (p: Partial<PlaylistTrackItem>) => ({ itemId: p.path, path: '', filename: '', title: '', artist: '', genre: '', key: null, bpm: null, rating: null, mood: '', comments: '', durationSec: 0, analyzed: false, ...p }) as PlaylistTrackItem;
const ctx = { isAnalyzed: (t: PlaylistTrackItem) => t.analyzed, similarityScore: () => null };

describe('playlist list', () => {
    it('missing_bpm_goes_last_in_both_directions', () => {
        const list = [pl({ path: 'none' }), pl({ path: 'fast', bpm: 140 }), pl({ path: 'slow', bpm: 90 }), pl({ path: 'zero', bpm: 0 })];
        const asc = [...list].sort(comparePlaylistTracks('bpm', 'asc', ctx)).map(t => t.path);
        const desc = [...list].sort(comparePlaylistTracks('bpm', 'desc', ctx)).map(t => t.path);
        expect(asc.slice(0, 2)).toEqual(['slow', 'fast']);
        expect(desc.slice(0, 2)).toEqual(['fast', 'slow']);
        expect(new Set(asc.slice(2))).toEqual(new Set(['none', 'zero']));
    });

    it('keys_sort_around_the_camelot_wheel', () => {
        expect(camelotRank('1A')).toBeLessThan(camelotRank('1B'));
        expect(camelotRank('1B')).toBeLessThan(camelotRank('2A'));
        expect(camelotRank('nonsense')).toBe(9999);
        const list = [pl({ path: 'x', key: '10A' }), pl({ path: 'y', key: '2B' }), pl({ path: 'z', key: null })];
        expect([...list].sort(comparePlaylistTracks('key', 'asc', ctx)).map(t => t.path)).toEqual(['y', 'x', 'z']);
    });

    it('similarity_puts_the_playing_track_first_and_unscored_last', () => {
        const score: Record<string, number> = { a: 0.2, b: 0.9 };
        const c = { ...ctx, playingPath: 'p', similarityScore: (t: PlaylistTrackItem) => (score[t.path] != null ? { score: score[t.path] } : null) };
        const list = [pl({ path: 'none' }), pl({ path: 'a' }), pl({ path: 'p' }), pl({ path: 'b' })];
        expect([...list].sort(comparePlaylistTracks('similarity', 'desc', c)).map(t => t.path)).toEqual(['p', 'b', 'a', 'none']);
    });

    it('search', () => {
        expect(matchesPlaylistSearch(pl({ title: 'One', comments: 'warm-up' }), 'WARM')).toBe(true);
        expect(matchesPlaylistSearch(pl({ title: 'One' }), 'two')).toBe(false);
    });
});

describe('explorer list', () => {
    const e = (filename: string, dir = false, extra: Partial<{ size: number; mtimeSec: number; isAudio: boolean }> = {}) =>
        ({ filename, dir, size: 0, mtimeSec: 0, ext: filename.split('.').pop()!, isAudio: !dir, ...extra });

    it('folders_first_and_names_in_reading_order', () => {
        const list = listEntries([e('track10.mp3'), e('Beta', true), e('track2.mp3'), e('alpha', true)], { audioOnly: false, filter: '', sortBy: 'name', sortDesc: false });
        expect(list.map(x => x.filename)).toEqual(['alpha', 'Beta', 'track2.mp3', 'track10.mp3']);
        const desc = listEntries([e('a.mp3'), e('dir', true), e('b.mp3')], { audioOnly: false, filter: '', sortBy: 'name', sortDesc: true });
        expect(desc.map(x => x.filename)).toEqual(['dir', 'b.mp3', 'a.mp3']);
    });

    it('audio_only_and_filter_and_size', () => {
        const entries = [e('a.mp3', false, { size: 5 }), e('notes.txt', false, { isAudio: false }), e('b.flac', false, { size: 1 })];
        expect(listEntries(entries, { audioOnly: true, filter: '', sortBy: 'size', sortDesc: false }).map(x => x.filename)).toEqual(['b.flac', 'a.mp3']);
        expect(listEntries(entries, { audioOnly: false, filter: ' NOTES', sortBy: 'name', sortDesc: false }).map(x => x.filename)).toEqual(['notes.txt']);
        // The input list is not reordered
        expect(entries[0].filename).toBe('a.mp3');
    });
});

describe('loudness results', () => {
    const tr = (path: string, folder: string, state: TrackLoudness['state'], albumLoudness: number | null = null) =>
        ({ path, folder, state, albumLoudness, albumGain: null } as unknown as TrackLoudness);

    it('a_track_sent_twice_replaces_itself_in_the_counts', () => {
        const counts = { analyzed: 0, written: 0, skipped: 0, failed: 0 };
        let processed = 0;
        const r = new LoudnessResults(counts, (d) => { processed += d; }, () => false);
        r.update(tr('/a/1', '/a', 'analyzed'));
        expect(counts).toEqual({ analyzed: 1, written: 0, skipped: 0, failed: 0 });
        expect(processed).toBe(0);
        r.update(tr('/a/1', '/a', 'written'));
        expect(counts).toEqual({ analyzed: 1, written: 1, skipped: 0, failed: 0 });
        expect(processed).toBe(1);
        r.update(tr('/a/2', '/a', 'failed'));
        expect(processed).toBe(2);
        r.reset();
        expect(counts).toEqual({ analyzed: 0, written: 0, skipped: 0, failed: 0 });
        expect(r.size).toBe(0);
    });

    it('in_a_dry_run_analyzed_is_final', () => {
        const counts = { analyzed: 0, written: 0, skipped: 0, failed: 0 };
        let processed = 0;
        const r = new LoudnessResults(counts, (d) => { processed += d; }, () => true);
        r.update(tr('/a/1', '/a', 'analyzed'));
        expect(processed).toBe(1);
    });

    it('rows_are_grouped_by_folder_and_sorted', () => {
        const r = new LoudnessResults({ analyzed: 0, written: 0, skipped: 0, failed: 0 }, () => {}, () => false);
        r.update(tr('/b/2', '/b', 'analyzed'));
        r.update(tr('/a/9', '/a', 'analyzed', -9));
        r.update(tr('/b/1', '/b', 'analyzed'));
        const rows = r.rows();
        expect(rows.map(x => x.kind === 'track' ? x.track.path : `${x.kind}:${x.path}`))
            .toEqual(['folder:/a', 'cols:/a', '/a/9', 'folder:/b', 'cols:/b', '/b/1', '/b/2']);
        expect(rows[0]).toMatchObject({ albumLoudness: -9 });
    });

    it('eta_and_time', () => {
        expect(estimateEta(0.01, 10)).toBeUndefined();
        expect(estimateEta(0.5, 1)).toBeUndefined();
        expect(estimateEta(0.25, 10)).toBe(30);
        expect(fmtTime(65.4)).toBe('1:05');
        expect(fmtTime(-3)).toBe('0:00');
    });
});

describe('tool results', () => {
    it('recent_list_keeps_the_newest', () => {
        const list: number[] = [];
        for (let i = 0; i < 5; i++) pushRecent(list, i, 3);
        expect(list).toEqual([4, 3, 2]);
    });

    it('analyzer_failures_and_repair_filters', () => {
        expect(isAnalyzerFailure({ state: 'ok', similarityStatus: 'failed: decode' })).toBe(true);
        expect(isAnalyzerFailure({ state: 'ok', similarityStatus: 'computed' })).toBe(false);
        const rs = [{ state: 'ok' }, { state: 'needs_fix' }, { state: 'fixed' }, { state: 'failed' }];
        expect(filterRepairResults(rs, 'issues')).toEqual([{ state: 'needs_fix' }]);
        expect(filterRepairResults(rs, 'all')).toBe(rs);
        expect(baseName('C:\\m\\a.mp3')).toBe('a.mp3');
    });
});
