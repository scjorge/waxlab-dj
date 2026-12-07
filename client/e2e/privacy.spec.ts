// A folder refused by mistake in the macOS prompt: the app cannot ask again, so the error dialog
// says where to grant it and its button opens System Settings → Full Disk Access. Elsewhere the
// dialog stays the plain error. The recipe plays the backend's error event; the button's message
// is caught before it reaches the backend, so the test never opens System Settings.
import { expect, test } from '@playwright/test';
import { topCard } from './dialogs';
import { openApp } from './helpers';
import { fakeServer } from './ws';

test('a refused folder on macOS points to System Settings', async ({ page }) => {
    const sent: string[] = [];
    const server = await fakeServer(page, {
        fromClient: (msg) => {
            if (msg.action !== 'openPrivacySettings') return undefined;
            sent.push(msg.action);
            return null;
        },
    });
    await openApp(page, '/');
    await page.waitForTimeout(300);
    server.push({ action: 'error', message: 'permission denied: /Volumes/DJ', code: 'fs.permissionDenied', params: { path: '/Volumes/DJ' } });

    const card = topCard(page);
    await expect(card).toContainText('/Volumes/DJ');
    if (process.platform !== 'darwin') {
        await expect(card.getByRole('button', { name: 'Open Settings' })).toHaveCount(0);
        return;
    }
    await expect(card).toContainText('Full Disk Access');
    // Enter only closes it: System Settings open from the button alone
    await page.keyboard.press('Enter');
    await expect(page.locator('.q-dialog')).toHaveCount(0);
    expect(sent).toEqual([]);

    server.push({ action: 'error', message: 'permission denied: /Volumes/DJ', code: 'fs.permissionDenied', params: { path: '/Volumes/DJ' } });
    await topCard(page).getByRole('button', { name: 'Open Settings' }).click();
    await expect.poll(() => sent).toEqual(['openPrivacySettings']);
});

// The Explorer (and the folder picker) said only "could not open the folder" in a toast: a folder
// refused by macOS now opens the same dialog, with the guide to grant access
test('a folder macOS refuses in the Explorer points to System Settings', async ({ page }) => {
    const server = await fakeServer(page, {
        fromClient: (msg) => (msg.action === 'openPrivacySettings' ? null : undefined),
    });
    await openApp(page, '/explorer');
    await page.waitForTimeout(300);
    server.push({ action: 'explorerList', paneId: 'left:none', path: '/Volumes/DJ', error: 'permission denied: /Volumes/DJ' });
    // Elsewhere the Explorer keeps its notification (others, such as "New update available", may
    // show beside it)
    if (process.platform !== 'darwin') {
        await expect(page.locator('.q-notification', { hasText: 'Permission denied' })).toBeVisible();
        await expect(page.locator('.q-dialog')).toHaveCount(0);
        return;
    }
    const card = topCard(page);
    await expect(card).toContainText('/Volumes/DJ');
    await expect(card).toContainText('Full Disk Access');
    await expect(card.getByRole('button', { name: 'Open Settings' })).toBeVisible();
    await expect(page.locator('.q-notification')).toHaveCount(0);
});
