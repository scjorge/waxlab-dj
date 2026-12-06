import { describe, expect, it } from 'vitest';
import type { ToolJobSummary } from '../generated/protocol';
import {
    buildRequest, changingSteps, currentPhase, isInLibrary, newProfile, phasesOf, profileIssues, runProgress, stepsOn,
    uniqueName, type StandardizeProfile, type ToolProfiles,
} from './standardize';

const tools: ToolProfiles = {
    autotag: [{ name: 'Beatport', config: { platforms: ['beatport'], path: '/old' } }, { name: 'None', config: { platforms: [] } }],
    analyzer: [{ name: 'Keys', config: { analyzeBpm: true, dryRun: false, path: '/old' } }],
    renamer: [{ name: 'AT', config: { template: '%artist% - %title%', outDir: '  ', path: '/old' } }],
    converter: [{ name: 'MP3', config: { format: 'mp3_320', outDir: '', originalAction: 'keep' } }],
    loudness: [{ name: 'Tags', config: { apply: 'mp3gain', dryRun: true, skipTagged: true } }],
};

function profile(over: Partial<StandardizeProfile> = {}): StandardizeProfile {
    return { ...newProfile('P'), repair: false, ...over };
}

describe('profiles', () => {
    it('keep the fixed order whatever was turned on first', () => {
        expect(stepsOn(profile({ loudness: 'Tags', repair: true, renamer: 'AT' }))).toEqual(['repair', 'renamer', 'loudness']);
    });

    it('need one step and existing tool profiles, and Auto Tag needs a platform', () => {
        expect(profileIssues(profile(), tools)).toEqual([{ kind: 'noSteps' }]);
        expect(profileIssues(profile({ renamer: 'Gone' }), tools)).toEqual([{ kind: 'missingProfile', tool: 'renamer', profile: 'Gone' }]);
        expect(profileIssues(profile({ autotag: 'None' }), tools)).toEqual([{ kind: 'noPlatforms' }]);
        expect(profileIssues(profile({ autotag: 'Beatport', repair: true }), tools)).toEqual([]);
    });

    it('get unique names', () => {
        expect(uniqueName('Clean', [])).toBe('Clean');
        expect(uniqueName('Clean', ['Clean', 'Clean (2)'])).toBe('Clean (3)');
    });
});

describe('buildRequest', () => {
    it('copies each tool profile as its screen sends it, without its own folder', () => {
        const req = buildRequest(
            profile({ repair: true, autotag: 'Beatport', renamer: 'AT', converter: 'MP3', loudness: 'Tags' }),
            tools, { kind: 'folder', path: '/m/in' }, false,
        );
        expect(req?.scope).toEqual({ kind: 'folder', path: '/m/in' });
        expect(req?.steps.repair).toBe(true);
        expect(req?.steps.autotag).toMatchObject({ type: 'autoTagger', platforms: ['beatport'] });
        expect(req?.steps.autotag).not.toHaveProperty('path');
        expect(req?.steps.renamer).toMatchObject({ outDir: null, template: '%artist% - %title%' });
        expect(req?.steps.converter).toMatchObject({ outDir: null });
        // A dry-run loudness profile never changes the audio and doesn't skip tagged files
        expect(req?.steps.loudness).toMatchObject({ apply: 'none', skipTagged: false, threads: 0 });
        expect(req?.steps.analyzer).toBeUndefined();
    });

    it('is refused for a profile with issues, and the copy is not the profile', () => {
        expect(buildRequest(profile(), tools, { kind: 'library' }, true)).toBeNull();
        const req = buildRequest(profile({ analyzer: 'Keys' }), tools, { kind: 'library' }, true);
        (tools.analyzer[0].config as { analyzeBpm: boolean }).analyzeBpm = false;
        expect(req?.steps.analyzer).toMatchObject({ analyzeBpm: true });
        expect(req?.simulate).toBe(true);
    });
});

describe('isInLibrary', () => {
    it('takes folders under a root and leaves excluded ones out', () => {
        const roots = ['/music', 'D:\\DJ'];
        expect(isInLibrary('/music/house', roots, [])).toBe(true);
        expect(isInLibrary('/music', roots, [])).toBe(true);
        expect(isInLibrary('/musicx', roots, [])).toBe(false);
        expect(isInLibrary('/music/old', roots, ['/music/old'])).toBe(false);
        expect(isInLibrary('d:/dj/sets', roots, [])).toBe(true);
        expect(isInLibrary('', roots, [])).toBe(false);
    });
});

describe('changingSteps', () => {
    it('lists the steps that write, without the dry runs', () => {
        const p = profile({ repair: true, analyzer: 'Keys', converter: 'MP3', loudness: 'Tags' });
        expect(changingSteps(p, tools)).toEqual(['repair', 'analyzer', 'converter']);
    });
});

describe('phases', () => {
    const job = (over: Partial<ToolJobSummary>): ToolJobSummary => ({
        jobId: 'x', kind: 'repair', status: 'completed', total: 0, done: 0, skipped: 0, failed: 0, missing: 0,
        createdAt: 0, finishedAt: null, parentId: null, phase: null, plan: [], ...over,
    });
    const parent = job({ jobId: 'p', kind: 'standardize', status: 'running', plan: ['repair', 'renamer', 'loudness'] });

    it('follow the plan, with the job of each phase that started', () => {
        const jobs = [parent, job({ jobId: 'c1', parentId: 'p', phase: 1 }), job({ jobId: 'c2', kind: 'renamer', parentId: 'p', phase: 2, status: 'running' })];
        const phases = phasesOf(parent, jobs);
        expect(phases.map(p => [p.kind, p.state])).toEqual([['repair', 'completed'], ['renamer', 'running'], ['loudness', 'waiting']]);
        expect(currentPhase(phases)?.phase).toBe(2);
    });

    it('count the run progress as an equal share per phase', () => {
        const running = job({ jobId: 'c2', kind: 'renamer', parentId: 'p', phase: 2, status: 'running', total: 4, done: 2 });
        const phases = phasesOf(parent, [job({ jobId: 'c1', parentId: 'p', phase: 1 }), running]);
        expect(runProgress(phases)).toBeCloseTo(0.5);
        expect(runProgress([])).toBe(0);
    });

    it('point at the last phase that ran once nothing runs', () => {
        const phases = phasesOf(parent, [job({ jobId: 'c1', parentId: 'p', phase: 1, status: 'stopped' })]);
        expect(currentPhase(phases)?.phase).toBe(1);
        expect(currentPhase(phasesOf(parent, []))).toBeNull();
    });
});
