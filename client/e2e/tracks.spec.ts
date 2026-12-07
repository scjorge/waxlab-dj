// The track table (redesign phase 5, spec docs/specs/mini-waveform.md): the Collection's Tracks view
// with its inspector, and fluid scrolling over 10 000 rows (the UI gallery's table).
import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { addLibraryRoot, music, openApp, removeLibraryRoots } from './helpers';

test('the Collection lists the library in the track table, with the selected track in the inspector', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const lib = join(music, 'tracks-lib');
    mkdirSync(lib, { recursive: true });
    for (const [i, freq] of [300, 450].entries()) {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', [
            '-v', 'error', '-y', '-f', 'lavfi', '-i', `sine=frequency=${freq}:duration=2`, '-c:a', 'pcm_s16le', join(lib, `tt_${i}.wav`),
        ], { stdio: 'pipe' });
    }
    await addLibraryRoot(page, lib);
    await page.getByRole('button', { name: 'Sync / Scan Library' }).click();

    await page.locator('[data-test=library-view]').getByRole('button', { name: 'Tracks' }).click();
    const rows = page.locator('[data-test=tt-row]');
    await expect(rows).toHaveCount(2, { timeout: 20_000 });

    // Not analysed: the waveform cell stays empty, nothing else changes
    await expect(rows.first().locator('.wl-mini-wave--empty')).toBeVisible();

    // A click selects the row and fills the inspector; the search filters the rows
    await rows.nth(1).click();
    await expect(rows.nth(1)).toHaveAttribute('aria-selected', 'true');
    const inspector = page.locator('[data-test=inspector]');
    await expect(inspector).toContainText('tt_');
    await expect(inspector.getByRole('button', { name: 'Play' })).toBeVisible();
    if (process.env.WL_SCREENSHOTS) await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'collection-tracks.png') });
    await page.getByPlaceholder('Search title, artist, genre…').fill('tt_1');
    await expect(rows).toHaveCount(1);

    // Sorting by BPM and back keeps every row
    await page.getByPlaceholder('Search title, artist, genre…').fill('');
    await page.locator('[data-test=tt-head-bpm]').click();
    await expect(page.locator('[data-test=tt-head-bpm]')).toHaveAttribute('aria-sort', 'ascending');
    await expect(rows).toHaveCount(2);

    // The inspector folds to a strip and opens again
    await page.locator('[data-test=inspector-toggle]').click();
    await expect(inspector).not.toContainText('tt_');
    await page.locator('[data-test=inspector-toggle]').click();
    await expect(inspector).toContainText('tt_');

    await page.locator('[data-test=library-view]').getByRole('button', { name: 'Overview' }).click();
    await removeLibraryRoots(page);
    expect(errors).toEqual([]);
});

test('the track table scrolls 10 000 rows fluidly and renders only what is visible', async ({ page }) => {
    await openApp(page, '/ui-gallery');
    const table = page.locator('[data-test=gallery-tracks]');
    await table.scrollIntoViewIfNeeded();
    const rows = table.locator('[data-test=tt-row]');
    await expect(rows.first()).toBeVisible();
    // Virtualized: a slice of rows in the page, never all of them
    expect(await rows.count()).toBeLessThan(120);
    if (process.env.WL_SCREENSHOTS) await table.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'track-table-gallery.png') });

    // Scroll from top to bottom over about a second and a half, timing every frame
    const frames = await page.evaluate(async () => {
        const body = document.querySelector('[data-test=gallery-tracks] .wl-track-table__body') as HTMLElement;
        const gaps: number[] = [];
        let last = performance.now();
        const steps = 90;
        for (let i = 1; i <= steps; i++) {
            body.scrollTop = (body.scrollHeight - body.clientHeight) * (i / steps);
            await new Promise(requestAnimationFrame);
            const now = performance.now();
            gaps.push(now - last);
            last = now;
        }
        gaps.sort((a, b) => a - b);
        return { p95: gaps[Math.floor(gaps.length * 0.95)], max: gaps[gaps.length - 1] };
    });
    // A frame under 50 ms in 95% of the steps: no visible stutter (60 fps is 16.7 ms; headless CI
    // machines are slower)
    expect(frames.p95).toBeLessThan(50);
    await expect(table.getByText('Track 10000', { exact: true }).or(table.getByText('Track 9999', { exact: true })).first()).toBeVisible();
});
