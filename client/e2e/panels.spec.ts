// Side panels and dialogs keep their size where the user expects it: Tag's inspector widens by
// dragging its left edge (and keeps the width), the side panels narrow with the window, and the
// Settings dialog is one size whatever the tab.
import { expect, test } from '@playwright/test';
import { nav, openApp } from './helpers';

test("Tag's inspector widens by dragging its left edge, and keeps the width", async ({ page }) => {
    await openApp(page, '/tag');
    // Tag shows a short "loading platforms" dialog when it opens: wait until it has come and gone
    await page.getByText('Loading platforms...').waitFor({ timeout: 3000 }).catch(() => undefined);
    await expect(page.locator('.q-dialog')).toHaveCount(0);
    const inspector = page.locator('[data-test=inspector]');
    const before = (await inspector.boundingBox())!.width;
    const edge = (await page.locator('[data-test=inspector-resizer]').boundingBox())!;
    await page.mouse.move(edge.x + 2, edge.y + 100);
    await page.mouse.down();
    await page.mouse.move(edge.x - 98, edge.y + 100, { steps: 5 });
    await page.mouse.up();
    const after = (await inspector.boundingBox())!.width;
    expect(after).toBeGreaterThan(before + 80);

    // Saved in the settings: another screen and back keeps it
    await nav(page, 'Collection').click();
    await nav(page, 'Tag').click();
    await expect.poll(async () => Math.round((await inspector.boundingBox())!.width)).toBe(Math.round(after));
});

test('the side panels narrow with the window', async ({ page }) => {
    // At most about a fifth of a 1200 px window, whatever width was dragged (260 by default)
    await page.setViewportSize({ width: 1200, height: 900 });
    for (const [route, panel] of [['/library', '.lib-sidebar'], ['/discovery', '.discovery-sidebar'], ['/playlists', '.playlists-sidebar']]) {
        await openApp(page, route);
        const w = (await page.locator(panel).boundingBox())!.width;
        expect(w, route).toBeLessThanOrEqual(0.24 * 1200 + 1);
        expect(w, route).toBeGreaterThanOrEqual(200);
    }
    // Discovery's four modes are all visible, none cut off
    await openApp(page, '/discovery');
    for (const mode of ['Seed & Grow', 'Set Journey', '2D Galaxy', 'Clusters']) {
        await expect(page.locator('[data-test=disc-mode]').getByRole('button', { name: mode })).toBeInViewport({ ratio: 1 });
    }
});

test('the Settings dialog keeps one size and its tabs one width on every tab', async ({ page }) => {
    await openApp(page);
    await page.locator('[data-test=open-settings]').click();
    const dialog = page.locator('.wl-dialog');
    const tabs = dialog.locator('.q-tabs').first().getByRole('tab');
    const sizes = new Set<string>();
    for (const name of ['Tag', 'Explorer', 'Stream', 'Edit', 'General']) {
        await tabs.filter({ hasText: name }).click();
        await page.waitForTimeout(300);
        const box = (await dialog.boundingBox())!;
        const first = (await tabs.first().boundingBox())!;
        sizes.add(`${Math.round(box.width)}x${Math.round(box.height)} ${Math.round(first.width)}`);
    }
    expect([...sizes]).toHaveLength(1);
});
