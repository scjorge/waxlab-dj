// Backups (spec docs/specs/backups.md): "Back up to…" on a folder in the Explorer opens a new
// backup of it; it mirrors the folder into two copies, the copy that already had other files waits
// for confirmation, and a later sync changes only what changed in the reference. Removed files are
// deleted for good here (never the system trash, which on macOS is the real user's).
import { expect, test } from '@playwright/test';
import { existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { explorerAt, music, pickFolder } from './helpers';

function put(p: string, content: string) {
    mkdirSync(dirname(p), { recursive: true });
    writeFileSync(p, content);
}

/** Every file under `dir` (relative path), the backup's own marker left out */
function files(dir: string): string[] {
    return (readdirSync(dir, { recursive: true, withFileTypes: true }) as import('node:fs').Dirent[])
        .filter(e => e.isFile() && e.name !== '.waxlab-backup')
        .map(e => join(e.parentPath, e.name).slice(dir.length + 1).replace(/\\/g, '/'))
        .sort();
}

test('a backup mirrors a folder into its copies and asks before removing other files', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const root = join(music, 'backup-e2e');
    rmSync(root, { recursive: true, force: true });
    const ref = join(root, 'Sets');
    const [copy1, copy2] = [join(root, 'usb1', 'Sets'), join(root, 'usb2')];
    put(join(ref, 'a.mp3'), 'a1');
    put(join(ref, 'Sub', 'b.mp3'), 'b1');
    for (let i = 0; i < 10; i++) put(join(ref, 'pad', `${i}.mp3`), 'p');
    mkdirSync(copy1, { recursive: true });
    put(join(copy2, 'mine.mp3'), 'not in the reference');

    // "Back up to…" on the folder: Export & Sync with a new backup of it
    await explorerAt(page, root);
    await page.locator('.exp-row', { hasText: /^\s*Sets\b/ }).first().click({ button: 'right' });
    await page.locator('[data-test=explorer-backup]').click();
    await expect(page).toHaveURL(/#\/library\/export$/);
    const editor = page.locator('[data-test=export-editor]');
    await expect(editor).toBeVisible();
    await page.waitForTimeout(400); // the dialog's open transition
    // The folder field shows the folder as the backend resolved it: /var is /private/var on macOS, and
    // a Windows 8.3 short name (RUNNER~1) is the long one, which only the native realpath expands
    const reference = editor.locator('[data-test=backup-options] [data-test=folder-path-field]').first();
    await expect(reference).toContainText('Sets');
    await reference.hover();
    await expect(page.locator('.q-tooltip')).toHaveText(realpathSync.native(ref));
    // No copy yet: Save stays off
    await expect(editor.locator('[data-test=export-save]')).toBeDisabled();
    // Each folder field opens the folder picker in a dialog, as in Settings
    const copyField = (n: number) => editor.locator('[data-test=backup-copy] [data-test=folder-path-field]').nth(n);
    if (process.env.WL_SCREENSHOTS) {
        await copyField(0).click();
        await page.waitForTimeout(400);
        await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'backup-picker.png') });
        await page.keyboard.press('Escape');
    }
    await pickFolder(page, copyField(0), copy1);
    await editor.locator('[data-test=backup-add-copy]').click();
    await pickFolder(page, copyField(1), copy2);
    // Deleting for good is asked first
    await editor.locator('[data-test=backup-removed]').getByRole('button', { name: 'Delete permanently' }).click();
    await page.locator('[data-test=backup-permanent-yes]').click();
    if (process.env.WL_SCREENSHOTS) await editor.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'backup-editor.png') });
    await editor.locator('[data-test=export-save]').click();
    await expect(editor).toBeHidden();

    const detail = page.locator('[data-test=export-detail]');
    await expect(detail.locator('[data-test=export-state]')).toContainText('Never synced');
    await expect(detail.locator('[data-test=backup-copies]')).toContainText('Not synced yet');

    // The preview: the second copy has a file the reference lacks, so it waits
    await detail.locator('[data-test=export-preview]').click();
    const preview = detail.locator('[data-test=backup-preview]');
    await expect(preview.locator('[data-test=backup-preview-copy]')).toHaveCount(2);
    await expect(preview.locator('[data-test=backup-confirm-reason]')).toHaveCount(1);
    await expect(preview).toContainText('mine.mp3');

    // Sync now: the first copy is made, the second left as it was
    await detail.locator('[data-test=export-sync]').click();
    await expect(detail.locator('[data-test=export-summary]').first()).toContainText('warnings', { timeout: 30_000 });
    expect(files(copy1)).toEqual(files(ref));
    expect(files(copy2)).toEqual(['mine.mp3']);

    // Confirmed: the second copy too, its own file deleted
    await detail.locator('[data-test=export-preview]').click();
    await preview.locator('[data-test=backup-confirm-sync]').click();
    await expect(detail.locator('[data-test=export-state]')).toContainText('Up to date', { timeout: 30_000 });
    expect(files(copy2)).toEqual(files(ref));
    if (process.env.WL_SCREENSHOTS) await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'backup-detail.png') });

    // A changed, a new and a removed file: only those change in the copies
    put(join(ref, 'a.mp3'), 'a2 changed');
    put(join(ref, 'New', 'c.mp3'), 'c1');
    rmSync(join(ref, 'Sub', 'b.mp3'));
    await detail.locator('[data-test=export-sync]').click();
    await expect.poll(() => files(copy1), { timeout: 30_000 }).toEqual(files(ref));
    await expect.poll(() => files(copy2), { timeout: 30_000 }).toEqual(files(ref));
    await expect(detail.locator('[data-test=export-state]')).toContainText('Up to date', { timeout: 30_000 });
    for (const c of [copy1, copy2]) {
        expect(files(c)).toEqual(files(ref));
        expect(readFileSync(join(c, 'a.mp3'), 'utf8')).toBe('a2 changed');
        expect(existsSync(join(c, 'Sub', 'b.mp3'))).toBe(false);
    }
    expect(readFileSync(join(ref, 'a.mp3'), 'utf8')).toBe('a2 changed');
    expect(errors).toEqual([]);
});
