import { describe, expect, it } from 'vitest';
import type { LibraryDashboardStats } from '../scripts/library';
import { dashboardCharts, dashboardStats, dashboardTodos, formatBytes, formatHours, formatPercent, NO_BPM_BUCKET, percentOf } from './libraryDashboard';

function stats(over: Partial<LibraryDashboardStats> = {}): LibraryDashboardStats {
    return {
        totalTracks: 200, availableCount: 200, missingCount: 0, analyzedCount: 50, totalSizeBytes: 3 * 1024 ** 3,
        totalDurationSec: 5400, missingGenreCount: 0, missingBpmCount: 4, missingKeyCount: 0, notAnalyzedCount: 150,
        duplicateHashCount: 0, losslessCount: 25, mp3Count: 175, aacCount: 0, otherFormatCount: 0,
        formats: [{ label: 'MP3', count: 175, percent: 87.5 }], genres: [],
        bpmBuckets: [{ label: '118–125', count: 10, percent: 5 }, { label: NO_BPM_BUCKET, count: 4, percent: 2 }],
        topKeys: [], ...over,
    };
}

describe('library dashboard', () => {
    it('formats shares, play time and sizes', () => {
        expect(percentOf(1, 3)).toBe(33.3);
        expect(percentOf(5, 0)).toBe(0);
        expect(formatPercent(40)).toBe('40%');
        expect(formatPercent(12.54)).toBe('12.5%');
        expect(formatHours(5400)).toBe('1h 30m');
        expect(formatHours(300)).toBe('5m');
        expect(formatBytes(3 * 1024 ** 3)).toBe('3.0 GB');
        expect(formatBytes(5 * 1024 ** 2)).toBe('5 MB');
    });

    it('gives the four stat cards', () => {
        expect(dashboardStats(stats()).map(s => s.value)).toEqual([200, '1h 30m', '3.0 GB', '12.5%']);
    });

    it('lists only the work that has tracks, each with its Tag filter', () => {
        expect(dashboardTodos(stats()).map(x => [x.filter, x.count])).toEqual([['notAnalyzed', 150], ['noBpm', 4]]);
        expect(dashboardTodos(stats({ notAnalyzedCount: 0, missingBpmCount: 0 }))).toEqual([]);
    });

    it("translates the backend's no-BPM bucket and leaves other labels as they are", () => {
        const bpm = dashboardCharts(stats()).find(c => c.key === 'bpm')!;
        expect(bpm.bars.map(b => [b.label, b.translate])).toEqual([['118–125', false], ['library.dash.noBpm', true]]);
        // An empty library has no BPM chart rows
        expect(dashboardCharts(stats({ totalTracks: 0 })).find(c => c.key === 'bpm')!.bars).toEqual([]);
    });
});
