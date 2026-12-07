// Smoke (6.6): the main flows against the real backend, each one checked on disk.
import { expect, test } from '@playwright/test';
import { copyFileSync, existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { explorerAt, fileHasText, inbox, music, openApp, row, toolRun, nav } from './helpers';

test('the app opens and every main tab answers', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await openApp(page);
    const routes: Record<string, string> = {
        Collection: 'library', Tag: 'tag', Playlists: 'playlists', Discovery: 'discovery',
        Explorer: 'explorer', Edit: 'edit', Tools: 'autotagger',
    };
    for (const [tab, route] of Object.entries(routes)) {
        await nav(page, tab).click();
        await expect(page).toHaveURL(new RegExp(`#/${route}$`));
    }
    expect(errors).toEqual([]);
});

// The app shell (ADR 004): the command palette reaches screens and actions from the keyboard,
// and the sidebar collapses to icons and back, keeping its links
test('the command palette and the sidebar navigate', async ({ page }) => {
    await openApp(page, '/library');
    await page.locator('body').click({ position: { x: 600, y: 300 } });
    await page.keyboard.press('ControlOrMeta+k');
    const palette = page.locator('[data-test=command-palette]');
    await expect(palette).toBeVisible();
    await page.locator('[data-test=command-palette-input]').fill('export');
    // Enter opens the highlighted item: wait until the filter put Export & Sync there
    await expect(palette.locator('[aria-selected=true]')).toContainText('Export');
    await page.keyboard.press('Enter');
    await expect(page).toHaveURL(/#\/library\/export$/);
    await expect(palette).toHaveCount(0);
    await expect(nav(page, 'Export & Sync')).toHaveAttribute('aria-current', 'page');

    // An action: Settings
    await page.locator('[data-test=palette-open]').click();
    await page.locator('[data-test=command-palette-input]').fill('settings');
    await page.locator('[data-test="command-action:settings"]').click();
    await expect(palette).toHaveCount(0);
    await expect(page.locator('.q-dialog')).toContainText('Settings');
    await page.keyboard.press('Escape');

    // Collapsed: icons only, the links still work
    await page.locator('[data-test=nav-collapse]').click();
    const sidebar = page.locator('[data-test=app-sidebar]');
    await expect(sidebar).toHaveClass(/wl-sidebar--collapsed/);
    await page.locator('[data-test=app-sidebar]').getByRole('link', { name: 'Tag', exact: true }).click();
    await expect(page).toHaveURL(/#\/tag$/);
    await page.locator('[data-test=nav-collapse]').click();
    await expect(sidebar).not.toHaveClass(/wl-sidebar--collapsed/);
    // The choice is saved: a reload keeps it expanded (and the next tests start that way)
    await page.reload();
    await expect(nav(page, 'Explorer')).toBeVisible();
    await expect(sidebar).not.toHaveClass(/wl-sidebar--collapsed/);
});

test('Explorer copies a file and keeps the original', async ({ page }) => {
    await explorerAt(page, inbox);
    await row(page, 'tone_a.mp3').click();
    await page.keyboard.press('ControlOrMeta+KeyC');
    await explorerAt(page, music);
    await expect(row(page, 'in')).toBeVisible();
    await row(page, 'in').click();
    await page.keyboard.press('ControlOrMeta+KeyV');
    await expect(row(page, 'tone_a.mp3')).toBeVisible();
    const copy = join(music, 'tone_a.mp3');
    await expect.poll(() => existsSync(copy)).toBe(true);
    expect(readFileSync(copy).equals(readFileSync(join(inbox, 'tone_a.mp3')))).toBe(true);
});

test('Shift+Delete deletes nothing until the dialog is confirmed', async ({ page }) => {
    // The window-wide shortcut deleted for good at once, while the pane's dialog still asked
    const victim = join(inbox, 'keep_me.mp3');
    copyFileSync(join(inbox, 'tone_a.mp3'), victim);
    await explorerAt(page, inbox);
    await row(page, 'keep_me.mp3').click();
    await page.keyboard.press('Shift+Delete');
    // The modal one: Quasar may also have an empty seamless dialog in the page (seen on Windows CI)
    const dialog = page.getByRole('dialog').filter({ hasText: 'Delete permanently' });
    await expect(dialog).toBeVisible();
    await page.waitForTimeout(1000);
    expect(existsSync(victim)).toBe(true);
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await page.waitForTimeout(500);
    expect(existsSync(victim)).toBe(true);
    // Confirmed: now it goes
    await row(page, 'keep_me.mp3').click();
    await page.keyboard.press('Shift+Delete');
    await dialog.getByRole('button', { name: 'Delete' }).click();
    await expect.poll(() => existsSync(victim)).toBe(false);
});

test('Converter converts one file and keeps the original', async ({ page }) => {
    const dir = join(music, 'conv');
    await toolRun(page, '/converter', dir);
    await page.getByRole('button', { name: 'Start' }).click();
    const out = join(dir, 'tone_d.mp3');
    await expect.poll(() => existsSync(out), { timeout: 30_000 }).toBe(true);
    // Never a half file: it appears complete (an MP3 frame or an ID3 tag at the start)
    const head = readFileSync(out).subarray(0, 3);
    expect(head.toString('latin1') === 'ID3' || head[0] === 0xff).toBe(true);
    expect(existsSync(join(dir, 'tone_d.wav'))).toBe(true);
});

test('Loudness writes ReplayGain tags to one file', async ({ page }) => {
    const dir = join(music, 'loud');
    const file = join(dir, 'tone_e.mp3');
    const before = readFileSync(file);
    await toolRun(page, '/loudness', dir);
    await page.getByRole('button', { name: 'Start' }).click();
    await expect
        .poll(() => fileHasText(readFileSync(file), 'REPLAYGAIN_TRACK_GAIN') || fileHasText(readFileSync(file), 'replaygain_track_gain'), { timeout: 30_000 })
        .toBe(true);
    expect(readFileSync(file).length).toBeGreaterThan(before.length / 2);
});

test('Renamer previews the new name without touching the file', async ({ page }) => {
    const dir = join(music, 'ren');
    await toolRun(page, '/renamer', dir);
    await page.getByRole('tab', { name: 'Profiles' }).click();
    await page.getByText('Artist - Title', { exact: true }).click();
    await expect(page.getByText('Renamed Artist - Renamed Title.mp3')).toBeVisible();
    expect(existsSync(join(dir, 'tone_f.mp3'))).toBe(true);
    expect(existsSync(join(dir, 'Renamed Artist - Renamed Title.mp3'))).toBe(false);
});

test('a tag edited in the Tag view is saved to the file', async ({ page }) => {
    const file = join(inbox, 'tone_b.mp3');
    await explorerAt(page, inbox);
    await page.getByRole('button', { name: 'Open in Library' }).click();
    await nav(page, 'Tag').click();
    await page.getByText('Tone B', { exact: true }).first().click({ button: 'right' });
    await page.getByText('Edit Tags', { exact: true }).click();
    const title = page.locator('.q-dialog .row', { hasText: 'TIT2' }).locator('input').first();
    await expect(title).toHaveValue('Tone B');
    await title.fill('Smoke Title');
    await title.press('Tab');
    await page.getByRole('button', { name: 'Save & close' }).click();
    await expect.poll(() => fileHasText(readFileSync(file), 'Smoke Title')).toBe(true);
    expect(fileHasText(readFileSync(file), 'Test Artist')).toBe(true);
});

test('an .opus file plays', async ({ page }) => {
    await explorerAt(page, inbox);
    await page.getByRole('button', { name: 'Open in Library' }).click();
    await nav(page, 'Tag').click();
    await page.getByText('Tone C', { exact: true }).first().click();
    const elapsed = page.locator('.dj-time-elapsed');
    await page.getByTestId('player-play').click();
    await expect(page.locator('.dj-time-remaining')).not.toHaveText('-00:00.0');
    await expect.poll(async () => (await elapsed.textContent())?.trim(), { timeout: 15_000 }).not.toBe('00:00.0');
});
