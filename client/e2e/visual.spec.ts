// Reference screenshots of the main screens (phase 6 risk control): breaking up the big
// components must not change how they look. Fonts and rendering differ per OS, so the baseline
// lives with the machine doing the refactor (macOS) and the CI runs only the smoke flows.
// Update on purpose with: npx playwright test visual --update-snapshots
import { expect, test, type Locator, type Page } from '@playwright/test';
import { closeDialog, openDialog } from './dialogs';
import { explorerAt, inbox, openApp, removeLibraryRoots } from './helpers';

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

/// The export dialog opens with the options of the last export (e2e/edit-export.spec.ts leaves
/// FLAC, loudness, master + tracks): back to the defaults. Nothing is saved until an export starts
async function exportDefaults(page: Page, card: Locator) {
    await card.locator('[data-test=export-format]').click();
    await page.getByRole('option', { name: 'WAV', exact: true }).click();
    await card.getByLabel('Bit depth').click();
    await page.getByRole('option', { name: '16-bit' }).click();
    await card.locator('[data-test=export-normalize]').getByRole('button', { name: 'Off' }).click();
    await card.locator('[data-test=export-targets]').getByRole('button', { name: 'Master', exact: true }).click();
    await expect(card).toContainText('WAV · 16-bit · Source rate · Stereo');
}

// Main dialogs (layout refactor, Phase 0): the card only, opened with its recipe of e2e/dialogs.ts.
// `mask` hides text that changes between runs (the temp folder in a path)
for (const [id, mask] of [
    ['ui-gallery-md', []],
    ['edit-export', []],
    ['qt-convert', ['.monospace']],
    ['smart-rules', []],
    ['playlist-node', []],
    ['settings', []],
    ['tag-editor', []],
    ['exit', []],
] as const) {
    test(`dialog ${id}`, async ({ page }) => {
        try {
            const card = await openDialog(page, id);
            if (id === 'edit-export') await exportDefaults(page, card);
            await expect(card).toHaveScreenshot(`dialog-${id}.png`, {
                mask: mask.map((m) => card.locator(m)), maxDiffPixelRatio: 0.01, animations: 'disabled',
            });
        } finally {
            await closeDialog(page, id);
        }
    });
}
