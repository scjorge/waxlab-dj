import { describe, expect, it } from 'vitest';
import type { ToolJobItem, ToolJobSummary } from '../generated/protocol';
import { appendPage, canClear, canResume, etaSec, hasPhases, listsFiles, needsAttention, nextAfterSeq, processed, progressOf, splitPath, upsertJob } from './toolJobs';

function job(over: Partial<ToolJobSummary> = {}): ToolJobSummary {
    return {
        jobId: 'j1', kind: 'converter', status: 'running', total: 10,
        done: 0, skipped: 0, failed: 0, missing: 0, createdAt: 1000, finishedAt: null,
        parentId: null, phase: null, plan: [], ...over,
    };
}

function rows(...seqs: number[]): ToolJobItem[] {
    return seqs.map(seq => ({ seq, state: 'done', path: `/m/${seq}.wav`, message: null, output: null }));
}

describe('tool jobs', () => {
    it('a run with a plan (standardize, an export sync) is made of phases', () => {
        expect(hasPhases(job({ kind: 'export', plan: ['exportTracks', 'exportPlaylists'] }))).toBe(true);
        expect(hasPhases(job({ kind: 'standardize', plan: ['repair'] }))).toBe(true);
        expect(hasPhases(job())).toBe(false);
        expect(hasPhases(null)).toBe(false);
        // A sync's rows are in its phases; standardize lists its files itself
        expect(listsFiles(job({ kind: 'export', plan: ['exportPlaylists'] }))).toBe(false);
        expect(listsFiles(job({ kind: 'standardize', plan: ['repair'] }))).toBe(true);
    });

    it('progress counts every file the job is through', () => {
        const j = job({ done: 2, skipped: 1, failed: 1, missing: 1 });
        expect(processed(j)).toBe(5);
        expect(progressOf(j)).toBe(0.5);
        expect(progressOf(job({ total: 0 }))).toBe(0);
        expect(progressOf(job({ total: 2, done: 3 }))).toBe(1);
    });

    it('needs attention when interrupted or finished with errors', () => {
        expect(needsAttention(job({ status: 'interrupted' }))).toBe(true);
        expect(needsAttention(job({ status: 'completedWithErrors' }))).toBe(true);
        expect(needsAttention(job({ status: 'completed' }))).toBe(false);
        expect(needsAttention(job())).toBe(false);
        expect(canClear('running')).toBe(false);
        expect(canClear('stopped')).toBe(true);
    });

    it('estimates the time left from the pace so far', () => {
        // 4 of 10 in 40 s: 6 left at 10 s each
        expect(etaSec(job({ done: 4 }), 1040)).toBe(60);
        expect(etaSec(job(), 1040)).toBeNull();
        expect(etaSec(job({ done: 4, status: 'stopped' }), 1040)).toBeNull();
        expect(etaSec(job({ done: 10 }), 1040)).toBeNull();
    });

    it('updates a job in place and puts a new one first', () => {
        const list = [job({ jobId: 'a' }), job({ jobId: 'b' })];
        expect(upsertJob(list, job({ jobId: 'b', done: 3 })).map(j => [j.jobId, j.done])).toEqual([['a', 0], ['b', 3]]);
        expect(upsertJob(list, job({ jobId: 'c' })).map(j => j.jobId)).toEqual(['c', 'a', 'b']);
    });

    it('appends only rows past the last one', () => {
        expect(appendPage(rows(0, 1), rows(1, 2, 3)).map(r => r.seq)).toEqual([0, 1, 2, 3]);
        const same = rows(0, 1);
        expect(appendPage(same, rows(0, 1))).toBe(same);
        expect(nextAfterSeq([])).toBeNull();
        expect(nextAfterSeq(rows(4, 9))).toBe(9);
    });

    it('splits a path on either separator', () => {
        expect(splitPath('/Music/a.mp3')).toEqual({ name: 'a.mp3', folder: '/Music' });
        expect(splitPath('C:\\Music\\b.flac')).toEqual({ name: 'b.flac', folder: 'C:\\Music' });
        expect(splitPath('c.wav')).toEqual({ name: 'c.wav', folder: '' });
    });
});

describe('canResume', () => {
    it('resumes interrupted and stopped jobs only', () => {
        expect(canResume('interrupted')).toBe(true);
        expect(canResume('stopped')).toBe(true);
        expect(canResume('running')).toBe(false);
        expect(canResume('completed')).toBe(false);
        expect(canResume('completedWithErrors')).toBe(false);
    });
});
