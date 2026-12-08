// Library Export & Sync (spec docs/specs/library-export.md): an M3U destination is added in the
// Export & Sync tab, synced in the background, then synced again with nothing to change. Apple
// Music is only offered on macOS and is never synced here (it would change the user's Music).
import { expect, test } from '@playwright/test';
import { existsSync, mkdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { music, openApp, pickFolder } from './helpers';

test('an M3U destination syncs the playlists to a folder in the background', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const out = join(music, 'export-m3u');
    mkdirSync(out, { recursive: true });

    await openApp(page, '/library');
    await page.locator('[data-test=nav-export]').click();
    await expect(page).toHaveURL(/#\/library\/export$/);
    const list = page.locator('[data-test=export-list]');
    await expect(list).toBeVisible();

    // Add: Apple Music only on macOS
    await list.locator('[data-test=export-add]').click();
    await expect(page.locator('[data-test=export-add-appleMusic]')).toHaveCount(process.platform === 'darwin' ? 1 : 0);
    await page.locator('[data-test=export-add-m3u]').click();
    const editor = page.locator('[data-test=export-editor]');
    await expect(editor).toBeVisible();
    await page.waitForTimeout(400); // the dialog's open transition
    await editor.locator('[data-test=export-name]').fill('E2E USB');
    // The whole library goes along with every playlist
    await editor.locator('[data-test=export-library]').click();
    await expect(editor.locator('[data-test=export-library]')).toHaveAttribute('aria-checked', 'true');
    // No folder yet: Save stays off
    await expect(editor.locator('[data-test=export-save]')).toBeDisabled();
    await pickFolder(page, editor.locator('[data-test=folder-path-field]'), out);
    await editor.locator('[data-test=export-save]').click();
    await expect(editor).toBeHidden();

    // The new destination is open, never synced
    const detail = page.locator('[data-test=export-detail]');
    await expect(detail).toContainText('E2E USB');
    await expect(detail.locator('[data-test=export-state]')).toContainText('Never synced');

    // Sync: a job of Background tasks; the destination ends up to date
    await detail.locator('[data-test=export-sync]').click();
    await expect(detail.locator('[data-test=export-state]')).toContainText('Up to date', { timeout: 30_000 });
    await expect(detail.locator('[data-test=export-summary]').first()).toContainText('Completed');
    expect(existsSync(join(out, '.waxlab-export.json'))).toBe(true);
    expect(readFileSync(join(out, 'Library.m3u8'), 'utf8').startsWith('#EXTM3U')).toBe(true);
    const manifest = JSON.parse(readFileSync(join(out, '.waxlab-export.json'), 'utf8'));
    for (const rel of Object.keys(manifest.files)) {
        expect(readFileSync(join(out, rel), 'utf8').startsWith('#EXTM3U')).toBe(true);
    }

    // Again: nothing changed, the history keeps the first one
    await detail.locator('[data-test=export-sync]').click();
    await expect(detail.locator('[data-test=export-history]')).toBeVisible({ timeout: 30_000 });
    await expect(detail.locator('[data-test=export-state]')).toContainText('Up to date');
    if (process.env.WL_SCREENSHOTS) await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'export-detail.png') });

    // The sync's log opens in Background tasks, with its phase
    await detail.locator('[data-test=export-log]').click();
    const panel = page.locator('[data-test=tool-jobs-panel]');
    await expect(panel).toContainText('Export & Sync');
    await expect(panel.locator('[data-test=std-phases]')).toContainText('Playlists');
    await page.keyboard.press('Escape');

    // Another folder: the editor says what happens to the old one
    await detail.locator('[data-test=export-edit]').click();
    await expect(editor).toBeVisible();
    await page.waitForTimeout(400);
    await expect(editor.locator('[data-test=export-m3u-moved]')).toHaveCount(0);
    mkdirSync(join(music, 'export-m3u-2'), { recursive: true });
    await pickFolder(page, editor.locator('[data-test=folder-path-field]'), join(music, 'export-m3u-2'));
    await expect(editor.locator('[data-test=export-m3u-moved]')).toBeVisible();
    await editor.locator('[data-test=export-m3u-moved]').scrollIntoViewIfNeeded();
    if (process.env.WL_SCREENSHOTS) await editor.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'export-moved.png') });
    await editor.getByRole('button', { name: 'Cancel' }).click();
    await expect(editor).toBeHidden();

    // Delete: the files stay
    await detail.locator('[data-test=export-delete]').click();
    await page.locator('[data-test=export-delete-confirm]').click();
    await expect(page.locator('[data-test=export-item]', { hasText: 'E2E USB' })).toHaveCount(0);
    expect(existsSync(join(out, '.waxlab-export.json'))).toBe(true);
    expect(errors).toEqual([]);
});
