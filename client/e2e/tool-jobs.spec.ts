// Background tasks (ADR 002, spec docs/specs/background-tools.md): a batch tool run becomes a job
// the top bar icon opens from any screen, with its log file by file.
import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { fakeServer } from './ws';
import { music, openApp, toolRun, nav, pickFolder } from './helpers';

test('a Converter run is listed in Background tasks with its log, from any screen', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const dir = join(music, 'jobs');
    mkdirSync(dir, { recursive: true });
    for (const [i, freq] of [300, 400, 500].entries()) {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', [
            '-v', 'error', '-y', '-f', 'lavfi', '-i', `sine=frequency=${freq}:duration=2`, '-c:a', 'pcm_s16le', join(dir, `job_${i}.wav`),
        ], { stdio: 'pipe' });
    }

    await toolRun(page, '/converter', dir);
    await page.getByRole('button', { name: 'Start' }).click();

    // Another screen: the icon still opens the job
    await nav(page, 'Explorer').click();
    await page.locator('[data-test=tool-jobs-button]').click();
    const panel = page.locator('[data-test=tool-jobs-panel]');
    // Newest first: earlier tests may have left jobs of their own
    const cards = panel.locator('[data-test=tool-job-card]');
    const card = cards.first();
    await expect(card).toContainText('Converter');
    await expect(card).toContainText('Completed', { timeout: 30_000 });
    await expect(card).toContainText('3 of 3');

    // Its log, file by file, filtered by state and searched by name
    await card.click();
    const rows = panel.locator('[data-test=tool-job-row]');
    await expect(rows).toHaveCount(3);
    // In the order they finished (the converter runs files in parallel)
    for (const i of [0, 1, 2]) await expect(rows.filter({ hasText: `job_${i}.wav` })).toHaveCount(1);
    await panel.locator('[data-test=tool-job-filter]').getByRole('button', { name: 'Failed' }).click();
    await expect(panel).toContainText('No files here');
    await panel.locator('[data-test=tool-job-filter]').getByRole('button', { name: 'All' }).click();
    await panel.locator('[data-test=tool-job-search]').fill('job_2');
    await expect(rows).toHaveCount(1);
    await expect(rows.first()).toContainText('job_2.wav');

    // Clear removes the job and its log
    await panel.locator('[data-test=tool-jobs-back]').click();
    const before = await cards.count();
    await card.locator('.q-btn', { has: page.locator('.mdi-close') }).click();
    await expect(cards).toHaveCount(before - 1);
    expect(errors).toEqual([]);
});

test('a stopped Converter run resumes from where it stopped and completes', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const dir = join(music, 'jobs-resume');
    mkdirSync(dir, { recursive: true });
    const n = 24;
    for (let i = 0; i < n; i++) {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', [
            '-v', 'error', '-y', '-f', 'lavfi', '-i', `sine=frequency=${200 + i * 20}:duration=40`, '-c:a', 'pcm_s16le', join(dir, `r_${i}.wav`),
        ], { stdio: 'pipe' });
    }
    await toolRun(page, '/converter', dir);
    await page.getByRole('button', { name: 'Start' }).click();

    // Stop it from the panel while it runs
    await page.locator('[data-test=tool-jobs-button]').click();
    const panel = page.locator('[data-test=tool-jobs-panel]');
    const card = panel.locator('[data-test=tool-job-card]').first();
    await expect(card).toContainText('Running');
    await card.locator('.q-btn', { has: page.locator('.mdi-stop') }).click();
    await expect(card).toContainText('Stopped', { timeout: 30_000 });
    expect(await card.textContent()).not.toContain(`${n} of ${n}`);

    // Resume: the same job goes on and completes, every file once
    await card.locator('[data-test=tool-job-resume]').click();
    await expect(card).toContainText('Completed', { timeout: 60_000 });
    await expect(card).toContainText(`${n} of ${n}`);
    await expect(card).toContainText(`Done ${n}`);
    for (let i = 0; i < n; i++) expect(existsSync(join(dir, `r_${i}.mp3`))).toBe(true);
    expect(errors).toEqual([]);
});

test('a running batch shows its pill, and another tool waits for it', async ({ page }) => {
    const job = {
        jobId: 'e2e-running', kind: 'loudness', status: 'running', total: 1200, done: 480, skipped: 12,
        failed: 3, missing: 1, createdAt: Math.floor(Date.now() / 1000) - 90, finishedAt: null,
        // As the contract has them (a tool job: no parent, no phases)
        parentId: null, phase: null, plan: [],
    };
    // The backend knows nothing of this job: the list it sends is replaced by one with it
    const server = await fakeServer(page, {
        fromServer: (msg) => (msg.action === 'toolJobsList' ? { action: 'toolJobsList', jobs: [job] } : msg),
        fromClient: (msg) => (msg.action === 'toolJobItems' ? { action: 'toolJobItems', jobId: job.jobId, afterSeq: null, items: [], end: true } : undefined),
    });
    await openApp(page, '/converter');
    server.push({ action: 'toolJobUpdated', job, current: '/music/Artist - A long track name.flac' });
    const pill = page.locator('[data-test=tool-jobs-pill]');
    await expect(pill).toContainText('Loudness running');
    await expect(pill).toContainText('41%');
    await expect(pill).toContainText('Artist - A long track name.flac');

    // One batch at a time: Start says what is running instead
    await page.getByRole('tab', { name: 'Run' }).click();
    await pickFolder(page, page.locator('[data-test=folder-path-field]').first(), join(music, 'conv'));
    await page.getByRole('button', { name: 'Start' }).click();
    await expect(page.getByText('Loudness is running (41%)')).toBeVisible();

    // The pill opens the job's log
    await pill.click();
    await expect(page.locator('[data-test=tool-job-log]')).toBeVisible();
    await expect(pill).toHaveCount(0);
});
