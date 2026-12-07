// Explorer → Info (docs/specs/explorer-info.md): a folder's total size, counts and space per
// format, and an audio file's sound and tags, from the context menu and the shortcut.
import { expect, test } from '@playwright/test';
import { topCard } from './dialogs';
import { explorerAt, inbox, music } from './helpers';

test('a folder shows its total size, counts and space by format', async ({ page }) => {
    await explorerAt(page, music);
    await page.locator('.exp-row', { hasText: /^\s*in\b/ }).first().click({ button: 'right' });
    await page.locator('[data-test=exp-info]').click();
    const card = topCard(page);
    await expect(card.locator('.wl-dialog__title')).toHaveText('in');
    await expect(card.locator('[data-test=info-kind]')).toHaveText('Folder');
    await expect(card.locator('[data-test=info-size]')).toContainText('bytes');
    await expect(card.locator('[data-test=info-size]')).not.toContainText('Calculating');
    await expect(card.locator('[data-test=info-contents]')).toContainText('files');
    await expect(card).toContainText('Space by format');
    await expect(card).toContainText('MP3');
    await expect(card.locator('[data-test=info-stop]')).toHaveCount(0);
    await card.getByRole('button', { name: 'Close' }).click();
    await expect(page.locator('.q-dialog')).toHaveCount(0);
});

test('an audio file shows its sound and tags, opened with the shortcut', async ({ page }) => {
    await explorerAt(page, inbox);
    await page.locator('.exp-row', { hasText: 'tone_a.mp3' }).first().click();
    await page.keyboard.press(process.platform === 'darwin' ? 'Meta+KeyI' : 'Alt+Enter');
    const card = topCard(page);
    await expect(card.locator('.wl-dialog__title')).toHaveText('tone_a.mp3');
    await expect(card.locator('[data-test=info-kind]')).toHaveText('MP3 audio');
    await expect(card).toContainText('0:03');
    await expect(card).toContainText('kbps');
    await expect(card).toContainText('Tone A');
    await expect(card).toContainText('Test Artist');
    await expect(card.locator('[data-test=info-bar]')).toHaveCount(0);
});
