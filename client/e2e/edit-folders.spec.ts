// Edit project folders (spec docs/specs/edit-project-folders.md): a folder and the project in it
// are kept by the backend, so they are still there after a reload with the webview's storage
// cleared. Bug it prevents: the folders lived only in localStorage (on macOS, WebKit's own
// storage), so a cleared data folder still showed them and cleared webview storage lost them.
import { expect, test } from '@playwright/test';
import { nav, openApp } from './helpers';

const FOLDER = 'E2E Folder';
const PROJECT = 'E2E In Folder';

test('Edit: a folder and its project survive a reload with the webview storage cleared', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await openApp(page, '/edit');
    const projectsBtn = page.getByRole('button', { name: 'Projects' });
    if (await projectsBtn.isVisible()) await projectsBtn.click();

    // A new folder is selected; a project created there goes into it
    await page.locator('.q-btn', { has: page.locator('.mdi-folder-plus-outline') }).first().click();
    const prompt = page.locator('.q-dialog').last();
    await prompt.locator('input').fill(FOLDER);
    await prompt.getByRole('button', { name: 'OK' }).click();
    const folderItem = page.locator('.q-item', { hasText: FOLDER }).first();
    await expect(folderItem).toHaveClass(/edit-hub-folder-active/);
    await page.getByLabel('Project Name').fill(PROJECT);
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.locator('.edit-project-title')).toContainText(PROJECT);

    // Reload with localStorage gone: the backend still has both
    await page.evaluate(() => localStorage.clear());
    await page.reload();
    await expect(nav(page, 'Explorer')).toBeVisible();
    if (await projectsBtn.isVisible()) await projectsBtn.click();
    await expect(folderItem).toBeVisible();
    await folderItem.click();
    const card = page.locator('.edit-hub-card', { hasText: PROJECT });
    await expect(card).toBeVisible();
    await expect(card).toContainText(FOLDER);

    // Deleting the folder keeps the project, now without a folder; then leave the hub as it was
    await folderItem.hover();
    await folderItem.locator('.q-btn', { has: page.locator('.mdi-close') }).click();
    await expect(page.locator('.q-item', { hasText: FOLDER })).toHaveCount(0);
    await expect(card).toContainText('No Folder', { ignoreCase: true });
    await card.locator('.q-btn', { has: page.locator('.mdi-delete-outline') }).click();
    await page.locator('.q-dialog').getByRole('button', { name: 'Delete Project' }).click();
    await expect(card).toHaveCount(0);
    expect(errors).toEqual([]);
});
