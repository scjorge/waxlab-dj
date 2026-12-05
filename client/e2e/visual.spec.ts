// Reference screenshots of the main screens (phase 6 risk control): breaking up the big
// components must not change how they look. Fonts and rendering differ per OS, so the baseline
// lives with the machine doing the refactor (macOS) and the CI runs only the smoke flows.
// Update on purpose with: npx playwright test visual --update-snapshots
import { expect, test, type Page } from '@playwright/test';
import { explorerAt, inbox, openApp } from './helpers';

test.skip(process.platform !== 'darwin' || !!process.env.CI, 'baseline is per OS; kept on macOS');

/// What changes from run to run or from machine to machine: the temp path, file dates, the
/// drives plugged in, the update notice, the player clock
function dynamic(page: Page) {
    return [
        page.locator('.q-notifications'),
        page.locator('.exp-breadcrumbs'),
        page.locator('.exp-col-date'),
        page.locator('.exp-sidebar'),
        page.locator('.dj-time-display'),
    ];
}

async function shot(page: Page, name: string) {
    // Let transitions and lazy panels settle; the startup "Loading platforms" dialog must be gone
    await expect(page.locator('.q-dialog')).toHaveCount(0);
    await page.waitForTimeout(600);
    await expect(page).toHaveScreenshot(name, { mask: dynamic(page), maxDiffPixelRatio: 0.01, animations: 'disabled' });
}

/// Earlier tests that open a folder in the Tag view leave it as a Library root; the baseline is the
/// empty Library, whatever ran before
async function removeLibraryRoots(page: Page) {
    const remove = page.locator('div.row', { has: page.locator('.mdi-folder-music') }).locator('.q-btn', { has: page.locator('.mdi-close') });
    // The roots load after the page: wait for a root or the empty-Library hint
    await expect(remove.or(page.getByText('Add one or more folders to define your Library')).first()).toBeVisible();
    while (await remove.count() > 0) {
        const n = await remove.count();
        await remove.first().click();
        await expect(remove).toHaveCount(n - 1);
    }
}

test('explorer', async ({ page }) => {
    await explorerAt(page, inbox);
    await shot(page, 'explorer.png');
});

test('tag view', async ({ page }) => {
    await explorerAt(page, inbox);
    await page.getByRole('button', { name: 'Open in Library' }).click();
    await page.getByRole('tab', { name: 'Tag' }).click();
    await expect(page.getByText('Tone A', { exact: true }).first()).toBeVisible();
    await shot(page, 'tag.png');
});

for (const [name, route] of [
    ['library', '/library'],
    ['playlists', '/playlists'],
    ['edit', '/edit'],
    ['autotagger', '/autotagger'],
    ['converter', '/converter'],
    ['loudness', '/loudness'],
    ['renamer', '/renamer'],
    ['analyzer', '/analyzer'],
    ['discovery', '/discovery'],
] as const) {
    test(name, async ({ page }) => {
        await openApp(page, route);
        if (name === 'library') await removeLibraryRoots(page);
        await shot(page, `${name}.png`);
    });
}
