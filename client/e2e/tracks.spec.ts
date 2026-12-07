// The track table (redesign phase 5, spec docs/specs/mini-waveform.md): fluid scrolling over
// 10 000 rows (the UI gallery's table).
import { expect, test } from '@playwright/test';
import { join } from 'node:path';
import { openApp } from './helpers';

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
    // machines are slower). The macOS CI runners draw without a GPU and became slower (Dec 2026):
    // the last green commit measured 74-94 ms there too, so they get a wider budget. Rendering only
    // the visible rows (checked above) is what keeps the table fluid.
    const budget = process.env.CI && process.platform === 'darwin' ? 150 : 50;
    expect(frames.p95).toBeLessThan(budget);
    await expect(table.getByText('Track 10000', { exact: true }).or(table.getByText('Track 9999', { exact: true })).first()).toBeVisible();
});
