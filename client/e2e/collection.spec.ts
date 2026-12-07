// The Collection: the library folders beside an overview of what they hold (no track list), its
// to-do items opening their tracks in Tag, and a folder panel that resizes by its edge.
import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { addLibraryRoot, music, noStartupDialog, openApp, removeLibraryRoots } from './helpers';

test('the Collection shows the overview of its folders and opens what is left to do in Tag', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const lib = join(music, 'collection-lib');
    mkdirSync(lib, { recursive: true });
    for (const [i, freq] of [300, 450].entries()) {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', [
            '-v', 'error', '-y', '-f', 'lavfi', '-i', `sine=frequency=${freq}:duration=2`, '-c:a', 'pcm_s16le', join(lib, `col_${i}.wav`),
        ], { stdio: 'pipe' });
    }
    await addLibraryRoot(page, lib);
    await page.getByRole('button', { name: 'Sync / Scan Library' }).click();

    // The folder's counter and the overview's numbers
    const dash = page.locator('[data-test=library-dashboard]');
    await expect(page.locator('[data-test=lib-root]')).toContainText('2 tracks', { timeout: 20_000 });
    await expect(dash.locator('.wl-stat', { hasText: 'Tracks' })).toContainText('2');
    await expect(dash.getByText('0 of 2 tracks analyzed')).toBeVisible();
    // No track list and no view switch any more
    await expect(page.locator('[data-test=library-view]')).toHaveCount(0);
    await expect(page.locator('[data-test=tt-row]')).toHaveCount(0);
    if (process.env.WL_SCREENSHOTS) await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'collection-overview.png') });

    // "Not analyzed" opens those two tracks in Tag
    await dash.locator('[data-test=library-todo-notAnalyzed]').click();
    await expect(page).toHaveURL(/#\/tag/);
    await expect(page.locator('[data-test=qt-track-table]')).toContainText('col_1');

    await openApp(page, '/library');
    await removeLibraryRoots(page);
    expect(errors).toEqual([]);
});

test('the folder panel widens by dragging its edge, never past a third of the page', async ({ page }) => {
    await page.setViewportSize({ width: 1400, height: 900 });
    await openApp(page, '/library');
    await noStartupDialog(page);
    const panel = page.locator('.lib-sidebar');
    const before = (await panel.boundingBox())!.width;
    const edge = (await page.locator('[data-test=lib-resizer]').boundingBox())!;
    await page.mouse.move(edge.x + edge.width / 2, edge.y + 200);
    await page.mouse.down();
    await page.mouse.move(edge.x + 60, edge.y + 200, { steps: 4 });
    await page.mouse.up();
    const after = (await panel.boundingBox())!.width;
    expect(after).toBeGreaterThan(before + 40);

    // Far to the right: a third of the page at most
    await page.mouse.move(edge.x + 60, edge.y + 200);
    await page.mouse.down();
    await page.mouse.move(edge.x + 900, edge.y + 200, { steps: 4 });
    await page.mouse.up();
    const page3 = (await page.locator('.lib-page').boundingBox())!.width / 3;
    expect((await panel.boundingBox())!.width).toBeLessThanOrEqual(page3 + 1);
});
